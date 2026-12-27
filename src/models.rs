use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

pub const SIDEBAR_WIDTH_DEFAULT: u32 = 268;
pub const SIDEBAR_WIDTH_MIN: u32 = 224;
pub const SIDEBAR_WIDTH_MAX: u32 = 420;

pub const VALID_THEMES: &[&str] = &[
    "midnight",
    "night",
    "dark",
    "day",
    "fantasy",
    "cyberpunk",
    "warhammer",
    "elemental",
    "storm",
];

pub const VALID_SCALES: &[&str] = &[
    "auto", "75", "85", "100", "115", "125", "150", "175", "200",
];

pub const VALID_ACCOUNT_SORTS: &[&str] = &[
    "default",
    "5h_asc",
    "5h_desc",
    "7d_asc",
    "7d_desc",
    "weekly_asc",
    "weekly_desc",
    "name_asc",
    "expiry_asc",
];

pub fn clamp_sidebar_width(width: Option<u32>) -> Option<u32> {
    width.map(|w| w.clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX))
}

pub fn effective_sidebar_width(width: Option<u32>) -> u32 {
    clamp_sidebar_width(width).unwrap_or(SIDEBAR_WIDTH_DEFAULT)
}

pub fn normalize_theme_name(raw: &str) -> String {
    let lc = raw.trim().to_ascii_lowercase();
    if VALID_THEMES.contains(&lc.as_str()) {
        lc
    } else {
        "midnight".to_string()
    }
}

pub fn normalize_accent_hex(raw: &str) -> String {
    let acc = raw.trim();
    if acc.len() == 7 && acc.starts_with('#') && acc[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        acc.to_ascii_uppercase()
    } else {
        "#8B5CF6".to_string()
    }
}

pub fn normalize_scale_value(raw: &serde_json::Value) -> Option<String> {
    match raw {
        serde_json::Value::String(s) => {
            let trimmed = s.trim().trim_end_matches('%').to_ascii_lowercase();
            if VALID_SCALES.contains(&trimmed.as_str()) {
                return Some(trimmed);
            }
            if let Ok(num) = trimmed.parse::<f64>() {
                return normalize_scale_number(num);
            }
            None
        }
        serde_json::Value::Number(n) => n.as_f64().and_then(normalize_scale_number),
        _ => None,
    }
}

fn normalize_scale_number(num: f64) -> Option<String> {
    if !num.is_finite() || num <= 0.0 {
        return None;
    }
    let pct = if num <= 3.0 {
        (num * 100.0).round() as i64
    } else {
        num.round() as i64
    };
    const NUMERIC_SCALES: &[i64] = &[75, 85, 100, 115, 125, 150, 175, 200];
    let nearest = NUMERIC_SCALES
        .iter()
        .copied()
        .min_by_key(|&cand| (cand - pct).abs())?;
    Some(nearest.to_string())
}

pub fn normalize_account_sort(raw: &str) -> String {
    let trimmed = raw.trim();
    if VALID_ACCOUNT_SORTS.contains(&trimmed) {
        trimmed.to_string()
    } else {
        "default".to_string()
    }
}

