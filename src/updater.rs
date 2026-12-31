use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use chrono::Utc;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::models::UpdateInfo;

const SGW_LATEST_URL: &str =
    "https://stormgamesworld.ru/api/programs/releases?repo=STORM_LIMITS&latest=1";
const GITHUB_LATEST_URL: &str =
    "https://api.github.com/repos/ReiKatari/STORM_LIMITS/releases/latest";

/// Pinned SHA-1 thumbprint of the official STORM TEAM code-signing certificate (`CN=STORM TEAM, O=STORM TEAM`).
const STORM_CERT_SHA1_THUMBPRINT: &str = "D996584B7CA0B17D2A348D321D06F1071CA46E58";

#[derive(Debug, Clone)]
pub struct DownloadProgressEvent {
    pub stage: &'static str,
    pub downloaded: u64,
    pub total: u64,
    pub pct: u8,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
}

#[derive(Debug, Clone)]
pub enum UpdateDownloadError {
    Cancelled,
    Failed { key: &'static str, args: Value },
}

impl UpdateDownloadError {
    pub fn failed(key: &'static str, args: Value) -> Self {
        Self::Failed { key, args }
    }
}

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

fn normalize_sha256_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix("sha256:")
        .or_else(|| trimmed.strip_prefix("SHA256:"))
        .unwrap_or(trimmed)
        .trim();
    if stripped.len() == 64 && stripped.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(stripped.to_ascii_lowercase())
    } else {
        None
    }
}

fn extract_asset_sha256(asset: &Value) -> String {
    for key in ["sha256", "digest", "sha256_hex", "checksum"] {
        if let Some(raw) = asset.get(key).and_then(|v| v.as_str()) {
            if let Some(norm) = normalize_sha256_hex(raw) {
                return norm;
            }
        }
    }
    String::new()
}

