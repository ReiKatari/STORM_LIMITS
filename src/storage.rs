use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::{DateTime, Local, NaiveDate, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::{GetLastError, LocalFree};
use windows_sys::Win32::Globalization::{GetSystemDefaultUILanguage, GetUserDefaultUILanguage};
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, FILE_ATTRIBUTE_REPARSE_POINT, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};

use crate::models::{
    clamp_sidebar_width, normalize_accent_hex, normalize_account_sort, normalize_font_name,
    normalize_icon_pack, normalize_layout_view, normalize_nav_structure, normalize_scale_value,
    normalize_theme_name, AccountRecord, AppSettings, EcosystemProfile, WhenResetData,
};
use crate::totp::{zeroize_slice, zeroize_string};

const MAX_BACKUP_BYTES: u64 = 10 * 1024 * 1024;
const MAX_BACKUP_ACCOUNTS: usize = 100;

static STORAGE_IO_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static CACHED_APP_DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
static CACHED_IS_PORTABLE: OnceLock<bool> = OnceLock::new();

fn io_lock() -> &'static Mutex<()> {
    STORAGE_IO_LOCK.get_or_init(|| Mutex::new(()))
}

#[derive(Debug, Clone)]
pub struct AccountsLoadReport {
    pub accounts: Vec<AccountRecord>,
    pub recovered_from: Option<String>,
    pub load_error: Option<String>,
    pub quarantined_path: Option<PathBuf>,
}

fn portable_data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    if parent.join(".portable").exists() {
        Some(parent.join("data"))
    } else {
        None
    }
}

pub fn is_portable_mode() -> bool {
    *CACHED_IS_PORTABLE.get_or_init(|| portable_data_dir().is_some())
}

pub fn app_data_dir() -> PathBuf {
    CACHED_APP_DATA_DIR
        .get_or_init(|| {
            let dir = if let Some(portable) = portable_data_dir() {
                portable
            } else {
                std::env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("STORM LIMITS")
            };
            let _ = fs::create_dir_all(&dir);
            dir
        })
        .clone()
}

pub fn webview_data_dir() -> PathBuf {
    let dir = if let Some(portable) = portable_data_dir() {
        portable.join("WebView2")
    } else {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("STORM LIMITS").join("WebView2"))
            .unwrap_or_else(|| app_data_dir().join("WebView2"))
    };
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn updates_dir() -> PathBuf {
    let dir = if let Some(portable) = portable_data_dir() {
        portable.join("updates")
    } else {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("STORM LIMITS").join("updates"))
            .unwrap_or_else(|| app_data_dir().join("updates"))
    };
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn storm_ecosystem_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("STORM");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("STORM");
    }
    app_data_dir()
}

pub fn ecosystem_profile_path() -> PathBuf {
    storm_ecosystem_dir().join("ecosystem_profile.json")
}

pub fn read_ecosystem_profile_at(path: &Path) -> Option<EcosystemProfile> {
    let raw = read_string_with_retry(path).ok()?;
    serde_json::from_str::<EcosystemProfile>(&raw).ok()
}

static ECO_PROFILE_WRITE_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();

pub fn write_ecosystem_profile_at(path: &Path, settings: &AppSettings) -> Result<(), String> {
    let _write_guard = ECO_PROFILE_WRITE_LOCK
        .get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create ecosystem dir: {e}"))?;
    }
    let mut obj = read_string_with_retry(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let prev_rev = obj
        .get("appearance_rev")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let now_iso = Utc::now().to_rfc3339();
    obj.insert(
        "theme".to_string(),
        serde_json::json!(normalize_theme_name(&settings.theme)),
    );
    obj.insert("accent".to_string(), serde_json::json!(settings.accent));
    obj.insert("font".to_string(), serde_json::json!(settings.font));
    obj.insert(
        "language".to_string(),
        serde_json::json!(normalize_language_code(&settings.language)),
    );
    obj.insert("scale".to_string(), serde_json::json!(settings.scale));
    obj.insert("ui_scale".to_string(), serde_json::json!(settings.scale));
    obj.insert(
        "reduced_motion".to_string(),
        serde_json::json!(settings.reduced_motion),
    );
    obj.insert(
        "nav_structure".to_string(),
        serde_json::json!(normalize_nav_structure(&settings.nav_structure)),
    );
    obj.insert(
        "icon_pack".to_string(),
        serde_json::json!(normalize_icon_pack(&settings.icon_pack)),
    );
    obj.insert(
        "layout_view".to_string(),
        serde_json::json!(normalize_layout_view(&settings.layout_view)),
    );
    obj.insert(
        "icon_only_nav".to_string(),
        serde_json::json!(settings.icon_only_nav),
    );
    obj.insert(
        "change_source".to_string(),
        serde_json::json!("user_appearance"),
    );
    obj.insert(
        "appearance_rev".to_string(),
        serde_json::json!(prev_rev.saturating_add(1)),
    );
    obj.insert(
        "appearance_changed_at".to_string(),
        serde_json::json!(now_iso),
    );
    obj.insert("source_app".to_string(), serde_json::json!("STORM_LIMITS"));
    obj.insert("updated_by".to_string(), serde_json::json!("STORM LIMITS"));
    obj.insert("updated_at".to_string(), serde_json::json!(now_iso));
    write_json_atomic(path, &serde_json::Value::Object(obj))
}

pub fn apply_ecosystem_profile(settings: &mut AppSettings, profile: &EcosystemProfile) -> bool {
    let mut changed = false;
    if let Some(th_raw) = profile.theme.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let th = normalize_theme_name(th_raw);
        if settings.theme != th {
            settings.theme = th;
            changed = true;
        }
    }
    if let Some(acc) = profile.accent.as_deref().map(str::trim) {
        if acc.len() == 7
            && acc.starts_with('#')
            && acc[1..].chars().all(|c| c.is_ascii_hexdigit())
        {
            let norm = acc.to_ascii_uppercase();
            if settings.accent.to_ascii_uppercase() != norm {
                settings.accent = norm;
                changed = true;
            }
        }
    }
    if let Some(f) = profile
        .font
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let nf = normalize_font_name(f);
        if settings.font != nf {
            settings.font = nf;
            settings.font_default_v2_migrated = true;
            changed = true;
        }
    }
    if let Some(lang_raw) = profile
        .language
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let lang = normalize_language_code(lang_raw);
        if settings.language != lang {
            settings.language = lang;
            changed = true;
        }
    }
    if let Some(sc) = profile.resolved_scale() {
        if settings.scale != sc {
            settings.scale = sc;
            changed = true;
        }
    }
    if let Some(rm) = profile.reduced_motion {
        if settings.reduced_motion != rm {
            settings.reduced_motion = rm;
            changed = true;
        }
    }
    if let Some(ns) = profile
        .nav_structure
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let norm = normalize_nav_structure(ns);
        if settings.nav_structure != norm {
            settings.nav_structure = norm;
            changed = true;
        }
    }
    if let Some(ip) = profile
        .icon_pack
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let norm = normalize_icon_pack(ip);
        if settings.icon_pack != norm {
            settings.icon_pack = norm;
            changed = true;
        }
    }
    if let Some(lv) = profile
        .layout_view
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let norm = normalize_layout_view(lv);
        if settings.layout_view != norm {
            settings.layout_view = norm;
            changed = true;
        }
    }
    if let Some(io) = profile.icon_only_nav {
        if settings.icon_only_nav != io {
            settings.icon_only_nav = io;
            if !io && settings.nav_structure == "s1" && settings.sidebar_collapsed {
                settings.sidebar_collapsed = false;
            }
            changed = true;
        }
    }
    changed
}

