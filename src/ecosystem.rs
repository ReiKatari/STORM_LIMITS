use std::collections::{BTreeMap, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE,
    REG_SZ,
};

use crate::models::{
    compute_days_until_expiry, AccountRecord, BestAccountRecommendation, EcosystemAppInfo,
    NearestResetSummary, RecommendationReason, WhenResetData, WindowKind,
};
use crate::storage;

const MAX_URI_LEN: usize = 512;

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut std::ffi::c_void;
    fn Process32FirstW(h_snapshot: *mut std::ffi::c_void, lppe: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(h_snapshot: *mut std::ffi::c_void, lppe: *mut ProcessEntry32W) -> i32;
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> *mut std::ffi::c_void;
    fn QueryFullProcessImageNameW(
        h_process: *mut std::ffi::c_void,
        dw_flags: u32,
        lp_exe_name: *mut u16,
        lpdw_size: *mut u32,
    ) -> i32;
    fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn GetWindowThreadProcessId(hwnd: *mut std::ffi::c_void, lpdw_process_id: *mut u32) -> u32;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StormDeepLink {
    Open,
    Refresh,
    Settings,
    Accounts,
    WhenReset,
    BestAccount,
    SelectAccount(String),
}

/// Strict allowlist parser for `storm://limits/...` deep links (P1-104, P1-404).
pub fn parse_storm_uri(raw: &str) -> Option<StormDeepLink> {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.is_empty() || trimmed.len() > MAX_URI_LEN {
        return None;
    }
    let parsed = url::Url::parse(trimmed).ok()?;
    if !parsed.scheme().eq_ignore_ascii_case("storm") {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host != "limits" && host != "storm-limits" {
        return None;
    }
    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|part| !part.is_empty()).collect())
        .unwrap_or_default();
    if segments.is_empty() {
        return Some(StormDeepLink::Open);
    }
    match segments[0].to_ascii_lowercase().as_str() {
        "open" | "home" | "focus" => Some(StormDeepLink::Open),
        "refresh" => Some(StormDeepLink::Refresh),
        "settings" => Some(StormDeepLink::Settings),
        "accounts" => Some(StormDeepLink::Accounts),
        "whenreset" | "resets" => Some(StormDeepLink::WhenReset),
        "best" | "next" | "recommended" => Some(StormDeepLink::BestAccount),
        "account" => {
            let id = segments.get(1)?.trim();
            if id.is_empty()
                || id.len() > 64
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                return None;
            }
            Some(StormDeepLink::SelectAccount(id.to_string()))
        }
        _ => None,
    }
}

pub fn limits_status_path() -> PathBuf {
    storage::storm_ecosystem_dir().join("limits_status.json")
}

pub fn installed_apps_registry_path() -> PathBuf {
    storage::storm_ecosystem_dir().join("installed_apps.json")
}

/// Masks raw emails so zero PII ever reaches `%AppData%\STORM\limits_status.json`.
pub fn redact_public_label(raw: &str, fallback_index: usize) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return format!("Account #{fallback_index}");
    }
    if let Some((local, _domain)) = trimmed.split_once('@') {
        let clean: String = local.chars().take(16).collect();
        if clean.is_empty() {
            format!("Account #{fallback_index}")
        } else {
            format!("{clean}***")
        }
    } else {
        trimmed.chars().take(48).collect()
    }
}

#[allow(dead_code)]
pub fn compute_best_ready_account(
    accounts: &[AccountRecord],
) -> Option<BestAccountRecommendation> {
    compute_best_ready_account_at(accounts, Utc::now(), chrono::Local::now().date_naive())
}

