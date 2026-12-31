use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;
use url::Url;

use crate::models::{AccountRecord, AppSettings};
use crate::storage;

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v2/userinfo";

const OAUTH_SCOPES: &str = "https://www.googleapis.com/auth/cloud-platform https://www.googleapis.com/auth/userinfo.email https://www.googleapis.com/auth/userinfo.profile https://www.googleapis.com/auth/cclog https://www.googleapis.com/auth/experimentsandconfigs";

#[derive(Debug, Clone, Copy)]
pub struct OAuthCopy {
    pub html_lang: &'static str,
    pub success_title: &'static str,
    pub success_body: &'static str,
    pub error_title: &'static str,
    pub error_prefix: &'static str,
    pub error_suffix: &'static str,
    pub state_mismatch: &'static str,
    pub missing_code: &'static str,
}

pub fn localized_oauth_copy(lang: &str) -> OAuthCopy {
    match lang {
        "de" => OAuthCopy {
            html_lang: "de",
            success_title: "STORM LIMITS",
            success_body: "Autorisierung abgeschlossen. Sie können diesen Tab schließen und zu STORM LIMITS zurückkehren.",
            error_title: "STORM LIMITS - Fehler",
            error_prefix: "Autorisierungsfehler: ",
            error_suffix: ". Sie können diesen Tab schließen.",
            state_mismatch: "Ungültiger OAuth-Statusparameter. Bitte versuchen Sie es erneut.",
            missing_code: "Autorisierungscode fehlt.",
        },
        "es" => OAuthCopy {
            html_lang: "es",
            success_title: "STORM LIMITS",
            success_body: "Autorización completada. Puede cerrar esta pestaña y volver a STORM LIMITS.",
            error_title: "STORM LIMITS - Error",
            error_prefix: "Error de autorización: ",
            error_suffix: ". Puede cerrar esta pestaña.",
            state_mismatch: "Parámetro de estado OAuth inválido. Intente nuevamente desde STORM LIMITS.",
            missing_code: "Falta el código de autorización.",
        },
        "fr" => OAuthCopy {
            html_lang: "fr",
            success_title: "STORM LIMITS",
            success_body: "Autorisation terminée. Vous pouvez fermer cet onglet et revenir dans STORM LIMITS.",
            error_title: "STORM LIMITS - Erreur",
            error_prefix: "Erreur d'autorisation: ",
            error_suffix: ". Vous pouvez fermer cet onglet.",
            state_mismatch: "Paramètre d'état OAuth invalide. Veuillez réessayer depuis STORM LIMITS.",
            missing_code: "Code d'autorisation manquant.",
        },
        "it" => OAuthCopy {
            html_lang: "it",
            success_title: "STORM LIMITS",
            success_body: "Autorizzazione completata. Puoi chiudere questa scheda e tornare in STORM LIMITS.",
            error_title: "STORM LIMITS - Errore",
            error_prefix: "Errore di autorizzazione: ",
            error_suffix: ". Puoi chiudere questa scheda.",
            state_mismatch: "Parametro OAuth state non valido. Riprova da STORM LIMITS.",
            missing_code: "Codice di autorizzazione mancante.",
        },
        "pt-BR" | "pt" => OAuthCopy {
            html_lang: "pt-BR",
            success_title: "STORM LIMITS",
            success_body: "Autorização concluída. Você pode fechar esta aba e voltar ao STORM LIMITS.",
            error_title: "STORM LIMITS - Erro",
            error_prefix: "Erro de autorização: ",
            error_suffix: ". Você pode fechar esta aba.",
            state_mismatch: "Parâmetro OAuth state inválido. Tente novamente no STORM LIMITS.",
            missing_code: "Código de autorização ausente.",
        },
        "vi" => OAuthCopy {
            html_lang: "vi",
            success_title: "STORM LIMITS",
            success_body: "Xác thực hoàn tất. Bạn có thể đóng tab này và quay lại STORM LIMITS.",
            error_title: "STORM LIMITS - Lỗi",
            error_prefix: "Lỗi xác thực: ",
            error_suffix: ". Bạn có thể đóng tab này.",
            state_mismatch: "Tham số OAuth state không hợp lệ. Vui lòng thử lại từ STORM LIMITS.",
            missing_code: "Thiếu mã xác thực.",
        },
        "be" => OAuthCopy {
            html_lang: "be",
            success_title: "STORM LIMITS",
            success_body: "Аўтарызацыя завершана! Можна закрыць гэтую ўкладку і вярнуцца ў STORM LIMITS.",
            error_title: "STORM LIMITS - Памылка",
            error_prefix: "Памылка аўтарызацыі: ",
            error_suffix: ". Вы можаце закрыць гэтую ўкладку.",
            state_mismatch: "Некарэктны параметр OAuth state. Паспрабуйце ўвайсці зноў з STORM LIMITS.",
            missing_code: "Адсутнічае код аўтарызацыі.",
        },
        "ru" => OAuthCopy {
            html_lang: "ru",
            success_title: "STORM LIMITS",
            success_body: "Авторизация выполнена! Можно закрыть эту вкладку и вернуться в STORM LIMITS.",
            error_title: "STORM LIMITS - Ошибка",
            error_prefix: "Ошибка авторизации: ",
            error_suffix: ". Вы можете закрыть эту вкладку.",
            state_mismatch: "Некорректный параметр OAuth state. Попробуйте войти снова из STORM LIMITS.",
            missing_code: "Отсутствует код авторизации.",
        },
        "uk" => OAuthCopy {
            html_lang: "uk",
            success_title: "STORM LIMITS",
            success_body: "Авторизацію виконано! Можна закрити цю вкладку і повернутися в STORM LIMITS.",
            error_title: "STORM LIMITS - Помилка",
            error_prefix: "Помилка авторизації: ",
            error_suffix: ". Ви можете закрити цю вкладку.",
            state_mismatch: "Некоректний параметр OAuth state. Спробуйте увійти знову з STORM LIMITS.",
            missing_code: "Відсутній код авторизації.",
        },
        "ur" => OAuthCopy {
            html_lang: "ur",
            success_title: "STORM LIMITS",
            success_body: "توثیق مکمل ہو گئی۔ آپ یہ ٹیب بند کر کے STORM LIMITS پر واپس جا سکتے ہیں۔",
            error_title: "STORM LIMITS - خرابی",
            error_prefix: "توثیق میں خرابی: ",
            error_suffix: "۔ آپ یہ ٹیب بند کر سکتے ہیں۔",
            state_mismatch: "غلط OAuth state پیرامیٹر۔ براہ کرم STORM LIMITS سے دوبارہ کوشش کریں۔",
            missing_code: "توثیقی کوڈ موجود نہیں ہے۔",
        },
        "ar" => OAuthCopy {
            html_lang: "ar",
            success_title: "STORM LIMITS",
            success_body: "اكتملت المصادقة بنجاح. يمكنك إغلاق هذه الصفحة والعودة إلى STORM LIMITS.",
            error_title: "STORM LIMITS - خطأ",
            error_prefix: "خطأ في المصادقة: ",
            error_suffix: ". يمكنك إغلاق هذه الصفحة.",
            state_mismatch: "معامل OAuth state غير صالح. يرجى المحاولة مرة أخرى من STORM LIMITS.",
            missing_code: "رمز المصادقة مفقود.",
        },
        "hi" => OAuthCopy {
            html_lang: "hi",
            success_title: "STORM LIMITS",
            success_body: "प्रमाणीकरण पूर्ण हुआ। आप यह टैब बंद करके STORM LIMITS पर लौट सकते हैं।",
            error_title: "STORM LIMITS - त्रुटि",
            error_prefix: "प्रमाणीकरण त्रुटि: ",
            error_suffix: "। आप यह टैब बंद कर सकते हैं।",
            state_mismatch: "अमान्य OAuth state पैरामीटर। कृपया STORM LIMITS से पुनः प्रयास करें।",
            missing_code: "प्रमाणीकरण कोड अनुपलब्ध है।",
        },
        "bn" => OAuthCopy {
            html_lang: "bn",
            success_title: "STORM LIMITS",
            success_body: "অনুমোদন সম্পূর্ণ হয়েছে। আপনি এই ট্যাবটি বন্ধ করে STORM LIMITS-এ ফিরে যেতে পারেন।",
            error_title: "STORM LIMITS - ত্রুটি",
            error_prefix: "অনুমোদন ব্যর্থ: ",
            error_suffix: "। আপনি এই ট্যাবটি বন্ধ করতে পারেন।",
            state_mismatch: "অবৈধ OAuth state প্যারামিটার। STORM LIMITS থেকে আবার চেষ্টা করুন।",
            missing_code: "অনুমোদন কোড পাওয়া যায়নি।",
        },
        "ja" => OAuthCopy {
            html_lang: "ja",
            success_title: "STORM LIMITS",
            success_body: "認証が完了しました。このタブを閉じて STORM LIMITS に戻ることができます。",
            error_title: "STORM LIMITS - エラー",
            error_prefix: "認証エラー: ",
            error_suffix: "。このタブを閉じてください。",
            state_mismatch: "OAuth state パラメータが無効です。STORM LIMITS から再試行してください。",
            missing_code: "認証コードがありません。",
        },
        "zh" => OAuthCopy {
            html_lang: "zh",
            success_title: "STORM LIMITS",
            success_body: "授权已完成。您可以关闭此标签页并返回 STORM LIMITS。",
            error_title: "STORM LIMITS - 错误",
            error_prefix: "授权失败: ",
            error_suffix: "。您可以关闭此标签页。",
            state_mismatch: "OAuth 状态参数无效，请从 STORM LIMITS 重试。",
            missing_code: "缺少授权码。",
        },
        _ => OAuthCopy {
            html_lang: "en",
            success_title: "STORM LIMITS",
            success_body: "Authorization complete. You can close this tab and return to STORM LIMITS.",
            error_title: "STORM LIMITS - Error",
            error_prefix: "Authorization failed: ",
            error_suffix: ". You can close this tab.",
            state_mismatch: "Invalid OAuth state parameter. Please try again from STORM LIMITS.",
            missing_code: "Missing authorization code.",
        },
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct RefreshedToken {
    pub access_token: String,
    pub expires_in_secs: u64,
}

#[derive(Debug, Deserialize)]
struct UserInfoResponse {
    id: Option<String>,
    email: Option<String>,
    name: Option<String>,
    picture: Option<String>,
}

fn resolve_client_creds(settings: &AppSettings) -> Result<(String, String), String> {
    let cid = settings
        .custom_oauth_client_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or_else(|| {
            std::env::var("STORM_LIMITS_OAUTH_CLIENT_ID")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| {
            option_env!("STORM_LIMITS_OAUTH_CLIENT_ID")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        })
        .unwrap_or_default();

    let csec = settings
        .custom_oauth_client_secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .or_else(|| {
            std::env::var("STORM_LIMITS_OAUTH_CLIENT_SECRET")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| {
            option_env!("STORM_LIMITS_OAUTH_CLIENT_SECRET")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        })
        .unwrap_or_default();

    if cid.is_empty() || csec.is_empty() {
        return Err(
            "OAuth Client ID / Secret not configured. Set them in Settings -> System -> Advanced OAuth."
                .to_string(),
        );
    }
    Ok((cid, csec))
}

fn random_urlsafe(byte_len: usize) -> String {
    let mut buf = vec![0u8; byte_len];
    rand::rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(&buf)
}

fn pkce_challenge(verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let digest = hasher.finalize();
    URL_SAFE_NO_PAD.encode(digest)
}

pub async fn start_google_login(
    http: &reqwest::Client,
    settings: &AppSettings,
    mut cancel_rx: watch::Receiver<bool>,
) -> Result<(AccountRecord, RefreshedToken), String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind local OAuth callback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read callback port: {e}"))?
        .port();

    let redirect_uri = format!("http://127.0.0.1:{port}/oauth-callback");
    let verifier = random_urlsafe(48);
    let challenge = pkce_challenge(&verifier);
    let state = random_urlsafe(24);
    let (client_id, mut client_secret) = resolve_client_creds(settings)?;
    let eff_lang = crate::storage::resolve_effective_language(&settings.language);
    let copy = localized_oauth_copy(&eff_lang);

    let mut auth_url =
        Url::parse(AUTH_URL).map_err(|e| format!("Invalid auth URL: {e}"))?;
    auth_url
        .query_pairs_mut()
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", OAUTH_SCOPES)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent select_account")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state);

    if let Err(e) = open::that(auth_url.as_str()) {
        crate::totp::zeroize_string(&mut client_secret);
        return Err(format!("Failed to open browser for Google login: {e}"));
    }

    let code = match await_oauth_callback(&listener, &state, copy, &mut cancel_rx).await {
        Ok(c) => c,
        Err(e) => {
            crate::totp::zeroize_string(&mut client_secret);
            return Err(e);
        }
    };

    let token_res = http
        .post(TOKEN_URL)
        .form(&[
            ("code", code.as_str()),
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("code_verifier", verifier.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await;
    crate::totp::zeroize_string(&mut client_secret);
    let token_res = token_res.map_err(|e| format!("Token exchange network error: {e}"))?;

    if !token_res.status().is_success() {
        let status = token_res.status().as_u16();
        let body = crate::quota::read_response_text_bounded(token_res, 512 * 1024).await.unwrap_or_default();
        let err_code = extract_oauth_error_code(&body);
        return Err(format!("OAuth token exchange failed (HTTP {status}: {err_code})"));
    }

    let token_bytes = crate::quota::read_response_bytes_bounded(token_res, 512 * 1024)
        .await
        .map_err(|e| format!("Token read failed: {e}"))?;
    let tokens: TokenResponse = serde_json::from_slice(&token_bytes)
        .map_err(|e| format!("Invalid token JSON: {e}"))?;
    let expires_in = tokens.expires_in.unwrap_or(3600).clamp(120, 86_400);

    let user_res = http
        .get(USERINFO_URL)
        .bearer_auth(&tokens.access_token)
        .send()
        .await
        .map_err(|e| format!("Userinfo request failed: {e}"))?;

    let userinfo: UserInfoResponse = if user_res.status().is_success() {
        let ubytes = crate::quota::read_response_bytes_bounded(user_res, 512 * 1024).await.unwrap_or_default();
        serde_json::from_slice(&ubytes).unwrap_or(UserInfoResponse {
            id: None,
            email: None,
            name: None,
            picture: None,
        })
    } else {
        UserInfoResponse {
            id: None,
            email: None,
            name: None,
            picture: None,
        }
    };

    let email = userinfo
        .email
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "google-user@gmail.com".to_string());
    let id = userinfo
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| email.clone());
    let display_name = userinfo
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| email.clone());

    let encrypted_refresh = match tokens.refresh_token {
        Some(rt) if !rt.is_empty() => Some(storage::dpapi_encrypt(&rt)?),
        _ => None,
    };

    let account = AccountRecord {
        id,
        email,
        display_name,
        alias: None,
        avatar_url: userinfo.picture,
        tier: "Antigravity".to_string(),
        custom_tier: None,
        project_id: None,
        encrypted_refresh_token: encrypted_refresh,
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
        last_snapshot: None,
        last_error: None,
    };

    Ok((account, RefreshedToken { access_token: tokens.access_token, expires_in_secs: expires_in }))
}

fn extract_oauth_error_code(body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(code) = v.get("error").and_then(|x| x.as_str()) {
            let safe: String = code
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .take(48)
                .collect();
            if !safe.is_empty() {
                return safe;
            }
        }
    }
    "oauth_error".to_string()
}