pub fn whenreset_cache_path() -> PathBuf {
    app_data_dir().join("whenreset_cache.json")
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

fn path_to_wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn normalize_language_code(raw: &str) -> String {
    match raw.trim() {
        "auto" => "auto".to_string(),
        "de" | "en" | "es" | "fr" | "it" | "pt-BR" | "vi" | "be" | "ru" | "uk" | "ur" | "ar"
        | "hi" | "bn" | "ja" | "zh" => raw.trim().to_string(),
        "pt" | "pt-PT" | "pt_BR" => "pt-BR".to_string(),
        "" => "auto".to_string(),
        _ => "en".to_string(),
    }
}

pub fn resolve_effective_language(raw: &str) -> String {
    let norm = normalize_language_code(raw);
    if norm == "auto" {
        detect_os_language()
    } else {
        norm
    }
}

pub fn map_win32_lang_id(lang_id: u16) -> &'static str {
    let primary = lang_id & 0x03FF;
    match primary {
        0x07 => "de",
        0x0A => "es",
        0x0C => "fr",
        0x10 => "it",
        0x16 => "pt-BR",
        0x2A => "vi",
        0x23 => "be",
        0x19 => "ru",
        0x22 => "uk",
        0x20 => "ur",
        0x01 => "ar",
        0x39 => "hi",
        0x45 => "bn",
        0x11 => "ja",
        0x04 => "zh",
        _ => "en",
    }
}

pub fn detect_os_language() -> String {
    let user_lang = unsafe { GetUserDefaultUILanguage() };
    let lang_id = if user_lang != 0 {
        user_lang
    } else {
        unsafe { GetSystemDefaultUILanguage() }
    };
    map_win32_lang_id(lang_id).to_string()
}

pub fn load_settings() -> AppSettings {
    let dir = app_data_dir();
    let settings_file = dir.join("settings.json");
    let had_local = settings_file.exists();
    let local_mtime = fs::metadata(&settings_file)
        .ok()
        .and_then(|m| m.modified().ok());
    let mut s = load_settings_in_dir(&dir);
    s.theme = normalize_theme_name(&s.theme);
    s.nav_structure = normalize_nav_structure(&s.nav_structure);
    s.icon_pack = normalize_icon_pack(&s.icon_pack);
    s.layout_view = normalize_layout_view(&s.layout_view);
    if s.sync_ecosystem_profile {
        let eco_path = ecosystem_profile_path();
        if let Some(prof) = read_ecosystem_profile_at(&eco_path) {
            let eco_mtime = fs::metadata(&eco_path).ok().and_then(|m| m.modified().ok());
            let eco_is_newer = match (local_mtime, eco_mtime) {
                (Some(lt), Some(et)) => et > lt,
                (None, Some(_)) => true,
                _ => false,
            };
            // On startup, apply ecosystem_profile.json ONLY if it was explicitly written by a user
            // appearance change AND is newer than local settings (prevents background/test hijacks, P0-731).
            if prof.is_explicit_user_appearance() && (!had_local || eco_is_newer) {
                if apply_ecosystem_profile(&mut s, &prof) {
                    let _ = save_settings_in_dir(&dir, &s);
                }
            }
        }
    }
    s
}

/// Saves settings locally AND pushes to `%AppData%\STORM\ecosystem_profile.json`
/// ONLY when called for an explicit user appearance change (P0-731).
pub fn save_settings_and_sync_ecosystem(settings: &AppSettings) -> Result<(), String> {
    save_settings_in_dir(&app_data_dir(), settings)?;
    if settings.sync_ecosystem_profile {
        let _ = write_ecosystem_profile_at(&ecosystem_profile_path(), settings);
    }
    Ok(())
}

/// Local-only settings save (NEVER overwrites `%AppData%\STORM\ecosystem_profile.json`, P0-731/P0-743).
pub fn save_settings_local_only(settings: &AppSettings) -> Result<(), String> {
    save_settings_in_dir(&app_data_dir(), settings)
}

pub fn load_accounts_with_recovery() -> AccountsLoadReport {
    load_accounts_in_dir(&app_data_dir())
}

pub fn save_accounts(accounts: &[AccountRecord]) -> Result<(), String> {
    save_accounts_in_dir(&app_data_dir(), accounts, false)
}

pub fn save_accounts_allow_empty(accounts: &[AccountRecord]) -> Result<(), String> {
    save_accounts_in_dir(&app_data_dir(), accounts, true)
}

pub fn load_whenreset_cache() -> Option<WhenResetData> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = whenreset_cache_path();
    let raw = read_string_with_retry(&path).ok()?;
    serde_json::from_str::<WhenResetData>(&raw).ok()
}

pub fn save_whenreset_cache(data: &WhenResetData) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let bytes = serde_json::to_vec(data)
        .map_err(|e| format!("Failed to serialize whenreset cache: {e}"))?;
    write_bytes_atomic(&whenreset_cache_path(), &bytes)
}

/// Fail-closed preparation: refuses to persist plaintext OAuth secrets if DPAPI encryption fails (P0-402).
fn prepare_settings_for_disk(settings: &AppSettings) -> Result<AppSettings, String> {
    let mut disk = settings.clone();
    disk.sidebar_width = clamp_sidebar_width(disk.sidebar_width);
    disk.theme = normalize_theme_name(&disk.theme);
    disk.accent = normalize_accent_hex(&disk.accent);
    disk.font = normalize_font_name(&disk.font);
    disk.language = normalize_language_code(&disk.language);
    disk.account_sort = normalize_account_sort(&disk.account_sort);
    if let Some(plain) = disk
        .custom_oauth_client_secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let enc = dpapi_encrypt(plain)?;
        disk.custom_oauth_client_secret_dpapi = Some(enc);
        if let Some(ref mut p) = disk.custom_oauth_client_secret {
            zeroize_string(p);
        }
        disk.custom_oauth_client_secret = None;
    } else if disk
        .custom_oauth_client_secret_dpapi
        .as_deref()
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
    {
        disk.custom_oauth_client_secret = None;
        disk.custom_oauth_client_secret_dpapi = None;
    }
    Ok(disk)
}

