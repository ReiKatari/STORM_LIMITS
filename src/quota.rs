use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use chrono::{DateTime, Duration, Utc};
use serde_json::{json, Value};

use crate::models::{
    AccountQuotaSnapshot, AccountRecord, AppSettings, ModelQuota, NearestResetSummary, QuotaWindow,
    WindowKind,
};
use crate::oauth;

const BASE_DAILY: &str = "https://daily-cloudcode-pa.googleapis.com";
const BASE_PROD: &str = "https://cloudcode-pa.googleapis.com";
const ANTIGRAVITY_UA_PRIMARY: &str = "antigravity/hub/2.30.0";
const ANTIGRAVITY_UA_ALT: &str = "antigravity/2.30.0 windows/amd64";

#[derive(Clone)]
struct CachedAccessToken {
    token: String,
    expires_at: Instant,
}

static TOKEN_CACHE: OnceLock<Mutex<HashMap<String, CachedAccessToken>>> = OnceLock::new();

fn token_cache() -> &'static Mutex<HashMap<String, CachedAccessToken>> {
    TOKEN_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn cache_access_token(account_id: &str, access_token: &str, expires_in_secs: u64) {
    let ttl = expires_in_secs.saturating_sub(60).max(60);
    let expires_at = Instant::now() + std::time::Duration::from_secs(ttl);
    if let Ok(mut map) = token_cache().lock() {
        map.insert(
            account_id.to_string(),
            CachedAccessToken {
                token: access_token.to_string(),
                expires_at,
            },
        );
    }
}

pub fn invalidate_access_token(account_id: &str) {
    if let Ok(mut map) = token_cache().lock() {
        if let Some(mut old) = map.remove(account_id) {
            crate::totp::zeroize_string(&mut old.token);
        }
    }
}

fn get_cached_access_token(account_id: &str) -> Option<String> {
    let map = token_cache().lock().ok()?;
    let entry = map.get(account_id)?;
    if Instant::now() < entry.expires_at {
        Some(entry.token.clone())
    } else {
        None
    }
}

/// O(1) modular catch-up for expired periodic reset timestamps (prevents CPU hang DoS on ancient dates, P0-403).
pub fn advance_reset_cycle_o1(reset: DateTime<Utc>, now: DateTime<Utc>, period: Duration) -> DateTime<Utc> {
    if reset > now {
        return reset;
    }
    let period_secs = period.num_seconds().max(1);
    let elapsed_secs = (now - reset).num_seconds().max(0);
    let cycles = (elapsed_secs / period_secs) + 1;
    let add_secs = cycles.saturating_mul(period_secs);
    reset
        .checked_add_signed(Duration::seconds(add_secs))
        .unwrap_or_else(|| now + period)
}

async fn post_json_with_backoff(
    http: &reqwest::Client,
    url: &str,
    access_token: &str,
    ua: &str,
    body: &Value,
) -> Result<reqwest::Response, String> {
    let backoffs_ms = [0u64, 300, 900];
    let mut last_err = String::new();
    for (attempt, &delay_ms) in backoffs_ms.iter().enumerate() {
        if delay_ms > 0 {
            let jitter = (attempt as u64 * 73) % 120;
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms + jitter)).await;
        }
        match http
            .post(url)
            .bearer_auth(access_token)
            .header("User-Agent", ua)
            .json(body)
            .send()
            .await
        {
            Ok(resp) => {
                let code = resp.status().as_u16();
                if (code == 429 || (500..=599).contains(&code)) && attempt + 1 < backoffs_ms.len() {
                    if let Some(ra) = resp
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|s| s.trim().parse::<u64>().ok())
                    {
                        tokio::time::sleep(std::time::Duration::from_secs(ra.min(5))).await;
                    }
                    last_err = format!("HTTP {code}");
                    continue;
                }
                return Ok(resp);
            }
            Err(e) => {
                last_err = format!("network error: {e}");
                if attempt + 1 >= backoffs_ms.len() {
                    break;
                }
            }
        }
    }
    Err(last_err)
}

#[derive(Debug, Default)]
pub struct ParsedSummary {
    pub gemini_five_hour: Option<QuotaWindow>,
    pub gemini_weekly: Option<QuotaWindow>,
    pub claude_five_hour: Option<QuotaWindow>,
    pub claude_weekly: Option<QuotaWindow>,
}

pub async fn refresh_account_with_token(
    http: &reqwest::Client,
    account: &mut AccountRecord,
    access_token: &str,
) -> Result<(), String> {
    let now = Utc::now();
    let mut best_snap: Option<AccountQuotaSnapshot> = None;
    let mut best_score: i32 = -1;
    let mut last_err: Option<String> = None;

    for base in [BASE_DAILY, BASE_PROD] {
        match fetch_from_base(http, base, account, access_token, now).await {
            Ok(snap) => {
                let score = snapshot_richness_score(&snap);
                if score > best_score {
                    best_score = score;
                    best_snap = Some(snap);
                }
                // Early exit when BASE_DAILY already delivers complete 5h + weekly quota data (P0-203)
                if best_score >= 80 {
                    break;
                }
            }
            Err(e) => {
                last_err = Some(e);
            }
        }
    }

    if let Some(snap) = best_snap {
        if !snap.tier.is_empty() {
            account.tier = snap.tier.clone();
        }
        account.last_snapshot = Some(snap);
        account.last_error = None;
        apply_overrides(account, now);
        return Ok(());
    }

    apply_overrides(account, now);
    let err_msg = last_err.unwrap_or_else(|| "Failed to fetch Antigravity quota".to_string());
    account.last_error = Some(err_msg.clone());
    Err(err_msg)
}

fn snapshot_richness_score(snap: &AccountQuotaSnapshot) -> i32 {
    let mut score = 0;
    if snap
        .five_hour
        .as_ref()
        .and_then(|w| w.reset_time)
        .is_some()
    {
        score += 40;
    }
    if snap.weekly.as_ref().and_then(|w| w.reset_time).is_some() {
        score += 40;
    }
    if snap
        .claude_five_hour
        .as_ref()
        .and_then(|w| w.reset_time)
        .is_some()
    {
        score += 15;
    }
    if snap
        .claude_weekly
        .as_ref()
        .and_then(|w| w.reset_time)
        .is_some()
    {
        score += 15;
    }
    for m in &snap.models {
        let low = m.model_id.to_lowercase();
        if low.contains("neon")
            || low.contains("carbon")
            || low.contains("claude")
            || low.contains("orchestrator")
        {
            score += 5;
        } else {
            score += 1;
        }
    }
    score
}