async fn read_http_request_head(stream: &mut tokio::net::TcpStream) -> Option<String> {
    const MAX_HEAD: usize = 16 * 1024;
    let mut data = Vec::with_capacity(2048);
    let mut chunk = [0u8; 2048];
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    while data.len() < MAX_HEAD {
        let rem = deadline.saturating_duration_since(tokio::time::Instant::now());
        if rem.is_zero() {
            break;
        }
        match tokio::time::timeout(rem, stream.read(&mut chunk)).await {
            Ok(Ok(0)) => break,
            Ok(Ok(n)) => {
                let take = n.min(MAX_HEAD - data.len());
                data.extend_from_slice(&chunk[..take]);
                if data.windows(4).any(|w| w == b"\r\n\r\n") || data.windows(2).any(|w| w == b"\n\n") {
                    break;
                }
            }
            _ => break,
        }
    }
    if data.is_empty() {
        None
    } else {
        Some(String::from_utf8_lossy(&data).into_owned())
    }
}

async fn await_oauth_callback(
    listener: &TcpListener,
    expected_state: &str,
    copy: OAuthCopy,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<String, String> {
    let deadline = tokio::time::sleep(std::time::Duration::from_secs(180));
    tokio::pin!(deadline);

    loop {
        tokio::select! {
            _ = &mut deadline => {
                return Err("Google OAuth login timed out (180s)".to_string());
            }
            changed = cancel_rx.changed() => {
                if changed.is_ok() && *cancel_rx.borrow() {
                    return Err("Google OAuth login cancelled".to_string());
                }
            }
            accepted = listener.accept() => {
                let (mut stream, _) = accepted.map_err(|e| format!("Callback accept error: {e}"))?;
                let Some(req_text) = tokio::time::timeout(
                    std::time::Duration::from_secs(5),
                    read_http_request_head(&mut stream),
                ).await.ok().flatten() else {
                    continue;
                };
                let first_line = req_text.lines().next().unwrap_or("");
                let mut parts = first_line.split_whitespace();
                let method = parts.next().unwrap_or("");
                let path_part = parts.next().unwrap_or("/");

                if path_part.starts_with("/favicon") || method != "GET" {
                    let _ = send_html_response(&mut stream, 404, copy.html_lang, "Not found", "Not found").await;
                    continue;
                }

                let full = format!("http://127.0.0.1{path_part}");
                let Ok(parsed) = Url::parse(&full) else {
                    let _ = send_html_response(&mut stream, 400, copy.html_lang, copy.error_title, copy.missing_code).await;
                    continue;
                };
                if parsed.path() != "/oauth-callback" {
                    let _ = send_html_response(&mut stream, 404, copy.html_lang, "Not found", "Not found").await;
                    continue;
                }

                let mut code: Option<String> = None;
                let mut state: Option<String> = None;
                let mut err: Option<String> = None;
                for (k, v) in parsed.query_pairs() {
                    match k.as_ref() {
                        "code" => code = Some(v.into_owned()),
                        "state" => state = Some(v.into_owned()),
                        "error" => err = Some(v.into_owned()),
                        _ => {}
                    }
                }

                // Always validate OAuth state BEFORE handling error/code, and continue listening so a stray hit cannot DoS login (P1-402)
                if state.as_deref() != Some(expected_state) {
                    let _ = send_html_response(
                        &mut stream,
                        400,
                        copy.html_lang,
                        copy.error_title,
                        copy.state_mismatch,
                    ).await;
                    continue;
                }

                if let Some(e) = err {
                    let safe_err: String = e.chars().take(120).collect();
                    let _ = send_html_response(
                        &mut stream,
                        400,
                        copy.html_lang,
                        copy.error_title,
                        &format!("{}{safe_err}{}", copy.error_prefix, copy.error_suffix),
                    ).await;
                    return Err(format!("Google authorization error: {safe_err}"));
                }

                if let Some(auth_code) = code {
                    let _ = send_html_response(
                        &mut stream,
                        200,
                        copy.html_lang,
                        copy.success_title,
                        copy.success_body,
                    ).await;
                    return Ok(auth_code);
                }

                let _ = send_html_response(
                    &mut stream,
                    400,
                    copy.html_lang,
                    copy.error_title,
                    copy.missing_code,
                ).await;
            }
        }
    }
}

fn html_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn html_dir_for_lang(html_lang: &str) -> &'static str {
    match html_lang.trim().to_ascii_lowercase().as_str() {
        "ar" | "ur" => "rtl",
        _ => "ltr",
    }
}