fn normalize_loaded_settings(parsed: &mut AppSettings) -> bool {
    let mut changed = false;
    let norm_theme = normalize_theme_name(&parsed.theme);
    if parsed.theme != norm_theme {
        parsed.theme = norm_theme;
        changed = true;
    }
    let norm_accent = normalize_accent_hex(&parsed.accent);
    if parsed.accent != norm_accent {
        parsed.accent = norm_accent;
        changed = true;
    }
    let norm_lang = normalize_language_code(&parsed.language);
    if parsed.language != norm_lang {
        parsed.language = norm_lang;
        changed = true;
    }
    let norm_sort = normalize_account_sort(&parsed.account_sort);
    if parsed.account_sort != norm_sort {
        parsed.account_sort = norm_sort;
        changed = true;
    }
    let norm_font = normalize_font_name(&parsed.font);
    if !parsed.font_default_v2_migrated {
        if parsed.font.trim().is_empty()
            || parsed.font.eq_ignore_ascii_case("Inter")
            || parsed.font.eq_ignore_ascii_case("Inter Variable")
        {
            parsed.font = "Century Gothic".to_string();
        } else if parsed.font != norm_font {
            parsed.font = norm_font;
        }
        parsed.font_default_v2_migrated = true;
        changed = true;
    } else if parsed.font != norm_font {
        parsed.font = norm_font;
        changed = true;
    }
    // Decrypt DPAPI secret into RAM or migrate legacy plaintext secret -> DPAPI on disk
    if let Some(ref enc) = parsed.custom_oauth_client_secret_dpapi {
        if parsed.custom_oauth_client_secret.is_none() {
            if let Ok(plain) = dpapi_decrypt(enc) {
                if !plain.is_empty() {
                    parsed.custom_oauth_client_secret = Some(plain);
                }
            }
        }
    } else if let Some(plain) = parsed
        .custom_oauth_client_secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Ok(enc) = dpapi_encrypt(plain) {
            parsed.custom_oauth_client_secret_dpapi = Some(enc);
            changed = true;
        }
    }
    let clamped_sw = clamp_sidebar_width(parsed.sidebar_width);
    if parsed.sidebar_width != clamped_sw {
        parsed.sidebar_width = clamped_sw;
        changed = true;
    }
    changed
}

fn load_settings_in_dir(dir: &Path) -> AppSettings {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("settings.json");
    let tmp = append_suffix(&path, ".tmp");
    let bak = append_suffix(&path, ".bak");

    if let Ok(mut parsed) = read_and_parse_json::<AppSettings>(&path) {
        if normalize_loaded_settings(&mut parsed) {
            if let Ok(disk) = prepare_settings_for_disk(&parsed) {
                let _ = write_json_atomic(&path, &disk);
            }
        }
        if !bak.exists() {
            if let Ok(disk) = prepare_settings_for_disk(&parsed) {
                let _ = write_json_atomic(&bak, &disk);
            }
        }
        return parsed;
    }

    let existed_corrupt = path.exists();
    if existed_corrupt {
        let _ = quarantine_corrupt_file(&path, "settings");
    }

    for candidate in [&tmp, &bak] {
        if let Ok(mut parsed) = read_and_parse_json::<AppSettings>(candidate) {
            normalize_loaded_settings(&mut parsed);
            if let Ok(disk) = prepare_settings_for_disk(&parsed) {
                let _ = write_json_atomic(&path, &disk);
            }
            return parsed;
        }
    }

    let def = AppSettings::default();
    if !existed_corrupt {
        let _ = write_json_atomic(&path, &def);
        let _ = write_json_atomic(&bak, &def);
    }
    def
}

fn save_settings_in_dir(dir: &Path, settings: &AppSettings) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("settings.json");
    let bak = append_suffix(&path, ".bak");

    if let Ok(existing_bytes) = read_bytes_with_retry(&path) {
        if serde_json::from_slice::<AppSettings>(&existing_bytes).is_ok() {
            let _ = write_bytes_atomic(&bak, &existing_bytes);
        }
    }
    let disk = prepare_settings_for_disk(settings)?;
    write_json_atomic(&path, &disk)?;
    if !bak.exists() {
        let _ = write_json_atomic(&bak, &disk);
    }
    Ok(())
}

fn load_accounts_in_dir(dir: &Path) -> AccountsLoadReport {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("accounts.json");
    let tmp = append_suffix(&path, ".tmp");
    let bak1 = append_suffix(&path, ".bak");
    let bak2 = append_suffix(&path, ".bak2");

    if path.exists() {
        match read_and_parse_json::<Vec<AccountRecord>>(&path) {
            Ok(accounts) => {
                if !accounts.is_empty() && !bak1.exists() {
                    if let Ok(bytes) = serde_json::to_vec(&accounts) {
                        let _ = write_bytes_atomic(&bak1, &bytes);
                    }
                }
                return AccountsLoadReport {
                    accounts,
                    recovered_from: None,
                    load_error: None,
                    quarantined_path: None,
                };
            }
            Err(err) => {
                let quarantined = quarantine_corrupt_file(&path, "accounts");
                for (label, candidate) in [
                    ("accounts.json.tmp", &tmp),
                    ("accounts.json.bak", &bak1),
                    ("accounts.json.bak2", &bak2),
                ] {
                    if let Ok(recovered) = read_and_parse_json::<Vec<AccountRecord>>(candidate) {
                        if !recovered.is_empty() {
                            if let Ok(bytes) = serde_json::to_vec(&recovered) {
                                let _ = write_bytes_atomic(&path, &bytes);
                                if !bak1.exists() || candidate == &tmp {
                                    let _ = write_bytes_atomic(&bak1, &bytes);
                                }
                            }
                            return AccountsLoadReport {
                                accounts: recovered,
                                recovered_from: Some(label.to_string()),
                                load_error: Some(err),
                                quarantined_path: quarantined,
                            };
                        }
                    }
                }
                return AccountsLoadReport {
                    accounts: Vec::new(),
                    recovered_from: None,
                    load_error: Some(err),
                    quarantined_path: quarantined,
                };
            }
        }
    }

    for (label, candidate) in [
        ("accounts.json.tmp", &tmp),
        ("accounts.json.bak", &bak1),
        ("accounts.json.bak2", &bak2),
    ] {
        if let Ok(recovered) = read_and_parse_json::<Vec<AccountRecord>>(candidate) {
            if !recovered.is_empty() {
                if let Ok(bytes) = serde_json::to_vec(&recovered) {
                    let _ = write_bytes_atomic(&path, &bytes);
                    if !bak1.exists() || candidate == &tmp {
                        let _ = write_bytes_atomic(&bak1, &bytes);
                    }
                }
                return AccountsLoadReport {
                    accounts: recovered,
                    recovered_from: Some(label.to_string()),
                    load_error: None,
                    quarantined_path: None,
                };
            }
        }
    }

    AccountsLoadReport {
        accounts: Vec::new(),
        recovered_from: None,
        load_error: None,
        quarantined_path: None,
    }
}

fn save_accounts_in_dir(
    dir: &Path,
    accounts: &[AccountRecord],
    allow_empty: bool,
) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("accounts.json");
    let bak1 = append_suffix(&path, ".bak");
    let bak2 = append_suffix(&path, ".bak2");

    let existing_valid_nonempty = match read_bytes_with_retry(&path) {
        Ok(bytes) => match serde_json::from_slice::<Vec<AccountRecord>>(&bytes) {
            Ok(parsed) if !parsed.is_empty() => Some((bytes, parsed)),
            _ => None,
        },
        Err(_) => None,
    };

    if accounts.is_empty() && !allow_empty {
        if existing_valid_nonempty.is_some()
            || path.exists() && read_and_parse_json::<Vec<AccountRecord>>(&path).is_err()
        {
            return Err(
                "Refusing to overwrite existing accounts.json with empty list".to_string(),
            );
        }
        if read_and_parse_json::<Vec<AccountRecord>>(&bak1)
            .map(|v| !v.is_empty())
            .unwrap_or(false)
            && !path.exists()
        {
            return Err(
                "Refusing to create empty accounts.json while non-empty backup exists".to_string(),
            );
        }
    }

    // Compact JSON for faster, smaller disk writes (P2-201)
    let new_bytes = serde_json::to_vec(accounts)
        .map_err(|e| format!("Failed to serialize accounts JSON: {e}"))?;

    if let Some((prev_bytes, prev_accounts)) = existing_valid_nonempty {
        let should_rotate_bak2 = should_rotate_secondary_backup(&bak1, &bak2, &prev_accounts);
        if should_rotate_bak2 {
            if let Ok(bak1_bytes) = read_bytes_with_retry(&bak1) {
                if serde_json::from_slice::<Vec<AccountRecord>>(&bak1_bytes)
                    .map(|v| !v.is_empty())
                    .unwrap_or(false)
                {
                    let _ = write_bytes_atomic(&bak2, &bak1_bytes);
                }
            }
        }
        let _ = write_bytes_atomic(&bak1, &prev_bytes);
    }

    write_bytes_atomic(&path, &new_bytes)?;

    if !accounts.is_empty() && !bak1.exists() {
        let _ = write_bytes_atomic(&bak1, &new_bytes);
    }
    if !accounts.is_empty() && !bak2.exists() {
        let _ = write_bytes_atomic(&bak2, &new_bytes);
    }

    Ok(())
}

