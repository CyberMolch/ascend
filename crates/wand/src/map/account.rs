//! What the user's account keeps of a map: the pins found and the user's own. Asked each time, never kept on disk.

use std::collections::HashSet;

use anyhow::{Context, Result, anyhow, ensure};
use model::{AccountMap, AccountPin};
use serde::Deserialize;
use serde_json::value::RawValue;

use super::parse::{Collection, Coords, Feature, Geometry, features, point, rgb};
use crate::{or_default, safe_id, session::Session, transport::Transport};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    pinnable_id: Option<String>,
    #[serde(default)]
    found: bool,
    pinnable_type: Option<String>,
}

#[derive(Deserialize)]
struct Own<'a> {
    #[serde(borrow, default, deserialize_with = "or_default")]
    geojson: Collection<'a>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnPin {
    external_id: Option<String>,
    title: Option<String>,
    description: Option<String>,
    color: Option<String>,
    game_coords: Option<Coords>,
}

pub async fn account(session: &Session, t: &Transport, id: &str) -> Result<AccountMap> {
    ensure!(safe_id(id), "invalid map id");
    let (found, pins) = (format!("/v3/game_map/{id}/user-pin-statuses"), format!("/v3/game_maps/{id}/user"));
    let (statuses, own) = futures::try_join!(session.get::<Vec<Box<RawValue>>>(t, &found), session.get::<Box<RawValue>>(t, &pins))?;
    read(&statuses, own.get()).with_context(|| format!("GET {pins}: HTTP 200"))
}

// Ids are remote: one that could not be a pin's is dropped with its record, as is a malformed record.
fn read(statuses: &[Box<RawValue>], own: &str) -> Result<AccountMap> {
    // Serde's words may quote the body.
    let Own { geojson } = serde_json::from_str(own).map_err(|_| anyhow!("unexpected format of the user's pins"))?;
    let mut found = Vec::new();
    let mut mine = HashSet::new();
    let statuses = statuses.iter().filter_map(|status| serde_json::from_str::<Status>(status.get()).ok());
    for status in statuses.filter(|status| status.found) {
        let Some(id) = status.pinnable_id.filter(|id| safe_id(id)) else { continue };
        match status.pinnable_type.as_deref() {
            Some("pin") => found.push(id),
            Some("user_pin") => _ = mine.insert(id),
            _ => {}
        }
    }
    let pins = features::<OwnPin>(geojson)
        .filter_map(|Feature { geometry, properties: p }| {
            let Geometry::Point(at) = geometry else { return None };
            let id = p.external_id.filter(|id| safe_id(id))?;
            // A pin made in the game lies at [0, 0]: its game coordinates place it.
            let at = (at.get(..2) != Some(&[0., 0.][..])).then(|| point(&at)).flatten();
            let position = p.game_coords.as_ref().map(Coords::position);
            (at.is_some() || position.is_some()).then(|| AccountPin {
                found: mine.contains(&id),
                id,
                at,
                position,
                name: p.title.unwrap_or_default(),
                description: p.description.unwrap_or_default(),
                color: p.color.as_deref().and_then(rgb),
            })
        })
        .collect();
    Ok(AccountMap { found, pins })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn statuses(json: serde_json::Value) -> Vec<Box<RawValue>> {
        serde_json::from_str(&json.to_string()).unwrap()
    }

    #[tokio::test]
    #[ignore = "asks the account for real, signed in from Wand; needs IMPULSE_E2E_MAPS (map ids, comma-separated)"]
    async fn the_account_answers_for_its_maps() {
        let dir = std::env::temp_dir().join(format!("impulse-account-test-{}", std::process::id()));
        let transport = Transport::spawn(dir.clone()).unwrap();
        let (session, _) = crate::session::connect(&transport, dir, false).await.unwrap();
        for id in std::env::var("IMPULSE_E2E_MAPS").expect("IMPULSE_E2E_MAPS is not set").split(',') {
            match account(&session, &transport, id).await {
                Ok(map) => {
                    let placed = map.pins.iter().filter(|pin| pin.at.is_some()).count();
                    println!("{id}: {} found, {} own pins ({placed} on the plane)", map.found.len(), map.pins.len());
                }
                Err(e) => println!("{id}: {e:#}"),
            }
        }
    }

    #[test]
    fn found_pins_split_by_kind_and_bad_ids_are_dropped() {
        let statuses = statuses(serde_json::json!([
            {"pinnableId": "p1", "found": true, "pinnableType": "pin"},
            {"pinnableId": "p2", "found": false, "pinnableType": "pin"},
            {"pinnableId": "../p3", "found": true, "pinnableType": "pin"},
            {"pinnableId": "u1", "found": true, "pinnableType": "user_pin"},
            {"pinnableId": "x1", "found": true, "pinnableType": "region"},
            {"pinnableId": 7, "found": true, "pinnableType": "pin"},
            {"found": true, "pinnableType": "pin"}
        ]));
        let own = r##"{"geojson": {"features": [
            {"geometry": {"type": "Point", "coordinates": [0, 0]}, "properties": {"externalId": "u1", "title": "Cache", "color": "#ff0000", "gameCoords": {"x": 1, "y": 2, "z": 3}}},
            {"geometry": {"type": "Point", "coordinates": [10, 20]}, "properties": {"externalId": "u2", "description": "**note**", "color": "red"}},
            {"geometry": {"type": "Point", "coordinates": [0, 0]}, "properties": {"externalId": "u3"}},
            {"geometry": {"type": "Point", "coordinates": [1, 1]}, "properties": {"externalId": "bad id"}},
            {"geometry": {"type": "Polygon", "coordinates": []}, "properties": {"externalId": "u4"}},
            {"broken": true}
        ]}}"##;
        let map = read(&statuses, own).unwrap();
        assert_eq!(map.found, ["p1"]);
        let [cache, note] = &map.pins[..] else { panic!("two pins, got {}", map.pins.len()) };
        assert_eq!((cache.id.as_str(), cache.name.as_str(), cache.found), ("u1", "Cache", true));
        assert_eq!((cache.at, cache.position, cache.color), (None, Some([1., 2., 3.]), Some(0xFF0000)));
        assert_eq!((note.id.as_str(), note.description.as_str(), note.found, note.color), ("u2", "**note**", false, None));
        assert!(note.at.is_some_and(|at| at.x > 0.5 && at.y < 0.5));
    }

    #[test]
    fn no_pins_of_the_users_is_an_empty_list() {
        let map = read(&[], r#"{"geojson": null}"#).unwrap();
        assert!(map.found.is_empty() && map.pins.is_empty());
        let err = read(&[], r#""S3CRET""#).unwrap_err();
        assert!(!format!("{err:#}").contains("S3CRET"), "no body in the log");
    }
}