/// Urgency-first account priority engine (2.0.1):
/// Recommends the account that needs to be used soonest so its subscription/quota does not
/// expire unused OR so its unstarted 7d/5h reset timer begins counting down as early as possible.
pub fn compute_best_ready_account_at(
    accounts: &[AccountRecord],
    now: DateTime<Utc>,
    today: NaiveDate,
) -> Option<BestAccountRecommendation> {
    const INF_SECS: i64 = i64::MAX / 4;
    const INF_DAYS: i64 = i64::MAX / 4;

    // Lower tuple key = higher urgency priority (deterministic, preserves slice order on exact ties).
    let mut best: Option<((u8, i64, i64, i64, i64), BestAccountRecommendation)> = None;

    for acc in accounts {
        if acc.last_error.is_some() {
            continue;
        }
        let Some(snap) = acc.last_snapshot.as_ref() else {
            continue;
        };

        let (f5_pct, f5_exh, blocked_w) = match snap.five_hour.as_ref() {
            Some(w) => (
                (w.remaining_fraction.clamp(0.0, 1.0) * 100.0).round() as u8,
                w.is_exhausted,
                w.blocked_by_weekly,
            ),
            None => (100, false, false),
        };
        let (fw_pct, fw_exh) = match snap.weekly.as_ref() {
            Some(w) => (
                (w.remaining_fraction.clamp(0.0, 1.0) * 100.0).round() as u8,
                w.is_exhausted,
            ),
            None => (100, false),
        };
        if f5_exh || fw_exh || blocked_w || f5_pct == 0 || fw_pct == 0 {
            continue;
        }

        // Manual / 5h-only accounts with weekly == None must never trigger weekly tiers.
        let f5_not_started = snap
            .five_hour
            .as_ref()
            .map(|w| !w.is_override && (w.not_started || (w.reset_time.is_none() && f5_pct >= 99)))
            .unwrap_or(false);
        let fw_not_started = snap
            .weekly
            .as_ref()
            .map(|w| !w.is_override && (w.not_started || (w.reset_time.is_none() && fw_pct >= 99)))
            .unwrap_or(false);

        // Only live future reset timestamps (reset_time > now) count as ticking countdowns.
        let f5_active = snap
            .five_hour
            .as_ref()
            .filter(|w| !f5_not_started || w.is_override)
            .and_then(|w| w.reset_time)
            .and_then(|rt| {
                let s = (rt - now).num_seconds();
                if s > 0 { Some((s, rt)) } else { None }
            });
        let fw_active = snap
            .weekly
            .as_ref()
            .filter(|w| !fw_not_started || w.is_override)
            .and_then(|w| w.reset_time)
            .and_then(|rt| {
                let s = (rt - now).num_seconds();
                if s > 0 { Some((s, rt)) } else { None }
            });

        let days_until_expiry = acc
            .expires_at
            .as_deref()
            .and_then(|d| compute_days_until_expiry(d, today));
        let is_already_expired = days_until_expiry.map(|d| d < 0).unwrap_or(false);
        let active_expiry_days = days_until_expiry.filter(|&d| d >= 0);

        let exp_key = active_expiry_days.unwrap_or(INF_DAYS);
        let w7_key = fw_active.map(|(s, _)| s).unwrap_or(INF_SECS);
        let h5_key = f5_active.map(|(s, _)| s).unwrap_or(INF_SECS);
        let nearest_active_secs = w7_key.min(h5_key);
        let comfortable = f5_pct >= 10 && fw_pct >= 5;

        let (key, reason, urgency, score, reset_in_secs, reset_at) = if is_already_expired {
            (
                (9u8, 0i64, -(f5_pct as i64), -(fw_pct as i64), nearest_active_secs),
                RecommendationReason::LowQuotaFallback,
                "normal",
                5u8,
                fw_active.or(f5_active).map(|(s, _)| s),
                fw_active.or(f5_active).map(|(_, rt)| rt),
            )
        } else if !comfortable {
            (
                (8u8, exp_key, nearest_active_secs, -(f5_pct as i64), -(fw_pct as i64)),
                RecommendationReason::LowQuotaFallback,
                "normal",
                15u8,
                fw_active.or(f5_active).map(|(s, _)| s),
                fw_active.or(f5_active).map(|(_, rt)| rt),
            )
        } else if let Some(days) = active_expiry_days.filter(|&d| d <= 3) {
            let urg = if days <= 1 { "critical" } else { "soon" };
            let sc = (100 - days * 3).clamp(90, 100) as u8;
            let drv = fw_active.or(f5_active);
            (
                (1u8, days, -(fw_pct as i64), nearest_active_secs, -(f5_pct as i64)),
                RecommendationReason::ExpiringCritical,
                urg,
                sc,
                drv.map(|(s, _)| s),
                drv.map(|(_, rt)| rt),
            )
        } else if let Some((s7, rt7)) = fw_active.filter(|&(s, _)| {
            (s <= 24 * 3600 && fw_pct >= 10) || (s <= 48 * 3600 && fw_pct >= 35)
        }) {
            let urg = if s7 <= 12 * 3600 { "critical" } else { "soon" };
            let sc = if s7 <= 12 * 3600 {
                92u8
            } else if s7 <= 24 * 3600 {
                86u8
            } else {
                80u8
            };
            (
                (2u8, s7, -(fw_pct as i64), exp_key, -(f5_pct as i64)),
                RecommendationReason::WeeklyResetSoon,
                urg,
                sc,
                Some(s7),
                Some(rt7),
            )
        } else if fw_not_started {
            (
                (3u8, exp_key, -(fw_pct as i64), -(f5_pct as i64), 0i64),
                RecommendationReason::StartWeeklyReset,
                "start",
                76u8,
                None,
                None,
            )
        } else if let Some(days) = active_expiry_days.filter(|&d| d <= 7) {
            let sc = (74 - (days - 4) * 2).clamp(66, 74) as u8;
            let drv = fw_active.or(f5_active);
            (
                (4u8, days, w7_key, -(fw_pct as i64), -(f5_pct as i64)),
                RecommendationReason::ExpiringSoon,
                "soon",
                sc,
                drv.map(|(s, _)| s),
                drv.map(|(_, rt)| rt),
            )
        } else if let Some((s5, rt5)) = f5_active.filter(|&(s, _)| s <= 2 * 3600 && f5_pct >= 20) {
            let sc = if s5 <= 3600 { 64u8 } else { 58u8 };
            (
                (5u8, s5, -(f5_pct as i64), w7_key, exp_key),
                RecommendationReason::FiveHourResetSoon,
                "soon",
                sc,
                Some(s5),
                Some(rt5),
            )
        } else if f5_not_started {
            (
                (6u8, w7_key, exp_key, -(fw_pct as i64), -(f5_pct as i64)),
                RecommendationReason::StartFiveHourReset,
                "start",
                52u8,
                fw_active.map(|(s, _)| s),
                fw_active.map(|(_, rt)| rt),
            )
        } else {
            let drv = fw_active.or(f5_active);
            let drv_secs = drv.map(|(s, _)| s).unwrap_or(INF_SECS);
            (
                (7u8, drv_secs, exp_key, h5_key, -(fw_pct as i64)),
                RecommendationReason::SoonestResetActive,
                "normal",
                40u8,
                drv.map(|(s, _)| s),
                drv.map(|(_, rt)| rt),
            )
        };

        let rec = BestAccountRecommendation {
            account_id: acc.id.clone(),
            account_label: acc.effective_label(),
            tier: acc.effective_tier(),
            five_hour_pct: f5_pct,
            weekly_pct: fw_pct,
            score,
            reason,
            urgency: urgency.to_string(),
            days_until_expiry: active_expiry_days,
            reset_in_secs,
            reset_at,
        };
        if best.as_ref().map(|(k, _)| key < *k).unwrap_or(true) {
            best = Some((key, rec));
        }
    }
    best.map(|(_, r)| r)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitsStatusNearest {
    pub account_label: String,
    pub window_kind: WindowKind,
    pub remaining_pct: u8,
    pub reset_time: DateTime<Utc>,
    pub is_exhausted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitsStatusAccount {
    pub label: String,
    pub tier: String,
    pub five_hour_pct: Option<u8>,
    pub weekly_pct: Option<u8>,
    pub five_hour_reset: Option<DateTime<Utc>>,
    pub weekly_reset: Option<DateTime<Utc>>,
    pub status: String,
}

/// Strictly ZERO-SECRET live ecosystem feed (`schema: "storm.limits.status/1"`, P1-102).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitsStatusFeed {
    pub schema: String,
    pub app: String,
    pub version: String,
    pub updated_at: DateTime<Utc>,
    pub accounts_count: usize,
    pub ready_accounts_count: usize,
    pub exhausted_accounts_count: usize,
    pub active_account_label: Option<String>,
    pub best_ready_account_label: Option<String>,
    pub nearest_reset: Option<LimitsStatusNearest>,
    pub whenreset_recent_alert: bool,
    pub accounts: Vec<LimitsStatusAccount>,
}

pub fn build_limits_status_feed(
    accounts: &[AccountRecord],
    active_account_id: Option<&str>,
    nearest: Option<&NearestResetSummary>,
    whenreset: Option<&WhenResetData>,
) -> LimitsStatusFeed {
    let mut ready_count = 0usize;
    let mut exhausted_count = 0usize;
    let mut out_accounts = Vec::with_capacity(accounts.len());
    let mut active_label = None;

    for (idx, acc) in accounts.iter().enumerate() {
        let safe_label = redact_public_label(&acc.effective_label(), idx + 1);
        if active_account_id == Some(acc.id.as_str()) {
            active_label = Some(safe_label.clone());
        }
        let (f5_pct, f5_reset, f5_exh, f5_blocked) = acc
            .last_snapshot
            .as_ref()
            .and_then(|s| s.five_hour.as_ref())
            .map(|w| {
                (
                    Some((w.remaining_fraction.clamp(0.0, 1.0) * 100.0).round() as u8),
                    w.reset_time,
                    w.is_exhausted,
                    w.blocked_by_weekly,
                )
            })
            .unwrap_or((None, None, false, false));
        let (fw_pct, fw_reset, fw_exh) = acc
            .last_snapshot
            .as_ref()
            .and_then(|s| s.weekly.as_ref())
            .map(|w| {
                (
                    Some((w.remaining_fraction.clamp(0.0, 1.0) * 100.0).round() as u8),
                    w.reset_time,
                    w.is_exhausted,
                )
            })
            .unwrap_or((None, None, false));

        let status = if acc.last_error.is_some() {
            "error"
        } else if f5_exh || fw_exh || f5_blocked {
            exhausted_count += 1;
            "exhausted"
        } else if f5_pct.unwrap_or(0) >= 80 && fw_pct.unwrap_or(100) >= 20 {
            ready_count += 1;
            "ready"
        } else {
            "active"
        };

        out_accounts.push(LimitsStatusAccount {
            label: safe_label,
            tier: acc.effective_tier(),
            five_hour_pct: f5_pct,
            weekly_pct: fw_pct,
            five_hour_reset: f5_reset,
            weekly_reset: fw_reset,
            status: status.to_string(),
        });
    }

    let now = Utc::now();
    let today = chrono::Local::now().date_naive();
    let best_label = compute_best_ready_account_at(accounts, now, today)
        .map(|b| redact_public_label(&b.account_label, 1));

    let nearest_summary = nearest.map(|n| LimitsStatusNearest {
        account_label: redact_public_label(&n.account_label, 1),
        window_kind: n.window_kind,
        remaining_pct: (n.remaining_fraction.clamp(0.0, 1.0) * 100.0).round() as u8,
        reset_time: n.reset_time,
        is_exhausted: n.is_exhausted,
    });

    LimitsStatusFeed {
        schema: "storm.limits.status/1".to_string(),
        app: "STORM LIMITS".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        updated_at: Utc::now(),
        accounts_count: accounts.len(),
        ready_accounts_count: ready_count,
        exhausted_accounts_count: exhausted_count,
        active_account_label: active_label,
        best_ready_account_label: best_label,
        nearest_reset: nearest_summary,
        whenreset_recent_alert: whenreset.map(|w| w.is_recent_alert).unwrap_or(false),
        accounts: out_accounts,
    }
}

static LAST_STATUS_HASH: OnceLock<Mutex<[u8; 32]>> = OnceLock::new();

pub fn emit_limits_status_feed_if_changed(feed: &LimitsStatusFeed) {
    // Hash everything except `updated_at` so unchanged polls perform zero disk writes
    let mut for_hash = feed.clone();
    for_hash.updated_at = DateTime::from_timestamp(0, 0).unwrap_or_else(Utc::now);
    let Ok(canonical) = serde_json::to_vec(&for_hash) else {
        return;
    };
    let digest: [u8; 32] = Sha256::digest(&canonical).into();
    let lock = LAST_STATUS_HASH.get_or_init(|| Mutex::new([0u8; 32]));
    let mut prev = lock.lock().unwrap_or_else(|e| e.into_inner());
    if *prev == digest {
        return;
    }
    if storage::write_json_atomic(&limits_status_path(), feed).is_ok() {
        *prev = digest;
    }
}

#[derive(Debug, Clone)]
pub struct DiscoveredAppEntry {
    pub info: EcosystemAppInfo,
    pub exe_path: PathBuf,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn reg_read_string(hkey: HKEY, value_name: &str) -> Option<String> {
    let val_w = to_wide(value_name);
    let mut val_type = 0u32;
    let mut byte_len = 0u32;
    let rc = unsafe {
        RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null_mut(),
            &mut val_type,
            ptr::null_mut(),
            &mut byte_len,
        )
    };
    if rc != 0 || byte_len == 0 || byte_len > 4096 || val_type != REG_SZ {
        return None;
    }
    let mut buf = vec![0u16; (byte_len as usize / 2) + 1];
    let rc2 = unsafe {
        RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null_mut(),
            &mut val_type,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        )
    };
    if rc2 != 0 {
        return None;
    }
    let nul = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let s = String::from_utf16_lossy(&buf[..nul]).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn reg_write_string(hkey: HKEY, value_name: &str, value: &str) {
    let val_w = to_wide(value_name);
    let data_w = to_wide(value);
    unsafe {
        let _ = RegSetValueExW(
            hkey,
            val_w.as_ptr(),
            0,
            REG_SZ,
            data_w.as_ptr() as *const u8,
            (data_w.len() * 2) as u32,
        );
    }
}

fn reg_create_key_hkcu(subkey: &str) -> Option<HKEY> {
    let sub_w = to_wide(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE | KEY_READ,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        )
    };
    if rc == 0 && !hkey.is_null() {
        Some(hkey)
    } else {
        None
    }
}