pub async fn refresh_account(
    http: &reqwest::Client,
    account: &mut AccountRecord,
    settings: &AppSettings,
) -> Result<(), String> {
    let now = Utc::now();
    if account.is_manual {
        refresh_manual_account(account, now);
        return Ok(());
    }

    let enc = match account
        .encrypted_refresh_token
        .as_deref()
        .filter(|t| !t.is_empty())
    {
        Some(t) => t.to_string(),
        None => {
            apply_overrides(account, now);
            let msg = "No refresh token stored; please sign in again".to_string();
            account.last_error = Some(msg.clone());
            return Err(msg);
        }
    };

    let cached_hit = get_cached_access_token(&account.id);
    let access_token = if let Some(tok) = cached_hit.clone() {
        tok
    } else {
        match oauth::refresh_access_token(http, &enc, settings).await {
            Ok(refreshed) => {
                cache_access_token(&account.id, &refreshed.access_token, refreshed.expires_in_secs);
                refreshed.access_token
            }
            Err(e) => {
                apply_overrides(account, now);
                account.last_error = Some(e.clone());
                return Err(e);
            }
        }
    };

    let res = refresh_account_with_token(http, account, &access_token).await;
    if res.is_err() && cached_hit.is_some() {
        // Cached token may have been revoked early: invalidate once and retry fresh OAuth token
        invalidate_access_token(&account.id);
        if let Ok(refreshed) = oauth::refresh_access_token(http, &enc, settings).await {
            cache_access_token(&account.id, &refreshed.access_token, refreshed.expires_in_secs);
            return refresh_account_with_token(http, account, &refreshed.access_token).await;
        }
    }
    res
}

pub fn refresh_manual_account(account: &mut AccountRecord, now: DateTime<Utc>) {
    if let Some(r5) = account.manual_5h_reset {
        if r5 <= now {
            account.manual_5h_reset = Some(advance_reset_cycle_o1(r5, now, Duration::hours(5)));
            account.manual_5h_remaining = Some(1.0);
        }
    }
    if let Some(rw) = account.manual_weekly_reset {
        if rw <= now {
            account.manual_weekly_reset = Some(advance_reset_cycle_o1(rw, now, Duration::days(7)));
            account.manual_weekly_remaining = Some(1.0);
        }
    }

    let five_rem = account.manual_5h_remaining.unwrap_or(1.0).clamp(0.0, 1.0);
    let week_rem = account.manual_weekly_remaining.unwrap_or(1.0).clamp(0.0, 1.0);

    let five_hour = account.manual_5h_reset.map(|rt| QuotaWindow {
        id: "manual-5h".to_string(),
        label: "5-hour window".to_string(),
        window_kind: WindowKind::FiveHour,
        remaining_fraction: five_rem,
        used_percent: ((1.0 - five_rem) * 100.0).clamp(0.0, 100.0),
        reset_time: Some(rt),
        is_exhausted: five_rem <= 0.001,
        not_started: false,
        is_override: true,
        raw_remaining_fraction: None,
        capped_by_weekly: false,
        blocked_by_weekly: false,
    });

    let weekly = account.manual_weekly_reset.map(|rt| QuotaWindow {
        id: "manual-weekly".to_string(),
        label: "Weekly window".to_string(),
        window_kind: WindowKind::Weekly,
        remaining_fraction: week_rem,
        used_percent: ((1.0 - week_rem) * 100.0).clamp(0.0, 100.0),
        reset_time: Some(rt),
        is_exhausted: week_rem <= 0.001,
        not_started: false,
        is_override: true,
        raw_remaining_fraction: None,
        capped_by_weekly: false,
        blocked_by_weekly: false,
    });

    account.last_snapshot = Some(AccountQuotaSnapshot {
        fetched_at: now,
        tier: {
            let eff = account.effective_tier();
            if eff.is_empty() {
                "Manual".to_string()
            } else {
                eff
            }
        },
        five_hour,
        weekly,
        claude_five_hour: None,
        claude_weekly: None,
        models: Vec::new(),
        source: "manual".to_string(),
    });
    account.last_error = None;
    if let Some(ref mut s) = account.last_snapshot {
        reconcile_snapshot(s);
    }
    apply_overrides(account, now);
}

pub fn apply_overrides(account: &mut AccountRecord, now: DateTime<Utc>) {
    if let Some(r5) = account.override_5h_reset {
        if r5 <= now {
            account.override_5h_reset = Some(advance_reset_cycle_o1(r5, now, Duration::hours(5)));
            account.override_5h_remaining = Some(1.0);
        }
    }
    if let Some(rw) = account.override_weekly_reset {
        if rw <= now {
            account.override_weekly_reset =
                Some(advance_reset_cycle_o1(rw, now, Duration::days(7)));
            account.override_weekly_remaining = Some(1.0);
        }
    }

    if account.override_5h_reset.is_none() && account.override_weekly_reset.is_none() {
        return;
    }

    let fallback_tier = {
        let eff = account.effective_tier();
        if eff.is_empty() {
            "Antigravity".to_string()
        } else {
            eff
        }
    };
    let snap = account
        .last_snapshot
        .get_or_insert_with(|| AccountQuotaSnapshot {
            fetched_at: now,
            tier: fallback_tier,
            five_hour: None,
            weekly: None,
            claude_five_hour: None,
            claude_weekly: None,
            models: Vec::new(),
            source: "override".to_string(),
        });

    if let Some(rt) = account.override_5h_reset {
        let rem = account.override_5h_remaining.unwrap_or(1.0).clamp(0.0, 1.0);
        snap.five_hour = Some(QuotaWindow {
            id: "override-5h".to_string(),
            label: "5-hour window".to_string(),
            window_kind: WindowKind::FiveHour,
            remaining_fraction: rem,
            used_percent: ((1.0 - rem) * 100.0).clamp(0.0, 100.0),
            reset_time: Some(rt),
            is_exhausted: rem <= 0.001,
            not_started: false,
            is_override: true,
            raw_remaining_fraction: None,
            capped_by_weekly: false,
            blocked_by_weekly: false,
        });
    }

    if let Some(rt) = account.override_weekly_reset {
        let rem = account
            .override_weekly_remaining
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        snap.weekly = Some(QuotaWindow {
            id: "override-weekly".to_string(),
            label: "Weekly window".to_string(),
            window_kind: WindowKind::Weekly,
            remaining_fraction: rem,
            used_percent: ((1.0 - rem) * 100.0).clamp(0.0, 100.0),
            reset_time: Some(rt),
            is_exhausted: rem <= 0.001,
            not_started: false,
            is_override: true,
            raw_remaining_fraction: None,
            capped_by_weekly: false,
            blocked_by_weekly: false,
        });
    }

    reconcile_snapshot(snap);
}

/// Size of one 5-hour window relative to the weekly budget:
/// 1% of the weekly quota equals 10% of a 5-hour window.
pub const WEEKLY_TO_FIVE_HOUR_RATIO: f64 = 10.0;

pub const MAX_API_JSON_BYTES: usize = 4 * 1024 * 1024;

/// Streams an HTTP response body with a strict upper bound so oversized/malicious payloads cannot OOM.
pub async fn read_response_bytes_bounded(
    mut resp: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    if let Some(cl) = resp.content_length() {
        if cl as usize > max_bytes {
            return Err(format!("Response exceeds limit ({cl} > {max_bytes} bytes)"));
        }
    }
    let mut out = Vec::with_capacity(max_bytes.min(64 * 1024));
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("HTTP body read error: {e}"))?
    {
        if out.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!("Response body exceeded {max_bytes} byte limit"));
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

pub async fn read_response_json_bounded(
    resp: reqwest::Response,
    max_bytes: usize,
) -> Result<Value, String> {
    let bytes = read_response_bytes_bounded(resp, max_bytes).await?;
    serde_json::from_slice::<Value>(&bytes).map_err(|e| format!("Invalid JSON response: {e}"))
}

