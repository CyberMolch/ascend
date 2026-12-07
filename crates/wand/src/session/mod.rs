pub mod account;
mod api;
mod handoff;
mod vault;

use std::{
    fmt,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use blocking::unblock;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::transport::Transport;

const CLIENT_ID: &str = "overlay";
// The client Wand's own sign-in names.
const WAND_CLIENT_ID: &str = "infinity";
const VAULT: &str = "session.bin";
// Refresh with under a day left, so a running app does not hit expiry mid-use.
const REFRESH_MARGIN: u64 = 86_400;

#[derive(Default, Serialize, Deserialize)]
pub struct Session {
    access_token: String,
    refresh_token: String,
    expires_at: u64,
    // 0 in a file from before it was kept: refreshed once.
    #[serde(default)]
    refresh_at: u64,
    // The API refused the access token before its expiry: the next connect refreshes it.
    #[serde(skip)]
    rejected: AtomicBool,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session(<redacted>)")
    }
}

#[derive(Clone, Copy)]
pub enum Source {
    Restored,
    Refreshed,
    Wand,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

#[derive(Deserialize)]
struct Login {
    access_token: String,
}

#[derive(Deserialize)]
struct Token {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}

impl TryFrom<Token> for Session {
    type Error = anyhow::Error;

    fn try_from(t: Token) -> Result<Self> {
        let now = now();
        let expires_at = now.checked_add(t.expires_in).context("token expiry out of range")?;
        // Short-lived tokens refresh at half-life so a just-refreshed session does not loop on every call.
        let margin = REFRESH_MARGIN.min(t.expires_in / 2);
        Ok(Self {
            access_token: t.access_token,
            refresh_token: t.refresh_token,
            expires_at,
            refresh_at: expires_at.saturating_sub(margin),
            rejected: AtomicBool::default(),
        })
    }
}

/// Stored session, refreshed when close to expiry or `refresh`; a new one from Wand only when there is none or it was revoked.
pub async fn connect(t: &Transport, data_dir: PathBuf, refresh: bool) -> Result<(Session, Source)> {
    let stored = {
        let vault = data_dir.join(VAULT);
        unblock(move || vault::load(&vault)).await
    };
    let (session, source) = match stored {
        Some(s) if !refresh && !s.needs_refresh() => return Ok((s, Source::Restored)),
        Some(s) => match s.refresh(t).await {
            Ok(s) => (s, Source::Refreshed),
            // Network errors must not burn a new Wand handoff; only a rejected refresh token does.
            Err(e) if api::is_rejected(&e) => (from_wand(t).await?, Source::Wand),
            Err(e) => return Err(e),
        },
        None => (from_wand(t).await?, Source::Wand),
    };
    Ok((keep(data_dir, session, source).await, source))
}

/// A failed save keeps the session usable for this run; the next start falls back to Wand.
async fn keep(data_dir: PathBuf, session: Session, source: Source) -> Session {
    let (session, saved) = unblock(move || {
        // The kept name may be another account's.
        if matches!(source, Source::Wand) {
            account::forget(&data_dir);
        }
        let saved = vault::save(&data_dir.join(VAULT), &session);
        (session, saved)
    })
    .await;
    if let Err(e) = saved {
        log::warn!("session not saved: {e:#}");
    }
    session
}

async fn from_wand(t: &Transport) -> Result<Session> {
    let wand = unblock(handoff::read).await?;
    sign_in(t, wand.expose()).await
}

/// The account's own sign-in, kept as a new session; `turnstile` is a token from `Transport::challenge`.
pub async fn log_in(t: &Transport, data_dir: PathBuf, username: &str, password: &str, turnstile: &str) -> Result<Session> {
    let form = [
        ("grant_type", "app_password"),
        ("client_id", WAND_CLIENT_ID),
        ("username", username),
        ("password", password),
        ("turnstile_token", turnstile),
    ];
    let Login { access_token } = api::call(t, "POST", "/auth/token", None, Some(&form), 200).await.map_err(api::refused)?;
    let session = sign_in(t, &access_token).await;
    // Only the exchange needed it.
    if let Err(e) = api::revoke(t, &access_token).await {
        log::warn!("sign-in token not revoked: {e:#}");
    }
    Ok(keep(data_dir, session?, Source::Wand).await)
}

/// A token of Wand's client only mints the overlay code; the resulting session is Impulse's own.
async fn sign_in(t: &Transport, access_token: &str) -> Result<Session> {
    let Code { code } = api::call(t, "POST", "/v3/auth/overlay_code", Some(access_token), None, 201).await?;
    let form = [("grant_type", "tiny_code"), ("code", code.as_str()), ("client_id", CLIENT_ID)];
    let token: Token = api::call(t, "POST", "/auth/token", None, Some(&form), 200).await.context("exchange Wand sign-in code")?;
    token.try_into()
}

impl Session {
    pub fn expires_in(&self) -> Duration {
        Duration::from_secs(self.expires_at.saturating_sub(now()))
    }