pub fn normalize_font_name(font: &str) -> String {
    let trimmed = font.trim();
    if trimmed.is_empty() {
        return "Century Gothic".to_string();
    }
    if trimmed.eq_ignore_ascii_case("inter") || trimmed.eq_ignore_ascii_case("inter variable") {
        return "Inter Variable".to_string();
    }
    if trimmed.eq_ignore_ascii_case("geist") || trimmed.eq_ignore_ascii_case("geist sans") {
        return "Geist Sans".to_string();
    }
    if trimmed.eq_ignore_ascii_case("rajdhani") || trimmed.eq_ignore_ascii_case("orbitron") {
        return "Orbitron".to_string();
    }
    if trimmed.eq_ignore_ascii_case("cascadia code") || trimmed.eq_ignore_ascii_case("fira code") {
        return "Fira Code".to_string();
    }
    const CANONICAL: &[&str] = &[
        "Century Gothic",
        "Inter Variable",
        "Plus Jakarta Sans",
        "Geist Sans",
        "Manrope",
        "Outfit",
        "Montserrat",
        "Rubik",
        "Orbitron",
        "JetBrains Mono",
        "Fira Code",
    ];
    for c in CANONICAL {
        if c.eq_ignore_ascii_case(trimmed) {
            return (*c).to_string();
        }
    }
    "Century Gothic".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: String,
    pub accent: String,
    pub font: String,
    pub scale: String,
    pub language: String,
    pub refresh_interval_secs: u64,
    pub compact_mode: bool,
    pub always_on_top: bool,
    pub custom_oauth_client_id: Option<String>,
    /// Strictly kept in RAM only; never serialized to disk or WebView2 (P0-402).
    #[serde(default, skip_serializing)]
    pub custom_oauth_client_secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_oauth_client_secret_dpapi: Option<String>,
    pub last_seen_global_reset: Option<String>,
    pub account_sort: String,
    pub close_to_tray: bool,
    pub auto_check_updates: bool,
    #[serde(default = "default_true_setting")]
    pub sync_ecosystem_profile: bool,
    #[serde(default)]
    pub reduced_motion: bool,
    #[serde(default = "default_true_setting")]
    pub notify_on_reset: bool,
    pub skipped_update_version: Option<String>,
    pub sidebar_collapsed: bool,
    #[serde(default)]
    pub sidebar_width: Option<u32>,
    pub settings_modal_w: Option<u32>,
    pub settings_modal_h: Option<u32>,
    #[serde(default)]
    pub win_x: Option<i32>,
    #[serde(default)]
    pub win_y: Option<i32>,
    #[serde(default)]
    pub win_w: Option<u32>,
    #[serde(default)]
    pub win_h: Option<u32>,
    #[serde(default)]
    pub win_maximized: bool,
    #[serde(default)]
    pub font_default_v2_migrated: bool,
}

fn default_true_setting() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "midnight".to_string(),
            accent: "#8B5CF6".to_string(),
            font: "Century Gothic".to_string(),
            scale: "auto".to_string(),
            language: "auto".to_string(),
            refresh_interval_secs: 180,
            compact_mode: false,
            always_on_top: false,
            custom_oauth_client_id: None,
            custom_oauth_client_secret: None,
            custom_oauth_client_secret_dpapi: None,
            last_seen_global_reset: None,
            account_sort: "default".to_string(),
            close_to_tray: true,
            auto_check_updates: true,
            sync_ecosystem_profile: true,
            reduced_motion: false,
            notify_on_reset: true,
            skipped_update_version: None,
            sidebar_collapsed: false,
            sidebar_width: None,
            settings_modal_w: None,
            settings_modal_h: None,
            win_x: None,
            win_y: None,
            win_w: None,
            win_h: None,
            win_maximized: false,
            font_default_v2_migrated: true,
        }
    }
}

/// Redacted settings view safe to send to WebView2 (zero plaintext or DPAPI OAuth secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicSettingsView {
    pub theme: String,
    pub accent: String,
    pub font: String,
    pub scale: String,
    pub language: String,
    pub refresh_interval_secs: u64,
    pub compact_mode: bool,
    pub always_on_top: bool,
    pub custom_oauth_client_id: Option<String>,
    pub has_custom_oauth_client_secret: bool,
    pub last_seen_global_reset: Option<String>,
    pub account_sort: String,
    pub close_to_tray: bool,
    pub auto_check_updates: bool,
    pub sync_ecosystem_profile: bool,
    pub reduced_motion: bool,
    pub notify_on_reset: bool,
    pub skipped_update_version: Option<String>,
    pub sidebar_collapsed: bool,
    pub sidebar_width: u32,
    pub settings_modal_w: Option<u32>,
    pub settings_modal_h: Option<u32>,
}

