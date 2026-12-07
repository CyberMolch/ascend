use std::path::PathBuf;

use super::{
    App,
    registry::{self, LOCAL_MACHINE, View},
};

pub const CLIENT: &str = "GalaxyClient.exe";

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())
}

/// GOG Galaxy's folder from its registry entry, when its client is there.
pub fn launcher() -> Option<PathBuf> {
    let dir = PathBuf::from(registry::value(LOCAL_MACHINE, r"SOFTWARE\GOG.com\GalaxyClient\paths", "client", View::Wow32)?);
    dir.join(CLIENT).is_file().then_some(dir)
}

// Galaxy and offline installers both register here, so the Galaxy client is not required.
pub fn apps() -> Vec<App> {
    registry::children(LOCAL_MACHINE, r"SOFTWARE\GOG.com\Games", View::Wow32)
        .into_iter()
        .filter_map(|(_, key)| {
            let id: u64 = registry::string(&key, "gameID")?.parse().ok()?;
            let app = App::new(format!("gog:{id}"), registry::string(&key, "path")?.into());
            Some(app.named(registry::string(&key, "gameName").as_deref()))
        })
        .collect()
}
