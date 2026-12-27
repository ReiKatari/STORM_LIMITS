use std::ptr;
use std::sync::atomic::{compiler_fence, Ordering};

use url::Url;

#[derive(Debug, Clone)]
pub struct TotpSnapshot {
    pub code_formatted: String,
    pub next_code_formatted: String,
    pub seconds_remaining: u64,
    pub window_end_unix: u64,
    #[cfg(test)]
    pub code_raw: String,
}

pub fn zeroize_slice(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        unsafe {
            ptr::write_volatile(b, 0);
        }
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn zeroize_string(s: &mut String) {
    // SAFETY: Writing zero bytes (ASCII NUL) preserves valid UTF-8.
    let bytes = unsafe { s.as_bytes_mut() };
    zeroize_slice(bytes);
    s.clear();
}

pub fn extract_totp_secret(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty TOTP secret".to_string());
    }

    let mut candidate = if trimmed.to_ascii_lowercase().starts_with("otpauth://") {
        let parsed = Url::parse(trimmed).map_err(|_| "Invalid otpauth URI".to_string())?;
        parsed
            .query_pairs()
            .find(|(k, _)| k.eq_ignore_ascii_case("secret"))
            .map(|(_, v)| v.into_owned())
            .ok_or_else(|| "Missing secret parameter in otpauth URI".to_string())?
    } else {
        trimmed.to_string()
    };

    let mut normalized: String = candidate
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    zeroize_string(&mut candidate);

    if normalized.is_empty() {
        return Err("Empty Base32 secret".to_string());
    }

    let mut key_buf = [0u8; 128];
    let res = decode_base32_into(&normalized, &mut key_buf);
    zeroize_slice(&mut key_buf);
    match res {
        Ok(_) => Ok(normalized),
        Err(e) => {
            zeroize_string(&mut normalized);
            Err(e)
        }
    }
}

/// Decodes a Base32 secret directly into a caller-provided stack buffer (up to 128 bytes / 1024 bits),
/// falling back cleanly with an error if the key exceeds 128 bytes or contains invalid Base32 chars.
fn decode_base32_into(input: &str, out: &mut [u8]) -> Result<usize, String> {
    let mut buffer: u32 = 0;
    let mut bits_left: u8 = 0;
    let mut len = 0usize;

    for ch in input.bytes() {
        if ch.is_ascii_whitespace() || ch == b'-' || ch == b'=' {
            continue;
        }
        let val = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a',
            b'2'..=b'7' => ch - b'2' + 26,
            _ => return Err("Invalid Base32 character in TOTP key".to_string()),
        };
        buffer = (buffer << 5) | (val as u32);
        bits_left += 5;
        if bits_left >= 8 {
            bits_left -= 8;
            if len >= out.len() {
                return Err("TOTP key exceeds maximum supported length".to_string());
            }
            out[len] = ((buffer >> bits_left) & 0xFF) as u8;
            len += 1;
        }
    }

    if len == 0 {
        return Err("TOTP key decoded to zero bytes".to_string());
    }
    Ok(len)
}

#[inline]
fn sha1_compress(state: &mut [u32; 5], block: &[u8; 64]) {
    let mut w = [0u32; 80];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([
            block[i * 4],
            block[i * 4 + 1],
            block[i * 4 + 2],
            block[i * 4 + 3],
        ]);
    }
    for i in 16..80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
    }

    let (mut a, mut b, mut c, mut d, mut e) =
        (state[0], state[1], state[2], state[3], state[4]);
    for (i, &wi) in w.iter().enumerate() {
        let (f, k) = match i {
            0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
            20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
            40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
            _ => (b ^ c ^ d, 0xCA62_C1D6),
        };
        let temp = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(wi);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = temp;
    }

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
}

/// Zero-allocation streaming SHA-1 over slices (no heap Vec).
fn sha1_digest_chunks(chunks: &[&[u8]]) -> [u8; 20] {
    let mut state = [
        0x6745_2301u32,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let mut block = [0u8; 64];
    let mut pos = 0usize;
    let mut total_len = 0u64;

    for &slice in chunks {
        total_len = total_len.wrapping_add(slice.len() as u64);
        let mut idx = 0usize;
        while idx < slice.len() {
            let take = (64 - pos).min(slice.len() - idx);
            block[pos..pos + take].copy_from_slice(&slice[idx..idx + take]);
            pos += take;
            idx += take;
            if pos == 64 {
                sha1_compress(&mut state, &block);
                pos = 0;
            }
        }
    }

    block[pos] = 0x80;
    pos += 1;
    if pos > 56 {
        block[pos..64].fill(0);
        sha1_compress(&mut state, &block);
        pos = 0;
    }
    block[pos..56].fill(0);
    let bit_len = total_len.wrapping_mul(8);
    block[56..64].copy_from_slice(&bit_len.to_be_bytes());
    sha1_compress(&mut state, &block);
    zeroize_slice(&mut block);

    let mut out = [0u8; 20];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn hmac_sha1_stack(key: &[u8], message: &[u8]) -> [u8; 20] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha1_digest_chunks(&[key]);
        k_block[..20].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = k_block[i] ^ 0x36;
        opad[i] = k_block[i] ^ 0x5C;
    }
    let inner_hash = sha1_digest_chunks(&[&ipad, message]);
    let digest = sha1_digest_chunks(&[&opad, &inner_hash]);

    zeroize_slice(&mut k_block);
    zeroize_slice(&mut ipad);
    zeroize_slice(&mut opad);
    digest
}