impl AppSettings {
    pub fn to_public_view(&self) -> PublicSettingsView {
        let has_secret = self
            .custom_oauth_client_secret
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
            || self
                .custom_oauth_client_secret_dpapi
                .as_deref()
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
        PublicSettingsView {
            theme: self.theme.clone(),
            accent: self.accent.clone(),
            font: self.font.clone(),
            scale: self.scale.clone(),
            language: self.language.clone(),
            refresh_interval_secs: self.refresh_interval_secs,
            compact_mode: self.compact_mode,
            always_on_top: self.always_on_top,
            custom_oauth_client_id: self.custom_oauth_client_id.clone(),
            has_custom_oauth_client_secret: has_secret,
            last_seen_global_reset: self.last_seen_global_reset.clone(),
            account_sort: self.account_sort.clone(),
            close_to_tray: self.close_to_tray,
            auto_check_updates: self.auto_check_updates,
            sync_ecosystem_profile: self.sync_ecosystem_profile,
            reduced_motion: self.reduced_motion,
            notify_on_reset: self.notify_on_reset,
            skipped_update_version: self.skipped_update_version.clone(),
            sidebar_collapsed: self.sidebar_collapsed,
            sidebar_width: effective_sidebar_width(self.sidebar_width),
            settings_modal_w: self.settings_modal_w,
            settings_modal_h: self.settings_modal_h,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcosystemProfile {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub scale: Option<serde_json::Value>,
    #[serde(default)]
    pub ui_scale: Option<serde_json::Value>,
    #[serde(default)]
    pub reduced_motion: Option<bool>,
    #[serde(default)]
    pub source_app: Option<String>,
    #[serde(default)]
    pub updated_by: Option<String>,
    #[serde(default)]
    pub updated_at: Option<serde_json::Value>,
}

impl EcosystemProfile {
    pub fn resolved_scale(&self) -> Option<String> {
        self.scale
            .as_ref()
            .and_then(normalize_scale_value)
            .or_else(|| self.ui_scale.as_ref().and_then(normalize_scale_value))
    }

    pub fn effective_updater(&self) -> Option<&str> {
        self.updated_by
            .as_deref()
            .or(self.source_app.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowKind {
    FiveHour,
    Weekly,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaWindow {
    pub id: String,
    pub label: String,
    pub window_kind: WindowKind,
    pub remaining_fraction: f64,
    pub used_percent: f64,
    pub reset_time: Option<DateTime<Utc>>,
    pub is_exhausted: bool,
    pub not_started: bool,
    #[serde(default)]
    pub is_override: bool,
    #[serde(default)]
    pub raw_remaining_fraction: Option<f64>,
    #[serde(default)]
    pub capped_by_weekly: bool,
    #[serde(default)]
    pub blocked_by_weekly: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelQuota {
    pub model_id: String,
    pub display_name: String,
    pub group: String,
    pub remaining_fraction: f64,
    pub reset_time: Option<DateTime<Utc>>,
    pub is_exhausted: bool,
    pub not_started: bool,
    pub window_kind: WindowKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountQuotaSnapshot {
    pub fetched_at: DateTime<Utc>,
    pub tier: String,
    pub five_hour: Option<QuotaWindow>,
    pub weekly: Option<QuotaWindow>,
    #[serde(default)]
    pub claude_five_hour: Option<QuotaWindow>,
    #[serde(default)]
    pub claude_weekly: Option<QuotaWindow>,
    pub models: Vec<ModelQuota>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountRecord {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub alias: Option<String>,
    pub avatar_url: Option<String>,
    pub tier: String,
    #[serde(default)]
    pub custom_tier: Option<String>,
    pub project_id: Option<String>,
    pub encrypted_refresh_token: Option<String>,
    pub is_manual: bool,
    pub manual_5h_reset: Option<DateTime<Utc>>,
    pub manual_weekly_reset: Option<DateTime<Utc>>,
    pub manual_5h_remaining: Option<f64>,
    pub manual_weekly_remaining: Option<f64>,
    #[serde(default)]
    pub override_5h_reset: Option<DateTime<Utc>>,
    #[serde(default)]
    pub override_5h_remaining: Option<f64>,
    #[serde(default)]
    pub override_weekly_reset: Option<DateTime<Utc>>,
    #[serde(default)]
    pub override_weekly_remaining: Option<f64>,
    #[serde(default)]
    pub vault_login: Option<String>,
    #[serde(default)]
    pub recovery_email: Option<String>,
    #[serde(default)]
    pub encrypted_password: Option<String>,
    #[serde(default)]
    pub password_remind_at: Option<String>,
    #[serde(default)]
    pub encrypted_totp_secret: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    pub last_snapshot: Option<AccountQuotaSnapshot>,
    pub last_error: Option<String>,
}

impl AccountRecord {
    pub fn effective_label(&self) -> String {
        if let Some(a) = &self.alias {
            let trimmed = a.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        if !self.display_name.trim().is_empty() {
            return self.display_name.clone();
        }
        self.email.clone()
    }

    pub fn effective_tier(&self) -> String {
        if let Some(ct) = &self.custom_tier {
            let trimmed = ct.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        self.tier.clone()
    }

    pub fn to_public_view(&self, today: NaiveDate) -> PublicAccountView {
        let days_until_expiry = self
            .expires_at
            .as_deref()
            .and_then(|d| compute_days_until_expiry(d, today));
        let days_until_password_remind = self
            .password_remind_at
            .as_deref()
            .and_then(|d| compute_days_until_expiry(d, today));
        PublicAccountView {
            id: self.id.clone(),
            email: self.email.clone(),
            display_name: self.display_name.clone(),
            alias: self.alias.clone(),
            effective_label: self.effective_label(),
            avatar_url: self.avatar_url.clone(),
            tier: self.effective_tier(),
            custom_tier: self.custom_tier.clone(),
            detected_tier: self.tier.clone(),
            project_id: self.project_id.clone(),
            is_manual: self.is_manual,
            has_refresh_token: self.encrypted_refresh_token.is_some(),
            has_5h_override: self.override_5h_reset.is_some() || self.manual_5h_reset.is_some(),
            has_weekly_override: self.override_weekly_reset.is_some()
                || self.manual_weekly_reset.is_some(),
            override_5h_reset: self.override_5h_reset.or(self.manual_5h_reset),
            override_5h_remaining: self.override_5h_remaining.or(self.manual_5h_remaining),
            override_weekly_reset: self.override_weekly_reset.or(self.manual_weekly_reset),
            override_weekly_remaining: self
                .override_weekly_remaining
                .or(self.manual_weekly_remaining),
            vault_login: self.vault_login.clone(),
            recovery_email: self.recovery_email.clone(),
            has_password: self
                .encrypted_password
                .as_deref()
                .map(|s| !s.is_empty())
                .unwrap_or(false),
            password_remind_at: self.password_remind_at.clone(),
            days_until_password_remind,
            has_totp_secret: self
                .encrypted_totp_secret
                .as_deref()
                .map(|s| !s.is_empty())
                .unwrap_or(false),
            totp_code: None,
            totp_next_code: None,
            totp_window_end_unix: None,
            expires_at: self.expires_at.clone(),
            days_until_expiry,
            comment: self.comment.clone(),
            last_snapshot: self.last_snapshot.clone(),
            last_error: self.last_error.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicAccountView {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub alias: Option<String>,
    pub effective_label: String,
    pub avatar_url: Option<String>,
    pub tier: String,
    pub custom_tier: Option<String>,
    pub detected_tier: String,
    pub project_id: Option<String>,
    pub is_manual: bool,
    pub has_refresh_token: bool,
    pub has_5h_override: bool,
    pub has_weekly_override: bool,
    pub override_5h_reset: Option<DateTime<Utc>>,
    pub override_5h_remaining: Option<f64>,
    pub override_weekly_reset: Option<DateTime<Utc>>,
    pub override_weekly_remaining: Option<f64>,
    pub vault_login: Option<String>,
    pub recovery_email: Option<String>,
    pub has_password: bool,
    pub password_remind_at: Option<String>,
    pub days_until_password_remind: Option<i64>,
    pub has_totp_secret: bool,
    pub totp_code: Option<String>,
    pub totp_next_code: Option<String>,
    pub totp_window_end_unix: Option<u64>,
    pub expires_at: Option<String>,
    pub days_until_expiry: Option<i64>,
    pub comment: Option<String>,
    pub last_snapshot: Option<AccountQuotaSnapshot>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoonestExpirySummary {
    pub account_id: String,
    pub account_label: String,
    pub email: String,
    pub expires_at: String,
    pub days_remaining: i64,
}

pub fn compute_days_until_expiry(date_str: &str, today: NaiveDate) -> Option<i64> {
    let parsed = NaiveDate::parse_from_str(date_str.trim(), "%Y-%m-%d").ok()?;
    Some((parsed - today).num_days())
}

pub fn compute_soonest_expiry(
    accounts: &[AccountRecord],
    today: NaiveDate,
) -> Option<SoonestExpirySummary> {
    compute_soonest_date(accounts, today, |acc| acc.expires_at.as_deref())
}

pub fn compute_soonest_password_remind(
    accounts: &[AccountRecord],
    today: NaiveDate,
) -> Option<SoonestExpirySummary> {
    compute_soonest_date(accounts, today, |acc| acc.password_remind_at.as_deref())
}

fn compute_soonest_date<F>(
    accounts: &[AccountRecord],
    today: NaiveDate,
    date_fn: F,
) -> Option<SoonestExpirySummary>
where
    F: Fn(&AccountRecord) -> Option<&str>,
{
    let mut candidates: Vec<SoonestExpirySummary> = accounts
        .iter()
        .filter_map(|acc| {
            let exp = date_fn(acc)?.trim();
            if exp.is_empty() {
                return None;
            }
            let days = compute_days_until_expiry(exp, today)?;
            Some(SoonestExpirySummary {
                account_id: acc.id.clone(),
                account_label: acc.effective_label(),
                email: acc.email.clone(),
                expires_at: exp.to_string(),
                days_remaining: days,
            })
        })
        .collect();
    candidates.sort_by_key(|c| c.days_remaining);
    candidates.into_iter().next()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NearestResetSummary {
    pub account_id: String,
    pub account_label: String,
    pub email: String,
    pub window_kind: WindowKind,
    pub label: String,
    pub remaining_fraction: f64,
    pub reset_time: DateTime<Utc>,
    pub seconds_remaining: i64,
    pub is_exhausted: bool,
    pub not_started: bool,
    #[serde(default)]
    pub is_override: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BestAccountRecommendation {
    pub account_id: String,
    pub account_label: String,
    pub tier: String,
    pub five_hour_pct: u8,
    pub weekly_pct: u8,
    pub score: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcosystemAppInfo {
    pub slug: String,
    pub name: String,
    pub version: Option<String>,
    pub category: String,
    pub running: bool,
    pub is_self: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhenResetEvent {
    pub published_at: DateTime<Utc>,
    pub title: String,
    pub description: String,
    pub url: String,
    pub author: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhenResetData {
    pub fetched_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub source: String,
    pub last_reset_at: Option<DateTime<Utc>>,
    pub total_resets: u64,
    pub resets_last_30_days: u64,
    pub median_gap_hours: Option<f64>,
    pub estimated_next_at: Option<DateTime<Utc>>,
    pub elapsed_days: Option<f64>,
    pub is_recent_alert: bool,
    pub is_new_unseen: bool,
    pub last_error: Option<String>,
    pub events: Vec<WhenResetEvent>,
}

/// Static fields sent once on UI bootstrap (P0-202).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaticBootstrapPayload {
    pub version: String,
    pub os_language: String,
    pub is_portable: bool,
    pub data_dir: String,
    pub status_feed_path: String,
    pub app_icon_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryPatch {
    pub ram_mb: u64,
    pub thread_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotpPatch {
    pub account_id: String,
    pub totp_code: String,
    pub totp_next_code: String,
    pub totp_window_end_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStatePayload {
    pub rev: u64,
    pub version: String,
    pub os_language: String,
    pub is_portable: bool,
    pub data_dir: String,
    pub ram_mb: u64,
    pub thread_count: u32,
    pub settings: PublicSettingsView,
    pub accounts: Vec<PublicAccountView>,
    pub active_account_id: Option<String>,
    pub best_account: Option<BestAccountRecommendation>,
    pub nearest_reset: Option<NearestResetSummary>,
    pub soonest_expiry: Option<SoonestExpirySummary>,
    pub soonest_password_remind: Option<SoonestExpirySummary>,
    pub whenreset: Option<WhenResetData>,
    pub ecosystem_apps: Vec<EcosystemAppInfo>,
    pub is_refreshing: bool,
    pub oauth_in_progress: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub title: String,
    pub notes: String,
    pub download_url: String,
    pub source: String,
    pub asset_name: String,
    pub checked_at: String,
    pub published_at: String,
    pub asset_size: u64,
    pub release_url: String,
    pub sgw_download_url: String,
    pub sgw_asset_name: String,
    pub sgw_asset_size: u64,
    pub sgw_release_url: String,
    pub github_download_url: String,
    pub github_asset_name: String,
    pub github_asset_size: u64,
    pub github_release_url: String,
    pub error: String,
}

#[derive(Debug, Clone)]
pub enum UserEvent {
    ShowWindow,
    HideToTray,
    MinimizeWindow,
    ToggleMaximizeWindow,
    DragWindow,
    UiReady,
    UpdateTooltips,
    TelemetryTick(TelemetryPatch),
    ApplyWindowMode {
        compact: bool,
        always_on_top: bool,
    },
    ToggleCompact,
    RefreshAll,
    PowerResume,
    EcosystemProfileChanged,
    DeepLink(String),
    DragHoverState(bool),
    DragDropPaths(Vec<String>),
    ResetReadyNotify {
        title: String,
        body: String,
    },
    OpenAbout,
    CheckUpdates,
    UpdateCheckDone {
        info: Box<UpdateInfo>,
        manual: bool,
    },
    UpdateProgress {
        downloaded: u64,
        total: u64,
        pct: u8,
    },
    ExitApp,
    InitStatic(Box<StaticBootstrapPayload>),
    PushState(Box<AppStatePayload>),
    PatchTotp(TotpPatch),
    EvalJs(String),
    ToastMessage {
        kind: String,
        text: String,
    },
    ToastI18n {
        kind: String,
        key: String,
        args: serde_json::Value,
    },
}

pub fn theme_bg_rgba(theme: &str) -> (u8, u8, u8, u8) {
    match theme {
        "day" => (244, 246, 251, 255),
        "night" => (4, 5, 8, 255),
        "dark" => (17, 19, 24, 255),
        "fantasy" => (14, 19, 36, 255),
        "cyberpunk" => (11, 10, 16, 255),
        "warhammer" => (12, 10, 8, 255),
        "elemental" => (9, 19, 24, 255),
        "storm" => (7, 11, 26, 255),
        _ => (13, 11, 24, 255),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TrayThemeColors {
    pub bg: u32,
    pub border: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
}

pub fn theme_tray_colors(theme: &str, accent_hex: &str) -> TrayThemeColors {
    let border = parse_hex_colorref(accent_hex).unwrap_or(0x00F65C8B);
    match theme {
        "day" => TrayThemeColors {
            bg: 0x00FBF6F4,
            border,
            hover: 0x00F5E9E3,
            text: 0x002A170F,
            muted: 0x00554133,
        },
        "night" => TrayThemeColors {
            bg: 0x00140D0A,
            border,
            hover: 0x003E281E,
            text: 0x00FAF2EE,
            muted: 0x00C2A79A,
        },
        "dark" => TrayThemeColors {
            bg: 0x00221C19,
            border,
            hover: 0x003C302B,
            text: 0x00F6F4F4,
            muted: 0x00B3A7A1,
        },
        "fantasy" => TrayThemeColors {
            bg: 0x0030151A,
            border,
            hover: 0x005C2935,
            text: 0x00C3F9FE,
            muted: 0x00DEB8CB,
        },
        "cyberpunk" => TrayThemeColors {
            bg: 0x00261015,
            border,
            hover: 0x0047182A,
            text: 0x00FCFAF8,
            muted: 0x00FCD37D,
        },
        "warhammer" => TrayThemeColors {
            bg: 0x00101419,
            border,
            hover: 0x00242C38,
            text: 0x00C7F3FE,
            muted: 0x008CA9BD,
        },
        "elemental" => TrayThemeColors {
            bg: 0x00282010,
            border,
            hover: 0x0046381B,
            text: 0x00FDFAEF,
            muted: 0x00CFC18F,
        },
        "storm" => TrayThemeColors {
            bg: 0x00361910,
            border,
            hover: 0x0062311D,
            text: 0x00FFF5F1,
            muted: 0x00E4B49E,
        },
        _ => TrayThemeColors {
            // midnight: bg #141026, hover #2e2652, text #f8fafc, muted #b5a9d8
            bg: 0x00261014,
            border,
            hover: 0x0052262E,
            text: 0x00FCFAF8,
            muted: 0x00D8A9B5,
        },
    }
}

/// Convert `#RRGGBB` into Win32 `COLORREF` (`0x00BBGGRR`).
pub fn parse_hex_colorref(hex: &str) -> Option<u32> {
    let s = hex.trim().strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let r = u32::from_str_radix(&s[0..2], 16).ok()?;
    let g = u32::from_str_radix(&s[2..4], 16).ok()?;
    let b = u32::from_str_radix(&s[4..6], 16).ok()?;
    Some((b << 16) | (g << 8) | r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_remind_and_sort_defaults_are_backward_compatible() {
        let old_settings = r#"{"theme":"midnight","language":"ru"}"#;
        let parsed: AppSettings = serde_json::from_str(old_settings).expect("parse old settings");
        assert_eq!(parsed.account_sort, "default");
        assert!(!parsed.reduced_motion);
        assert!(parsed.notify_on_reset);
        assert_eq!(effective_sidebar_width(parsed.sidebar_width), SIDEBAR_WIDTH_DEFAULT);

        let today = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let make = |id: &str, rem: Option<&str>| AccountRecord {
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
            recovery_email: Some(format!("backup-{id}@example.com")),
            encrypted_password: None,
            password_remind_at: rem.map(|s| s.to_string()),
            encrypted_totp_secret: None,
            expires_at: None,
            comment: None,
            last_snapshot: None,
            last_error: None,
        };

        let accs = vec![
            make("a", Some("2027-01-14")),
            make("b", Some("2026-12-18")),
            make("c", None),
        ];
        let view_b = accs[1].to_public_view(today);
        assert_eq!(view_b.recovery_email.as_deref(), Some("backup-b@example.com"));
        assert_eq!(view_b.password_remind_at.as_deref(), Some("2026-12-18"));
        assert_eq!(view_b.days_until_password_remind, Some(3));
        assert_eq!(view_b.comment, None);

        let legacy_json = serde_json::to_string(&accs[0])
            .unwrap()
            .replace(r#""recovery_email":"backup-a@example.com","#, "")
            .replace(r#""comment":null,"#, "");
        let parsed_legacy: AccountRecord = serde_json::from_str(&legacy_json)
            .expect("legacy account without recovery_email or comment");
        assert_eq!(parsed_legacy.recovery_email, None);
        assert_eq!(parsed_legacy.comment, None);

        let soonest = compute_soonest_password_remind(&accs, today).expect("soonest remind");
        assert_eq!(soonest.account_id, "b");
        assert_eq!(soonest.days_remaining, 3);
    }

    #[test]
    fn custom_tier_overrides_detected_tier_and_preserves_backward_compat() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let legacy_json = r#"{
            "id":"acc-legacy",
            "email":"legacy@example.com",
            "display_name":"Legacy",
            "alias":null,
            "avatar_url":null,
            "tier":"Google AI Pro",
            "project_id":null,
            "encrypted_refresh_token":null,
            "is_manual":false,
            "manual_5h_reset":null,
            "manual_weekly_reset":null,
            "manual_5h_remaining":null,
            "manual_weekly_remaining":null,
            "last_snapshot":null,
            "last_error":null
        }"#;
        let mut acc: AccountRecord =
            serde_json::from_str(legacy_json).expect("legacy deserialize without custom_tier");
        assert_eq!(acc.custom_tier, None);
        assert_eq!(acc.effective_tier(), "Google AI Pro");

        acc.custom_tier = Some("Gemini Ultra 20X".to_string());
        let view = acc.to_public_view(today);
        assert_eq!(view.tier, "Gemini Ultra 20X");
        assert_eq!(view.custom_tier.as_deref(), Some("Gemini Ultra 20X"));
        assert_eq!(view.detected_tier, "Google AI Pro");

        acc.custom_tier = Some("   ".to_string());
        assert_eq!(acc.effective_tier(), "Google AI Pro");
    }

    #[test]
    fn settings_default_font_and_canonical_mapping_work() {
        let def = AppSettings::default();
        assert_eq!(def.font, "Century Gothic");
        assert!(def.font_default_v2_migrated);
        assert_eq!(normalize_font_name("Inter"), "Inter Variable");
        assert_eq!(normalize_font_name("Geist"), "Geist Sans");
        assert_eq!(normalize_font_name("Rajdhani"), "Orbitron");
        assert_eq!(normalize_font_name("Cascadia Code"), "Fira Code");
        assert_eq!(normalize_font_name("Orbitron"), "Orbitron");
    }

    #[test]
    fn public_settings_view_never_exposes_oauth_secrets() {
        let mut s = AppSettings::default();
        s.custom_oauth_client_secret = Some("SUPER_SECRET_PLAIN".to_string());
        s.custom_oauth_client_secret_dpapi = Some("DPAPI_BLOB_XYZ".to_string());

        let disk_json = serde_json::to_string(&s).unwrap();
        assert!(!disk_json.contains("SUPER_SECRET_PLAIN"));

        let pub_view = s.to_public_view();
        assert!(pub_view.has_custom_oauth_client_secret);
        let pub_json = serde_json::to_string(&pub_view).unwrap();
        assert!(!pub_json.contains("SUPER_SECRET_PLAIN"));
        assert!(!pub_json.contains("DPAPI_BLOB_XYZ"));
    }

    #[test]
    fn ecosystem_profile_parses_numeric_scale_and_i64_timestamp() {
        let raw = r##"{"theme":"storm","accent":"#06b6d4","font":"Inter","ui_scale":1.25,"reduced_motion":true,"updated_at":1798000000,"source_app":"STORM_READER"}"##;
        let prof: EcosystemProfile = serde_json::from_str(raw).expect("parse numeric ui_scale");
        assert_eq!(prof.resolved_scale().as_deref(), Some("125"));
        assert_eq!(prof.reduced_motion, Some(true));
        assert_eq!(prof.effective_updater(), Some("STORM_READER"));
    }
}