async fn send_html_response(
    stream: &mut tokio::net::TcpStream,
    status: u16,
    html_lang: &str,
    title: &str,
    message: &str,
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        _ => "Bad Request",
    };
    let safe_lang = html_escape(html_lang);
    let dir = html_dir_for_lang(html_lang);
    let safe_title = html_escape(title);
    let safe_message = html_escape(message);
    let body = format!(
        r#"<!DOCTYPE html>
<html lang="{safe_lang}" dir="{dir}">
<head>
<meta charset="utf-8"/>
<title>{safe_title}</title>
<style>
  body {{
    margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center;
    background: radial-gradient(circle at top, #211940, #141026);
    color: #ffffff; font-family: "Segoe UI", system-ui, sans-serif;
  }}
  .card {{
    background: rgba(28, 22, 54, 0.92); border: 1px solid #8B5CF6; border-radius: 16px;
    padding: 32px 36px; max-width: 440px; text-align: center;
    box-shadow: 0 20px 60px rgba(0,0,0,0.45);
  }}
  .brand {{ font-size: 22px; font-weight: 900; letter-spacing: 0.06em; margin-bottom: 12px; }}
  .brand span {{ color: #8B5CF6; }}
  p {{ color: #cbd5e1; line-height: 1.5; margin: 0; }}
</style>
</head>
<body>
  <div class="card">
    <div class="brand"><span>STORM</span> LIMITS</div>
    <p>{safe_message}</p>
  </div>
</body>
</html>"#
    );
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.flush().await
}

pub async fn refresh_access_token(
    http: &reqwest::Client,
    encrypted_refresh_token: &str,
    settings: &AppSettings,
) -> Result<RefreshedToken, String> {
    let mut refresh_token = storage::dpapi_decrypt(encrypted_refresh_token)?;
    if refresh_token.is_empty() {
        return Err("Refresh token is empty".to_string());
    }
    let (client_id, mut client_secret) = resolve_client_creds(settings)?;

    let res = http
        .post(TOKEN_URL)
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh_token.as_str()),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await;
    crate::totp::zeroize_string(&mut refresh_token);
    crate::totp::zeroize_string(&mut client_secret);
    let res = res.map_err(|_| "Token refresh network error".to_string())?;

    if !res.status().is_success() {
        let status = res.status().as_u16();
        let body = crate::quota::read_response_text_bounded(res, 512 * 1024).await.unwrap_or_default();
        let err_code = extract_oauth_error_code(&body);
        return Err(format!("Token refresh failed (HTTP {status}: {err_code})"));
    }

    let rbytes = crate::quota::read_response_bytes_bounded(res, 512 * 1024)
        .await
        .map_err(|_| "Refresh body too large".to_string())?;
    let parsed: TokenResponse = serde_json::from_slice(&rbytes)
        .map_err(|_| "Invalid refresh response".to_string())?;
    Ok(RefreshedToken {
        access_token: parsed.access_token,
        expires_in_secs: parsed.expires_in.unwrap_or(3600).clamp(120, 86_400),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_oauth_copy_ru_has_no_em_dash() {
        let copy = localized_oauth_copy("ru");
        assert!(copy.success_body.contains("Авторизация выполнена"));
        assert!(!copy.success_body.contains('\u{2014}'));
        assert!(!copy.error_title.contains('\u{2014}'));
    }

    #[test]
    fn oauth_html_escape_neutralizes_xss_payloads() {
        let evil = r#"<script>alert("xss"&'1')</script>"#;
        let escaped = html_escape(evil);
        assert!(!escaped.contains('<'));
        assert!(!escaped.contains('>'));
        assert!(escaped.contains("&lt;script&gt;"));
        assert!(escaped.contains("&quot;xss&quot;"));
        assert!(escaped.contains("&#39;1&#39;"));
    }

    #[test]
    fn oauth_rtl_languages_set_rtl_direction() {
        assert_eq!(html_dir_for_lang("ar"), "rtl");
        assert_eq!(html_dir_for_lang("ur"), "rtl");
        assert_eq!(html_dir_for_lang("ru"), "ltr");
        assert_eq!(html_dir_for_lang("en"), "ltr");
    }
}
