//! The control center's cards: a glyph in its well, a name and what the card leads to, then what it shows.

use gpui_kit::{
    App, Div, Hsla, IntoElement, Role as Aria, SharedString, Stateful,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{badge, control, icon, panel, text},
};

use crate::ui::assets::Icon;

/// A card's glyph in a square well, `side` px.
pub fn well(glyph: Icon, side: f32, ink: Hsla, cx: &App) -> Div {
    let tk = tokens(cx);
    div().size(px(side)).flex_none().flex().items_center().justify_center().rounded(tk.radius(Radius::Lg)).bg(tk.color.sunken).child(icon(
        glyph.path(),
        side * 0.46,
        ink,
    ))
}

/// The card's face and words; `trail` is what it shows at its end. A whole card is one button: the caller adds
/// `on_press`, and a control in `trail` stops its press there.
pub fn card(id: &'static str, glyph: Icon, name: SharedString, about: SharedString, trail: impl IntoElement, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .gap(tk.u(1.))
        .child(text(Text::Title, name.clone(), cx).text_color(tk.color.text_1))
        .child(text(Text::Hint, about, cx).text_color(tk.color.text_3));
    let face = panel(cx)
        .id(id)
        .flex_1()
        .min_w_0()
        .min_h(px(96.))
        .flex()
        .items_center()
        .gap(tk.u(4.))
        .px(tk.u(4.5))
        .py(tk.u(3.5))
        .child(well(glyph, 52., tk.color.text_2, cx))
        .child(words)
        .child(h_flex().flex_none().gap(tk.u(2.5)).child(trail));
    control(face, Aria::Button, name, cx).cursor_pointer()
}

/// A card that opens something: its badge, then the chevron.
pub fn leads(badge_of: Option<(SharedString, Role)>, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    h_flex().gap(tk.u(3.)).children(badge_of.map(|(said, role)| badge(said, role, cx))).child(icon(
        Icon::ChevronRight.path(),
        16.,
        tk.color.text_3,
    ))
}