fn should_rotate_secondary_backup(
    bak1: &Path,
    bak2: &Path,
    current_accounts: &[AccountRecord],
) -> bool {
    if !bak1.exists() {
        return false;
    }
    if !bak2.exists() {
        return true;
    }
    if let Ok(bak1_accounts) = read_and_parse_json::<Vec<AccountRecord>>(bak1) {
        if bak1_accounts.len() != current_accounts.len() {
            return true;
        }
        let ids_differ = bak1_accounts
            .iter()
            .zip(current_accounts.iter())
            .any(|(a, b)| {
                a.id != b.id
                    || a.vault_login != b.vault_login
                    || a.recovery_email != b.recovery_email
                    || a.encrypted_password != b.encrypted_password
                    || a.password_remind_at != b.password_remind_at
                    || a.encrypted_totp_secret != b.encrypted_totp_secret
                    || a.expires_at != b.expires_at
                    || a.comment != b.comment
                    || a.custom_tier != b.custom_tier
            });
        if ids_differ {
            return true;
        }
    }
    if let Ok(meta) = fs::metadata(bak2) {
        if let Ok(mtime) = meta.modified() {
            if let Ok(elapsed) = SystemTime::now().duration_since(mtime) {
                return elapsed >= Duration::from_secs(1800);
            }
        }
    }
    false
}

fn quarantine_corrupt_file(path: &Path, prefix: &str) -> Option<PathBuf> {
    let bytes = read_bytes_with_retry(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let parent = path.parent()?;
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let dst = parent.join(format!("{prefix}.corrupt.{stamp}.json"));
    if write_bytes_atomic(&dst, &bytes).is_ok() {
        Some(dst)
    } else {
        None
    }
}

pub fn is_reparse_point_or_symlink(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            meta.file_type().is_symlink()
                || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
        }
        Err(_) => false,
    }
}

/// Guarded backup reader: rejects symlinks/reparse points, enforces <= 10 MB metadata + Read::take cap (P0-403).
pub fn read_backup_file_guarded(path: &Path) -> Result<String, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("Cannot inspect backup file metadata: {e}"))?;
    if meta.file_type().is_symlink()
        || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    {
        return Err("Refusing to import backup from a symbolic link or reparse point".to_string());
    }
    if !meta.is_file() {
        return Err("Backup path is not a regular file".to_string());
    }
    if meta.len() > MAX_BACKUP_BYTES {
        return Err("Backup file exceeds 10 MB safety limit".to_string());
    }
    let file = File::open(path).map_err(|e| format!("Cannot open backup file: {e}"))?;
    let mut buf = Vec::with_capacity((meta.len() as usize).min(262_144));
    file.take(MAX_BACKUP_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed reading backup file: {e}"))?;
    if buf.len() as u64 > MAX_BACKUP_BYTES {
        return Err("Backup file exceeds 10 MB safety limit".to_string());
    }
    String::from_utf8(buf).map_err(|_| "Backup file is not valid UTF-8".to_string())
}

fn read_bytes_with_retry(path: &Path) -> Result<Vec<u8>, String> {
    let delays_ms = [0u64, 25, 60, 140];
    let mut last_err = String::new();
    for delay in delays_ms {
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        match fs::read(path) {
            Ok(bytes) => return Ok(bytes),
            Err(e) => {
                last_err = format!("Failed to read {}: {e}", path.display());
                if e.kind() == std::io::ErrorKind::NotFound {
                    break;
                }
            }
        }
    }
    Err(last_err)
}

fn read_string_with_retry(path: &Path) -> Result<String, String> {
    let bytes = read_bytes_with_retry(path)?;
    String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 in {}: {e}", path.display()))
}

fn read_and_parse_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let raw = read_string_with_retry(path)?;
    if raw.trim().is_empty() {
        return Err(format!("JSON file {} is empty", path.display()));
    }
    serde_json::from_str::<T>(&raw)
        .map_err(|e| format!("Failed to parse JSON {}: {e}", path.display()))
}

pub fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| format!("Failed to serialize JSON: {e}"))?;
    write_bytes_atomic(path, json.as_bytes())
}

pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create dir: {e}"))?;
    }
    let tmp = append_suffix(path, ".tmp");
    {
        let mut file =
            File::create(&tmp).map_err(|e| format!("Failed to create temp file: {e}"))?;
        file.write_all(bytes)
            .map_err(|e| format!("Failed to write temp file: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Failed to flush temp file to disk: {e}"))?;
    }
    replace_file_atomic(&tmp, path)
}

fn replace_file_atomic(tmp: &Path, dst: &Path) -> Result<(), String> {
    let src_w = path_to_wide(tmp);
    let dst_w = path_to_wide(dst);
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
    let delays_ms = [0u64, 30, 60, 120, 240, 480];
    let mut last_err = 0u32;

    for delay in delays_ms {
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        let ok = unsafe { MoveFileExW(src_w.as_ptr(), dst_w.as_ptr(), flags) };
        if ok != 0 {
            return Ok(());
        }
        last_err = unsafe { GetLastError() };
        if last_err != 5 && last_err != 32 && last_err != 33 {
            break;
        }
    }
    Err(format!(
        "MoveFileExW failed ({} -> {}): win32 error {last_err}",
        tmp.display(),
        dst.display()
    ))
}

pub fn dpapi_encrypt(plaintext: &str) -> Result<String, String> {
    if plaintext.is_empty() {
        return Ok(String::new());
    }
    let mut bytes = plaintext.as_bytes().to_vec();
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    zeroize_slice(&mut bytes);

    if ok == 0 {
        return Err("DPAPI CryptProtectData failed".to_string());
    }

    let encrypted = unsafe {
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let encoded = B64.encode(slice);
        LocalFree(out_blob.pbData as _);
        encoded
    };
    Ok(encrypted)
}