/// Registers STORM LIMITS cleanly in HKCU\Software\STORM\Apps\STORM_LIMITS,
/// `%AppData%\STORM\installed_apps.json`, and `storm://` URI handler (if unowned or already ours).
pub fn register_self_in_ecosystem() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe_str = exe.to_string_lossy().to_string();
    let install_dir = exe
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let version = env!("CARGO_PKG_VERSION");
    let status_path = limits_status_path().to_string_lossy().to_string();
    let now_iso = Utc::now().to_rfc3339();

    if let Some(hkey) = reg_create_key_hkcu(r"Software\STORM\Apps\STORM_LIMITS") {
        reg_write_string(hkey, "DisplayName", "STORM LIMITS");
        reg_write_string(hkey, "Version", version);
        reg_write_string(hkey, "InstallLocation", &install_dir);
        reg_write_string(hkey, "ExePath", &exe_str);
        reg_write_string(hkey, "StatusFeedPath", &status_path);
        reg_write_string(hkey, "UriScheme", "storm://limits/");
        reg_write_string(hkey, "UpdatedAt", &now_iso);
        unsafe {
            RegCloseKey(hkey);
        }
    }

    // Register storm:// protocol handler in HKCU if absent or already owned by STORM LIMITS
    let should_register_storm_uri = {
        let mut hkey: HKEY = ptr::null_mut();
        let sub_w = to_wide(r"Software\Classes\storm\shell\open\command");
        let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if rc != 0 || hkey.is_null() {
            true
        } else {
            let existing = reg_read_string(hkey, "").unwrap_or_default();
            unsafe {
                RegCloseKey(hkey);
            }
            existing.is_empty()
                || existing.to_ascii_uppercase().contains("STORM LIMITS")
                || existing.to_ascii_uppercase().contains("STORM_LIMITS")
        }
    };
    if should_register_storm_uri {
        if let Some(hroot) = reg_create_key_hkcu(r"Software\Classes\storm") {
            reg_write_string(hroot, "", "URL:STORM Ecosystem Protocol");
            reg_write_string(hroot, "URL Protocol", "");
            unsafe {
                RegCloseKey(hroot);
            }
        }
        if let Some(hcmd) = reg_create_key_hkcu(r"Software\Classes\storm\shell\open\command") {
            reg_write_string(hcmd, "", &format!("\"{exe_str}\" \"%1\""));
            unsafe {
                RegCloseKey(hcmd);
            }
        }
    }

    // Non-destructive merge into %AppData%\STORM\installed_apps.json
    let reg_path = installed_apps_registry_path();
    let mut root_obj = fs::read_to_string(&reg_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    root_obj.insert(
        "schema".to_string(),
        serde_json::json!("storm.ecosystem.apps/1"),
    );
    let mut apps_map = root_obj
        .get("apps")
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    apps_map.insert(
        "STORM_LIMITS".to_string(),
        serde_json::json!({
            "slug": "STORM_LIMITS",
            "name": "STORM LIMITS",
            "version": version,
            "exe_path": exe_str,
            "install_dir": install_dir,
            "is_portable": storage::is_portable_mode(),
            "status_feed": status_path,
            "uri_scheme": "storm://limits/",
            "updated_at": now_iso,
        }),
    );
    root_obj.insert("apps".to_string(), serde_json::Value::Object(apps_map));
    let _ = storage::write_json_atomic(&reg_path, &serde_json::Value::Object(root_obj));
}

