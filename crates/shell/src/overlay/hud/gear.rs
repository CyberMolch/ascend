//! The cog at the HUD's bottom right: the overlay's hotkeys, bound without leaving the game; the OVERLAY tab has them
//! too.

use gpui_kit::{App, Entity, IntoElement, base::Align, component::v_flex, prelude::*, px};
use tweak_ui::widgets::{Side, popover};

use super::EDGE;
use crate::{
    hotkeys::Hotkeys,
    overlay::{
        Layer,
        caps::{KeyCap, spec},
        docks::{bar_button, bar_slot},
        settings::ROWS,
    },
    trainer::Trainers,
    ui::{
        assets::Icon,
        key,
        menu::{menu_row, menu_title},
        text::t,
    },
};

pub(super) struct Gear([Entity<KeyCap>; ROWS.len()]);

impl Gear {
    pub fn new(layer: &Entity<Layer>, hotkeys: &Entity<Hotkeys>, trainers: &Entity<Trainers>, cx: &mut App) -> Self {
        Self(ROWS.map(|(slot, _)| KeyCap::make(slot, true, layer, hotkeys, trainers, cx)))
    }

    pub fn view(&self, cx: &App) -> impl IntoElement {
        let name = t(cx, key::OVERLAY_SETTINGS);
        let caps = self.0.clone();
        let menu = popover(name.clone(), bar_button("hud-gear", name, Icon::Settings, cx), move |_, _, cx| {
            let rows = ROWS.into_iter().enumerate().zip(caps).map(|((at, (slot, _)), cap)| {
                let name = spec(slot).2;
                menu_row(("hud-gear-name", at), t(cx, name), cap, cx)
            });
            v_flex().child(menu_title(key::OVERLAY_SETTINGS, cx)).children(rows)
        })
        .side(Side::Top)
        .align(Align::End);
        // Occluding, so a dock under it does not take its press.
        bar_slot(false, cx).occlude().absolute().right(px(EDGE)).bottom(px(EDGE)).child(menu)
    }
}
