//! The user's groups and icons: the pickers of a pin's group and icon, the dialogs that make or change a group or a
//! category.

mod category;
mod editor;
mod group_picker;
mod icon_picker;

use client::map::state::PALETTE;
use gpui_kit::{App, Context, Div, IntoElement, SharedString, Stateful, component::h_flex, div, prelude::*, rgb};
use tweak_ui::{
    tokens,
    widgets::{Press, swatch},
};

pub use category::CategoryEditor;
pub use editor::GroupEditor;
pub use group_picker::GroupPicker;
pub use icon_picker::{IconPicker, named as icon_name};

/// What a group's or an icon's select shows: its mark, then its name cut to fit.
pub fn worn(mark: impl IntoElement, name: SharedString, cx: &App) -> Div {
    h_flex().gap(tokens(cx).u(2.)).child(mark).child(div().flex_1().min_w_0().truncate().child(name))
}

/// The palette's swatches, `chosen` lit; a press gives its color to `pick`.
pub fn swatches<V: 'static>(
    id: &'static str,
    chosen: Option<u32>,
    pick: impl Fn(&mut V, u32, &mut Context<V>) + Clone + 'static,
    cx: &Context<V>,
) -> Vec<Stateful<Div>> {
    let swatch_of = |(slot, &hex): (usize, &u32)| {
        let pick = pick.clone();
        swatch((id, slot), format!("#{hex:06X}"), rgb(hex), chosen == Some(hex), cx)
            .on_press(cx.listener(move |view, _, _, cx| pick(view, hex, cx)))
    };
    PALETTE.iter().enumerate().map(swatch_of).collect()
}
