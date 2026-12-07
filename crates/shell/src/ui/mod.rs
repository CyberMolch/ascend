//! What every slice draws with: the texts, the inputs, the dialog, the icons and the art cache. Colors, type and the
//! widgets are the kit's.

use gpui_kit::{App, Div, ElementId, Global, SharedString, Stateful, Styled, px};
use tweak_ui::{
    Role, tokens,
    widgets::{Size, Variant, pressable},
};

pub mod anchor;
pub mod art;
pub mod assets;
pub mod dialog;
pub mod flash;
pub mod fonts;
pub mod input;
pub mod key;
pub mod menu;
pub mod select;
pub mod text;

/// Set by `Settings` on each change of the look or the language: what a cache of drawn text observes.
pub struct Look;

impl Global for Look {}

/// A status bar button: a ghost one, as low as the bar's text.
pub fn status_button(id: impl Into<ElementId>, name: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    pressable(id, name, Variant::Ghost, Role::Neutral, Size::Sm, cx).h(px(22.)).px(tokens(cx).u(1.5))
}
