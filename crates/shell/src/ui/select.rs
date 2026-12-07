//! A select's trigger for the kit's `Dropdown`, as every field of Settings is: darkened a little.

use gpui_kit::{App, Div, ElementId, IntoElement, Stateful, Styled};
use tweak_ui::widgets::select;

use super::input::tint;

pub fn select_face(id: impl Into<ElementId>, label: impl IntoElement, cx: &App) -> Stateful<Div> {
    select(id, label, cx).bg(tint(cx))
}