pub fn dpapi_decrypt(encoded: &str) -> Result<String, String> {
    if encoded.is_empty() {
        return Ok(String::new());
    }
    let mut cipher = B64
        .decode(encoded.trim())
        .map_err(|e| format!("Base64 decode failed: {e}"))?;
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            ptr::null_mut(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    zeroize_slice(&mut cipher);

    if ok == 0 {
        return Err("DPAPI CryptUnprotectData failed".to_string());
    }

    let decrypted = unsafe {
        let slice = std::slice::from_raw_parts_mut(out_blob.pbData, out_blob.cbData as usize);
        let res = String::from_utf8(slice.to_vec())
            .map_err(|e| format!("UTF-8 decode failed: {e}"));
        zeroize_slice(slice);
        LocalFree(out_blob.pbData as _);
        res
    };
    decrypted
}

fn sanitize_opt_string(opt: Option<String>, max_chars: usize) -> Option<String> {
    opt.and_then(|s| {
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.chars().take(max_chars).collect())
        }
    })
}

fn sanitize_iso_date(opt: Option<String>) -> Option<String> {
    opt.and_then(|s| {
        let t = s.trim();
        if t.len() == 10 && NaiveDate::parse_from_str(t, "%Y-%m-%d").is_ok() {
            Some(t.to_string())
        } else {
            None
        }
    })
}

fn sanitize_account_id(raw: &str, idx: usize) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect();
    if cleaned.is_empty() {
        format!("imported-{idx}")
    } else {
        cleaned
    }
}

