//! A game's trainer releases, as the menu that picks one lists them.

use anyhow::Result;
use serde::Deserialize;
use serde_json::Value;

use super::text;
use crate::{safe_id, session::Session, transport::Transport};

/// The game's releases that were published, newest first (at most `RELEASES`).
pub async fn history(session: &Session, t: &Transport, game_id: &str) -> Result<Vec<model::TrainerVersion>> {
    anyhow::ensure!(safe_id(game_id), "unusable game id");
    let rows: Vec<Value> = session.get(t, &format!("/v3/games/{game_id}/trainers")).await?;
    Ok(releases(rows))
}

/// A row we cannot read is skipped, not the list.
fn releases(rows: Vec<Value>) -> Vec<model::TrainerVersion> {
    let rows = rows.into_iter().filter_map(|row| serde_json::from_value::<Release>(row).ok());
    let mut versions: Vec<_> = rows.filter_map(Release::into_model).collect();
    // ISO dates sort the same way as text.
    versions.sort_by(|a, b| b.released.cmp(&a.released));
    versions.truncate(RELEASES);
    versions
}

/// More than a game's history has had; the list is remote data.
const RELEASES: usize = 100;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    id: Value,
    #[serde(default)]
    cheat_count: u32,
    #[serde(default)]
    supported_versions: Vec<u32>,
    released_at: Option<String>,
}

impl Release {
    /// Without an id fit for a path, or without a date (not released), it is none.
    fn into_model(self) -> Option<model::TrainerVersion> {
        let id = text(&self.id).filter(|id| safe_id(id))?;
        let released = self.released_at.filter(|date| !date.is_empty())?;
        Some(model::TrainerVersion { id, released: Some(released), cheats: self.cheat_count, builds: self.supported_versions })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_needs_a_date_and_an_id_fit_for_a_path_and_a_bad_row_leaves_the_rest() {
        let rows: Vec<Value> = serde_json::from_str(
            r#"[
            {"id": 41, "releasedAt": "2025-01-01T00:00:00Z"},
            {"id": "abc-1", "cheatCount": 12, "supportedVersions": [7, 8], "releasedAt": "2026-03-01T10:00:00Z"},
            {"id": "no-date", "releasedAt": null},
            {"id": "bad-date", "releasedAt": 42},
            {"id": "../x", "releasedAt": "2026-01-01T00:00:00Z"},
            {"id": {"a": 1}, "releasedAt": "2026-01-01T00:00:00Z"}
        ]"#,
        )
        .unwrap();
        let versions = releases(rows);
        assert_eq!(versions.iter().map(|version| version.id.as_str()).collect::<Vec<_>>(), ["abc-1", "41"], "newest first");
        assert_eq!((versions[0].cheats, versions[0].builds.clone()), (12, vec![7, 8]));
    }
}