pub async fn read_response_text_bounded(
    resp: reqwest::Response,
    max_bytes: usize,
) -> Result<String, String> {
    let bytes = read_response_bytes_bounded(resp, max_bytes).await?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn reconcile_five_hour_with_weekly(
    five_hour: &mut Option<QuotaWindow>,
    weekly: &Option<QuotaWindow>,
) {
    // Always start from the raw API value so repeated reconciliation is idempotent
    if let Some(f) = five_hour.as_mut() {
        let raw = f
            .raw_remaining_fraction
            .unwrap_or(f.remaining_fraction)
            .clamp(0.0, 1.0);
        f.raw_remaining_fraction = Some(raw);
        f.remaining_fraction = raw;
        f.used_percent = ((1.0 - raw) * 100.0).clamp(0.0, 100.0);
        f.is_exhausted = raw <= 0.001;
        f.capped_by_weekly = false;
        f.blocked_by_weekly = false;
    }

    let Some(w) = weekly.as_ref() else {
        return;
    };

    if w.is_exhausted || w.remaining_fraction <= 0.001 {
        // Weekly exhausted: 5-hour window is exhausted too and has no live countdown
        match five_hour {
            Some(f) => {
                f.remaining_fraction = 0.0;
                f.used_percent = 100.0;
                f.is_exhausted = true;
                f.blocked_by_weekly = true;
            }
            None => {
                *five_hour = Some(QuotaWindow {
                    id: "blocked-5h".to_string(),
                    label: "5-hour window".to_string(),
                    window_kind: WindowKind::FiveHour,
                    remaining_fraction: 0.0,
                    used_percent: 100.0,
                    reset_time: None,
                    is_exhausted: true,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: Some(0.0),
                    capped_by_weekly: false,
                    blocked_by_weekly: true,
                });
            }
        }
        return;
    }

    if let Some(f) = five_hour.as_mut() {
        let cap = (w.remaining_fraction * WEEKLY_TO_FIVE_HOUR_RATIO).clamp(0.0, 1.0);
        if cap < f.remaining_fraction {
            f.remaining_fraction = cap;
            f.used_percent = ((1.0 - cap) * 100.0).clamp(0.0, 100.0);
            f.is_exhausted = cap <= 0.001;
            f.capped_by_weekly = true;
        }
    }
}

pub fn reconcile_snapshot(snap: &mut AccountQuotaSnapshot) {
    reconcile_five_hour_with_weekly(&mut snap.five_hour, &snap.weekly);
    reconcile_five_hour_with_weekly(&mut snap.claude_five_hour, &snap.claude_weekly);
}

async fn fetch_from_base(
    http: &reqwest::Client,
    base: &str,
    account: &mut AccountRecord,
    access_token: &str,
    now: DateTime<Utc>,
) -> Result<AccountQuotaSnapshot, String> {
    let mut tier = account.tier.clone();
    let mut project_id = account.project_id.clone();

    // 1. Skip loadCodeAssist when project_id and real tier are already cached (P0-203)
    let need_load_assist = project_id
        .as_deref()
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
        || tier.trim().is_empty()
        || tier.eq_ignore_ascii_case("Antigravity");

    if need_load_assist {
        let load_url = format!("{base}/v1internal:loadCodeAssist");
        let payloads = [
            json!({
                "metadata": {
                    "ideType": "ANTIGRAVITY",
                    "platform": "WINDOWS_AMD64",
                    "pluginType": "GEMINI"
                }
            }),
            json!({
                "metadata": {
                    "ideType": "ANTIGRAVITY"
                }
            }),
        ];
        for body in payloads {
            if let Ok(res) =
                post_json_with_backoff(http, &load_url, access_token, ANTIGRAVITY_UA_PRIMARY, &body)
                    .await
            {
                if res.status().is_success() {
                    if let Ok(v) = read_response_json_bounded(res, MAX_API_JSON_BYTES).await {
                        if let Some(pid) = extract_project_id(&v) {
                            project_id = Some(pid.clone());
                            account.project_id = Some(pid);
                        }
                        if let Some(t) = extract_tier(&v) {
                            tier = t;
                        }
                        break;
                    }
                }
            }
        }
    }

    let proj_body = match &project_id {
        Some(pid) if !pid.is_empty() => json!({ "project": pid }),
        _ => json!({}),
    };

    // 2 & 3. Fetch retrieveUserQuotaSummary and fetchAvailableModels concurrently via tokio::join! (P0-203)
    let summary_url = format!("{base}/v1internal:retrieveUserQuotaSummary");
    let models_url = format!("{base}/v1internal:fetchAvailableModels");

    let summary_fut = async {
        let mut summary = ParsedSummary::default();
        for ua in [ANTIGRAVITY_UA_PRIMARY, ANTIGRAVITY_UA_ALT] {
            if let Ok(res) =
                post_json_with_backoff(http, &summary_url, access_token, ua, &proj_body).await
            {
                if res.status().is_success() {
                    if let Ok(v) = read_response_json_bounded(res, MAX_API_JSON_BYTES).await {
                        let parsed = parse_quota_summary(&v, now);
                        let has_gemini_timer = parsed
                            .gemini_five_hour
                            .as_ref()
                            .and_then(|w| w.reset_time)
                            .is_some()
                            || parsed
                                .gemini_weekly
                                .as_ref()
                                .and_then(|w| w.reset_time)
                                .is_some();
                        if summary.gemini_five_hour.is_none()
                            || summary.gemini_weekly.is_none()
                            || has_gemini_timer
                        {
                            summary = parsed;
                        }
                        if has_gemini_timer {
                            break;
                        }
                    }
                }
            }
        }
        summary
    };

    let models_fut = async {
        let mut models: Vec<ModelQuota> = Vec::new();
        let mut models_ok = false;
        let mut models_err: Option<String> = None;

        for ua in [ANTIGRAVITY_UA_PRIMARY, ANTIGRAVITY_UA_ALT] {
            match post_json_with_backoff(http, &models_url, access_token, ua, &proj_body).await {
                Ok(res) => {
                    let status = res.status();
                    if status.is_success() {
                        if let Ok(v) = read_response_json_bounded(res, MAX_API_JSON_BYTES).await {
                            let parsed_models = parse_available_models(&v, now);
                            models_ok = true;
                            if parsed_models.len() >= models.len() {
                                models = parsed_models;
                            }
                            if models.iter().any(|m| {
                                let low = m.model_id.to_lowercase();
                                low.contains("neon")
                                    || low.contains("carbon")
                                    || low.contains("claude")
                            }) {
                                break;
                            }
                        }
                    } else {
                        models_err = Some(format!("fetchAvailableModels HTTP {}", status.as_u16()));
                    }
                }
                Err(e) => {
                    models_err = Some(format!("fetchAvailableModels {e}"));
                }
            }
        }
        (models, models_ok, models_err)
    };

    let (summary, (models, models_ok, models_err)) = tokio::join!(summary_fut, models_fut);

    if summary.gemini_five_hour.is_none()
        && summary.gemini_weekly.is_none()
        && summary.claude_five_hour.is_none()
        && !models_ok
    {
        return Err(
            models_err.unwrap_or_else(|| format!("Both quota endpoints failed on {base}"))
        );
    }

    let mut five_hour = summary.gemini_five_hour;
    let mut weekly = summary.gemini_weekly;

    if five_hour
        .as_ref()
        .and_then(|w| w.reset_time)
        .is_none()
    {
        if let Some(synth) = synthesize_window_from_models(&models, WindowKind::FiveHour) {
            five_hour = Some(synth);
        }
    }

    if weekly
        .as_ref()
        .and_then(|w| w.reset_time)
        .is_none()
    {
        if let Some(synth) = synthesize_window_from_models(&models, WindowKind::Weekly) {
            weekly = Some(synth);
        }
    }

    let mut snap = AccountQuotaSnapshot {
        fetched_at: now,
        tier: if tier.is_empty() {
            "Antigravity".to_string()
        } else {
            tier
        },
        five_hour,
        weekly,
        claude_five_hour: summary.claude_five_hour,
        claude_weekly: summary.claude_weekly,
        models,
        source: base.to_string(),
    };
    reconcile_snapshot(&mut snap);
    Ok(snap)
}

fn extract_project_id(v: &Value) -> Option<String> {
    if let Some(s) = v.get("cloudaicompanionProject").and_then(|x| x.as_str()) {
        if !s.trim().is_empty() {
            return Some(s.to_string());
        }
    }
    if let Some(s) = v
        .get("cloudaicompanionProject")
        .and_then(|x| x.get("id"))
        .and_then(|x| x.as_str())
    {
        if !s.trim().is_empty() {
            return Some(s.to_string());
        }
    }
    None
}

fn extract_tier(v: &Value) -> Option<String> {
    for path in [
        ("paidTier", "name"),
        ("paidTier", "id"),
        ("currentTier", "name"),
        ("currentTier", "id"),
    ] {
        if let Some(s) = v
            .get(path.0)
            .and_then(|o| o.get(path.1))
            .and_then(|x| x.as_str())
        {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

pub fn classify_window(
    id: &str,
    label: &str,
    window_str: &str,
    reset_time: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> WindowKind {
    let combined = format!("{id} {label} {window_str}").to_lowercase();
    if combined.contains("week") || combined.contains("7d") || combined.contains("недел") {
        return WindowKind::Weekly;
    }
    if combined.contains("5h")
        || combined.contains("5-hour")
        || combined.contains("5 hour")
        || combined.contains("five_hour")
        || combined.contains("five-hour")
        || combined.contains("rolling")
        || combined.contains("5 час")
    {
        return WindowKind::FiveHour;
    }
    if let Some(rt) = reset_time {
        let delta_secs = (rt - now).num_seconds();
        if delta_secs > 0 && delta_secs <= 6 * 3600 {
            return WindowKind::FiveHour;
        }
        if delta_secs > 6 * 3600 {
            return WindowKind::Weekly;
        }
    }
    WindowKind::Other
}

fn parse_fraction_fields(obj: &Value, reset_time: Option<DateTime<Utc>>) -> (f64, f64, bool) {
    let is_exhausted_flag = obj
        .get("isExhausted")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let used_percent_raw = obj.get("usedPercent").and_then(|x| x.as_f64());

    let rem = if let Some(rf) = obj.get("remainingFraction").and_then(|x| x.as_f64()) {
        rf.clamp(0.0, 1.0)
    } else if let Some(up) = used_percent_raw {
        (1.0 - up / 100.0).clamp(0.0, 1.0)
    } else if is_exhausted_flag || reset_time.is_some() {
        0.0
    } else {
        1.0
    };

    let used = used_percent_raw
        .map(|u| u.clamp(0.0, 100.0))
        .unwrap_or_else(|| ((1.0 - rem) * 100.0).clamp(0.0, 100.0));
    let exhausted = is_exhausted_flag || rem <= 0.001 || used >= 99.9;
    (rem, used, exhausted)
}

fn is_untouched_bucket(
    remaining_fraction: f64,
    is_exhausted: bool,
    reset_time: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    kind: WindowKind,
) -> bool {
    if is_exhausted || remaining_fraction < 0.999 {
        return false;
    }
    let Some(rt) = reset_time else {
        return true;
    };
    let delta = (rt - now).num_seconds();
    match kind {
        WindowKind::FiveHour => delta >= 5 * 3600 - 120,
        WindowKind::Weekly => delta >= 7 * 86400 - 300,
        WindowKind::Other => false,
    }
}

pub fn parse_quota_summary(root: &Value, now: DateTime<Utc>) -> ParsedSummary {
    let mut summary = ParsedSummary::default();
    let Some(groups) = root.get("groups").and_then(|g| g.as_array()) else {
        return summary;
    };

    for group in groups {
        let gid = group.get("id").and_then(|x| x.as_str()).unwrap_or("");
        let gname = group
            .get("displayName")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let g_lower = format!("{gid} {gname}").to_lowercase();
        let is_claude_group = g_lower.contains("3p")
            || g_lower.contains("claude")
            || g_lower.contains("gpt")
            || g_lower.contains("anthropic");

        let Some(buckets) = group.get("buckets").and_then(|b| b.as_array()) else {
            continue;
        };
        for b in buckets {
            let bid = b.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let blabel = b
                .get("label")
                .or_else(|| b.get("name"))
                .and_then(|x| x.as_str())
                .unwrap_or(&bid)
                .to_string();
            let bwin = b.get("window").and_then(|x| x.as_str()).unwrap_or("");
            let reset_time = b
                .get("resetTime")
                .and_then(|x| x.as_str())
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));

            let kind = classify_window(&bid, &blabel, bwin, reset_time, now);
            let (rem, used, exhausted) = parse_fraction_fields(b, reset_time);
            let not_started = is_untouched_bucket(rem, exhausted, reset_time, now, kind);

            let win = QuotaWindow {
                id: if bid.is_empty() {
                    format!("{gid}-{kind:?}")
                } else {
                    bid
                },
                label: if blabel.is_empty() {
                    gname.to_string()
                } else {
                    blabel
                },
                window_kind: kind,
                remaining_fraction: rem,
                used_percent: used,
                reset_time,
                is_exhausted: exhausted,
                not_started,
                is_override: false,
                raw_remaining_fraction: None,
                capped_by_weekly: false,
                blocked_by_weekly: false,
            };

            if is_claude_group {
                match kind {
                    WindowKind::FiveHour => {
                        if summary.claude_five_hour.is_none() || win.reset_time.is_some() {
                            summary.claude_five_hour = Some(win);
                        }
                    }
                    WindowKind::Weekly => {
                        if summary.claude_weekly.is_none() || win.reset_time.is_some() {
                            summary.claude_weekly = Some(win);
                        }
                    }
                    WindowKind::Other => {}
                }
            } else {
                match kind {
                    WindowKind::FiveHour => {
                        if summary.gemini_five_hour.is_none() || win.reset_time.is_some() {
                            summary.gemini_five_hour = Some(win);
                        }
                    }
                    WindowKind::Weekly => {
                        if summary.gemini_weekly.is_none() || win.reset_time.is_some() {
                            summary.gemini_weekly = Some(win);
                        }
                    }
                    WindowKind::Other => {}
                }
            }
        }
    }

    summary
}

fn is_excluded_model(model_id_lower: &str, display_lower: &str) -> bool {
    if model_id_lower.starts_with("tab_") || display_lower.starts_with("tab_") {
        return true;
    }
    let excluded_tokens = [
        "tab_flash",
        "tab_jump",
        "flash_lite_preview",
        "autocomplete",
        "inline_completion",
        "gemini-2.5",
        "gemini 2.5",
        "gemini-3-flash",
        "gemini 3 flash",
        "gemini-3.1",
        "gemini 3.1",
        "gemini-3.5",
        "gemini 3.5",
        "gemini-3.8",
        "gemini 3.8",
        "flash-lite",
        "flash lite",
        "flash-image",
        "flash image",
        "-sonar",
    ];
    excluded_tokens
        .iter()
        .any(|t| model_id_lower.contains(t) || display_lower.contains(t))
}

fn normalize_model_display_name(raw_display: &str, raw_id: &str) -> String {
    let mut base = raw_display.trim().to_string();
    if base.is_empty() {
        base = raw_id.trim().to_string();
    }

    let paren_suffixes = [
        "(xhigh)",
        "(extra high)",
        "(high)",
        "(medium)",
        "(med)",
        "(low)",
        "(minimal)",
        "(thinking)",
        "(fast)",
        "(default)",
        "(preview)",
    ];
    loop {
        let lower = base.to_lowercase();
        let mut stripped = false;
        for suf in paren_suffixes {
            if lower.ends_with(suf) {
                let cut = base.len() - suf.len();
                base = base[..cut].trim_end().to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }

    // Clean raw hyphenated effort suffixes if displayName wasn't human-formatted
    let id_suffixes = ["-xhigh", "-high", "-medium", "-low", "-thinking"];
    loop {
        let lower = base.to_lowercase();
        let mut stripped = false;
        for suf in id_suffixes {
            if lower.ends_with(suf) {
                let cut = base.len() - suf.len();
                base = base[..cut].trim_end().to_string();
                stripped = true;
                break;
            }
        }
        if !stripped {
            break;
        }
    }

    base
}

fn model_sort_priority(m: &ModelQuota) -> (u8, String) {
    let low = format!("{} {}", m.model_id, m.display_name).to_lowercase();
    let rank = if low.contains("orchestrator") {
        0
    } else if low.contains("carbon") {
        1
    } else if low.contains("neon") {
        2
    } else if low.contains("hydrogen") {
        3
    } else if low.contains("nano banana") || low.contains("nano-banana") {
        4
    } else if low.contains("opus") {
        5
    } else if low.contains("sonnet") {
        6
    } else if low.contains("claude") {
        7
    } else if low.contains("gemini") {
        8
    } else {
        9
    };
    (rank, m.display_name.to_lowercase())
}

fn merge_model_entry(existing: &mut ModelQuota, incoming: ModelQuota) {
    let incoming_more_active = existing.not_started && !incoming.not_started;
    let same_activity_tighter = existing.not_started == incoming.not_started
        && (incoming.remaining_fraction < existing.remaining_fraction
            || (incoming.is_exhausted && !existing.is_exhausted));
    if incoming_more_active || same_activity_tighter {
        existing.remaining_fraction = incoming.remaining_fraction;
        existing.is_exhausted = incoming.is_exhausted;
        existing.not_started = incoming.not_started;
    }
    match (existing.reset_time, incoming.reset_time) {
        (None, Some(rt)) => existing.reset_time = Some(rt),
        (Some(a), Some(b)) if b < a => existing.reset_time = Some(b),
        _ => {}
    }
}

pub fn parse_available_models(root: &Value, now: DateTime<Utc>) -> Vec<ModelQuota> {
    let mut merged: Vec<ModelQuota> = Vec::new();
    let Some(models_obj) = root.get("models").and_then(|m| m.as_object()) else {
        return merged;
    };

    let mut index_by_key: HashMap<String, usize> = HashMap::new();

    for (key, val) in models_obj {
        let is_internal = val
            .get("isInternal")
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        let is_disabled = val
            .get("disabled")
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        let is_deprecated = val
            .get("deprecated")
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        let is_hidden = val.get("hidden").and_then(|x| x.as_bool()).unwrap_or(false);
        let status_deprecated = val
            .get("status")
            .and_then(|x| x.as_str())
            .map(|s| s.eq_ignore_ascii_case("DEPRECATED") || s.eq_ignore_ascii_case("RETIRED"))
            .unwrap_or(false);

        if is_internal || is_disabled || is_deprecated || is_hidden || status_deprecated {
            continue;
        }

        let model_id = val
            .get("modelId")
            .and_then(|x| x.as_str())
            .unwrap_or(key)
            .to_string();
        let raw_display = val
            .get("displayName")
            .and_then(|x| x.as_str())
            .unwrap_or(&model_id);

        let id_low = model_id.to_lowercase();
        let raw_low = raw_display.to_lowercase();

        if is_excluded_model(&id_low, &raw_low) {
            continue;
        }

        let display_name = normalize_model_display_name(raw_display, &model_id);
        let name_low = display_name.to_lowercase();
        let combined = format!("{id_low} {name_low}");
        let group = if combined.contains("orchestrator") {
            "Orchestrator".to_string()
        } else if combined.contains("claude")
            || combined.contains("opus")
            || combined.contains("sonnet")
            || combined.contains("haiku")
        {
            "Claude".to_string()
        } else if combined.contains("gemini")
            || combined.contains("neon")
            || combined.contains("carbon")
            || combined.contains("hydrogen")
            || combined.contains("argon")
            || combined.contains("nano banana")
        {
            "Gemini".to_string()
        } else {
            "Other".to_string()
        };

        let mut push_or_merge = |dedup_key: String, item: ModelQuota| {
            if let Some(&idx) = index_by_key.get(&dedup_key) {
                merge_model_entry(&mut merged[idx], item);
            } else {
                let idx = merged.len();
                index_by_key.insert(dedup_key, idx);
                merged.push(item);
            }
        };

        if let Some(q) = val.get("quotaInfo") {
            let reset_time = q
                .get("resetTime")
                .and_then(|x| x.as_str())
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let (rem, _, exhausted) = parse_fraction_fields(q, reset_time);
            let kind = classify_window(&model_id, &display_name, "", reset_time, now);
            let not_started = is_untouched_bucket(rem, exhausted, reset_time, now, kind);
            let dedup_key = format!("{}::{kind:?}", name_low.trim());
            push_or_merge(
                dedup_key,
                ModelQuota {
                    model_id: model_id.clone(),
                    display_name: display_name.clone(),
                    group: group.clone(),
                    remaining_fraction: rem,
                    reset_time,
                    is_exhausted: exhausted,
                    not_started,
                    window_kind: kind,
                },
            );
        }

        if let Some(wq) = val.get("weeklyQuotaInfo") {
            let reset_time = wq
                .get("resetTime")
                .and_then(|x| x.as_str())
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let (rem, _, exhausted) = parse_fraction_fields(wq, reset_time);
            let not_started =
                is_untouched_bucket(rem, exhausted, reset_time, now, WindowKind::Weekly);
            let dedup_key = format!("{}::weekly", name_low.trim());
            push_or_merge(
                dedup_key,
                ModelQuota {
                    model_id: format!("{model_id}::weekly"),
                    display_name: display_name.clone(),
                    group,
                    remaining_fraction: rem,
                    reset_time,
                    is_exhausted: exhausted,
                    not_started,
                    window_kind: WindowKind::Weekly,
                },
            );
        }
    }

    merged.sort_by_key(model_sort_priority);
    merged
}

fn synthesize_window_from_models(
    models: &[ModelQuota],
    target: WindowKind,
) -> Option<QuotaWindow> {
    let matching: Vec<&ModelQuota> = models
        .iter()
        .filter(|m| m.window_kind == target && m.group == "Gemini")
        .collect();
    let pool = if matching.is_empty() {
        models
            .iter()
            .filter(|m| m.window_kind == target)
            .collect::<Vec<_>>()
    } else {
        matching
    };
    if pool.is_empty() {
        return None;
    }

    let chosen = pool.iter().min_by(|a, b| {
        a.not_started
            .cmp(&b.not_started)
            .then_with(|| {
                a.remaining_fraction
                    .partial_cmp(&b.remaining_fraction)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.reset_time.cmp(&b.reset_time))
    })?;

    Some(QuotaWindow {
        id: format!("synth-{target:?}"),
        label: chosen.display_name.clone(),
        window_kind: target,
        remaining_fraction: chosen.remaining_fraction,
        used_percent: ((1.0 - chosen.remaining_fraction) * 100.0).clamp(0.0, 100.0),
        reset_time: chosen.reset_time,
        is_exhausted: chosen.is_exhausted,
        not_started: chosen.not_started,
        is_override: false,
        raw_remaining_fraction: None,
        capped_by_weekly: false,
        blocked_by_weekly: false,
    })
}

pub fn compute_top_resets(
    accounts: &[AccountRecord],
    now: DateTime<Utc>,
    limit: usize,
) -> Vec<NearestResetSummary> {
    if limit == 0 {
        return Vec::new();
    }
    let mut active_candidates: Vec<NearestResetSummary> = Vec::new();
    let mut fallback_candidates: Vec<NearestResetSummary> = Vec::new();

    for acc in accounts {
        let Some(snap) = &acc.last_snapshot else {
            continue;
        };
        let label = acc.effective_label();
        for win in [
            &snap.five_hour,
            &snap.weekly,
            &snap.claude_five_hour,
            &snap.claude_weekly,
        ]
        .into_iter()
        .flatten()
        {
            if win.blocked_by_weekly {
                continue;
            }
            let Some(rt) = win.reset_time else {
                continue;
            };
            let secs = (rt - now).num_seconds();
            if secs <= 0 {
                continue;
            }
            let raw_frac = win.raw_remaining_fraction.unwrap_or(win.remaining_fraction);
            let summary = NearestResetSummary {
                account_id: acc.id.clone(),
                account_label: label.clone(),
                email: acc.email.clone(),
                window_kind: win.window_kind,
                label: win.label.clone(),
                remaining_fraction: win.remaining_fraction,
                reset_time: rt,
                seconds_remaining: secs,
                is_exhausted: win.is_exhausted,
                not_started: win.not_started,
                is_override: win.is_override,
            };
            if win.is_override || !win.not_started || raw_frac < 0.999 || win.is_exhausted {
                active_candidates.push(summary);
            } else {
                fallback_candidates.push(summary);
            }
        }
    }

    active_candidates.sort_by_key(|c| c.reset_time);
    fallback_candidates.sort_by_key(|c| c.reset_time);

    let mut out: Vec<NearestResetSummary> = active_candidates.into_iter().take(limit).collect();
    if out.len() < limit {
        for fb in fallback_candidates {
            if out.len() >= limit {
                break;
            }
            out.push(fb);
        }
    }
    out
}

pub fn compute_nearest_reset(
    accounts: &[AccountRecord],
    now: DateTime<Utc>,
) -> Option<NearestResetSummary> {
    compute_top_resets(accounts, now, 1).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proto3_omitted_remaining_fraction_parses_as_zero() {
        let now = Utc::now();
        let reset = (now + Duration::minutes(95)).to_rfc3339();
        let payload = json!({
            "groups": [{
                "id": "gemini",
                "displayName": "Gemini Models",
                "buckets": [{
                    "id": "gemini-5h",
                    "label": "5-Hour Window",
                    "window": "5h",
                    "resetTime": reset,
                    "isExhausted": true
                }]
            }]
        });

        let summary = parse_quota_summary(&payload, now);
        let win = summary.gemini_five_hour.expect("should parse gemini 5h");
        assert_eq!(win.window_kind, WindowKind::FiveHour);
        assert_eq!(win.remaining_fraction, 0.0);
        assert!(win.is_exhausted);
        assert!(!win.not_started);
    }

    #[test]
    fn summary_keeps_gemini_and_claude_separate() {
        let now = Utc::now();
        let r5 = (now + Duration::minutes(120)).to_rfc3339();
        let rw = (now + Duration::days(4)).to_rfc3339();
        let payload = json!({
            "groups": [
                {
                    "id": "gemini",
                    "displayName": "Gemini Models",
                    "buckets": [
                        { "id": "g-5h", "window": "5h", "remainingFraction": 0.4, "resetTime": r5 },
                        { "id": "g-w", "window": "weekly", "remainingFraction": 0.7, "resetTime": rw }
                    ]
                },
                {
                    "id": "3p",
                    "displayName": "Claude and GPT models",
                    "buckets": [
                        { "id": "3p-5h", "window": "5h", "remainingFraction": 1.0 },
                        { "id": "3p-w", "window": "weekly", "remainingFraction": 1.0 }
                    ]
                }
            ]
        });

        let parsed = parse_quota_summary(&payload, now);
        assert!(parsed.gemini_five_hour.as_ref().unwrap().reset_time.is_some());
        assert!(parsed.gemini_weekly.as_ref().unwrap().reset_time.is_some());
        assert!(parsed.claude_five_hour.is_some());
        assert!(parsed.claude_weekly.is_some());
    }

    #[test]
    fn available_models_merges_variants_and_filters_tab_and_legacy() {
        let now = Utc::now();
        let rt = (now + Duration::hours(2)).to_rfc3339();
        let payload = json!({
            "models": {
                "tab_flash_lite_preview": {
                    "displayName": "tab_flash_lite_preview",
                    "quotaInfo": { "remainingFraction": 1.0, "resetTime": rt }
                },
                "tab_jump_flash_lite_preview": {
                    "displayName": "tab_jump_flash_lite_preview",
                    "quotaInfo": { "remainingFraction": 1.0, "resetTime": rt }
                },
                "gemini-3-flash": {
                    "displayName": "Gemini 3 Flash",
                    "quotaInfo": { "remainingFraction": 1.0, "resetTime": rt }
                },
                "gemini-4-neon-high": {
                    "displayName": "Gemini 4 Neon (High)",
                    "quotaInfo": { "remainingFraction": 0.75, "resetTime": rt }
                },
                "gemini-4-neon-low": {
                    "displayName": "Gemini 4 Neon (Low)",
                    "quotaInfo": { "remainingFraction": 0.65, "resetTime": rt }
                },
                "gemini-4-carbon-high": {
                    "displayName": "Gemini 4 Carbon (High)",
                    "quotaInfo": { "remainingFraction": 0.50, "resetTime": rt }
                },
                "gemini-4-carbon-medium": {
                    "displayName": "Gemini 4 Carbon (Medium)",
                    "quotaInfo": { "remainingFraction": 0.50, "resetTime": rt }
                },
                "gemini-4-hydrogen-xhigh": {
                    "displayName": "Gemini 4 Hydrogen (XHigh)",
                    "quotaInfo": { "remainingFraction": 0.55, "resetTime": rt }
                },
                "nano-banana-3": {
                    "displayName": "Nano Banana 3",
                    "quotaInfo": { "remainingFraction": 0.50, "resetTime": rt }
                },
                "claude-opus-5-5-high": {
                    "displayName": "Claude Opus 5.5 (High)",
                    "quotaInfo": { "remainingFraction": 0.90, "resetTime": rt }
                },
                "claude-sonnet-5-5-low": {
                    "displayName": "Claude Sonnet 5.5 (Low)",
                    "quotaInfo": { "remainingFraction": 0.85, "resetTime": rt }
                },
                "gemini-5-alpha": {
                    "displayName": "Gemini 5 Alpha",
                    "quotaInfo": { "remainingFraction": 0.99, "resetTime": rt }
                }
            }
        });

        let models = parse_available_models(&payload, now);
        let names: Vec<&str> = models.iter().map(|m| m.display_name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "Gemini 4 Carbon",
                "Gemini 4 Neon",
                "Gemini 4 Hydrogen",
                "Nano Banana 3",
                "Claude Opus 5.5",
                "Claude Sonnet 5.5",
                "Gemini 5 Alpha"
            ]
        );
        let neon = models.iter().find(|m| m.display_name == "Gemini 4 Neon").unwrap();
        assert!((neon.remaining_fraction - 0.65).abs() < 1e-6);
    }

    #[test]
    fn compute_top_resets_returns_three_soonest() {
        let now = Utc::now();
        let make_acc = |id: &str, mins_5h: i64, days_w: i64| AccountRecord {
            id: id.into(),
            email: format!("{id}@gmail.com"),
            display_name: id.into(),
            alias: None,
            avatar_url: None,
            tier: "Pro".into(),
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
            expires_at: None,
            comment: None,
            last_snapshot: Some(AccountQuotaSnapshot {
                fetched_at: now,
                tier: "Pro".into(),
                five_hour: Some(QuotaWindow {
                    id: "5h".into(),
                    label: "5h".into(),
                    window_kind: WindowKind::FiveHour,
                    remaining_fraction: 0.5,
                    used_percent: 50.0,
                    reset_time: Some(now + Duration::minutes(mins_5h)),
                    is_exhausted: false,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                weekly: Some(QuotaWindow {
                    id: "w".into(),
                    label: "w".into(),
                    window_kind: WindowKind::Weekly,
                    remaining_fraction: 0.4,
                    used_percent: 60.0,
                    reset_time: Some(now + Duration::days(days_w)),
                    is_exhausted: false,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                claude_five_hour: None,
                claude_weekly: None,
                models: vec![],
                source: "test".into(),
            }),
            last_error: None,
        };

        let accs = vec![
            make_acc("a1", 200, 3),
            make_acc("a2", 45, 5),
            make_acc("a3", 110, 4),
        ];
        let top3 = compute_top_resets(&accs, now, 3);
        let ids: Vec<&str> = top3.iter().map(|x| x.account_id.as_str()).collect();
        assert_eq!(ids, vec!["a2", "a3", "a1"]);
    }

    #[test]
    fn apply_overrides_sets_and_rolls_timers_on_oauth_account() {
        let now = Utc::now();
        let mut acc = AccountRecord {
            id: "u1".into(),
            email: "user@gmail.com".into(),
            display_name: "User".into(),
            alias: None,
            avatar_url: None,
            tier: "Google AI Pro".into(),
            custom_tier: None,
            project_id: None,
            encrypted_refresh_token: Some("enc".into()),
            is_manual: false,
            manual_5h_reset: None,
            manual_weekly_reset: None,
            manual_5h_remaining: None,
            manual_weekly_remaining: None,
            override_5h_reset: Some(now - Duration::minutes(10)),
            override_5h_remaining: Some(0.2),
            override_weekly_reset: Some(now + Duration::days(3)),
            override_weekly_remaining: Some(0.6),
            vault_login: None,
            recovery_email: None,
            encrypted_password: None,
            password_remind_at: None,
            encrypted_totp_secret: None,
            expires_at: None,
            comment: None,
            last_snapshot: None,
            last_error: None,
        };

        apply_overrides(&mut acc, now);
        let snap = acc.last_snapshot.expect("override should create snapshot");
        let w5 = snap.five_hour.expect("5h override present");
        let ww = snap.weekly.expect("weekly override present");
        assert!(w5.is_override);
        assert!(w5.reset_time.unwrap() > now);
        // 5-hour rolled to 1.0; weekly 60% * 10 exceeds 100%, so no cap applies
        assert_eq!(w5.remaining_fraction, 1.0);
        assert!(!w5.capped_by_weekly);
        assert_eq!(ww.remaining_fraction, 0.6);
    }

    #[test]
    fn classify_weekly_vs_five_hour_by_delta() {
        let now = Utc::now();
        let t_4h = Some(now + Duration::hours(4));
        let t_5d = Some(now + Duration::days(5));

        assert_eq!(
            classify_window("bucket-a", "Model Pool", "", t_4h, now),
            WindowKind::FiveHour
        );
        assert_eq!(
            classify_window("bucket-b", "Model Pool", "", t_5d, now),
            WindowKind::Weekly
        );
    }

    #[test]
    fn nearest_reset_prefers_active_over_untouched_across_accounts() {
        let now = Utc::now();
        let untouched_acc = AccountRecord {
            id: "1".into(),
            email: "full@gmail.com".into(),
            display_name: "Full".into(),
            alias: None,
            avatar_url: None,
            tier: "Pro".into(),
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
            expires_at: None,
            comment: None,
            last_snapshot: Some(AccountQuotaSnapshot {
                fetched_at: now,
                tier: "Pro".into(),
                five_hour: Some(QuotaWindow {
                    id: "5h".into(),
                    label: "5h".into(),
                    window_kind: WindowKind::FiveHour,
                    remaining_fraction: 1.0,
                    used_percent: 0.0,
                    reset_time: Some(now + Duration::minutes(299)),
                    is_exhausted: false,
                    not_started: true,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                weekly: None,
                claude_five_hour: None,
                claude_weekly: None,
                models: vec![],
                source: "test".into(),
            }),
            last_error: None,
        };

        let active_acc = AccountRecord {
            id: "2".into(),
            email: "work@gmail.com".into(),
            display_name: "Work".into(),
            alias: None,
            avatar_url: None,
            tier: "Pro".into(),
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
            expires_at: None,
            comment: None,
            last_snapshot: Some(AccountQuotaSnapshot {
                fetched_at: now,
                tier: "Pro".into(),
                five_hour: Some(QuotaWindow {
                    id: "5h".into(),
                    label: "5h".into(),
                    window_kind: WindowKind::FiveHour,
                    remaining_fraction: 0.35,
                    used_percent: 65.0,
                    reset_time: Some(now + Duration::minutes(120)),
                    is_exhausted: false,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                weekly: Some(QuotaWindow {
                    id: "w".into(),
                    label: "Weekly".into(),
                    window_kind: WindowKind::Weekly,
                    remaining_fraction: 0.60,
                    used_percent: 40.0,
                    reset_time: Some(now + Duration::days(3)),
                    is_exhausted: false,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                claude_five_hour: None,
                claude_weekly: None,
                models: vec![],
                source: "test".into(),
            }),
            last_error: None,
        };

        let nearest = compute_nearest_reset(&[untouched_acc, active_acc], now)
            .expect("should find nearest reset");
        assert_eq!(nearest.account_id, "2");
        assert_eq!(nearest.window_kind, WindowKind::FiveHour);
    }

    #[test]
    fn reconcile_five_hour_uses_one_to_ten_ratio_and_blocks_on_zero() {
        let now = Utc::now();
        let make_win = |kind, rem: f64, ex, ns| QuotaWindow {
            id: "w".into(),
            label: "w".into(),
            window_kind: kind,
            remaining_fraction: rem,
            used_percent: (1.0 - rem) * 100.0,
            reset_time: Some(now + Duration::hours(2)),
            is_exhausted: ex,
            not_started: ns,
            is_override: false,
            raw_remaining_fraction: None,
            capped_by_weekly: false,
            blocked_by_weekly: false,
        };

        // 1. Weekly 0% exhausted: 5h becomes 0%, exhausted, blocked (no countdown)
        let mut f1 = Some(make_win(WindowKind::FiveHour, 1.0, false, true));
        let w1 = Some(make_win(WindowKind::Weekly, 0.0, true, false));
        reconcile_five_hour_with_weekly(&mut f1, &w1);
        let r1 = f1.unwrap();
        assert_eq!(r1.remaining_fraction, 0.0);
        assert!(r1.is_exhausted && r1.blocked_by_weekly);

        // 2. Weekly 1% equals 10% of a 5h window
        let mut f2 = Some(make_win(WindowKind::FiveHour, 1.0, false, true));
        let w2 = Some(make_win(WindowKind::Weekly, 0.01, false, false));
        reconcile_five_hour_with_weekly(&mut f2, &w2);
        let r2 = f2.unwrap();
        assert!((r2.remaining_fraction - 0.10).abs() < 1e-9);
        assert!(r2.capped_by_weekly && !r2.blocked_by_weekly);
        assert!(r2.not_started, "capping must not fake an active countdown");

        // 3. Weekly 7% caps raw 100% at 70%
        let mut f3 = Some(make_win(WindowKind::FiveHour, 1.0, false, true));
        let w3 = Some(make_win(WindowKind::Weekly, 0.07, false, false));
        reconcile_five_hour_with_weekly(&mut f3, &w3);
        assert!((f3.as_ref().unwrap().remaining_fraction - 0.70).abs() < 1e-9);

        // 4. Weekly 2% (cap 20%) keeps a lower raw 5h value of 15%
        let mut f4 = Some(make_win(WindowKind::FiveHour, 0.15, false, false));
        let w4 = Some(make_win(WindowKind::Weekly, 0.02, false, false));
        reconcile_five_hour_with_weekly(&mut f4, &w4);
        let r4 = f4.unwrap();
        assert!((r4.remaining_fraction - 0.15).abs() < 1e-9);
        assert!(!r4.capped_by_weekly);

        // 5. Idempotent: reconciling again after weekly reset restores raw value
        let mut f5 = f3.clone();
        let w5 = Some(make_win(WindowKind::Weekly, 1.0, false, false));
        reconcile_five_hour_with_weekly(&mut f5, &w5);
        assert_eq!(f5.unwrap().remaining_fraction, 1.0);
    }

    #[test]
    fn top_resets_skip_five_hour_blocked_by_weekly() {
        let now = Utc::now();
        let acc = AccountRecord {
            id: "b".into(),
            email: "b@gmail.com".into(),
            display_name: "B".into(),
            alias: None,
            avatar_url: None,
            tier: "Ultra".into(),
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
            expires_at: None,
            comment: None,
            last_snapshot: Some(AccountQuotaSnapshot {
                fetched_at: now,
                tier: "Ultra".into(),
                five_hour: Some(QuotaWindow {
                    id: "5h".into(),
                    label: "5h".into(),
                    window_kind: WindowKind::FiveHour,
                    remaining_fraction: 0.0,
                    used_percent: 100.0,
                    reset_time: Some(now + Duration::minutes(30)),
                    is_exhausted: true,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: Some(0.4),
                    capped_by_weekly: false,
                    blocked_by_weekly: true,
                }),
                weekly: Some(QuotaWindow {
                    id: "w".into(),
                    label: "w".into(),
                    window_kind: WindowKind::Weekly,
                    remaining_fraction: 0.0,
                    used_percent: 100.0,
                    reset_time: Some(now + Duration::days(2)),
                    is_exhausted: true,
                    not_started: false,
                    is_override: false,
                    raw_remaining_fraction: None,
                    capped_by_weekly: false,
                    blocked_by_weekly: false,
                }),
                claude_five_hour: None,
                claude_weekly: None,
                models: vec![],
                source: "test".into(),
            }),
            last_error: None,
        };
        let top = compute_top_resets(&[acc], now, 3);
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].window_kind, WindowKind::Weekly);
    }

    #[test]
    fn compute_soonest_expiry_picks_smallest_days() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let make = |id: &str, exp: Option<&str>| AccountRecord {
            id: id.into(),
            email: format!("{id}@gmail.com"),
            display_name: id.into(),
            alias: None,
            avatar_url: None,
            tier: "Pro".into(),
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
            expires_at: exp.map(str::to_string),
            comment: None,
            last_snapshot: None,
            last_error: None,
        };

        let accs = vec![
            make("a1", Some("2027-01-10")),
            make("a2", Some("2026-12-12")),
            make("a3", None),
        ];
        let soonest = crate::models::compute_soonest_expiry(&accs, today).unwrap();
        assert_eq!(soonest.account_id, "a2");
        assert_eq!(soonest.days_remaining, 2);
    }

    #[test]
    fn ancient_reset_timestamp_advances_in_o1_without_loop_hang() {
        let ancient = DateTime::parse_from_rfc3339("1970-01-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let now = DateTime::parse_from_rfc3339("2026-12-27T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let next_5h = advance_reset_cycle_o1(ancient, now, Duration::hours(5));
        assert!(next_5h > now);
        assert!(next_5h <= now + Duration::hours(5));

        let next_7d = advance_reset_cycle_o1(ancient, now, Duration::days(7));
        assert!(next_7d > now);
        assert!(next_7d <= now + Duration::days(7));
    }

    #[test]
    fn token_cache_stores_returns_and_invalidates_safely() {
        let id = "__unit_test_acc_token_cache__";
        invalidate_access_token(id);
        assert!(get_cached_access_token(id).is_none());
        cache_access_token(id, "ya29.test-token-110", 3600);
        assert_eq!(get_cached_access_token(id).as_deref(), Some("ya29.test-token-110"));
        invalidate_access_token(id);
        assert!(get_cached_access_token(id).is_none());
    }
}