fn running_process_names_lower() -> HashSet<String> {
    let mut set = HashSet::new();
    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap.is_null() || snap as isize == -1 {
        return set;
    }
    let mut pe: ProcessEntry32W = unsafe { std::mem::zeroed() };
    pe.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
    if unsafe { Process32FirstW(snap, &mut pe) } != 0 {
        loop {
            let nul = pe
                .sz_exe_file
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(pe.sz_exe_file.len());
            if nul > 0 {
                let name = String::from_utf16_lossy(&pe.sz_exe_file[..nul]).to_ascii_lowercase();
                set.insert(name);
            }
            if unsafe { Process32NextW(snap, &mut pe) } == 0 {
                break;
            }
        }
    }
    unsafe {
        CloseHandle(snap);
    }
    set
}

fn is_safe_exe_path(path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let is_exe = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    if !is_exe {
        return false;
    }
    path.is_file() && !storage::is_reparse_point_or_symlink(path)
}

fn extract_exe_from_display_icon(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    let without_index = if let Some(stripped) = trimmed.strip_prefix('"') {
        stripped.split('"').next().unwrap_or("")
    } else {
        trimmed.split(',').next().unwrap_or(trimmed)
    }
    .trim();
    let p = PathBuf::from(without_index);
    if is_safe_exe_path(&p) {
        Some(p)
    } else {
        None
    }
}

fn find_exe_in_install_dir(dir: &Path, display_name: &str) -> Option<PathBuf> {
    let direct = dir.join(format!("{display_name}.exe"));
    if is_safe_exe_path(&direct) {
        return Some(direct);
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !is_safe_exe_path(&p) {
            continue;
        }
        let fname = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if fname.contains("unins") || fname.contains("setup") || fname.contains("updater") {
            continue;
        }
        if fname.starts_with("storm") {
            return Some(p);
        }
    }
    None
}

/// Strips trailing version suffixes (e.g., `"STORM AGGREGATOR 1.1.0"` -> `"STORM AGGREGATOR"`,
/// `"STORM RETROARCH v2.7.4"` -> `"STORM RETROARCH"`) so versions are never duplicated in tiles
/// and self-exclusion (`STORM_LIMITS`) works across versioned Uninstall keys (P1-725 / P1-733).
pub fn strip_trailing_version(raw: &str) -> String {
    let trimmed = raw.trim();
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let mut end = tokens.len();
    while end > 1 {
        let tok = tokens[end - 1].trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | '-' | ','));
        let core = tok
            .strip_prefix('v')
            .or_else(|| tok.strip_prefix('V'))
            .unwrap_or(tok);
        let parts: Vec<&str> = core.split('.').collect();
        let is_semver = parts.len() >= 2
            && parts.len() <= 4
            && parts
                .iter()
                .all(|seg| !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit()));
        if is_semver {
            end -= 1;
            // Also trim stray trailing hyphen separator like "STORM APP - 1.0.0"
            if end > 1 && tokens[end - 1] == "-" {
                end -= 1;
            }
        } else {
            break;
        }
    }
    tokens[..end].join(" ")
}

fn normalize_slug(name: &str) -> String {
    let clean = strip_trailing_version(name);
    let mut out = String::new();
    let mut prev_us = false;
    for ch in clean.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_uppercase());
            prev_us = false;
        } else if !prev_us && !out.is_empty() {
            out.push('_');
            prev_us = true;
        }
    }
    out.trim_matches('_').to_string()
}

fn canonical_exe_key(path: &Path) -> String {
    fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_ascii_lowercase()
}

fn scan_uninstall_hive(
    hive: HKEY,
    subkey: &str,
    found: &mut BTreeMap<String, (String, Option<String>, PathBuf, String)>,
    seen_exes: &mut HashSet<String>,
) {
    let sub_w = to_wide(subkey);
    let mut hroot: HKEY = ptr::null_mut();
    if unsafe { RegOpenKeyExW(hive, sub_w.as_ptr(), 0, KEY_READ, &mut hroot) } != 0
        || hroot.is_null()
    {
        return;
    }
    let mut idx = 0u32;
    let mut name_buf = [0u16; 260];
    loop {
        let mut name_len = name_buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                hroot,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if rc != 0 {
            break;
        }
        idx += 1;
        let child_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        let upper = child_name.to_ascii_uppercase();
        // Strictly STORM ecosystem apps only - third-party IDEs are excluded (P1-732)
        if !upper.starts_with("STORM") {
            continue;
        }
        let child_w = to_wide(&child_name);
        let mut hchild: HKEY = ptr::null_mut();
        if unsafe { RegOpenKeyExW(hroot, child_w.as_ptr(), 0, KEY_READ, &mut hchild) } != 0
            || hchild.is_null()
        {
            continue;
        }
        let raw_display =
            reg_read_string(hchild, "DisplayName").unwrap_or_else(|| child_name.clone());
        let display = strip_trailing_version(&raw_display);
        let version = reg_read_string(hchild, "DisplayVersion")
            .map(|v| v.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|v| !v.is_empty());
        let exe = reg_read_string(hchild, "DisplayIcon")
            .and_then(|s| extract_exe_from_display_icon(&s))
            .or_else(|| {
                reg_read_string(hchild, "InstallLocation")
                    .and_then(|loc| find_exe_in_install_dir(Path::new(&loc), &display))
            });
        unsafe {
            RegCloseKey(hchild);
        }
        if !display.to_ascii_uppercase().starts_with("STORM") {
            continue;
        }
        if let Some(exe_path) = exe {
            let slug = normalize_slug(&display);
            if slug.is_empty() || slug == "STORM_LIMITS" {
                continue;
            }
            let exe_key = canonical_exe_key(&exe_path);
            if seen_exes.contains(&exe_key) && !found.contains_key(&slug) {
                continue;
            }
            seen_exes.insert(exe_key);
            found
                .entry(slug)
                .and_modify(|existing| {
                    if existing.1.is_none() && version.is_some() {
                        existing.1 = version.clone();
                    }
                })
                .or_insert((display, version, exe_path, "storm".to_string()));
        }
    }
    unsafe {
        RegCloseKey(hroot);
    }
}

