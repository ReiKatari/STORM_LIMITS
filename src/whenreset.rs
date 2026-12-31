use chrono::{DateTime, Duration, Utc};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde_json::Value;

use crate::models::{WhenResetData, WhenResetEvent};
use crate::storage;

const JSON_API_URL: &str = "https://whenreset.dev/api/resets?provider=gemini";
const RSS_FEED_URL: &str = "https://whenreset.dev/api/reset-feed?provider=gemini";
const USER_AGENT: &str = concat!("STORM-LIMITS/", env!("CARGO_PKG_VERSION"));

async fn get_with_backoff(
    http: &reqwest::Client,
    url: &str,
) -> Result<reqwest::Response, String> {
    let delays_ms = [0u64, 350, 1000];
    let mut last_err = String::new();
    for (attempt, &delay_ms) in delays_ms.iter().enumerate() {
        if delay_ms > 0 {
            let jitter = (attempt as u64 * 91) % 140;
            tokio::time::sleep(std::time::Duration::from_millis(delay_ms + jitter)).await;
        }
        match http.get(url).header("User-Agent", USER_AGENT).send().await {
            Ok(resp) => {
                let code = resp.status().as_u16();
                if (code == 429 || (500..=599).contains(&code)) && attempt + 1 < delays_ms.len() {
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
                if attempt + 1 >= delays_ms.len() {
                    break;
                }
            }
        }
    }
    Err(last_err)
}

pub async fn fetch_whenreset(
    http: &reqwest::Client,
    last_seen_iso: Option<&str>,
    force: bool,
) -> WhenResetData {
    let now = Utc::now();
    // Run disk cache load off Tokio async worker threads (P0-201)
    let cached = tokio::task::spawn_blocking(storage::load_whenreset_cache)
        .await
        .ok()
        .flatten();

    if let Some(ref c) = cached {
        let age_secs = (now - c.fetched_at).num_seconds();
        let still_fresh = c
            .expires_at
            .map(|exp| exp > now)
            .unwrap_or(age_secs < 600);
        if (!force && still_fresh && age_secs < 600) || (force && age_secs < 5) {
            let mut res = c.clone();
            apply_alert_flags(&mut res, last_seen_iso, now);
            return res;
        }
    }

    // Try JSON API first, then RSS fallback
    let mut err_notes: Vec<String> = Vec::new();
    let mut parsed_opt: Option<WhenResetData> = None;

    match get_with_backoff(http, JSON_API_URL).await {
        Ok(resp) if resp.status().is_success() => {
            if let Ok(json_val) = crate::quota::read_response_json_bounded(resp, 2 * 1024 * 1024).await {
                if let Ok(mut data) = parse_whenreset_json(&json_val, now) {
                    // Enrich events from RSS if JSON payload omitted individual posts
                    if data.events.is_empty() {
                        if let Ok(rss_text) = fetch_rss_text(http).await {
                            if let Ok(rss_data) = parse_whenreset_rss(&rss_text, now) {
                                data.events = rss_data.events;
                                if data.last_reset_at.is_none() {
                                    data.last_reset_at = rss_data.last_reset_at;
                                }
                            }
                        }
                    }
                    parsed_opt = Some(data);
                }
            }
        }
        Ok(resp) => {
            err_notes.push(format!("JSON HTTP {}", resp.status().as_u16()));
        }
        Err(e) => {
            err_notes.push(format!("JSON error: {e}"));
        }
    }

    if parsed_opt.is_none() {
        match fetch_rss_text(http).await {
            Ok(xml) => match parse_whenreset_rss(&xml, now) {
                Ok(mut data) => {
                    if let Some(ref c) = cached {
                        if data.total_resets < c.total_resets {
                            data.total_resets = c.total_resets;
                        }
                        if data.estimated_next_at.is_none() {
                            data.estimated_next_at = c.estimated_next_at;
                        }
                        if data.median_gap_hours.is_none() {
                            data.median_gap_hours = c.median_gap_hours;
                        }
                    }
                    parsed_opt = Some(data);
                }
                Err(e) => err_notes.push(e),
            },
            Err(e) => err_notes.push(e),
        }
    }

    if let Some(mut data) = parsed_opt {
        apply_alert_flags(&mut data, last_seen_iso, now);
        let to_save = data.clone();
        let _ = tokio::task::spawn_blocking(move || {
            let _ = storage::save_whenreset_cache(&to_save);
        })
        .await;
        return data;
    }

    if let Some(mut c) = cached {
        c.source = "cache".to_string();
        c.last_error = if err_notes.is_empty() {
            None
        } else {
            Some(err_notes.join("; "))
        };
        apply_alert_flags(&mut c, last_seen_iso, now);
        return c;
    }

    WhenResetData {
        fetched_at: now,
        expires_at: None,
        source: "offline".to_string(),
        last_reset_at: None,
        total_resets: 0,
        resets_last_30_days: 0,
        median_gap_hours: None,
        estimated_next_at: None,
        elapsed_days: None,
        is_recent_alert: false,
        is_new_unseen: false,
        last_error: if err_notes.is_empty() {
            Some("Unable to reach whenreset.dev".to_string())
        } else {
            Some(err_notes.join("; "))
        },
        events: Vec::new(),
    }
}

async fn fetch_rss_text(http: &reqwest::Client) -> Result<String, String> {
    let resp = get_with_backoff(http, RSS_FEED_URL)
        .await
        .map_err(|e| format!("RSS {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("RSS HTTP {}", resp.status().as_u16()));
    }
    crate::quota::read_response_text_bounded(resp, 2 * 1024 * 1024)
        .await
        .map_err(|e| format!("RSS read error: {e}"))
}

pub fn apply_alert_flags(
    data: &mut WhenResetData,
    last_seen_iso: Option<&str>,
    now: DateTime<Utc>,
) {
    if let Some(last) = data.last_reset_at {
        let seen_dt = last_seen_iso
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&Utc));
        let is_acknowledged = seen_dt.map(|seen| last <= seen).unwrap_or(false);
        data.is_new_unseen = match seen_dt {
            Some(seen) => last > seen,
            None => (now - last) <= Duration::hours(24),
        };
        data.is_recent_alert = !is_acknowledged && (now - last) <= Duration::hours(24);
    } else {
        data.is_recent_alert = false;
        data.is_new_unseen = false;
    }
}