fn find_setup_asset(assets: &[Value]) -> (String, String, u64, String) {
    let mut fallback = (String::new(), String::new(), 0u64, String::new());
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
        let sha = extract_asset_sha256(a);
        if url.is_empty() || name.is_empty() {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with("_setup.exe") || lower.ends_with("setup.exe") {
            return (name, url, size, sha);
        }
        if fallback.0.is_empty() && lower.ends_with(".exe") {
            fallback = (name, url, size, sha);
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
        "https://stormgamesworld.ru/programs/STORM_LIMITS?tab=releases".to_string()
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
    let (asset_name, download_url, asset_size, asset_sha256) = find_setup_asset(assets);

    let (sgw_download_url, sgw_asset_name, sgw_asset_size, sgw_asset_sha256, sgw_release_url) =
        if source == "stormgamesworld" {
            (
                download_url.clone(),
                asset_name.clone(),
                asset_size,
                asset_sha256.clone(),
                release_url.clone(),
            )
        } else {
            (
                String::new(),
                String::new(),
                0,
                String::new(),
                String::new(),
            )
        };
    let (
        github_download_url,
        github_asset_name,
        github_asset_size,
        github_asset_sha256,
        github_release_url,
    ) = if source == "github" {
        (
            download_url.clone(),
            asset_name.clone(),
            asset_size,
            asset_sha256.clone(),
            release_url.clone(),
        )
    } else {
        (
            String::new(),
            String::new(),
            0,
            String::new(),
            String::new(),
        )
    };

    Some(UpdateInfo {
        current_version: current,
        latest_version: tag,
        has_update,
        title,
        notes,
        alt_notes: String::new(),
        download_url,
        source: source.to_string(),
        asset_name,
        asset_sha256,
        checked_at: Utc::now().to_rfc3339(),
        published_at,
        asset_size,
        release_url,
        sgw_download_url,
        sgw_asset_name,
        sgw_asset_size,
        sgw_asset_sha256,
        sgw_release_url,
        github_download_url,
        github_asset_name,
        github_asset_size,
        github_asset_sha256,
        github_release_url,
        is_portable: crate::storage::is_portable_mode(),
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
    let json = crate::quota::read_response_json_bounded(resp, 2 * 1024 * 1024).await.ok()?;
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
            chosen.sgw_asset_sha256 = s.asset_sha256;
            chosen.sgw_release_url = s.release_url;
            if chosen.published_at.is_empty() {
                chosen.published_at = s.published_at;
            }
            if chosen.notes.trim().is_empty() && !s.notes.trim().is_empty() {
                chosen.notes = s.notes;
            } else if chosen.source != "stormgamesworld" && !s.notes.trim().is_empty() {
                chosen.alt_notes = s.notes;
            }
        }
    }
    if let Some(g) = gh_opt {
        if normalize_semver(&g.latest_version) == target_ver {
            chosen.github_download_url = g.download_url;
            chosen.github_asset_name = g.asset_name;
            chosen.github_asset_size = g.asset_size;
            chosen.github_asset_sha256 = g.asset_sha256;
            chosen.github_release_url = g.release_url;
            if chosen.published_at.is_empty() {
                chosen.published_at = g.published_at;
            }
            if chosen.notes.trim().is_empty() && !g.notes.trim().is_empty() {
                chosen.notes = g.notes;
            } else if chosen.source != "github" && !g.notes.trim().is_empty() {
                chosen.alt_notes = g.notes;
            }
        }
    }
    if chosen.asset_sha256.is_empty() {
        if !chosen.sgw_asset_sha256.is_empty() {
            chosen.asset_sha256 = chosen.sgw_asset_sha256.clone();
        } else if !chosen.github_asset_sha256.is_empty() {
            chosen.asset_sha256 = chosen.github_asset_sha256.clone();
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
                alt_notes: String::new(),
                download_url: String::new(),
                source: "error".to_string(),
                asset_name: String::new(),
                asset_sha256: String::new(),
                checked_at: Utc::now().to_rfc3339(),
                published_at: String::new(),
                asset_size: 0,
                release_url: String::new(),
                sgw_download_url: String::new(),
                sgw_asset_name: String::new(),
                sgw_asset_size: 0,
                sgw_asset_sha256: String::new(),
                sgw_release_url: String::new(),
                github_download_url: String::new(),
                github_asset_name: String::new(),
                github_asset_size: 0,
                github_asset_sha256: String::new(),
                github_release_url: String::new(),
                is_portable: crate::storage::is_portable_mode(),
                error: "ERR:update_error_default".to_string(),
            };
        }
    };

    populate_matching_mirrors(chosen, sgw_opt, gh_opt)
}

fn url_has_safe_authority_and_path(parsed: &url::Url, raw_url: &str) -> bool {
    if parsed.scheme() != "https" {
        return false;
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return false;
    }
    if let Some(port) = parsed.port() {
        if port != 443 {
            return false;
        }
    }
    let raw_lc = raw_url.to_ascii_lowercase();
    if raw_lc.contains("%2e") || raw_lc.contains("%2f") || raw_lc.contains("%5c") || raw_lc.contains('\\') {
        return false;
    }
    let path_lc = parsed.path().to_ascii_lowercase();
    if path_lc.contains("..") {
        return false;
    }
    true
}

fn is_allowed_sgw_query_download(parsed: &url::Url, path_lc: &str) -> bool {
    if path_lc != "/api/programs/git" && path_lc != "/api/programs/releases" {
        return false;
    }
    let mut repo_count = 0usize;
    let mut action_count = 0usize;
    let mut repo_ok = false;
    let mut action_ok = false;
    for (k, v) in parsed.query_pairs() {
        if k.eq_ignore_ascii_case("repo") {
            repo_count += 1;
            let v_lc = v.trim().to_ascii_lowercase();
            if v_lc == "storm_limits" || v_lc == "storm-limits" {
                repo_ok = true;
            } else {
                return false;
            }
        } else if k.eq_ignore_ascii_case("action") {
            action_count += 1;
            if v.trim().eq_ignore_ascii_case("download_asset") {
                action_ok = true;
            } else {
                return false;
            }
        }
    }
    repo_count == 1 && action_count == 1 && repo_ok && action_ok
}

fn is_scoped_sgw_asset_path(path_lc: &str) -> bool {
    let scoped_prefix = path_lc.starts_with("/uploads/programs/storm_limits/")
        || path_lc.starts_with("/uploads/programs/storm-limits/")
        || path_lc.starts_with("/files/storm_limits")
        || path_lc.starts_with("/files/storm-limits")
        || path_lc.starts_with("/releases/storm_limits/")
        || path_lc.starts_with("/releases/storm-limits/")
        || path_lc.starts_with("/api/releases/storm_limits/")
        || path_lc.starts_with("/api/releases/storm-limits/");
    scoped_prefix
}

pub fn is_allowed_initial_download_url(raw_url: &str) -> bool {
    let trimmed = raw_url.trim();
    let Ok(parsed) = url::Url::parse(trimmed) else {
        return false;
    };
    if !url_has_safe_authority_and_path(&parsed, trimmed) {
        return false;
    }
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    let path_lc = parsed.path().to_ascii_lowercase();
    match host.as_str() {
        "stormgamesworld.ru" => {
            is_allowed_sgw_query_download(&parsed, &path_lc) || is_scoped_sgw_asset_path(&path_lc)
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
    let trimmed = raw_url.trim();
    let Ok(parsed) = url::Url::parse(trimmed) else {
        return false;
    };
    if !url_has_safe_authority_and_path(&parsed, trimmed) {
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

fn is_reparse_point(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            meta.file_type().is_symlink()
                || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
        }
        Err(_) => false,
    }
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

/// Resolves the authoritative expected SHA-256 for the selected asset:
/// 1) Selected mirror API asset digest (`sha256` / GitHub `digest`),
/// 2) Matching sibling mirror API asset digest (same asset filename),
/// 3) Primary release notes SHA-256 table,
/// 4) Alternate mirror release notes SHA-256 table.
pub fn resolve_expected_sha256(info: &UpdateInfo, mirror_choice: Option<&str>) -> Option<String> {
    let want_gh = matches!(mirror_choice, Some("github"));
    let want_sgw = matches!(mirror_choice, Some("storm") | Some("sgw") | Some("stormgamesworld"));

    if want_gh {
        if let Some(h) = normalize_sha256_hex(&info.github_asset_sha256) {
            return Some(h);
        }
    } else if want_sgw {
        if let Some(h) = normalize_sha256_hex(&info.sgw_asset_sha256) {
            return Some(h);
        }
    }

    if let Some(h) = normalize_sha256_hex(&info.asset_sha256) {
        return Some(h);
    }

    let target = info.asset_name.trim();
    if !target.is_empty() {
        if info.sgw_asset_name.eq_ignore_ascii_case(target) {
            if let Some(h) = normalize_sha256_hex(&info.sgw_asset_sha256) {
                return Some(h);
            }
        }
        if info.github_asset_name.eq_ignore_ascii_case(target) {
            if let Some(h) = normalize_sha256_hex(&info.github_asset_sha256) {
                return Some(h);
            }
        }
    }

    extract_expected_sha256(&info.notes, &info.asset_name)
        .or_else(|| extract_expected_sha256(&info.alt_notes, &info.asset_name))
}

/// Builds clean StormInstaller CLI flags for seamless in-place update (installed or portable).
pub fn build_installer_launch_args(is_portable: bool, current_exe_dir: Option<&Path>) -> String {
    let mut parts: Vec<String> = vec![
        "--silent".to_string(),
        "--auto".to_string(),
        "--update".to_string(),
    ];
    if is_portable {
        parts.push("--portable".to_string());
    }
    if let Some(dir) = current_exe_dir {
        let dir_str = dir.to_string_lossy();
        let norm_lc = dir_str.replace('/', "\\").to_ascii_lowercase();
        let is_cargo_dev_dir =
            norm_lc.ends_with("\\target\\release") || norm_lc.ends_with("\\target\\debug");
        if !dir_str.trim().is_empty() && (!is_cargo_dev_dir || is_portable) {
            let clean = dir_str.trim_end_matches(['\\', '/']);
            parts.push(format!("\"/D={clean}\""));
        }
    }
    parts.join(" ")
}

fn verify_file_sha256(path: &Path, expected_hex: &str) -> bool {
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(_) => return false,
        }
    }
    let actual_hex: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    actual_hex == expected_hex
}

/// Inspects the embedded PKCS#7 LEAF Authenticode signer certificate (not an arbitrary store cert)
/// and returns `(subject_is_storm, thumbprint_matches_pinned_storm_cert)`.
fn inspect_storm_leaf_signer(path: &Path) -> (bool, bool) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::Cryptography::{
        CertCloseStore, CertFreeCertificateContext, CertGetCertificateContextProperty,
        CertGetNameStringW, CertGetSubjectCertificateFromStore, CryptMsgClose, CryptMsgGetParam,
        CryptQueryObject, CERT_HASH_PROP_ID, CERT_INFO, CERT_NAME_SIMPLE_DISPLAY_TYPE,
        CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY,
        CERT_QUERY_OBJECT_FILE, CMSG_SIGNER_INFO, CMSG_SIGNER_INFO_PARAM, PKCS_7_ASN_ENCODING,
        X509_ASN_ENCODING,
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
        return (false, false);
    }

    let mut subject_matched = false;
    let mut thumbprint_matched = false;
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
                        subject_matched = subject.contains("STORM SERTIFICATE")
                            || subject.contains("STORM TEAM");
                    }
                    let mut hash_buf = [0u8; 32];
                    let mut hash_len = hash_buf.len() as u32;
                    if CertGetCertificateContextProperty(
                        leaf,
                        CERT_HASH_PROP_ID,
                        hash_buf.as_mut_ptr() as *mut _,
                        &mut hash_len,
                    ) != 0
                        && hash_len == 20
                    {
                        let hex: String = hash_buf[..20]
                            .iter()
                            .map(|b| format!("{b:02X}"))
                            .collect();
                        thumbprint_matched = hex == STORM_CERT_SHA1_THUMBPRINT;
                    }
                    CertFreeCertificateContext(leaf);
                }
            }
        }
        CertCloseStore(store, 0);
        CryptMsgClose(msg);
    }
    (subject_matched, thumbprint_matched)
}

