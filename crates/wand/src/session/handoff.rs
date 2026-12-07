//! Wand's own access token extracted from its localStorage store; stays inside `session`.

use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow};
use model::{Failure, FailureKind};
use serde_json::Value;

use crate::{
    store,
    texts::{NOT_INSTALLED, SIGNED_OUT, text},
};

pub(super) struct WandToken {
    access_token: String,
}

impl WandToken {
    pub(super) fn expose(&self) -> &str {
        &self.access_token
    }
}

impl fmt::Debug for WandToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WandToken(<redacted>)")
    }
}

/// Reads Wand's access token from an in-memory snapshot of its localStorage leveldb (blocking).
pub(super) fn read() -> Result<WandToken> {
    let found: Vec<_> = store::global_stores()?.iter().filter_map(token).collect();
    if found.is_empty() && !store::has_profile() {
        let missing = Failure::new(FailureKind::SignedOut).saying(text(NOT_INSTALLED));
        return Err(anyhow!("Wand has no profile on this PC").context(missing));
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    newest(found, now)
}

fn signed_out() -> Failure {
    Failure::new(FailureKind::SignedOut).saying(text(SIGNED_OUT))
}

fn newest(found: Vec<(f64, String)>, now: f64) -> Result<WandToken> {
    let (expires_at, access_token) =
        found.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).context("Wand session not found").context(signed_out())?;
    if expires_at <= now {
        return Err(anyhow!("Wand session expired").context(signed_out()));
    }
    Ok(WandToken { access_token })
}

fn token(store: &Value) -> Option<(f64, String)> {
    let token = &store["token"];
    token["expiresAt"].as_f64().zip(token["accessToken"].as_str()).map(|(at, t)| (at, t.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_newest_expiry() {
        let found = vec![(100.0, "old".to_owned()), (300.0, "new".to_owned()), (200.0, "mid".to_owned())];
        assert_eq!(newest(found, 50.0).unwrap().expose(), "new");
    }

    #[test]
    fn rejects_expired_and_missing() {
        let expired = Failure::from(newest(vec![(100.0, "old".to_owned())], 100.0).unwrap_err());
        assert_eq!((expired.kind, expired.detail.as_str()), (FailureKind::SignedOut, "SignedOut: Wand session expired"));
        let missing = Failure::from(newest(vec![], 0.0).unwrap_err());
        assert_eq!((missing.kind, missing.detail.as_str()), (FailureKind::SignedOut, "SignedOut: Wand session not found"));
    }

    #[test]
    fn debug_is_redacted() {
        let token = WandToken { access_token: "secret-value".to_owned() };
        assert!(!format!("{token:?}").contains("secret-value"));
    }
}