pub fn parse_whenreset_json(v: &Value, now: DateTime<Utc>) -> Result<WhenResetData, String> {
    let expires_at = v
        .get("expiresAt")
        .and_then(|x| x.as_str())
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));

    let gem = v
        .get("stats")
        .and_then(|s| s.get("gemini"))
        .ok_or_else(|| "Missing stats.gemini in whenreset JSON".to_string())?;

    let last_reset_at = gem
        .get("lastResetAt")
        .and_then(|x| x.as_str())
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));

    let total_resets = gem.get("total").and_then(|x| x.as_u64()).unwrap_or(0);
    let resets_last_30_days = gem
        .get("resetsLast30Days")
        .and_then(|x| x.as_u64())
        .unwrap_or(0);
    let median_gap_hours = gem.get("medianGapHours").and_then(|x| x.as_f64());
    let estimated_next_at = gem
        .get("estimatedNextAt")
        .and_then(|x| x.as_str())
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));
    let elapsed_days = gem
        .get("estimate")
        .and_then(|e| e.get("elapsedDays"))
        .and_then(|x| x.as_f64())
        .or_else(|| {
            last_reset_at.map(|lr| (now - lr).num_seconds() as f64 / 86400.0)
        });

    let mut events = Vec::new();
    for key in ["events", "records", "resets", "items", "feed"] {
        if let Some(arr) = v.get(key).and_then(|x| x.as_array()) {
            for item in arr {
                let provider = item
                    .get("provider")
                    .and_then(|x| x.as_str())
                    .unwrap_or("gemini")
                    .to_lowercase();
                if provider != "gemini" {
                    continue;
                }
                let dt_str = item
                    .get("publishedAt")
                    .or_else(|| item.get("createdAt"))
                    .or_else(|| item.get("at"))
                    .or_else(|| item.get("date"))
                    .and_then(|x| x.as_str());
                let Some(published_at) = dt_str
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .map(|d| d.with_timezone(&Utc))
                else {
                    continue;
                };
                let title = item
                    .get("title")
                    .or_else(|| item.get("author"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("Varun Mohan - Usage reset")
                    .replace('\u{00B7}', "-")
                    .replace('\u{2014}', "-")
                    .replace('\u{2013}', "-");
                let description = item
                    .get("description")
                    .or_else(|| item.get("text"))
                    .or_else(|| item.get("summary"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .replace('\u{00B7}', "-")
                    .replace('\u{2014}', "-")
                    .replace('\u{2013}', "-");
                let url = item
                    .get("url")
                    .or_else(|| item.get("link"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("https://whenreset.dev/gemini")
                    .to_string();
                let author = item
                    .get("author")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Varun Mohan")
                    .to_string();

                events.push(WhenResetEvent {
                    published_at,
                    title,
                    description,
                    url,
                    author,
                });
            }
            if !events.is_empty() {
                break;
            }
        }
    }

    Ok(WhenResetData {
        fetched_at: now,
        expires_at,
        source: "api-json".to_string(),
        last_reset_at,
        total_resets,
        resets_last_30_days,
        median_gap_hours,
        estimated_next_at,
        elapsed_days,
        is_recent_alert: false,
        is_new_unseen: false,
        last_error: None,
        events,
    })
}

pub fn parse_whenreset_rss(xml: &str, now: DateTime<Utc>) -> Result<WhenResetData, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut events: Vec<WhenResetEvent> = Vec::new();
    let mut in_item = false;
    let mut current_tag = String::new();
    let mut title = String::new();
    let mut link = String::new();
    let mut pub_date = String::new();
    let mut desc = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "item" {
                    in_item = true;
                    title.clear();
                    link.clear();
                    pub_date.clear();
                    desc.clear();
                } else if in_item {
                    current_tag = name;
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "item" && in_item {
                    in_item = false;
                    if let Ok(dt) = DateTime::parse_from_rfc2822(pub_date.trim()) {
                        let published_at = dt.with_timezone(&Utc);
                        let clean_title = title
                            .replace('\u{00B7}', "-")
                            .replace('\u{2014}', "-")
                            .replace('\u{2013}', "-")
                            .trim()
                            .to_string();
                        let clean_desc = desc
                            .replace('\u{00B7}', "-")
                            .replace('\u{2014}', "-")
                            .replace('\u{2013}', "-")
                            .trim()
                            .to_string();
                        events.push(WhenResetEvent {
                            published_at,
                            title: clean_title,
                            description: clean_desc,
                            url: link.trim().to_string(),
                            author: "Varun Mohan".to_string(),
                        });
                    }
                }
                current_tag.clear();
            }
            Ok(Event::Text(e)) if in_item => {
                let txt = e.unescape().unwrap_or_default().to_string();
                match current_tag.as_str() {
                    "title" => title.push_str(&txt),
                    "link" => link.push_str(&txt),
                    "pubDate" => pub_date.push_str(&txt),
                    "description" => desc.push_str(&txt),
                    _ => {}
                }
            }
            Ok(Event::CData(e)) if in_item => {
                let txt = String::from_utf8_lossy(e.as_ref()).to_string();
                if current_tag == "description" {
                    desc.push_str(&txt);
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("RSS XML parse error: {e}")),
            _ => {}
        }
    }

    events.sort_by(|a, b| b.published_at.cmp(&a.published_at));

    let last_reset_at = events.first().map(|e| e.published_at);
    let total_resets = events.len() as u64;
    let resets_last_30_days = events
        .iter()
        .filter(|e| (now - e.published_at) <= Duration::days(30))
        .count() as u64;

    let mut gaps: Vec<f64> = events
        .windows(2)
        .map(|w| (w[0].published_at - w[1].published_at).num_seconds() as f64 / 3600.0)
        .filter(|h| *h > 0.0)
        .collect();
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median_gap_hours = if gaps.is_empty() {
        None
    } else {
        Some(gaps[gaps.len() / 2])
    };
    let estimated_next_at = match (last_reset_at, median_gap_hours) {
        (Some(last), Some(med)) => last.checked_add_signed(Duration::seconds((med * 3600.0).clamp(0.0, 366.0 * 86400.0) as i64)),
        _ => None,
    };
    let elapsed_days = last_reset_at.map(|lr| (now - lr).num_seconds() as f64 / 86400.0);

    Ok(WhenResetData {
        fetched_at: now,
        expires_at: Some(now + Duration::minutes(15)),
        source: "rss-fallback".to_string(),
        last_reset_at,
        total_resets,
        resets_last_30_days,
        median_gap_hours,
        estimated_next_at,
        elapsed_days,
        is_recent_alert: false,
        is_new_unseen: false,
        last_error: None,
        events,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_whenreset_json_stats_correctly() {
        let raw = serde_json::json!({
            "expiresAt": "2026-12-09T16:15:15.215Z",
            "stats": {
                "gemini": {
                    "total": 11,
                    "resets": 11,
                    "lastResetAt": "2026-12-05T22:05:13.000Z",
                    "resetsLast30Days": 7,
                    "medianGapHours": 115.38,
                    "estimatedNextAt": "2026-12-13T01:37:07.124Z",
                    "estimate": {
                        "elapsedDays": 3.74
                    }
                }
            }
        });
        let now = Utc::now();
        let data = parse_whenreset_json(&raw, now).expect("should parse JSON");
        assert_eq!(data.total_resets, 11);
        assert_eq!(data.resets_last_30_days, 7);
        assert!(data.last_reset_at.is_some());
        assert!(data.estimated_next_at.is_some());
    }

    #[test]
    fn parses_whenreset_rss_items_correctly() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <rss version="2.0"><channel><title>Gemini reset announcements</title>
        <item>
            <title>Varun Mohan - Usage reset</title>
            <link>https://x.com/_mohansolo/status/2129336314948681895</link>
            <pubDate>Sat, 05 Dec 2026 22:05:13 GMT</pubDate>
            <description>Resetting Gemini quota for everyone!</description>
        </item>
        <item>
            <title>Varun Mohan - Usage reset</title>
            <link>https://x.com/_mohansolo/status/2127648858826223888</link>
            <pubDate>Tue, 01 Dec 2026 06:19:52 GMT</pubDate>
            <description>Resetting Gemini quota on AGY for all users</description>
        </item>
        </channel></rss>"#;

        let now = DateTime::parse_from_rfc3339("2026-12-09T15:50:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let data = parse_whenreset_rss(xml, now).expect("should parse RSS");
        assert_eq!(data.total_resets, 2);
        assert_eq!(data.resets_last_30_days, 2);
        assert_eq!(data.events[0].author, "Varun Mohan");
        assert!(data.median_gap_hours.unwrap() > 100.0);
    }

    #[test]
    fn dismissed_recent_reset_stays_hidden_until_newer_reset_arrives() {
        let now = DateTime::parse_from_rfc3339("2026-12-25T09:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let last = now - Duration::hours(2);
        let mut data = WhenResetData {
            fetched_at: now,
            expires_at: None,
            source: "whenreset.dev".to_string(),
            last_reset_at: Some(last),
            total_resets: 10,
            resets_last_30_days: 3,
            median_gap_hours: Some(120.0),
            estimated_next_at: None,
            elapsed_days: Some(0.08),
            is_recent_alert: false,
            is_new_unseen: false,
            last_error: None,
            events: Vec::new(),
        };

        // Unseen 2-hour-old reset shows alert
        apply_alert_flags(&mut data, None, now);
        assert!(data.is_new_unseen);
        assert!(data.is_recent_alert);

        // Once acknowledged, both flags stay false even within 24h
        let ack_iso = last.to_rfc3339();
        apply_alert_flags(&mut data, Some(&ack_iso), now);
        assert!(!data.is_new_unseen);
        assert!(!data.is_recent_alert);

        // A strictly newer reset triggers alert again
        data.last_reset_at = Some(last + Duration::minutes(30));
        apply_alert_flags(&mut data, Some(&ack_iso), now);
        assert!(data.is_new_unseen);
        assert!(data.is_recent_alert);
    }
}
