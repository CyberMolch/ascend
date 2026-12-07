//! A corner menu's parts, the map's and the HUD's: a section's title, a row with a name and its control.

use gpui_kit::{App, Div, ElementId, IntoElement, SharedString, Stateful, component::h_flex, prelude::*, px};
use i18n::Key;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Size, Variant, caption, clipped, icon, pressable, text},
};

use super::{assets::Icon, text::t};

pub fn menu_title(label: Key, cx: &App) -> impl IntoElement + use<> {
    let tk = tokens(cx);
    text(Text::Eyebrow, t(cx, label), cx).px(tk.u(2.5)).pt(tk.u(2.)).pb(tk.u(1.)).text_color(tk.color.text_3)
}

/// A way to make something, under a list: a row of the list's inset under a plus, its words cut where they do not fit.
pub fn menu_add(id: &'static str, name: SharedString, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    pressable(id, name.clone(), Variant::Ghost, Role::Neutral, Size::Sm, cx)
        .w_full()
        .justify_start()
        .px(tk.u(2.5))
        .gap(tk.u(2.5))
        .child(icon(Icon::Plus.path(), 12., tk.color.text_3))
        .child(caption((ElementId::from(id), "label"), name, Size::Sm, cx).min_w_0())
}

/// A name, cut where it does not fit, then its control.
pub fn menu_row(id: impl Into<ElementId>, name: SharedString, control: impl IntoElement, cx: &App) -> Div {
    let tk = tokens(cx);
    h_flex()
        .h(px(30.))
        .px(tk.u(2.5))
        .gap(tk.u(2.5))
        .justify_between()
        .child(clipped(id, Text::Name, name).min_w_0().text_color(tk.color.text_2))
        .child(control)
}