    async fn refresh(&self, t: &Transport) -> Result<Self> {
        let form = [("grant_type", "refresh_token"), ("refresh_token", self.refresh_token.as_str()), ("client_id", CLIENT_ID)];
        let token: Token = api::call(t, "POST", "/auth/token", None, Some(&form), 200).await.context("refresh ASCEND session")?;
        token.try_into()
    }

    /// Authorized GET of a JSON resource.
    pub async fn get<T: DeserializeOwned>(&self, t: &Transport, path: &str) -> Result<T> {
        let got = api::call(t, "GET", path, Some(&self.access_token), None, 200).await;
        if got.as_ref().is_err_and(api::is_unauthorized) {
            self.rejected.store(true, Ordering::Relaxed);
        }
        got
    }

    pub fn needs_refresh(&self) -> bool {
        self.rejected.load(Ordering::Relaxed) || now() >= self.refresh_at
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lasting(expires_in: u64) -> Result<Session> {
        Session::try_from(Token { access_token: "a".into(), refresh_token: "r".into(), expires_in })
    }

    #[tokio::test]
    #[ignore = "signs in for real through the bridge; needs IMPULSE_E2E_LOGIN and IMPULSE_E2E_PASSWORD (a Cloudflare click may be asked)"]
    async fn the_form_signs_in_through_the_bridge() {
        let var = |name| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
        let dir = std::env::temp_dir().join(format!("impulse-login-test-{}", std::process::id()));
        let transport = Transport::spawn(dir.clone()).unwrap();
        let turnstile = transport.challenge(|| println!("Cloudflare asks for a click")).await.unwrap();
        let session = log_in(&transport, dir, &var("IMPULSE_E2E_LOGIN"), &var("IMPULSE_E2E_PASSWORD"), &turnstile).await.unwrap();
        println!("signed in, the session lasts {} s", session.expires_in().as_secs());
    }

    #[test]
    fn debug_is_redacted() {
        let session =
            Session { access_token: "secret-access".to_owned(), refresh_token: "secret-refresh".to_owned(), ..Session::default() };
        assert_eq!(format!("{session:?}"), "Session(<redacted>)");
    }

    #[test]
    fn overflowing_expires_in_fails_instead_of_wrapping() {
        assert!(lasting(u64::MAX).is_err());
    }

    #[test]
    fn a_session_refreshes_once_rejected_past_its_margin_or_from_an_older_file() {
        let fresh = lasting(30 * REFRESH_MARGIN).unwrap();
        assert!(!fresh.needs_refresh());
        fresh.rejected.store(true, Ordering::Relaxed);
        assert!(fresh.needs_refresh());
        assert!(!lasting(3600).unwrap().needs_refresh(), "a short one at half its life");
        assert!(Session::default().needs_refresh());
    }
}