fn scan_storm_apps_registry(
    found: &mut BTreeMap<String, (String, Option<String>, PathBuf, String)>,
    seen_exes: &mut HashSet<String>,
) {
    let sub_w = to_wide(r"Software\STORM\Apps");
    let mut hroot: HKEY = ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, KEY_READ, &mut hroot) } != 0
        || hroot.is_null()
    {
        return;
    }
    let mut idx = 0u32;
    let mut name_buf = [0u16; 260];
    loop {
        let mut name_len = name_buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                hroot,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if rc != 0 {
            break;
        }
        idx += 1;
        let slug_key = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        let child_w = to_wide(&slug_key);
        let mut hchild: HKEY = ptr::null_mut();
        if unsafe { RegOpenKeyExW(hroot, child_w.as_ptr(), 0, KEY_READ, &mut hchild) } != 0
            || hchild.is_null()
        {
            continue;
        }
        let raw_display =
            reg_read_string(hchild, "DisplayName").unwrap_or_else(|| slug_key.clone());
        let display = strip_trailing_version(&raw_display);
        let version = reg_read_string(hchild, "Version")
            .map(|v| v.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|v| !v.is_empty());
        let exe = reg_read_string(hchild, "ExePath")
            .map(PathBuf::from)
            .filter(|p| is_safe_exe_path(p))
            .or_else(|| {
                reg_read_string(hchild, "InstallLocation")
                    .and_then(|loc| find_exe_in_install_dir(Path::new(&loc), &display))
            });
        unsafe {
            RegCloseKey(hchild);
        }
        if !display.to_ascii_uppercase().starts_with("STORM") {
            continue;
        }
        if let Some(exe_path) = exe {
            let slug = normalize_slug(&slug_key);
            if slug.is_empty() || slug == "STORM_LIMITS" {
                continue;
            }
            seen_exes.insert(canonical_exe_key(&exe_path));
            found.insert(slug, (display, version, exe_path, "storm".to_string()));
        }
    }
    unsafe {
        RegCloseKey(hroot);
    }
}

pub fn discover_ecosystem_apps_full() -> Vec<DiscoveredAppEntry> {
    let mut found: BTreeMap<String, (String, Option<String>, PathBuf, String)> = BTreeMap::new();
    let mut seen_exes: HashSet<String> = HashSet::new();

    // 1. Canonical HKCU\Software\STORM\Apps\* registry (highest priority, STORM apps only)
    scan_storm_apps_registry(&mut found, &mut seen_exes);

    // 2. Installed apps JSON registry (%AppData%\STORM\installed_apps.json)
    if let Ok(raw) = fs::read_to_string(installed_apps_registry_path()) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(apps) = v.get("apps").and_then(|a| a.as_object()) {
                for (slug_key, item) in apps {
                    let Some(exe_str) = item.get("exe_path").and_then(|x| x.as_str()) else {
                        continue;
                    };
                    let exe_path = PathBuf::from(exe_str);
                    if !is_safe_exe_path(&exe_path) {
                        continue;
                    }
                    let raw_name = item
                        .get("name")
                        .and_then(|x| x.as_str())
                        .unwrap_or(slug_key);
                    let name = strip_trailing_version(raw_name);
                    if !name.to_ascii_uppercase().starts_with("STORM") {
                        continue;
                    }
                    let version = item
                        .get("version")
                        .and_then(|x| x.as_str())
                        .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
                        .filter(|s| !s.is_empty());
                    let slug = normalize_slug(slug_key);
                    if slug.is_empty() || slug == "STORM_LIMITS" {
                        continue;
                    }
                    let exe_key = canonical_exe_key(&exe_path);
                    if seen_exes.contains(&exe_key) && !found.contains_key(&slug) {
                        continue;
                    }
                    seen_exes.insert(exe_key);
                    found
                        .entry(slug)
                        .and_modify(|existing| {
                            if existing.1.is_none() && version.is_some() {
                                existing.1 = version.clone();
                            }
                        })
                        .or_insert((name, version, exe_path, "storm".to_string()));
                }
            }
        }
    }

    // 3. Windows Uninstall keys (HKCU + HKLM) strictly for STORM* entries
    scan_uninstall_hive(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut found,
        &mut seen_exes,
    );
    scan_uninstall_hive(
        HKEY_LOCAL_MACHINE,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut found,
        &mut seen_exes,
    );

    let running_set = running_process_names_lower();
    let mut entries: Vec<DiscoveredAppEntry> = found
        .into_iter()
        .filter(|(slug, _)| slug != "STORM_LIMITS")
        .map(|(slug, (name, version, exe_path, category))| {
            let exe_lower = exe_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let running = running_set.contains(&exe_lower);
            DiscoveredAppEntry {
                info: EcosystemAppInfo {
                    slug,
                    name,
                    version,
                    category,
                    running,
                    is_self: false,
                },
                exe_path,
            }
        })
        .collect();

    // Sort: STORM CONNECT first, then alphabetical by clean STORM name
    entries.sort_by(|a, b| {
        let prio = |slug: &str| if slug == "STORM_CONNECT" { 0 } else { 1 };
        prio(&a.info.slug)
            .cmp(&prio(&b.info.slug))
            .then_with(|| a.info.name.cmp(&b.info.name))
    });
    entries
}

pub fn discover_ecosystem_apps() -> Vec<EcosystemAppInfo> {
    discover_ecosystem_apps_full()
        .into_iter()
        .map(|e| e.info)
        .collect()
}

/// Launches a discovered STORM ecosystem app strictly by validated slug (never accepts raw path from JS).
pub fn launch_ecosystem_app(slug: &str) -> Result<String, String> {
    let target = normalize_slug(slug);
    let entries = discover_ecosystem_apps_full();
    let Some(entry) = entries.into_iter().find(|e| e.info.slug == target) else {
        return Err("ERR:eco_launch_not_found".to_string());
    };
    if !is_safe_exe_path(&entry.exe_path) {
        return Err("ERR:eco_launch_invalid".to_string());
    }
    let mut cmd = Command::new(&entry.exe_path);
    if let Some(parent) = entry.exe_path.parent() {
        cmd.current_dir(parent);
    }
    cmd.spawn()
        .map_err(|_| "ERR:eco_launch_failed".to_string())?;
    Ok(entry.info.name)
}

