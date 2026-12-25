use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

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
    pub custom_oauth_client_secret: Option<String>,
    pub last_seen_global_reset: Option<String>,
    pub account_sort: String,
    pub close_to_tray: bool,
    pub auto_check_updates: bool,
    pub skipped_update_version: Option<String>,
    pub sidebar_collapsed: bool,
    pub settings_modal_w: Option<u32>,
    pub settings_modal_h: Option<u32>,
    #[serde(default)]
    pub font_default_v2_migrated: bool,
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
            last_seen_global_reset: None,
            account_sort: "default".to_string(),
            close_to_tray: true,
            auto_check_updates: true,
            skipped_update_version: None,
            sidebar_collapsed: false,
            settings_modal_w: None,
            settings_modal_h: None,
            font_default_v2_migrated: true,
        }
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStatePayload {
    pub version: String,
    pub os_language: String,
    pub is_portable: bool,
    pub data_dir: String,
    pub ram_mb: u64,
    pub thread_count: u32,
    pub settings: AppSettings,
    pub accounts: Vec<PublicAccountView>,
    pub active_account_id: Option<String>,
    pub nearest_reset: Option<NearestResetSummary>,
    pub soonest_expiry: Option<SoonestExpirySummary>,
    pub soonest_password_remind: Option<SoonestExpirySummary>,
    pub whenreset: Option<WhenResetData>,
    pub is_refreshing: bool,
    pub oauth_in_progress: bool,
    pub app_icon_data_uri: String,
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
    ApplyWindowMode {
        compact: bool,
        always_on_top: bool,
    },
    ToggleCompact,
    RefreshAll,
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
    PushState(Box<AppStatePayload>),
    EvalJs(String),
    ToastMessage {
        kind: String,
        text: String,
    },
}

pub fn theme_bg_rgba(theme: &str) -> (u8, u8, u8, u8) {
    match theme {
        "day" => (245, 247, 251, 255),
        "night" => (15, 19, 29, 255),
        "dark" => (20, 20, 22, 255),
        "fantasy" => (27, 18, 36, 255),
        "cyberpunk" => (14, 10, 26, 255),
        "warhammer" => (21, 20, 20, 255),
        "elemental" => (13, 24, 28, 255),
        "storm" => (15, 22, 41, 255),
        _ => (20, 16, 38, 255),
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
            bg: 0x00FAF7F5,
            border,
            hover: 0x00F3E8E2,
            text: 0x002B1E1A,
            muted: 0x008A736A,
        },
        "night" => TrayThemeColors {
            bg: 0x001D130F,
            border,
            hover: 0x0036241D,
            text: 0x00FAF2EE,
            muted: 0x00A89990,
        },
        "dark" => TrayThemeColors {
            bg: 0x00181818,
            border,
            hover: 0x002C2C2C,
            text: 0x00F5F5F5,
            muted: 0x00A0A0A0,
        },
        "fantasy" => TrayThemeColors {
            bg: 0x001E1624,
            border,
            hover: 0x00372844,
            text: 0x00F6EEFF,
            muted: 0x00B8A5D0,
        },
        "cyberpunk" => TrayThemeColors {
            bg: 0x001A0C12,
            border,
            hover: 0x00351626,
            text: 0x00F9FAFF,
            muted: 0x009EC5D6,
        },
        "warhammer" => TrayThemeColors {
            bg: 0x00141419,
            border,
            hover: 0x002B2834,
            text: 0x00EAE2D4,
            muted: 0x00A29886,
        },
        "elemental" => TrayThemeColors {
            bg: 0x001E170F,
            border,
            hover: 0x00382C1D,
            text: 0x00F2FAFF,
            muted: 0x009BB8C9,
        },
        "storm" => TrayThemeColors {
            bg: 0x00281511,
            border,
            hover: 0x00442620,
            text: 0x00F4F6FF,
            muted: 0x00A8B3D1,
        },
        _ => TrayThemeColors {
            // midnight default: bg #141026 -> BGR 0x261014, hover #2E2652 -> BGR 0x52262E
            bg: 0x00261014,
            border,
            hover: 0x0052262E,
            text: 0x00FFFFFF,
            muted: 0x00C4B5A8,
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

        // Ensure older accounts.json records without recovery_email or comment deserialize cleanly
        let legacy_json = serde_json::to_string(&accs[0])
            .unwrap()
            .replace(r#""recovery_email":"backup-a@example.com","#, "")
            .replace(r#""comment":null,"#, "");
        let parsed_legacy: AccountRecord =
            serde_json::from_str(&legacy_json).expect("legacy account without recovery_email or comment");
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
    fn settings_default_font_is_century_gothic_and_legacy_deserializes() {
        let def = AppSettings::default();
        assert_eq!(def.font, "Century Gothic");
        assert!(def.font_default_v2_migrated);
        let legacy: AppSettings = serde_json::from_str(r#"{"font":"Inter"}"#).expect("legacy settings");
        assert_eq!(legacy.font, "Inter");
        assert!(!legacy.font_default_v2_migrated);
    }

    #[test]
    fn settings_default_language_is_auto_os() {
        let def = AppSettings::default();
        assert_eq!(def.language, "auto");
        let parsed: AppSettings = serde_json::from_str(r#"{"theme":"midnight"}"#).expect("parse minimal settings");
        assert_eq!(parsed.language, "auto");
    }
}
