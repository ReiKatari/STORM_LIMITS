use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use chrono::Utc;
use serde_json::Value;

use crate::models::UpdateInfo;

const SGW_LATEST_URL: &str =
    "https://stormgamesworld.ru/api/programs/releases?repo=STORM_LIMITS&latest=1";
const GITHUB_LATEST_URL: &str =
    "https://api.github.com/repos/ReiKatari/STORM_LIMITS/releases/latest";

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn normalize_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let cleaned = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let core = cleaned
        .split(['-', '+', ' '])
        .next()
        .unwrap_or(cleaned)
        .trim();
    let mut parts = core.split('.').filter(|s| !s.is_empty());
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    Some((major, minor, patch))
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    let Some(r) = normalize_semver(remote) else {
        return false;
    };
    let Some(c) = normalize_semver(current) else {
        return false;
    };
    r > c
}

fn find_setup_asset(assets: &[Value]) -> (String, String, u64) {
    let mut fallback = (String::new(), String::new(), 0u64);
    for a in assets {
        let name = a
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let url = a
            .get("browser_download_url")
            .or_else(|| a.get("download_url"))
            .or_else(|| a.get("url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let size = a
            .get("size")
            .or_else(|| a.get("sizeBytes"))
            .or_else(|| a.get("size_bytes"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if url.is_empty() || name.is_empty() {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with("_setup.exe") || lower.ends_with("setup.exe") {
            return (name, url, size);
        }
        if fallback.0.is_empty() && lower.ends_with(".exe") {
            fallback = (name, url, size);
        }
    }
    fallback
}

fn parse_release_json(json: &Value, source: &str) -> Option<UpdateInfo> {
    let rel = json.get("release").unwrap_or(json);
    let tag = rel
        .get("tag_name")
        .or_else(|| rel.get("version"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string();
    if tag.is_empty() {
        return None;
    }
    let current = current_version().to_string();
    let has_update = is_newer_version(&tag, &current);
    let title = rel
        .get("name")
        .or_else(|| rel.get("title"))
        .and_then(|v| v.as_str())
        .unwrap_or(&format!("STORM LIMITS {tag}"))
        .to_string();
    let notes = rel
        .get("body")
        .or_else(|| rel.get("notes"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let published_at = rel
        .get("published_at")
        .or_else(|| rel.get("createdAt"))
        .or_else(|| rel.get("created_at"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let default_url = if source == "github" {
        format!("https://github.com/ReiKatari/STORM_LIMITS/releases/tag/{tag}")
    } else {
        "https://stormgamesworld.ru/programs?repo=STORM_LIMITS".to_string()
    };
    let release_url = rel
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("https://"))
        .map(|s| {
            if s.contains("0.0.0.0") {
                default_url.clone()
            } else {
                s.to_string()
            }
        })
        .unwrap_or(default_url);
    let assets = rel
        .get("assets")
        .and_then(|v| v.as_array())
        .map(|v| v.as_slice())
        .unwrap_or(&[]);
    let (asset_name, download_url, asset_size) = find_setup_asset(assets);

    let (sgw_download_url, sgw_asset_name, sgw_asset_size, sgw_release_url) =
        if source == "stormgamesworld" {
            (
                download_url.clone(),
                asset_name.clone(),
                asset_size,
                release_url.clone(),
            )
        } else {
            (String::new(), String::new(), 0, String::new())
        };
    let (github_download_url, github_asset_name, github_asset_size, github_release_url) =
        if source == "github" {
            (
                download_url.clone(),
                asset_name.clone(),
                asset_size,
                release_url.clone(),
            )
        } else {
            (String::new(), String::new(), 0, String::new())
        };

    Some(UpdateInfo {
        current_version: current,
        latest_version: tag,
        has_update,
        title,
        notes,
        download_url,
        source: source.to_string(),
        asset_name,
        checked_at: Utc::now().to_rfc3339(),
        published_at,
        asset_size,
        release_url,
        sgw_download_url,
        sgw_asset_name,
        sgw_asset_size,
        sgw_release_url,
        github_download_url,
        github_asset_name,
        github_asset_size,
        github_release_url,
        error: String::new(),
    })
}

async fn fetch_mirror(client: &reqwest::Client, url: &str, source: &str) -> Option<UpdateInfo> {
    let mut req = client
        .get(url)
        .timeout(Duration::from_secs(7))
        .header("User-Agent", format!("STORM-LIMITS/{}", current_version()));
    if source == "github" {
        req = req.header("Accept", "application/vnd.github+json");
    }
    let resp = req.send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let json = resp.json::<Value>().await.ok()?;
    parse_release_json(&json, source)
}

fn populate_matching_mirrors(
    mut chosen: UpdateInfo,
    sgw_opt: Option<UpdateInfo>,
    gh_opt: Option<UpdateInfo>,
) -> UpdateInfo {
    let target_ver = normalize_semver(&chosen.latest_version);
    if let Some(s) = sgw_opt {
        if normalize_semver(&s.latest_version) == target_ver {
            chosen.sgw_download_url = s.download_url;
            chosen.sgw_asset_name = s.asset_name;
            chosen.sgw_asset_size = s.asset_size;
            chosen.sgw_release_url = s.release_url;
            if chosen.published_at.is_empty() {
                chosen.published_at = s.published_at;
            }
        }
    }
    if let Some(g) = gh_opt {
        if normalize_semver(&g.latest_version) == target_ver {
            chosen.github_download_url = g.download_url;
            chosen.github_asset_name = g.asset_name;
            chosen.github_asset_size = g.asset_size;
            chosen.github_release_url = g.release_url;
            if chosen.published_at.is_empty() {
                chosen.published_at = g.published_at;
            }
        }
    }
    chosen
}

pub async fn check_for_updates(client: &reqwest::Client) -> UpdateInfo {
    let cur = current_version().to_string();
    let (sgw_opt, gh_opt) = tokio::join!(
        fetch_mirror(client, SGW_LATEST_URL, "stormgamesworld"),
        fetch_mirror(client, GITHUB_LATEST_URL, "github")
    );

    let chosen = match (sgw_opt.as_ref(), gh_opt.as_ref()) {
        (Some(s), Some(g)) => {
            let sv = normalize_semver(&s.latest_version).unwrap_or((0, 0, 0));
            let gv = normalize_semver(&g.latest_version).unwrap_or((0, 0, 0));
            if gv > sv {
                g.clone()
            } else {
                s.clone()
            }
        }
        (Some(s), None) => s.clone(),
        (None, Some(g)) => g.clone(),
        (None, None) => {
            return UpdateInfo {
                current_version: cur.clone(),
                latest_version: cur,
                has_update: false,
                title: String::new(),
                notes: String::new(),
                download_url: String::new(),
                source: "error".to_string(),
                asset_name: String::new(),
                checked_at: Utc::now().to_rfc3339(),
                published_at: String::new(),
                asset_size: 0,
                release_url: String::new(),
                sgw_download_url: String::new(),
                sgw_asset_name: String::new(),
                sgw_asset_size: 0,
                sgw_release_url: String::new(),
                github_download_url: String::new(),
                github_asset_name: String::new(),
                github_asset_size: 0,
                github_release_url: String::new(),
                error: "ERR:update_error_default".to_string(),
            };
        }
    };

    populate_matching_mirrors(chosen, sgw_opt, gh_opt)
}

pub fn is_allowed_initial_download_url(raw_url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(raw_url.trim()) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    let path_lc = parsed.path().to_ascii_lowercase();
    match host.as_str() {
        "stormgamesworld.ru" => {
            path_lc.contains("storm_limits")
                || path_lc.contains("storm-limits")
                || path_lc.starts_with("/api/releases/")
                || path_lc.starts_with("/uploads/")
                || path_lc.starts_with("/releases/")
        }
        "github.com" => path_lc.starts_with("/reikatari/storm_limits/releases/download/"),
        "api.github.com" => path_lc.starts_with("/repos/reikatari/storm_limits/releases/"),
        _ => false,
    }
}

pub fn is_allowed_download_url(raw_url: &str) -> bool {
    if is_allowed_initial_download_url(raw_url) {
        return true;
    }
    let Ok(parsed) = url::Url::parse(raw_url.trim()) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    let path_lc = parsed.path().to_ascii_lowercase();
    matches!(
        host.as_str(),
        "objects.githubusercontent.com" | "release-assets.githubusercontent.com"
    ) && !path_lc.is_empty()
        && path_lc != "/"
}

pub fn extract_expected_sha256(notes: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.to_ascii_lowercase();
    for line in notes.lines() {
        let lower = line.to_ascii_lowercase();
        if !target.is_empty() && !lower.contains(&target) {
            continue;
        }
        for tok in line.split(|c: char| !c.is_ascii_hexdigit()) {
            if tok.len() == 64 {
                return Some(tok.to_ascii_lowercase());
            }
        }
    }
    None
}

/// Verifies the LEAF Authenticode signer certificate (not an arbitrary store cert) belongs to STORM TEAM (P1-756).
fn verify_signer_is_storm(path: &std::path::Path) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::Cryptography::{
        CertCloseStore, CertFreeCertificateContext, CertGetNameStringW, CertGetSubjectCertificateFromStore,
        CryptMsgClose, CryptMsgGetParam, CryptQueryObject, CERT_INFO,
        CERT_NAME_SIMPLE_DISPLAY_TYPE, CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
        CERT_QUERY_FORMAT_FLAG_BINARY, CERT_QUERY_OBJECT_FILE, CMSG_SIGNER_INFO,
        CMSG_SIGNER_INFO_PARAM, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
    };
    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let mut store: *mut std::ffi::c_void = std::ptr::null_mut();
    let mut msg: *mut std::ffi::c_void = std::ptr::null_mut();
    let ok = unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            wide.as_ptr() as *const _,
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut store,
            &mut msg,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 || store.is_null() || msg.is_null() {
        unsafe {
            if !store.is_null() {
                CertCloseStore(store, 0);
            }
            if !msg.is_null() {
                CryptMsgClose(msg);
            }
        }
        return false;
    }

    let mut matched = false;
    unsafe {
        let mut signer_size: u32 = 0;
        if CryptMsgGetParam(
            msg,
            CMSG_SIGNER_INFO_PARAM,
            0,
            std::ptr::null_mut(),
            &mut signer_size,
        ) != 0
            && signer_size >= std::mem::size_of::<CMSG_SIGNER_INFO>() as u32
        {
            let mut buf = vec![0u8; signer_size as usize];
            if CryptMsgGetParam(
                msg,
                CMSG_SIGNER_INFO_PARAM,
                0,
                buf.as_mut_ptr() as *mut _,
                &mut signer_size,
            ) != 0
            {
                let signer = &*(buf.as_ptr() as *const CMSG_SIGNER_INFO);
                let mut cert_info: CERT_INFO = std::mem::zeroed();
                cert_info.Issuer = signer.Issuer;
                cert_info.SerialNumber = signer.SerialNumber;
                let leaf = CertGetSubjectCertificateFromStore(
                    store,
                    X509_ASN_ENCODING | PKCS_7_ASN_ENCODING,
                    &cert_info,
                );
                if !leaf.is_null() {
                    let mut name_buf = [0u16; 256];
                    let chars = CertGetNameStringW(
                        leaf,
                        CERT_NAME_SIMPLE_DISPLAY_TYPE,
                        0,
                        std::ptr::null_mut(),
                        name_buf.as_mut_ptr(),
                        name_buf.len() as u32,
                    );
                    if chars > 1 {
                        let subject =
                            String::from_utf16_lossy(&name_buf[..(chars as usize - 1)])
                                .to_ascii_uppercase();
                        matched = subject.contains("STORM SERTIFICATE")
                            || subject.contains("STORM TEAM");
                    }
                    CertFreeCertificateContext(leaf);
                }
            }
        }
        CertCloseStore(store, 0);
        CryptMsgClose(msg);
    }
    matched
}

fn run_win_verify_trust(path: &std::path::Path, revoke_flags: u32) -> i32 {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::WinTrust::{
        WinVerifyTrust, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
        WINTRUST_FILE_INFO, WTD_CHOICE_FILE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
        WTD_UI_NONE,
    };
    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: wide.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut trust_data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        pPolicyCallbackData: std::ptr::null_mut(),
        pSIPClientData: std::ptr::null_mut(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: revoke_flags,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        hWVTStateData: std::ptr::null_mut(),
        pwszURLReference: std::ptr::null_mut(),
        dwProvFlags: 0,
        dwUIContext: 0,
        pSignatureSettings: std::ptr::null_mut(),
    };
    let status = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            &mut trust_data as *mut _ as *mut _,
        )
    };
    trust_data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            &mut trust_data as *mut _ as *mut _,
        );
    }
    status
}

fn verify_authenticode(path: &std::path::Path) -> bool {
    use windows_sys::Win32::Security::WinTrust::{WTD_REVOKE_NONE, WTD_REVOKE_WHOLECHAIN};
    const CRYPT_E_NO_REVOCATION_CHECK: i32 = 0x8009_2012u32 as i32;
    const CRYPT_E_REVOCATION_OFFLINE: i32 = 0x8009_2013u32 as i32;

    let mut status = run_win_verify_trust(path, WTD_REVOKE_WHOLECHAIN);
    if status == CRYPT_E_NO_REVOCATION_CHECK || status == CRYPT_E_REVOCATION_OFFLINE {
        status = run_win_verify_trust(path, WTD_REVOKE_NONE);
    }
    status == 0 && verify_signer_is_storm(path)
}

pub async fn download_installer<F>(
    client: &reqwest::Client,
    info: &UpdateInfo,
    mut on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64, u8),
{
    let url = info.download_url.trim();
    if !is_allowed_initial_download_url(url) {
        return Err("Blocked untrusted initial update download URL".to_string());
    }
    let asset_name = info.asset_name.as_str();
    let safe_name: String = if asset_name.trim().is_empty() {
        "STORM_LIMITS_Setup.exe".to_string()
    } else {
        asset_name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(*c, '_' | '-' | '.'))
            .collect()
    };
    if !safe_name.to_ascii_lowercase().ends_with(".exe") || safe_name.contains("..") {
        return Err("Blocked non-executable update package filename".to_string());
    }
    let updates_root = crate::storage::updates_dir();
    let dest = updates_root.join(&safe_name);
    let part = updates_root.join(format!("{safe_name}.part"));

    let mut resp = client
        .get(url)
        .timeout(Duration::from_secs(300))
        .header("User-Agent", format!("STORM-LIMITS/{}", current_version()))
        .send()
        .await
        .map_err(|e| format!("Download request failed: {e}"))?;

    if !is_allowed_download_url(resp.url().as_str()) {
        return Err("Blocked redirect to untrusted update host".to_string());
    }

    if !resp.status().is_success() {
        return Err(format!("Server returned HTTP {}", resp.status()));
    }

    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    let total = resp.content_length().unwrap_or(0);
    let mut file =
        std::fs::File::create(&part).map_err(|e| format!("Cannot create update file: {e}"))?;
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 255;

    while let Some(bytes) = resp
        .chunk()
        .await
        .map_err(|e| format!("Stream error: {e}"))?
    {
        if downloaded.saturating_add(bytes.len() as u64) > 300 * 1024 * 1024 {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err("Update package exceeds 300 MB safety cap".to_string());
        }
        hasher.update(&bytes);
        file.write_all(&bytes)
            .map_err(|e| format!("Write error: {e}"))?;
        downloaded += bytes.len() as u64;
        let pct = if total > 0 {
            ((downloaded as f64 / total as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };
        if pct != last_pct {
            last_pct = pct;
            on_progress(downloaded, total, pct);
        }
    }
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);

    let actual_hex: String = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let expected_sha = extract_expected_sha256(&info.notes, &info.asset_name);
    match expected_sha {
        Some(ref expected_hex) => {
            if actual_hex != *expected_hex {
                let _ = std::fs::remove_file(&part);
                return Err("SHA-256 verification failed for downloaded update".to_string());
            }
        }
        None => {
            let _ = std::fs::remove_file(&part);
            return Err("Missing SHA-256 checksum in release notes; refusing unverified update".to_string());
        }
    }
    if !verify_authenticode(&part) {
        let _ = std::fs::remove_file(&part);
        return Err("Authenticode STORM signer verification failed for downloaded update".to_string());
    }

    let _ = std::fs::remove_file(&dest);
    std::fs::rename(&part, &dest)
        .map_err(|e| format!("Failed to finalize verified update package: {e}"))?;

    on_progress(downloaded, total.max(downloaded), 100);
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_normalization_never_self_updates() {
        assert_eq!(normalize_semver("1.0.6"), Some((1, 0, 6)));
        assert_eq!(normalize_semver("v1.0.6"), Some((1, 0, 6)));
        assert_eq!(normalize_semver("1.0.6.0"), Some((1, 0, 6)));
        assert!(!is_newer_version("1.0.6", "1.0.6"));
        assert!(!is_newer_version("v1.0.6", "1.0.6"));
        assert!(!is_newer_version("1.0.5", "1.0.6"));
        assert!(is_newer_version("1.0.7", "1.0.6"));
        assert!(is_newer_version("2.0.0", "1.9.9"));
    }

    #[test]
    fn allowlist_and_sha256_extraction() {
        assert!(is_allowed_download_url(
            "https://stormgamesworld.ru/files/STORM_LIMITS_1.0.7_Setup.exe"
        ));
        assert!(is_allowed_download_url(
            "https://github.com/ReiKatari/STORM_LIMITS/releases/download/1.0.7/STORM_LIMITS_1.0.7_Setup.exe"
        ));
        assert!(!is_allowed_download_url("http://github.com/a.exe"));
        assert!(!is_allowed_download_url(
            "https://github.com/attacker/rogue_repo/releases/download/1.0/malware.exe"
        ));
        assert!(!is_allowed_download_url(
            "https://stormgamesworld.ru/evil/payload.exe"
        ));
        assert!(!is_allowed_download_url(
            "https://evil.example/STORM_LIMITS_1.0.7_Setup.exe"
        ));
        let sha = "a".repeat(64);
        let notes = format!("| `STORM_LIMITS_1.0.7_Setup.exe` | 28 MB | `{sha}` |\n");
        assert_eq!(
            extract_expected_sha256(&notes, "STORM_LIMITS_1.0.7_Setup.exe"),
            Some(sha)
        );
    }

    #[test]
    fn parse_release_populates_dual_mirror_metadata() {
        let raw = serde_json::json!({
            "release": {
                "version": "9.9.9",
                "title": "STORM LIMITS 9.9.9",
                "notes": "> *Тестовый релиз.*",
                "createdAt": "2026-12-25T02:00:00Z",
                "html_url": "https://0.0.0.0:4000/programs/STORM_LIMITS?tab=releases",
                "assets": [
                    {
                        "name": "STORM_LIMITS_9.9.9_Setup.exe",
                        "download_url": "https://stormgamesworld.ru/files/STORM_LIMITS_9.9.9_Setup.exe",
                        "sizeBytes": 29000000
                    }
                ]
            }
        });
        let info = parse_release_json(&raw, "stormgamesworld").expect("parsed");
        assert!(info.has_update);
        assert_eq!(
            info.sgw_release_url,
            "https://stormgamesworld.ru/programs?repo=STORM_LIMITS"
        );
        assert_eq!(info.sgw_asset_size, 29000000);
    }

    #[test]
    fn mismatched_mirror_version_is_excluded_from_switcher() {
        let gh_raw = serde_json::json!({
            "tag_name": "9.9.9",
            "name": "STORM LIMITS 9.9.9",
            "body": "new",
            "published_at": "2026-12-25T02:00:00Z",
            "html_url": "https://github.com/ReiKatari/STORM_LIMITS/releases/tag/9.9.9",
            "assets": [{
                "name": "STORM_LIMITS_9.9.9_Setup.exe",
                "browser_download_url": "https://github.com/ReiKatari/STORM_LIMITS/releases/download/9.9.9/STORM_LIMITS_9.9.9_Setup.exe",
                "size": 3000000
            }]
        });
        let sgw_raw = serde_json::json!({
            "release": {
                "version": "9.9.8",
                "title": "STORM LIMITS 9.9.8",
                "notes": "old",
                "createdAt": "2026-12-24T02:00:00Z",
                "assets": [{
                    "name": "STORM_LIMITS_9.9.8_Setup.exe",
                    "download_url": "https://stormgamesworld.ru/files/STORM_LIMITS_9.9.8_Setup.exe",
                    "sizeBytes": 2900000
                }]
            }
        });
        let gh = parse_release_json(&gh_raw, "github").unwrap();
        let sgw = parse_release_json(&sgw_raw, "stormgamesworld").unwrap();
        let merged = populate_matching_mirrors(gh.clone(), Some(sgw), Some(gh));
        assert_eq!(merged.latest_version, "9.9.9");
        assert!(!merged.github_download_url.is_empty());
        assert!(
            merged.sgw_download_url.is_empty(),
            "stale SGW mirror must not be attached to 9.9.9"
        );
    }
}