/// Returns true iff the current foreground desktop window belongs to a sibling STORM application
/// (and NOT STORM LIMITS itself). Used only for backward-compatible live sync with older STORM apps
/// that have not yet adopted `change_source: "user_appearance"` (P0-731).
fn is_other_storm_app_foreground() -> bool {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return false;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 || len == 0 {
            return false;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let fname = Path::new(&full)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_uppercase();
        fname.starts_with("STORM")
            && !fname.contains("STORM LIMITS")
            && !fname.contains("STORM_LIMITS")
    }
}

#[derive(Default)]
pub struct ProfileWatcherState {
    initialized: bool,
    last_mtime: Option<SystemTime>,
    last_len: u64,
    last_hash: [u8; 32],
    last_appearance_rev: u64,
}

impl ProfileWatcherState {
    /// Seeds initial file state at startup so pre-existing files never fire a spurious reload,
    /// while a missing file at startup still allows detecting the very first explicit user change.
    pub fn seed(&mut self, path: &Path) {
        self.initialized = true;
        if let Ok(meta) = fs::metadata(path) {
            self.last_mtime = meta.modified().ok();
            self.last_len = meta.len();
            if let Ok(bytes) = fs::read(path) {
                self.last_hash = Sha256::digest(&bytes).into();
                if let Ok(prof) = serde_json::from_slice::<crate::models::EcosystemProfile>(&bytes) {
                    if let Some(rev) = prof.appearance_rev {
                        self.last_appearance_rev = rev;
                    }
                }
            }
        }
    }

    /// Checks if `%AppData%\STORM\ecosystem_profile.json` changed from an explicit user action
    /// in another STORM app (strictly ignoring self writes, non-user/test/startup writes, and
    /// background legacy writes when no sibling STORM window is in the foreground, P0-731).
    pub fn check_external_change(&mut self, path: &Path) -> Option<crate::models::EcosystemProfile> {
        self.check_external_change_with_fg(path, is_other_storm_app_foreground)
    }