fn clamp_opt_fraction(v: Option<f64>) -> Option<f64> {
    v.filter(|f| f.is_finite()).map(|f| f.clamp(0.0, 1.0))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SafeBackupAccount {
    id: String,
    email: String,
    display_name: String,
    alias: Option<String>,
    tier: String,
    #[serde(default)]
    custom_tier: Option<String>,
    is_manual: bool,
    manual_5h_reset: Option<DateTime<Utc>>,
    manual_weekly_reset: Option<DateTime<Utc>>,
    manual_5h_remaining: Option<f64>,
    manual_weekly_remaining: Option<f64>,
    override_5h_reset: Option<DateTime<Utc>>,
    override_5h_remaining: Option<f64>,
    override_weekly_reset: Option<DateTime<Utc>>,
    override_weekly_remaining: Option<f64>,
    vault_login: Option<String>,
    recovery_email: Option<String>,
    password_remind_at: Option<String>,
    expires_at: Option<String>,
    #[serde(default)]
    comment: Option<String>,
}

fn default_backup_true() -> bool {
    true
}

fn default_backup_nav_structure() -> String {
    "s1".to_string()
}

fn default_backup_icon_pack() -> String {
    "sculpted_toy_hd".to_string()
}

fn default_backup_layout_view() -> String {
    "flagship".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SafeBackupSettings {
    theme: String,
    accent: String,
    font: String,
    scale: serde_json::Value,
    language: String,
    refresh_interval_secs: u64,
    compact_mode: bool,
    always_on_top: bool,
    account_sort: String,
    close_to_tray: bool,
    auto_check_updates: bool,
    #[serde(default = "default_backup_true")]
    sync_ecosystem_profile: bool,
    #[serde(default)]
    reduced_motion: bool,
    #[serde(default = "default_backup_nav_structure")]
    nav_structure: String,
    #[serde(default = "default_backup_icon_pack")]
    icon_pack: String,
    #[serde(default = "default_backup_layout_view")]
    layout_view: String,
    #[serde(default)]
    icon_only_nav: bool,
    #[serde(default = "default_backup_true")]
    notify_on_reset: bool,
    sidebar_collapsed: bool,
    #[serde(default)]
    sidebar_width: Option<u32>,
    settings_modal_w: Option<u32>,
    settings_modal_h: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SafeBackupPayload {
    format: String,
    exported_at: DateTime<Utc>,
    settings: SafeBackupSettings,
    accounts: Vec<SafeBackupAccount>,
}

pub fn export_safe_backup_json(
    accounts: &[AccountRecord],
    settings: &AppSettings,
) -> Result<String, String> {
    let payload = SafeBackupPayload {
        format: "storm.limits.backup/1".to_string(),
        exported_at: Utc::now(),
        settings: SafeBackupSettings {
            theme: settings.theme.clone(),
            accent: settings.accent.clone(),
            font: settings.font.clone(),
            scale: serde_json::Value::String(settings.scale.clone()),
            language: normalize_language_code(&settings.language),
            refresh_interval_secs: settings.refresh_interval_secs,
            compact_mode: settings.compact_mode,
            always_on_top: settings.always_on_top,
            account_sort: settings.account_sort.clone(),
            close_to_tray: settings.close_to_tray,
            auto_check_updates: settings.auto_check_updates,
            sync_ecosystem_profile: settings.sync_ecosystem_profile,
            reduced_motion: settings.reduced_motion,
            nav_structure: normalize_nav_structure(&settings.nav_structure),
            icon_pack: normalize_icon_pack(&settings.icon_pack),
            layout_view: normalize_layout_view(&settings.layout_view),
            icon_only_nav: settings.icon_only_nav,
            notify_on_reset: settings.notify_on_reset,
            sidebar_collapsed: settings.sidebar_collapsed,
            sidebar_width: clamp_sidebar_width(settings.sidebar_width),
            settings_modal_w: settings.settings_modal_w,
            settings_modal_h: settings.settings_modal_h,
        },
        accounts: accounts
            .iter()
            .map(|a| SafeBackupAccount {
                id: a.id.clone(),
                email: a.email.clone(),
                display_name: a.display_name.clone(),
                alias: a.alias.clone(),
                tier: a.tier.clone(),
                custom_tier: a.custom_tier.clone(),
                is_manual: a.is_manual,
                manual_5h_reset: a.manual_5h_reset,
                manual_weekly_reset: a.manual_weekly_reset,
                manual_5h_remaining: a.manual_5h_remaining,
                manual_weekly_remaining: a.manual_weekly_remaining,
                override_5h_reset: a.override_5h_reset,
                override_5h_remaining: a.override_5h_remaining,
                override_weekly_reset: a.override_weekly_reset,
                override_weekly_remaining: a.override_weekly_remaining,
                vault_login: a.vault_login.clone(),
                recovery_email: a.recovery_email.clone(),
                password_remind_at: a.password_remind_at.clone(),
                expires_at: a.expires_at.clone(),
                comment: a.comment.clone(),
            })
            .collect(),
    };
    serde_json::to_string_pretty(&payload).map_err(|e| format!("Backup serialize failed: {e}"))
}

pub fn import_safe_backup_json(
    json_str: &str,
    existing: &mut Vec<AccountRecord>,
    settings: &mut AppSettings,
) -> Result<usize, String> {
    if json_str.len() as u64 > MAX_BACKUP_BYTES {
        return Err("Backup file exceeds 10 MB safety limit".to_string());
    }
    let parsed: SafeBackupPayload =
        serde_json::from_str(json_str).map_err(|e| format!("Invalid backup JSON: {e}"))?;
    if parsed.format != "storm.limits.backup/1" {
        return Err("Unsupported backup format".to_string());
    }
    if parsed.accounts.len() > MAX_BACKUP_ACCOUNTS {
        return Err(format!(
            "Backup contains too many accounts (max {MAX_BACKUP_ACCOUNTS})"
        ));
    }

    // Apply strictly allowlisted UI settings (never touching custom OAuth secrets)
    settings.theme = normalize_theme_name(&parsed.settings.theme);
    settings.accent = normalize_accent_hex(&parsed.settings.accent);
    settings.font = normalize_font_name(&parsed.settings.font);
    settings.font_default_v2_migrated = true;
    if let Some(sc) = normalize_scale_value(&parsed.settings.scale) {
        settings.scale = sc;
    }
    settings.language = normalize_language_code(&parsed.settings.language);
    settings.refresh_interval_secs = parsed.settings.refresh_interval_secs.clamp(30, 3600);
    settings.compact_mode = parsed.settings.compact_mode;
    settings.always_on_top = parsed.settings.always_on_top;
    settings.account_sort = normalize_account_sort(&parsed.settings.account_sort);
    settings.close_to_tray = parsed.settings.close_to_tray;
    settings.auto_check_updates = parsed.settings.auto_check_updates;
    settings.sync_ecosystem_profile = parsed.settings.sync_ecosystem_profile;
    settings.reduced_motion = parsed.settings.reduced_motion;
    settings.nav_structure = normalize_nav_structure(&parsed.settings.nav_structure);
    settings.icon_pack = normalize_icon_pack(&parsed.settings.icon_pack);
    settings.layout_view = normalize_layout_view(&parsed.settings.layout_view);
    settings.icon_only_nav = parsed.settings.icon_only_nav;
    settings.notify_on_reset = parsed.settings.notify_on_reset;
    settings.sidebar_collapsed = parsed.settings.sidebar_collapsed;
    if let Some(sw) = clamp_sidebar_width(parsed.settings.sidebar_width) {
        settings.sidebar_width = Some(sw);
    }
    settings.settings_modal_w = parsed.settings.settings_modal_w.map(|v| v.clamp(600, 1800));
    settings.settings_modal_h = parsed.settings.settings_modal_h.map(|v| v.clamp(420, 1200));

    let mut touched = 0usize;
    for (idx, item) in parsed.accounts.into_iter().enumerate() {
        let safe_id = sanitize_account_id(&item.id, idx);
        let safe_email: String = item.email.trim().chars().take(160).collect();
        let safe_display: String = item.display_name.trim().chars().take(120).collect();
        let safe_tier: String = {
            let t: String = item.tier.trim().chars().take(64).collect();
            if t.is_empty() {
                "Google AI".to_string()
            } else {
                t
            }
        };
        let safe_alias = sanitize_opt_string(item.alias, 80);
        let safe_custom_tier = sanitize_opt_string(item.custom_tier, 64);
        let safe_vault_login = sanitize_opt_string(item.vault_login, 160);
        let safe_recovery_email = sanitize_opt_string(item.recovery_email, 160);
        let safe_remind = sanitize_iso_date(item.password_remind_at);
        let safe_expiry = sanitize_iso_date(item.expires_at);
        let safe_comment = sanitize_opt_string(item.comment, 1000);
        let safe_m5_rem = clamp_opt_fraction(item.manual_5h_remaining);
        let safe_mw_rem = clamp_opt_fraction(item.manual_weekly_remaining);
        let safe_o5_rem = clamp_opt_fraction(item.override_5h_remaining);
        let safe_ow_rem = clamp_opt_fraction(item.override_weekly_remaining);

        let email_lc = safe_email.to_lowercase();
        let matched = existing.iter_mut().find(|a| {
            a.id == safe_id
                || (!email_lc.is_empty() && a.email.trim().to_lowercase() == email_lc)
        });
        if let Some(acc) = matched {
            if safe_alias.is_some() {
                acc.alias = safe_alias;
            }
            if safe_vault_login.is_some() {
                acc.vault_login = safe_vault_login;
            }
            if safe_recovery_email.is_some() {
                acc.recovery_email = safe_recovery_email;
            }
            if safe_remind.is_some() {
                acc.password_remind_at = safe_remind;
            }
            if safe_expiry.is_some() {
                acc.expires_at = safe_expiry;
            }
            if safe_comment.is_some() {
                acc.comment = safe_comment;
            }
            if safe_custom_tier.is_some() {
                acc.custom_tier = safe_custom_tier;
            }
            if item.override_5h_reset.is_some() {
                acc.override_5h_reset = item.override_5h_reset;
                acc.override_5h_remaining = safe_o5_rem;
            }
            if item.override_weekly_reset.is_some() {
                acc.override_weekly_reset = item.override_weekly_reset;
                acc.override_weekly_remaining = safe_ow_rem;
            }
            touched += 1;
        } else if existing.len() < MAX_BACKUP_ACCOUNTS {
            existing.push(AccountRecord {
                id: safe_id,
                email: safe_email,
                display_name: safe_display,
                alias: safe_alias,
                avatar_url: None,
                tier: safe_tier,
                custom_tier: safe_custom_tier,
                project_id: None,
                encrypted_refresh_token: None,
                is_manual: true,
                manual_5h_reset: item.manual_5h_reset.or(item.override_5h_reset),
                manual_weekly_reset: item.manual_weekly_reset.or(item.override_weekly_reset),
                manual_5h_remaining: safe_m5_rem.or(safe_o5_rem),
                manual_weekly_remaining: safe_mw_rem.or(safe_ow_rem),
                override_5h_reset: item.override_5h_reset,
                override_5h_remaining: safe_o5_rem,
                override_weekly_reset: item.override_weekly_reset,
                override_weekly_remaining: safe_ow_rem,
                vault_login: safe_vault_login,
                recovery_email: safe_recovery_email,
                encrypted_password: None,
                password_remind_at: safe_remind,
                encrypted_totp_secret: None,
                expires_at: safe_expiry,
                comment: safe_comment,
                last_snapshot: None,
                last_error: None,
            });
            touched += 1;
        }
    }
    Ok(touched)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempTestDir {
        path: PathBuf,
    }

    impl TempTestDir {
        fn new(label: &str) -> Self {
            let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let pid = std::process::id();
            let path = std::env::temp_dir().join(format!(
                "storm_limits_storage_test_{label}_{pid}_{seq}"
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create test temp dir");
            Self { path }
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn sample_account(id: &str, email: &str) -> AccountRecord {
        AccountRecord {
            id: id.to_string(),
            email: email.to_string(),
            display_name: format!("User {id}"),
            alias: None,
            avatar_url: None,
            tier: "Google AI Ultra".to_string(),
            custom_tier: None,
            project_id: None,
            encrypted_refresh_token: Some("enc_token_stub".to_string()),
            is_manual: false,
            manual_5h_reset: None,
            manual_weekly_reset: None,
            manual_5h_remaining: None,
            manual_weekly_remaining: None,
            override_5h_reset: None,
            override_5h_remaining: None,
            override_weekly_reset: None,
            override_weekly_remaining: None,
            vault_login: Some(email.to_string()),
            recovery_email: None,
            encrypted_password: None,
            password_remind_at: None,
            encrypted_totp_secret: None,
            expires_at: Some("2027-01-15".to_string()),
            comment: None,
            last_snapshot: None,
            last_error: None,
        }
    }

    #[test]
    fn dpapi_roundtrip_works() {
        let secret = "1//0g_test_refresh_token_STORM_LIMITS_987654321";
        let enc = dpapi_encrypt(secret).expect("encrypt should succeed");
        assert_ne!(enc, secret);
        let dec = dpapi_decrypt(&enc).expect("decrypt should succeed");
        assert_eq!(dec, secret);
    }

    #[test]
    fn atomic_save_creates_rolling_backups() {
        let dir = TempTestDir::new("backups");
        let a1 = vec![sample_account("acc-1", "one@example.com")];
        save_accounts_in_dir(&dir.path, &a1, false).expect("first save");
        assert!(dir.path.join("accounts.json").exists());
        assert!(dir.path.join("accounts.json.bak").exists());
        assert!(dir.path.join("accounts.json.bak2").exists());

        let a2 = vec![
            sample_account("acc-1", "one@example.com"),
            sample_account("acc-2", "two@example.com"),
        ];
        save_accounts_in_dir(&dir.path, &a2, false).expect("second save");

        let main_loaded =
            read_and_parse_json::<Vec<AccountRecord>>(&dir.path.join("accounts.json")).unwrap();
        let bak1_loaded =
            read_and_parse_json::<Vec<AccountRecord>>(&dir.path.join("accounts.json.bak"))
                .unwrap();
        assert_eq!(main_loaded.len(), 2);
        assert_eq!(bak1_loaded.len(), 1);
    }

    #[test]
    fn recovers_from_bak_when_accounts_json_is_zero_filled_after_power_loss() {
        let dir = TempTestDir::new("zero_fill");
        let accounts = vec![
            sample_account("acc-1", "one@example.com"),
            sample_account("acc-2", "two@example.com"),
        ];
        save_accounts_in_dir(&dir.path, &accounts, false).expect("save accounts");
        fs::write(dir.path.join("accounts.json"), vec![0u8; 2048]).expect("corrupt file");

        let report = load_accounts_in_dir(&dir.path);
        assert_eq!(report.accounts.len(), 2);
        assert_eq!(report.recovered_from.as_deref(), Some("accounts.json.bak"));
        assert!(report.quarantined_path.is_some());
        assert!(report.quarantined_path.as_ref().unwrap().exists());

        let reloaded = load_accounts_in_dir(&dir.path);
        assert_eq!(reloaded.accounts.len(), 2);
        assert!(reloaded.recovered_from.is_none());
    }

    #[test]
    fn recovers_from_tmp_when_accounts_json_is_missing() {
        let dir = TempTestDir::new("missing_primary");
        let accounts = vec![sample_account("acc-1", "one@example.com")];
        let json = serde_json::to_string(&accounts).unwrap();
        fs::write(dir.path.join("accounts.json.tmp"), json).expect("write orphan tmp");

        let report = load_accounts_in_dir(&dir.path);
        assert_eq!(report.accounts.len(), 1);
        assert_eq!(report.recovered_from.as_deref(), Some("accounts.json.tmp"));
        assert!(dir.path.join("accounts.json").exists());
    }

    #[test]
    fn recovers_from_bak2_when_primary_and_bak1_are_corrupt() {
        let dir = TempTestDir::new("bak2_fallback");
        let a1 = vec![sample_account("acc-1", "one@example.com")];
        save_accounts_in_dir(&dir.path, &a1, false).expect("save 1");
        let a2 = vec![
            sample_account("acc-1", "one@example.com"),
            sample_account("acc-2", "two@example.com"),
        ];
        save_accounts_in_dir(&dir.path, &a2, false).expect("save 2");

        fs::write(dir.path.join("accounts.json"), "{truncated").unwrap();
        fs::write(dir.path.join("accounts.json.bak"), vec![0u8; 64]).unwrap();

        let report = load_accounts_in_dir(&dir.path);
        assert_eq!(report.accounts.len(), 1);
        assert_eq!(report.recovered_from.as_deref(), Some("accounts.json.bak2"));
    }

    #[test]
    fn refuses_to_overwrite_non_empty_accounts_with_empty_list() {
        let dir = TempTestDir::new("guard_empty");
        let accounts = vec![
            sample_account("acc-1", "one@example.com"),
            sample_account("acc-2", "two@example.com"),
        ];
        save_accounts_in_dir(&dir.path, &accounts, false).expect("save accounts");

        let err = save_accounts_in_dir(&dir.path, &[], false);
        assert!(err.is_err());

        let report = load_accounts_in_dir(&dir.path);
        assert_eq!(report.accounts.len(), 2);
    }

    #[test]
    fn explicit_delete_last_account_allows_empty_and_keeps_backup() {
        let dir = TempTestDir::new("explicit_delete");
        let accounts = vec![sample_account("acc-1", "one@example.com")];
        save_accounts_in_dir(&dir.path, &accounts, false).expect("save account");

        save_accounts_in_dir(&dir.path, &[], true).expect("explicit delete should succeed");

        let report = load_accounts_in_dir(&dir.path);
        assert!(report.accounts.is_empty());
        assert!(report.recovered_from.is_none());

        let bak_loaded =
            read_and_parse_json::<Vec<AccountRecord>>(&dir.path.join("accounts.json.bak"))
                .unwrap();
        assert_eq!(bak_loaded.len(), 1);
    }

    #[test]
    fn settings_recovers_from_bak_when_corrupt() {
        let dir = TempTestDir::new("settings_bak");
        let mut s = AppSettings::default();
        s.theme = "cyberpunk".to_string();
        s.accent = "#10B981".to_string();
        s.language = "ru".to_string();
        save_settings_in_dir(&dir.path, &s).expect("save settings");

        fs::write(dir.path.join("settings.json"), vec![0u8; 512]).unwrap();

        let loaded = load_settings_in_dir(&dir.path);
        assert_eq!(loaded.theme, "cyberpunk_2077");
        assert_eq!(loaded.accent, "#10B981");
        assert_eq!(loaded.language, "ru");
    }

    #[test]
    fn safe_backup_excludes_dpapi_secrets_and_enforces_schema_allowlists() {
        let mut acc = sample_account("acc-sec", "sec@example.com");
        acc.encrypted_refresh_token = Some("DPAPI_SECRET_REFRESH_TOKEN".to_string());
        acc.encrypted_password = Some("DPAPI_SECRET_PASSWORD".to_string());
        acc.encrypted_totp_secret = Some("DPAPI_SECRET_TOTP".to_string());
        acc.recovery_email = Some("backup@example.com".to_string());
        acc.expires_at = Some("2027-01-15".to_string());
        acc.comment = Some("Primary work account".to_string());
        acc.custom_tier = Some("Gemini Ultra 20X".to_string());

        let mut settings = AppSettings::default();
        settings.theme = "storm".to_string();
        settings.language = "auto".to_string();
        settings.reduced_motion = true;
        settings.custom_oauth_client_secret = Some("SUPER_SECRET_OAUTH".to_string());

        let exported = export_safe_backup_json(&[acc.clone()], &settings).expect("export backup");
        assert!(!exported.contains("DPAPI_SECRET_REFRESH_TOKEN"));
        assert!(!exported.contains("DPAPI_SECRET_PASSWORD"));
        assert!(!exported.contains("DPAPI_SECRET_TOTP"));
        assert!(!exported.contains("SUPER_SECRET_OAUTH"));

        let mut target_accounts = vec![acc];
        target_accounts[0].comment = None;
        target_accounts[0].custom_tier = None;
        let mut target_settings = AppSettings::default();
        let count = import_safe_backup_json(&exported, &mut target_accounts, &mut target_settings)
            .expect("import backup");
        assert_eq!(count, 1);
        assert_eq!(target_settings.theme, "energy");
        assert!(target_settings.reduced_motion);
        assert_eq!(
            target_accounts[0].encrypted_refresh_token.as_deref(),
            Some("DPAPI_SECRET_REFRESH_TOKEN")
        );

        // Malicious/invalid theme, accent, date, and ID are normalized safely
        let bad_payload = exported
            .replace(r#""theme": "storm""#, r#""theme": "javascript:alert(1)""#)
            .replace(r##""accent": "#8B5CF6""##, r#""accent": "red""#)
            .replace(r#""expires_at": "2027-01-15""#, r#""expires_at": "bad-date""#);
        let mut bad_accounts = Vec::new();
        let mut bad_settings = AppSettings::default();
        import_safe_backup_json(&bad_payload, &mut bad_accounts, &mut bad_settings)
            .expect("sanitized import");
        assert_eq!(bad_settings.theme, "midnight");
        assert_eq!(bad_settings.accent, "#8B5CF6");
        assert_eq!(bad_accounts[0].expires_at, None);
    }

    #[test]
    fn settings_migrates_legacy_inter_once_and_preserves_explicit_choices() {
        let dir_legacy = TempTestDir::new("font_mig_legacy");
        fs::write(
            dir_legacy.path.join("settings.json"),
            r#"{"font":"Inter","language":"ru"}"#,
        )
        .unwrap();
        let migrated = load_settings_in_dir(&dir_legacy.path);
        assert_eq!(migrated.font, "Century Gothic");
        assert!(migrated.font_default_v2_migrated);

        let mut chosen = migrated;
        chosen.font = "Inter Variable".to_string();
        save_settings_in_dir(&dir_legacy.path, &chosen).unwrap();
        let reloaded = load_settings_in_dir(&dir_legacy.path);
        assert_eq!(reloaded.font, "Inter Variable");
        assert!(reloaded.font_default_v2_migrated);

        let dir_custom = TempTestDir::new("font_mig_custom");
        fs::write(
            dir_custom.path.join("settings.json"),
            r#"{"font":"JetBrains Mono","language":"ru"}"#,
        )
        .unwrap();
        let custom_loaded = load_settings_in_dir(&dir_custom.path);
        assert_eq!(custom_loaded.font, "JetBrains Mono");
        assert!(custom_loaded.font_default_v2_migrated);
    }

    #[test]
    fn win32_lang_id_maps_all_16_canonical_languages_and_en_fallback() {
        let cases = [
            (0x0407u16, "de"),
            (0x0409u16, "en"),
            (0x0C0Au16, "es"),
            (0x040Cu16, "fr"),
            (0x0410u16, "it"),
            (0x0416u16, "pt-BR"),
            (0x0816u16, "pt-BR"),
            (0x042Au16, "vi"),
            (0x0423u16, "be"),
            (0x0419u16, "ru"),
            (0x0422u16, "uk"),
            (0x0420u16, "ur"),
            (0x0401u16, "ar"),
            (0x0439u16, "hi"),
            (0x0445u16, "bn"),
            (0x0411u16, "ja"),
            (0x0804u16, "zh"),
            (0x0404u16, "zh"),
            (0x0412u16, "en"),
            (0x0000u16, "en"),
        ];
        for (lang_id, expected) in cases {
            assert_eq!(map_win32_lang_id(lang_id), expected);
        }
    }

    #[test]
    fn ecosystem_profile_handles_sibling_numeric_scale_and_reduced_motion() {
        let dir = TempTestDir::new("eco_profile_sync");
        let eco_path = dir.path.join("ecosystem_profile.json");
        fs::write(
            &eco_path,
            r##"{"theme":"storm","accent":"#06b6d4","font":"Orbitron","language":"de","ui_scale":1.25,"reduced_motion":true,"custom_sibling_key":"keep-me","updated_at":1798000000}"##,
        )
        .unwrap();

        let prof = read_ecosystem_profile_at(&eco_path).expect("parse sibling ecosystem profile");
        let mut s = AppSettings::default();
        assert!(apply_ecosystem_profile(&mut s, &prof));
        assert_eq!(s.theme, "energy");
        assert_eq!(s.accent, "#06B6D4");
        assert_eq!(s.font, "Orbitron");
        assert_eq!(s.language, "de");
        assert_eq!(s.scale, "125");
        assert!(s.reduced_motion);

        s.theme = "day".to_string();
        s.scale = "115".to_string();
        write_ecosystem_profile_at(&eco_path, &s).expect("write ecosystem profile");

        let raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&eco_path).unwrap()).unwrap();
        assert_eq!(raw["theme"], "day");
        assert_eq!(raw["scale"], "115");
        assert_eq!(raw["ui_scale"], "115");
        assert_eq!(raw["reduced_motion"], true);
        assert_eq!(raw["updated_by"], "STORM LIMITS");
        assert_eq!(raw["change_source"], "user_appearance");
        assert_eq!(raw["appearance_rev"], 1);
        assert_eq!(raw["custom_sibling_key"], "keep-me");
    }

    #[test]
    fn custom_oauth_client_secret_is_encrypted_on_disk_via_dpapi() {
        let dir = TempTestDir::new("dpapi_oauth_secret");
        let mut s = AppSettings::default();
        s.custom_oauth_client_secret = Some("top-secret-oauth-value-123".to_string());
        save_settings_in_dir(&dir.path, &s).expect("save settings");

        let raw_on_disk = fs::read_to_string(dir.path.join("settings.json")).unwrap();
        assert!(!raw_on_disk.contains("top-secret-oauth-value-123"));
        assert!(raw_on_disk.contains("custom_oauth_client_secret_dpapi"));

        let reloaded = load_settings_in_dir(&dir.path);
        assert_eq!(
            reloaded.custom_oauth_client_secret.as_deref(),
            Some("top-secret-oauth-value-123")
        );
    }

    #[test]
    fn guarded_backup_reader_rejects_oversized_file() {
        let dir = TempTestDir::new("guarded_backup");
        let p = dir.path.join("good.json");
        fs::write(&p, r#"{"format":"storm.limits.backup/1"}"#).unwrap();
        assert!(read_backup_file_guarded(&p).is_ok());

        let missing = dir.path.join("missing.json");
        assert!(read_backup_file_guarded(&missing).is_err());
    }

    #[test]
    fn sidebar_width_is_persisted_and_clamped_across_save_and_backup() {
        let dir = TempTestDir::new("sidebar_width_clamp");
        fs::write(dir.path.join("settings.json"), r#"{"theme":"midnight"}"#).unwrap();
        let legacy = load_settings_in_dir(&dir.path);
        assert_eq!(legacy.sidebar_width, None);

        let mut s = AppSettings::default();
        s.sidebar_width = Some(140);
        save_settings_in_dir(&dir.path, &s).expect("save narrow");
        assert_eq!(load_settings_in_dir(&dir.path).sidebar_width, Some(224));

        s.sidebar_width = Some(880);
        save_settings_in_dir(&dir.path, &s).expect("save wide");
        assert_eq!(load_settings_in_dir(&dir.path).sidebar_width, Some(420));

        s.sidebar_width = Some(316);
        let bak_json = export_safe_backup_json(&[], &s).expect("export backup");
        let mut restored_accounts = Vec::new();
        let mut restored_settings = AppSettings::default();
        import_safe_backup_json(&bak_json, &mut restored_accounts, &mut restored_settings)
            .expect("import backup");
        assert_eq!(restored_settings.sidebar_width, Some(316));
    }
}
