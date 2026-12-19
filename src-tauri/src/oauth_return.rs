//! Return leg of a third-party OAuth consent that ran in the system browser.
//!
//! Google refuses OAuth inside embedded webviews, so when the hosted app
//! starts a "Connect Google Business Profile" flow the shell's `on_navigation`
//! hands `accounts.google.com` to the user's real browser. Google then sends
//! the user to the ORCAA API callback — which, for a desktop-initiated flow,
//! 302s to `orcaa://oauth-return?kind=…&nonce=…&status=…` instead of the web
//! settings page. This module matches that deep link against the attempt the
//! page registered beforehand and brings the user back to Settings.
//!
//! Same shape as `payment.rs`: a return can only complete an attempt the
//! current ORCAA window registered, carries no credentials, and cannot make
//! the webview leave its own origin.
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, WebviewWindow};
use url::Url;

#[derive(Default)]
pub struct PendingOauthReturn(Mutex<Option<Attempt>>);

struct Attempt {
    kind: String,
    nonce: String,
    origin: String,
    expires_at: u64,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Integrations the shell knows how to land. Each maps to the settings tab the
/// web app reads its `?<param>=connected|error` hand-back on.
fn landing(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "google-business" => Some(("google-business", "google_business")),
        _ => None,
    }
}

fn valid_nonce(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|ch| ch.is_ascii_alphanumeric())
}

impl Attempt {
    fn matches(&self, url: &Url, origin: &str, now: u64) -> bool {
        let pairs: Vec<_> = url.query_pairs().collect();
        url.scheme() == "orcaa"
            && url.host_str() == Some("oauth-return")
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && (url.path().is_empty() || url.path() == "/")
            && url.fragment().is_none()
            && self.expires_at >= now
            && self.origin == origin
            // Exactly one `kind` and one `nonce` pair, each the registered value —
            // a second, forged pair must not ride along a legitimate one.
            && pairs.iter().filter(|(k, _)| k == "kind").count() == 1
            && pairs.iter().any(|(k, v)| k == "kind" && v == &self.kind)
            && pairs.iter().filter(|(k, _)| k == "nonce").count() == 1
            && pairs.iter().any(|(k, v)| k == "nonce" && v == &self.nonce)
    }
}

/// Where a matched return should drop the user: the integration's settings tab
/// on the origin that registered the attempt, with the hand-back params the
/// web page already understands. Anything else in the deep link is ignored.
fn landing_url(origin: &str, kind: &str, url: &Url) -> Option<Url> {
    let (tab, param) = landing(kind)?;
    let mut target = Url::parse(origin).ok()?;
    target.set_path("/settings");

    let status = url
        .query_pairs()
        .find(|(k, _)| k == "status")
        .map(|(_, v)| v.into_owned())
        .filter(|s| s == "connected" || s == "error")
        .unwrap_or_else(|| "error".into());

    {
        let mut q = target.query_pairs_mut();
        q.append_pair("tab", tab).append_pair(param, &status);
        for key in ["integration_id", "message"] {
            if let Some((_, v)) = url.query_pairs().find(|(k, _)| k == key) {
                let v = v.chars().take(500).collect::<String>();
                if !v.is_empty() {
                    q.append_pair(key, &v);
                }
            }
        }
    }

    Some(target)
}

#[tauri::command]
pub fn shell_oauth_register(
    window: WebviewWindow,
    state: tauri::State<'_, PendingOauthReturn>,
    kind: String,
    nonce: String,
    expires_at: u64,
) -> Result<(), String> {
    let current = window.url().map_err(|_| "Unavailable window")?;
    let now = now_ms();
    if window.label() != "main"
        || !crate::is_orcaa_host(&current)
        || !matches!(current.scheme(), "https" | "http")
        || landing(&kind).is_none()
        || !valid_nonce(&nonce)
        || expires_at <= now
        || expires_at > now + 3_660_000
    {
        return Err("Invalid OAuth return registration".into());
    }
    *state.0.lock().map_err(|_| "Unavailable OAuth state")? = Some(Attempt {
        kind,
        nonce,
        origin: current.origin().ascii_serialization(),
        expires_at,
    });
    Ok(())
}

pub fn complete(app: &AppHandle, url: &Url) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(current) = window.url() else {
        return;
    };
    let state = app.state::<PendingOauthReturn>();
    let Ok(mut pending) = state.0.lock() else {
        return;
    };
    let origin = current.origin().ascii_serialization();
    let Some(attempt) = pending.as_ref() else {
        return;
    };
    if !attempt.matches(url, &origin, now_ms()) {
        return;
    }
    let Some(target) = landing_url(&origin, &attempt.kind, url) else {
        return;
    };
    *pending = None;
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
    if let Err(err) = window.navigate(target) {
        log::warn!("oauth return: could not navigate the main window: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt() -> Attempt {
        Attempt {
            kind: "google-business".into(),
            nonce: "a".repeat(64),
            origin: "https://salon.orcaa.cloud".into(),
            expires_at: 1000,
        }
    }

    #[test]
    fn only_the_registered_origin_nonce_and_kind_can_return() {
        let attempt = attempt();
        let url = Url::parse(&format!(
            "orcaa://oauth-return?kind=google-business&nonce={}&status=connected",
            attempt.nonce
        ))
        .unwrap();
        assert!(valid_nonce(&attempt.nonce));
        assert!(attempt.matches(&url, &attempt.origin, 999));
        assert!(!attempt.matches(&url, "https://other.orcaa.cloud", 999));
        assert!(!attempt.matches(&url, &attempt.origin, 1001));
        assert!(!attempt.matches(
            &Url::parse(&format!("{}&nonce=wrong", url)).unwrap(),
            &attempt.origin,
            999
        ));
        assert!(!attempt.matches(
            &Url::parse(&url.as_str().replace("google-business", "calendar")).unwrap(),
            &attempt.origin,
            999
        ));
        assert!(!attempt.matches(
            &Url::parse(&url.as_str().replace("oauth-return", "auth")).unwrap(),
            &attempt.origin,
            999
        ));
    }

    #[test]
    fn landing_stays_on_the_registering_origin_and_whitelists_params() {
        let url = Url::parse(
            "orcaa://oauth-return?kind=google-business&nonce=x&status=connected&integration_id=abc&message=hi&evil=1",
        )
        .unwrap();
        let target = landing_url("https://salon.orcaa.cloud", "google-business", &url).unwrap();
        assert_eq!(
            target.origin().ascii_serialization(),
            "https://salon.orcaa.cloud"
        );
        assert_eq!(target.path(), "/settings");
        let q = target.query().unwrap();
        assert!(q.contains("tab=google-business"));
        assert!(q.contains("google_business=connected"));
        assert!(q.contains("integration_id=abc"));
        assert!(!q.contains("evil"));
    }

    #[test]
    fn an_unknown_status_lands_as_an_error_and_unknown_kinds_do_not_land() {
        let url = Url::parse("orcaa://oauth-return?kind=google-business&nonce=x&status=whatever")
            .unwrap();
        let target = landing_url("https://salon.orcaa.cloud", "google-business", &url).unwrap();
        assert!(target.query().unwrap().contains("google_business=error"));
        assert!(landing_url("https://salon.orcaa.cloud", "calendar", &url).is_none());
    }
}
