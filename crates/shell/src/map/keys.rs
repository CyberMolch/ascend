//! The map's keys, fixed: Escape, Ctrl+F and Ctrl+B anywhere in it; zoom, pan, follow, found, teleport and the card's
//! media (Shift with the left and right arrows) while the map itself has focus.

use gpui_kit::{App, KeyBinding, actions};

actions!(
    map_view,
    [
        CloseMap,
        FindPlace,
        ToggleSidebar,
        ZoomIn,
        ZoomOut,
        PanLeft,
        PanRight,
        PanUp,
        PanDown,
        Follow,
        MarkFound,
        TeleportSelected,
        PreviousMedia,
        NextMedia
    ]
);

pub const CONTEXT: &str = "MapView";
// Keys that would type into the search field act only while the map itself has focus.
pub const STAGE: &str = "MapStage";

pub fn bind_keys(cx: &mut App) {
    let stage = Some(STAGE);
    cx.bind_keys([
        KeyBinding::new("escape", CloseMap, Some(CONTEXT)),
        KeyBinding::new("ctrl-f", FindPlace, Some(CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleSidebar, Some(CONTEXT)),
        KeyBinding::new("=", ZoomIn, stage),
        KeyBinding::new("+", ZoomIn, stage),
        KeyBinding::new("-", ZoomOut, stage),
        KeyBinding::new("left", PanLeft, stage),
        KeyBinding::new("right", PanRight, stage),
        KeyBinding::new("up", PanUp, stage),
        KeyBinding::new("down", PanDown, stage),
        KeyBinding::new("f", Follow, stage),
        KeyBinding::new("m", MarkFound, stage),
        KeyBinding::new("t", TeleportSelected, stage),
        KeyBinding::new("shift-left", PreviousMedia, stage),
        KeyBinding::new("shift-right", NextMedia, stage),
    ]);
}