fn run_win_verify_trust(path: &Path, revoke_flags: u32) -> i32 {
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

pub fn verify_authenticode(path: &Path) -> bool {
    use windows_sys::Win32::Security::WinTrust::{WTD_REVOKE_NONE, WTD_REVOKE_WHOLECHAIN};
    const CRYPT_E_NO_REVOCATION_CHECK: i32 = 0x8009_2012u32 as i32;
    const CRYPT_E_REVOCATION_OFFLINE: i32 = 0x8009_2013u32 as i32;
    const CERT_E_UNTRUSTEDROOT: i32 = 0x800B_0109u32 as i32;

    let mut status = run_win_verify_trust(path, WTD_REVOKE_WHOLECHAIN);
    if status == CRYPT_E_NO_REVOCATION_CHECK || status == CRYPT_E_REVOCATION_OFFLINE {
        status = run_win_verify_trust(path, WTD_REVOKE_NONE);
    }
    let (subject_ok, thumbprint_ok) = inspect_storm_leaf_signer(path);
    if !subject_ok {
        return false;
    }
    // Standard trusted root pass OR fresh portable PC where WinVerifyTrust verified the PE digest
    // intact (`CERT_E_UNTRUSTEDROOT`, never `TRUST_E_BAD_DIGEST`) AND leaf cert matches the pinned
    // STORM TEAM SHA-1 thumbprint (paired with HTTPS API SHA-256 verification).
    status == 0 || (status == CERT_E_UNTRUSTEDROOT && thumbprint_ok)
}

pub async fn download_installer<F>(
    client: &reqwest::Client,
    info: &UpdateInfo,
    mirror_choice: Option<&str>,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> Result<PathBuf, UpdateDownloadError>
where
    F: FnMut(DownloadProgressEvent),
{
    if cancel.load(Ordering::SeqCst) {
        return Err(UpdateDownloadError::Cancelled);
    }

    let url = info.download_url.trim();
    if !is_allowed_initial_download_url(url) {
        return Err(UpdateDownloadError::failed("update_err_untrusted_url", json!({})));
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
        return Err(UpdateDownloadError::failed("update_err_invalid_asset", json!({})));
    }

    let expected_sha = resolve_expected_sha256(info, mirror_choice)
        .ok_or_else(|| UpdateDownloadError::failed("update_err_sha_missing", json!({})))?;

    let updates_root = crate::storage::updates_dir();
    if is_reparse_point(&updates_root) {
        return Err(UpdateDownloadError::failed("update_err_invalid_asset", json!({})));
    }
    let dest = updates_root.join(&safe_name);
    let part = updates_root.join(format!("{safe_name}.part"));
    if is_reparse_point(&dest) || is_reparse_point(&part) {
        return Err(UpdateDownloadError::failed("update_err_invalid_asset", json!({})));
    }

    // Fast path: if a previously downloaded installer already exists on disk (e.g. after UAC cancel),
    // verify its SHA-256 + Authenticode signature directly instead of re-downloading.
    if dest.exists() {
        on_progress(DownloadProgressEvent {
            stage: "verifying",
            downloaded: info.asset_size,
            total: info.asset_size,
            pct: 100,
            speed_bps: 0,
            eta_secs: Some(0),
        });
        if verify_file_sha256(&dest, &expected_sha) && verify_authenticode(&dest) {
            return Ok(dest);
        }
        let _ = std::fs::remove_file(&dest);
    }

    on_progress(DownloadProgressEvent {
        stage: "connecting",
        downloaded: 0,
        total: info.asset_size,
        pct: 0,
        speed_bps: 0,
        eta_secs: None,
    });

    let mut resp = client
        .get(url)
        .timeout(Duration::from_secs(300))
        .header("User-Agent", format!("STORM-LIMITS/{}", current_version()))
        .send()
        .await
        .map_err(|e| {
            UpdateDownloadError::failed("update_err_network", json!({ "err": e.to_string() }))
        })?;

    if cancel.load(Ordering::SeqCst) {
        return Err(UpdateDownloadError::Cancelled);
    }

    if !is_allowed_download_url(resp.url().as_str()) {
        return Err(UpdateDownloadError::failed("update_err_untrusted_url", json!({})));
    }

    if !resp.status().is_success() {
        return Err(UpdateDownloadError::failed(
            "update_err_http",
            json!({ "code": resp.status().as_u16() }),
        ));
    }

    let mut hasher = Sha256::new();
    let total = resp.content_length().unwrap_or(info.asset_size);
    let mut file = std::fs::File::create(&part).map_err(|e| {
        UpdateDownloadError::failed("update_err_io", json!({ "err": e.to_string() }))
    })?;
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 255;
    let mut last_emit_bytes: u64 = 0;
    let started_at = Instant::now();
    let mut last_emit_at = Instant::now() - Duration::from_secs(1);

    on_progress(DownloadProgressEvent {
        stage: "downloading",
        downloaded: 0,
        total,
        pct: 0,
        speed_bps: 0,
        eta_secs: None,
    });

    while let Some(bytes) = resp.chunk().await.map_err(|e| {
        let _ = std::fs::remove_file(&part);
        UpdateDownloadError::failed("update_err_network", json!({ "err": e.to_string() }))
    })? {
        if cancel.load(Ordering::SeqCst) {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err(UpdateDownloadError::Cancelled);
        }
        if downloaded.saturating_add(bytes.len() as u64) > 300 * 1024 * 1024 {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err(UpdateDownloadError::failed("update_err_size_cap", json!({})));
        }
        hasher.update(&bytes);
        file.write_all(&bytes).map_err(|e| {
            let _ = std::fs::remove_file(&part);
            UpdateDownloadError::failed("update_err_io", json!({ "err": e.to_string() }))
        })?;
        downloaded += bytes.len() as u64;
        let pct = if total > 0 {
            ((downloaded as f64 / total as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };
        let elapsed_since_emit = last_emit_at.elapsed();
        let should_emit = pct != last_pct
            || elapsed_since_emit >= Duration::from_millis(120)
            || downloaded.saturating_sub(last_emit_bytes) >= 131_072;
        if should_emit {
            last_pct = pct;
            last_emit_bytes = downloaded;
            last_emit_at = Instant::now();
            let total_secs = started_at.elapsed().as_secs_f64().max(0.05);
            let speed_bps = (downloaded as f64 / total_secs).round().max(0.0) as u64;
            let eta_secs = if total > downloaded && speed_bps > 0 {
                Some(((total - downloaded) as f64 / speed_bps as f64).ceil() as u64)
            } else {
                None
            };
            on_progress(DownloadProgressEvent {
                stage: "downloading",
                downloaded,
                total,
                pct,
                speed_bps,
                eta_secs,
            });
        }
    }

    if cancel.load(Ordering::SeqCst) {
        drop(file);
        let _ = std::fs::remove_file(&part);
        return Err(UpdateDownloadError::Cancelled);
    }

    file.sync_all().map_err(|e| {
        let _ = std::fs::remove_file(&part);
        UpdateDownloadError::failed("update_err_io", json!({ "err": e.to_string() }))
    })?;
    drop(file);

    on_progress(DownloadProgressEvent {
        stage: "verifying",
        downloaded,
        total: total.max(downloaded),
        pct: 100,
        speed_bps: 0,
        eta_secs: Some(0),
    });

    let actual_hex: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if actual_hex != expected_sha {
        let _ = std::fs::remove_file(&part);
        return Err(UpdateDownloadError::failed("update_err_sha_mismatch", json!({})));
    }
    if !verify_authenticode(&part) {
        let _ = std::fs::remove_file(&part);
        return Err(UpdateDownloadError::failed("update_err_signature", json!({})));
    }

    let _ = std::fs::remove_file(&dest);
    std::fs::rename(&part, &dest).map_err(|e| {
        UpdateDownloadError::failed("update_err_io", json!({ "err": e.to_string() }))
    })?;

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
    fn allowlist_supports_live_sgw_query_and_blocks_rogue_repos() {
        assert!(is_allowed_initial_download_url(
            "https://stormgamesworld.ru/api/programs/git?repo=STORM_LIMITS&action=download_asset&releaseId=rel_cd5929823827&assetId=asset_a57006a66b47"
        ));
        assert!(is_allowed_download_url(
            "https://stormgamesworld.ru/uploads/programs/storm_limits/STORM_LIMITS_2.0.7_Setup.exe"
        ));
        assert!(is_allowed_download_url(
            "https://stormgamesworld.ru/files/STORM_LIMITS_1.0.7_Setup.exe"
        ));
        assert!(is_allowed_download_url(
            "https://github.com/ReiKatari/STORM_LIMITS/releases/download/2.0.7/STORM_LIMITS_2.0.7_Setup.exe"
        ));
        assert!(!is_allowed_initial_download_url(
            "https://stormgamesworld.ru/api/programs/git?repo=OTHER_APP&action=download_asset&assetId=1"
        ));
        assert!(!is_allowed_initial_download_url(
            "https://stormgamesworld.ru/api/programs/git?repo=STORM_LIMITS&action=delete"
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
        // Negative security cases: duplicate repo query, unscoped uploads, %2e traversal, userinfo, non-443 port
        assert!(!is_allowed_initial_download_url(
            "https://stormgamesworld.ru/api/programs/git?repo=STORM_LIMITS&repo=OTHER_APP&action=download_asset"
        ));
        assert!(!is_allowed_initial_download_url(
            "https://stormgamesworld.ru/uploads/other_app/malware.exe"
        ));
        assert!(!is_allowed_initial_download_url(
            "https://github.com/ReiKatari/STORM_LIMITS/releases/download/2.0.7/%2e%2e/evil.exe"
        ));
        assert!(!is_allowed_initial_download_url(
            "https://user:pass@github.com/ReiKatari/STORM_LIMITS/releases/download/2.0.7/STORM_LIMITS_2.0.7_Setup.exe"
        ));
        assert!(!is_allowed_initial_download_url(
            "https://github.com:8443/ReiKatari/STORM_LIMITS/releases/download/2.0.7/STORM_LIMITS_2.0.7_Setup.exe"
        ));
    }

    #[test]
    fn parse_release_extracts_api_sha256_and_github_digest() {
        let sha_setup = "9fd49f2c54ece885311002361001f32528e32c5c603948951ed0aa2bd55fa7e5";
        let sgw_raw = serde_json::json!({
            "release": {
                "version": "9.9.9",
                "title": "STORM LIMITS 9.9.9",
                "notes": "> *Тестовый релиз без таблицы контрольных сумм.*",
                "createdAt": "2026-12-25T02:00:00Z",
                "html_url": "https://0.0.0.0:4000/programs/STORM_LIMITS?tab=releases",
                "assets": [
                    {
                        "name": "STORM_LIMITS_9.9.9_Setup.exe",
                        "sha256": sha_setup,
                        "browser_download_url": "https://stormgamesworld.ru/api/programs/git?repo=STORM_LIMITS&action=download_asset&releaseId=rel_1&assetId=asset_1",
                        "size": 5945936
                    }
                ]
            }
        });
        let gh_raw = serde_json::json!({
            "tag_name": "9.9.9",
            "name": "STORM LIMITS 9.9.9",
            "body": "> *GitHub release notes*",
            "published_at": "2026-12-25T02:00:00Z",
            "html_url": "https://github.com/ReiKatari/STORM_LIMITS/releases/tag/9.9.9",
            "assets": [{
                "name": "STORM_LIMITS_9.9.9_Setup.exe",
                "digest": format!("sha256:{sha_setup}"),
                "browser_download_url": "https://github.com/ReiKatari/STORM_LIMITS/releases/download/9.9.9/STORM_LIMITS_9.9.9_Setup.exe",
                "size": 5945936
            }]
        });
        let sgw = parse_release_json(&sgw_raw, "stormgamesworld").expect("sgw parsed");
        let gh = parse_release_json(&gh_raw, "github").expect("gh parsed");
        let merged = populate_matching_mirrors(sgw.clone(), Some(sgw), Some(gh));
        assert!(merged.has_update);
        assert_eq!(
            merged.sgw_release_url,
            "https://stormgamesworld.ru/programs/STORM_LIMITS?tab=releases"
        );
        assert_eq!(merged.sgw_asset_sha256, sha_setup);
        assert_eq!(merged.github_asset_sha256, sha_setup);
        assert_eq!(
            resolve_expected_sha256(&merged, Some("sgw")).as_deref(),
            Some(sha_setup)
        );
        assert_eq!(
            resolve_expected_sha256(&merged, Some("github")).as_deref(),
            Some(sha_setup)
        );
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

    #[test]
    fn installer_launch_args_handle_installed_portable_and_cargo_dirs() {
        assert_eq!(
            build_installer_launch_args(false, Some(Path::new(r"C:\Program Files\STORM LIMITS"))),
            r#"--silent --auto --update "/D=C:\Program Files\STORM LIMITS""#
        );
        assert_eq!(
            build_installer_launch_args(true, Some(Path::new(r"D:\Portable\STORM LIMITS\"))),
            r#"--silent --auto --update --portable "/D=D:\Portable\STORM LIMITS""#
        );
        assert_eq!(
            build_installer_launch_args(false, Some(Path::new(r"F:\STORM LIMITS\target\release"))),
            "--silent --auto --update"
        );
    }
}