    pub fn check_external_change_with_fg<F>(
        &mut self,
        path: &Path,
        other_storm_fg: F,
    ) -> Option<crate::models::EcosystemProfile>
    where
        F: FnOnce() -> bool,
    {
        if !self.initialized {
            self.seed(path);
            return None;
        }
        let meta = fs::metadata(path).ok()?;
        let mtime = meta.modified().ok();
        let len = meta.len();
        if mtime == self.last_mtime && len == self.last_len && self.last_hash != [0u8; 32] {
            return None;
        }
        let bytes = fs::read(path).ok()?;
        let hash: [u8; 32] = Sha256::digest(&bytes).into();
        if hash == self.last_hash {
            self.last_mtime = mtime;
            self.last_len = len;
            return None;
        }
        let profile = serde_json::from_slice::<crate::models::EcosystemProfile>(&bytes).ok()?;
        self.last_mtime = mtime;
        self.last_len = len;
        self.last_hash = hash;
        if let Some(updater) = profile.effective_updater() {
            if updater.eq_ignore_ascii_case("STORM LIMITS")
                || updater.eq_ignore_ascii_case("STORM_LIMITS")
            {
                if let Some(rev) = profile.appearance_rev {
                    self.last_appearance_rev = self.last_appearance_rev.max(rev);
                }
                return None;
            }
        }
        // Explicitly non-user writes (startup / auto / window_save / test) are ALWAYS ignored
        if profile.is_explicit_non_user() {
            return None;
        }
        if profile.is_explicit_user_appearance() {
            if let Some(rev) = profile.appearance_rev {
                if rev <= self.last_appearance_rev && self.last_appearance_rev > 0 {
                    return None;
                }
                self.last_appearance_rev = rev;
            }
            return Some(profile);
        }
        // Legacy sibling STORM app without `change_source`: ONLY accept when the user is actively
        // interacting with a foreground sibling STORM desktop window (never hidden background tests!)
        if other_storm_fg() {
            return Some(profile);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AccountQuotaSnapshot, QuotaWindow};

    #[test]
    fn storm_uri_parser_enforces_strict_allowlist() {
        assert_eq!(parse_storm_uri("storm://limits"), Some(StormDeepLink::Open));
        assert_eq!(
            parse_storm_uri("storm://limits/refresh"),
            Some(StormDeepLink::Refresh)
        );
        assert_eq!(
            parse_storm_uri("storm://limits/best"),
            Some(StormDeepLink::BestAccount)
        );
        assert_eq!(
            parse_storm_uri("storm://limits/next"),
            Some(StormDeepLink::BestAccount)
        );
        assert_eq!(
            parse_storm_uri("storm://limits/recommended"),
            Some(StormDeepLink::BestAccount)
        );
        assert_eq!(
            parse_storm_uri("storm://limits/account/acc_123-ok"),
            Some(StormDeepLink::SelectAccount("acc_123-ok".to_string()))
        );
        // Reject shell injection, traversal, other schemes, oversized IDs
        assert_eq!(parse_storm_uri("storm://limits/account/../etc"), None);
        assert_eq!(parse_storm_uri("storm://limits/account/a;calc.exe"), None);
        assert_eq!(parse_storm_uri("storm://limits/exec/cmd"), None);
        assert_eq!(parse_storm_uri("https://limits/refresh"), None);
    }

    #[test]
    fn limits_status_feed_contains_zero_secrets_or_emails() {
        let mut acc = AccountRecord {
            id: "acc-1".to_string(),
            email: "private.user@gmail.com".to_string(),
            display_name: "private.user@gmail.com".to_string(),
            alias: None,
            avatar_url: None,
            tier: "Google AI Ultra".to_string(),
            custom_tier: None,
            project_id: None,
            encrypted_refresh_token: Some("SECRET_REFRESH_TOKEN".to_string()),
            is_manual: false,
            manual_5h_reset: None,
            manual_weekly_reset: None,
            manual_5h_remaining: None,
            manual_weekly_remaining: None,
            override_5h_reset: None,
            override_5h_remaining: None,
            override_weekly_reset: None,
            override_weekly_remaining: None,
            vault_login: Some("vault_login_secret".to_string()),
            recovery_email: Some("recovery@secret.io".to_string()),
            encrypted_password: Some("SECRET_PASS".to_string()),
            password_remind_at: None,
            encrypted_totp_secret: Some("SECRET_TOTP".to_string()),
            expires_at: None,
            comment: Some("Secret order URL".to_string()),
            last_snapshot: Some(AccountQuotaSnapshot {
                fetched_at: Utc::now(),
                tier: "Google AI Ultra".to_string(),
                five_hour: Some(QuotaWindow {
                    id: "5h".to_string(),
                    label: "5h".to_string(),
                    window_kind: WindowKind::FiveHour,
                    remaining_fraction: 0.95,
                    used_percent: 5.0,
                    reset_time: None,
                    is_exhausted: false,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                weekly: Some(QuotaWindow {
                    id: "7d".to_string(),
                    label: "7d".to_string(),
                    window_kind: WindowKind::Weekly,
                    remaining_fraction: 0.80,
                    used_percent: 20.0,
                    reset_time: None,
                    is_exhausted: false,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                claude_five_hour: None,
                claude_weekly: None,
                models: Vec::new(),
                source: "api".to_string(),
            }),
            last_error: None,
        };

        let feed = build_limits_status_feed(&[acc.clone()], Some("acc-1"), None, None);
        let json = serde_json::to_string(&feed).unwrap();
        assert_eq!(feed.schema, "storm.limits.status/1");
        assert_eq!(feed.ready_accounts_count, 1);
        assert!(!json.contains("gmail.com"));
        assert!(!json.contains("SECRET_REFRESH_TOKEN"));
        assert!(!json.contains("SECRET_PASS"));
        assert!(!json.contains("SECRET_TOTP"));
        assert!(!json.contains("vault_login_secret"));
        assert!(!json.contains("recovery@secret.io"));
        assert!(!json.contains("Secret order URL"));

        // Best account recommendation skips errored accounts
        acc.last_error = Some("network down".to_string());
        assert!(compute_best_ready_account(&[acc]).is_none());
    }

    #[test]
    fn strip_trailing_version_removes_embedded_semver() {
        assert_eq!(strip_trailing_version("STORM AGGREGATOR 1.1.0"), "STORM AGGREGATOR");
        assert_eq!(strip_trailing_version("STORM RETROARCH 2.7.4"), "STORM RETROARCH");
        assert_eq!(strip_trailing_version("STORM DS DECRYPTOR v1.5.0"), "STORM DS DECRYPTOR");
        assert_eq!(strip_trailing_version("STORM LIMITS - 2.0.0"), "STORM LIMITS");
        assert_eq!(strip_trailing_version("STORM WARHAMMER 40K"), "STORM WARHAMMER 40K");
        assert_eq!(normalize_slug("STORM LIMITS 1.1.0"), "STORM_LIMITS");
    }

    #[test]
    fn profile_watcher_ignores_background_hijacks_and_applies_explicit_user_changes() {
        let dir = std::env::temp_dir().join(format!(
            "storm_limits_watcher_test_{}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("ecosystem_profile.json");
        fs::write(&p, r#"{"theme":"midnight","updated_by":"STORM LIMITS"}"#).unwrap();

        let mut watcher = ProfileWatcherState::default();
        watcher.seed(&p);

        // 1. Self update -> ignored
        fs::write(&p, r#"{"theme":"night","change_source":"user_appearance","appearance_rev":1,"updated_by":"STORM LIMITS"}"#).unwrap();
        assert!(watcher.check_external_change_with_fg(&p, || true).is_none());

        // 2. Background test / startup write of STORM DAY without user_appearance and not foreground -> IGNORED!
        fs::write(&p, r#"{"theme":"day","updated_by":"STORM WINDOS"}"#).unwrap();
        assert!(watcher.check_external_change_with_fg(&p, || false).is_none());

        // 3. Explicit non-user write -> IGNORED even if foreground!
        fs::write(&p, r#"{"theme":"day","change_source":"startup","updated_by":"STORM 3DS"}"#).unwrap();
        assert!(watcher.check_external_change_with_fg(&p, || true).is_none());

        // 4. Explicit user_appearance write from sibling -> APPLIED immediately!
        fs::write(
            &p,
            r#"{"theme":"electro","ui_scale":1.15,"reduced_motion":true,"change_source":"user_appearance","appearance_rev":2,"updated_by":"STORM CONNECT"}"#,
        )
        .unwrap();
        let changed = watcher
            .check_external_change_with_fg(&p, || false)
            .expect("must apply explicit user_appearance change");
        assert_eq!(changed.theme.as_deref(), Some("electro"));
        assert_eq!(changed.resolved_scale().as_deref(), Some("115"));
        assert_eq!(changed.reduced_motion, Some(true));

        // 5. Legacy sibling STORM app actively in foreground -> APPLIED immediately!
        fs::write(&p, r#"{"theme":"night","updated_by":"STORM TORRENT"}"#).unwrap();
        let legacy = watcher
            .check_external_change_with_fg(&p, || true)
            .expect("must apply foreground legacy sibling update");
        assert_eq!(legacy.theme.as_deref(), Some("night"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn urgency_recommendation_prioritizes_expiry_burning_quota_and_unstarted_resets() {
        use chrono::Duration;
        let now = DateTime::parse_from_rfc3339("2026-12-27T18:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();

        let make_win = |kind: WindowKind,
                        rem: f64,
                        reset_in_secs: Option<i64>,
                        not_started: bool| {
            QuotaWindow {
                id: format!("{kind:?}"),
                label: format!("{kind:?}"),
                window_kind: kind,
                remaining_fraction: rem,
                used_percent: ((1.0 - rem) * 100.0).clamp(0.0, 100.0),
                reset_time: reset_in_secs.map(|s| now + Duration::seconds(s)),
                is_exhausted: rem <= 0.001,
                not_started,
                is_override: false,
                raw_remaining_fraction: None,
                capped_by_weekly: false,
                blocked_by_weekly: false,
            }
        };

        let make_acc = |id: &str,
                        expires_at: Option<&str>,
                        w5: Option<QuotaWindow>,
                        ww: Option<QuotaWindow>| {
            AccountRecord {
                id: id.to_string(),
                email: format!("{id}@example.com"),
                display_name: id.to_string(),
                alias: None,
                avatar_url: None,
                tier: "Google AI Ultra".to_string(),
                custom_tier: None,
                project_id: None,
                encrypted_refresh_token: None,
                is_manual: false,
                manual_5h_reset: None,
                manual_weekly_reset: None,
                manual_5h_remaining: None,
                manual_weekly_remaining: None,
                override_5h_reset: None,
                override_5h_remaining: None,
                override_weekly_reset: None,
                override_weekly_remaining: None,
                vault_login: None,
                recovery_email: None,
                encrypted_password: None,
                password_remind_at: None,
                encrypted_totp_secret: None,
                expires_at: expires_at.map(|s| s.to_string()),
                comment: None,
                last_snapshot: Some(AccountQuotaSnapshot {
                    fetched_at: now,
                    tier: "Google AI Ultra".to_string(),
                    five_hour: w5,
                    weekly: ww,
                    claude_five_hour: None,
                    claude_weekly: None,
                    models: Vec::new(),
                    source: "api".to_string(),
                }),
                last_error: None,
            }
        };

        let exp_1d = make_acc(
            "exp-1d",
            Some("2026-12-28"),
            Some(make_win(WindowKind::FiveHour, 0.94, Some(38 * 60), false)),
            Some(make_win(WindowKind::Weekly, 0.98, Some(6 * 86400), false)),
        );
        let weekly_16h = make_acc(
            "weekly-16h",
            Some("2027-02-01"),
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 0.28, Some(16 * 3600), false)),
        );
        let weekly_36h_high = make_acc(
            "weekly-36h-high",
            None,
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 0.65, Some(36 * 3600), false)),
        );
        let weekly_36h_low = make_acc(
            "weekly-36h-low",
            None,
            Some(make_win(WindowKind::FiveHour, 0.80, Some(4 * 3600), false)),
            Some(make_win(WindowKind::Weekly, 0.15, Some(36 * 3600), false)),
        );
        let unstarted_7d = make_acc(
            "unstarted-7d",
            None,
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 1.0, None, true)),
        );
        let exp_6d = make_acc(
            "exp-6d",
            Some("2027-01-02"),
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 0.56, Some(6 * 86400), false)),
        );
        let fiveh_35m = make_acc(
            "fiveh-35m",
            Some("2027-02-15"),
            Some(make_win(WindowKind::FiveHour, 0.90, Some(35 * 60), false)),
            Some(make_win(WindowKind::Weekly, 0.90, Some(6 * 86400), false)),
        );
        let unstarted_5h_soon_7d = make_acc(
            "unstarted-5h-soon",
            Some("2027-01-20"),
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 1.0, Some(3 * 86400), false)),
        );
        let unstarted_5h_late_7d = make_acc(
            "unstarted-5h-late",
            Some("2027-01-20"),
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 0.75, Some(6 * 86400), false)),
        );
        let running_normal = make_acc(
            "running-normal",
            Some("2027-01-20"),
            Some(make_win(WindowKind::FiveHour, 0.99, Some(4 * 3600 + 50 * 60), false)),
            Some(make_win(WindowKind::Weekly, 0.98, Some(6 * 86400), false)),
        );
        let low_2pct = make_acc(
            "low-2pct",
            Some("2026-12-28"),
            Some(make_win(WindowKind::FiveHour, 0.02, Some(30 * 60), false)),
            Some(make_win(WindowKind::Weekly, 0.31, Some(12 * 3600), false)),
        );
        let already_expired = make_acc(
            "already-expired",
            Some("2026-12-20"),
            Some(make_win(WindowKind::FiveHour, 1.0, None, true)),
            Some(make_win(WindowKind::Weekly, 1.0, None, true)),
        );
        let stale_past_reset = make_acc(
            "stale-past",
            None,
            Some(make_win(WindowKind::FiveHour, 0.80, Some(-120), false)),
            Some(make_win(WindowKind::Weekly, 0.80, Some(-60), false)),
        );
        let manual_5h_only = make_acc(
            "manual-5h-only",
            None,
            Some(make_win(WindowKind::FiveHour, 0.85, Some(4 * 3600), false)),
            None,
        );

        // 1. ExpiringCritical beats everything (and ignores already_expired / low_2pct)
        let r1 = compute_best_ready_account_at(
            &[
                already_expired.clone(),
                low_2pct.clone(),
                running_normal.clone(),
                unstarted_7d.clone(),
                weekly_16h.clone(),
                exp_1d.clone(),
            ],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r1.account_id, "exp-1d");
        assert_eq!(r1.reason, RecommendationReason::ExpiringCritical);
        assert_eq!(r1.urgency, "critical");
        assert_eq!(r1.days_until_expiry, Some(1));

        // 2. WeeklyResetSoon (<=24h and high-quota <=48h) beats StartWeeklyReset
        let r2 = compute_best_ready_account_at(
            &[unstarted_7d.clone(), weekly_36h_high.clone(), weekly_16h.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r2.account_id, "weekly-16h");
        assert_eq!(r2.reason, RecommendationReason::WeeklyResetSoon);

        let r2b = compute_best_ready_account_at(
            &[unstarted_7d.clone(), weekly_36h_high.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r2b.account_id, "weekly-36h-high");
        assert_eq!(r2b.reason, RecommendationReason::WeeklyResetSoon);

        // 3. StartWeeklyReset beats low-quota 36h residue, ExpiringSoon (4..=7d), and manual 5h-only
        let r3 = compute_best_ready_account_at(
            &[
                manual_5h_only.clone(),
                exp_6d.clone(),
                weekly_36h_low.clone(),
                unstarted_7d.clone(),
            ],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r3.account_id, "unstarted-7d");
        assert_eq!(r3.reason, RecommendationReason::StartWeeklyReset);
        assert_eq!(r3.urgency, "start");

        // 4. ExpiringSoon (4..=7d) beats FiveHourResetSoon and StartFiveHourReset
        let r4 = compute_best_ready_account_at(
            &[fiveh_35m.clone(), unstarted_5h_soon_7d.clone(), exp_6d.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r4.account_id, "exp-6d");
        assert_eq!(r4.reason, RecommendationReason::ExpiringSoon);
        assert_eq!(r4.days_until_expiry, Some(6));

        // 5. FiveHourResetSoon (<=2h, >=20%) beats StartFiveHourReset
        let r5 = compute_best_ready_account_at(
            &[unstarted_5h_soon_7d.clone(), fiveh_35m.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r5.account_id, "fiveh-35m");
        assert_eq!(r5.reason, RecommendationReason::FiveHourResetSoon);
        assert!(r5.reset_at.is_some());

        // 6. StartFiveHourReset breaks ties by soonest active 7d reset
        let r6 = compute_best_ready_account_at(
            &[running_normal.clone(), unstarted_5h_late_7d.clone(), unstarted_5h_soon_7d.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r6.account_id, "unstarted-5h-soon");
        assert_eq!(r6.reason, RecommendationReason::StartFiveHourReset);

        // 7. SoonestResetActive ignores stale past timestamps & manual 5h-only never enters weekly tiers
        let r7 = compute_best_ready_account_at(
            &[stale_past_reset.clone(), running_normal.clone(), weekly_36h_low.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r7.account_id, "weekly-36h-low");
        assert_eq!(r7.reason, RecommendationReason::SoonestResetActive);

        let r_manual = compute_best_ready_account_at(&[manual_5h_only.clone()], now, today).unwrap();
        assert_eq!(r_manual.reason, RecommendationReason::SoonestResetActive);

        // 8. Low-quota (2%) beats already-expired (<0d), but both lose to any comfortable account
        let r8 = compute_best_ready_account_at(
            &[already_expired.clone(), low_2pct.clone()],
            now,
            today,
        )
        .unwrap();
        assert_eq!(r8.account_id, "low-2pct");
        assert_eq!(r8.reason, RecommendationReason::LowQuotaFallback);
    }
}
