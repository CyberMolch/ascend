//! The MODS dock's body, drawn cached: the map and minimap docks redraw the `Hud` as they move, and the cheat list
//! would be made again with it.

use gpui_kit::{Context, Entity, IntoElement, Render, Window, component::scroll::ScrollableElement, div, prelude::*};
use tweak_ui::tokens;

use super::MODS;
use crate::cheats::CheatList;

pub struct Mods(pub Entity<CheatList>);

impl Render for Mods {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().id(MODS).size_full().p(tokens(cx).u(4.)).overflow_y_scrollbar().child(self.0.clone())
    }
}