fn hotp_6(key: &[u8], counter: u64) -> ([u8; 6], String) {
    let hmac = hmac_sha1_stack(key, &counter.to_be_bytes());
    let offset = (hmac[19] & 0x0F) as usize;
    let bin = ((hmac[offset] as u32 & 0x7F) << 24)
        | ((hmac[offset + 1] as u32) << 16)
        | ((hmac[offset + 2] as u32) << 8)
        | (hmac[offset + 3] as u32);
    let mut code = bin % 1_000_000;
    let mut digits = [b'0'; 6];
    for i in (0..6).rev() {
        digits[i] = b'0' + (code % 10) as u8;
        code /= 10;
    }
    let mut formatted = String::with_capacity(7);
    formatted.push(digits[0] as char);
    formatted.push(digits[1] as char);
    formatted.push(digits[2] as char);
    formatted.push(' ');
    formatted.push(digits[3] as char);
    formatted.push(digits[4] as char);
    formatted.push(digits[5] as char);
    (digits, formatted)
}

/// Single-decode stack-buffered TOTP generator with automatic secret zeroization.
pub fn generate_totp(secret_input: &str, unix_secs: u64) -> Result<TotpSnapshot, String> {
    let trimmed = secret_input.trim();
    if trimmed.is_empty() {
        return Err("Empty TOTP secret".to_string());
    }

    let mut key_buf = [0u8; 128];
    let key_len = if trimmed.len() >= 10 && trimmed[..10].eq_ignore_ascii_case("otpauth://") {
        let parsed = Url::parse(trimmed).map_err(|_| "Invalid otpauth URI".to_string())?;
        let mut secret_param = parsed
            .query_pairs()
            .find(|(k, _)| k.eq_ignore_ascii_case("secret"))
            .map(|(_, v)| v.into_owned())
            .ok_or_else(|| "Missing secret parameter in otpauth URI".to_string())?;
        let res = decode_base32_into(&secret_param, &mut key_buf);
        zeroize_string(&mut secret_param);
        res
    } else {
        decode_base32_into(trimmed, &mut key_buf)
    };

    let key_len = match key_len {
        Ok(n) => n,
        Err(e) => {
            zeroize_slice(&mut key_buf);
            return Err(e);
        }
    };

    let step = unix_secs / 30;
    let rem = 30 - (unix_secs % 30);
    let window_end_unix = (step + 1) * 30;

    let (raw_digits, code_formatted) = hotp_6(&key_buf[..key_len], step);
    let (_, next_code_formatted) = hotp_6(&key_buf[..key_len], step + 1);
    zeroize_slice(&mut key_buf);

    #[cfg(test)]
    let code_raw = String::from_utf8(raw_digits.to_vec()).unwrap_or_default();
    #[cfg(not(test))]
    let _ = raw_digits;

    Ok(TotpSnapshot {
        code_formatted,
        next_code_formatted,
        seconds_remaining: rem,
        window_end_unix,
        #[cfg(test)]
        code_raw,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6238_sha1_vectors_match() {
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        assert_eq!(generate_totp(secret, 59).unwrap().code_raw, "287082");
        assert_eq!(
            generate_totp(secret, 1_111_111_109).unwrap().code_raw,
            "081804"
        );
        assert_eq!(
            generate_totp(secret, 1_234_567_890).unwrap().code_raw,
            "005924"
        );
    }

    #[test]
    fn normalizes_spaces_hyphens_and_otpauth_uri() {
        let s1 = generate_totp("jbsw-y3dp ehpk 3pxp", 1_700_000_000).unwrap();
        let s2 = generate_totp(
            "otpauth://totp/Google:user@gmail.com?secret=JBSWY3DPEHPK3PXP&issuer=Google",
            1_700_000_000,
        )
        .unwrap();
        assert_eq!(s1.code_raw, s2.code_raw);
        assert_eq!(s1.code_formatted.len(), 7);
    }

    #[test]
    fn zeroize_helpers_clear_sensitive_buffers() {
        let mut buf = [0xABu8; 32];
        zeroize_slice(&mut buf);
        assert!(buf.iter().all(|&b| b == 0));

        let mut secret = "SuperSecret2FAKey!".to_string();
        zeroize_string(&mut secret);
        assert!(secret.is_empty());
    }
}
