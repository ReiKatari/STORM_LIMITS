use url::Url;

#[derive(Debug, Clone)]
pub struct TotpSnapshot {
    #[allow(dead_code)]
    pub code_raw: String,
    pub code_formatted: String,
    pub next_code_formatted: String,
    pub seconds_remaining: u64,
    pub window_end_unix: u64,
}

pub fn extract_totp_secret(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Empty TOTP secret".to_string());
    }

    let candidate = if trimmed.to_ascii_lowercase().starts_with("otpauth://") {
        let parsed = Url::parse(trimmed).map_err(|_| "Invalid otpauth URI".to_string())?;
        parsed
            .query_pairs()
            .find(|(k, _)| k.eq_ignore_ascii_case("secret"))
            .map(|(_, v)| v.into_owned())
            .ok_or_else(|| "Missing secret parameter in otpauth URI".to_string())?
    } else {
        trimmed.to_string()
    };

    let normalized: String = candidate
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if normalized.is_empty() {
        return Err("Empty Base32 secret".to_string());
    }

    decode_base32(&normalized)?;
    Ok(normalized)
}

pub fn decode_base32(input: &str) -> Result<Vec<u8>, String> {
    let mut buffer: u32 = 0;
    let mut bits_left: u8 = 0;
    let mut out = Vec::with_capacity(input.len() * 5 / 8);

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
            out.push(((buffer >> bits_left) & 0xFF) as u8);
        }
    }

    if out.is_empty() {
        return Err("TOTP key decoded to zero bytes".to_string());
    }
    Ok(out)
}

fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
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

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

fn hmac_sha1(key: &[u8], message: &[u8]) -> [u8; 20] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha1_digest(key);
        k_block[..20].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Vec::with_capacity(64 + message.len());
    for &b in &k_block {
        inner.push(b ^ 0x36);
    }
    inner.extend_from_slice(message);
    let inner_hash = sha1_digest(&inner);

    let mut outer = [0u8; 64 + 20];
    for (i, &b) in k_block.iter().enumerate() {
        outer[i] = b ^ 0x5C;
    }
    outer[64..].copy_from_slice(&inner_hash);
    sha1_digest(&outer)
}

fn hotp_6(key: &[u8], counter: u64) -> String {
    let hmac = hmac_sha1(key, &counter.to_be_bytes());
    let offset = (hmac[19] & 0x0F) as usize;
    let bin = ((hmac[offset] as u32 & 0x7F) << 24)
        | ((hmac[offset + 1] as u32) << 16)
        | ((hmac[offset + 2] as u32) << 8)
        | (hmac[offset + 3] as u32);
    let code = bin % 1_000_000;
    format!("{code:06}")
}

fn format_code_3_3(raw: &str) -> String {
    if raw.len() == 6 {
        format!("{} {}", &raw[0..3], &raw[3..6])
    } else {
        raw.to_string()
    }
}

pub fn generate_totp(secret_input: &str, unix_secs: u64) -> Result<TotpSnapshot, String> {
    let normalized = extract_totp_secret(secret_input)?;
    let key = decode_base32(&normalized)?;
    let step = unix_secs / 30;
    let rem = 30 - (unix_secs % 30);
    let window_end_unix = (step + 1) * 30;

    let raw = hotp_6(&key, step);
    let next_raw = hotp_6(&key, step + 1);

    Ok(TotpSnapshot {
        code_formatted: format_code_3_3(&raw),
        code_raw: raw,
        next_code_formatted: format_code_3_3(&next_raw),
        seconds_remaining: rem,
        window_end_unix,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc6238_sha1_vectors_match() {
        // RFC 6238 ASCII "12345678901234567890" -> Base32 "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"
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
}
