//! The navigation under the title bar: the control center and the library are the page's two views; plugins and the
//! settings open their dialog at their tab.

use gpui_kit::{App, Context, Div, IntoElement, SharedString, Stateful, Window, component::h_flex, prelude::*};
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{Press, Size, Variant, anchor, icon, pressable, text},
};

use super::Page;
use crate::{
    settings::Tab,
    ui::{anchor, assets::Icon, key, text::t},
};

/// What the page shows under the navigation.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum View {
    /// The overview: a session's start, the slices' cards and the games as tiles.
    #[default]
    Control,
    /// The game list and the open game's pane: Impulse's page.
    Library,
}

impl Page {
    pub(super) fn show(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        cx.notify();
    }

    /// SETTINGS at `tab`, or where it was left.
    fn open_settings(&mut self, tab: Option<Tab>, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_view.update(cx, |view, cx| match tab {
            Some(tab) => view.open_at(tab, window, cx),
            None => view.open(window, cx),
        });
    }
}

pub fn nav(view: View, cx: &mut Context<Page>) -> impl IntoElement {
    let tk = tokens(cx);
    let control = entry("nav-control", Icon::Grid, t(cx, key::NAV_CONTROL), view == View::Control, cx)
        .on_press(cx.listener(|page, _, _, cx| page.show(View::Control, cx)));
    let library = entry("nav-library", Icon::Gamepad, t(cx, key::NAV_LIBRARY), view == View::Library, cx)
        .on_press(cx.listener(|page, _, _, cx| page.show(View::Library, cx)));
    let plugins = entry("nav-plugins", Icon::Puzzle, t(cx, key::NAV_PLUGINS), false, cx)
        .on_press(cx.listener(|page, _, window, cx| page.open_settings(Some(Tab::Plugins), window, cx)));
    let settings = entry("nav-settings", Icon::Settings, t(cx, key::SETTINGS), false, cx)
        .on_press(cx.listener(|page, _, window, cx| page.open_settings(None, window, cx)));
    h_flex()
        .flex_none()
        .justify_center()
        .gap(tk.u(3.))
        .pt(tk.u(3.))
        .pb(tk.u(1.))
        .child(control)
        .child(library)
        .child(plugins)
        .child(anchor(anchor::SETTINGS, settings))
}

/// An entry: its glyph and name, solid in the accent where the page is.
fn entry(id: &'static str, glyph: Icon, name: SharedString, current: bool, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let (variant, role, ink) = match current {
        true => (Variant::Solid, Role::Accent, tk.color.accent.fg),
        false => (Variant::Soft, Role::Neutral, tk.color.text_1),
    };
    pressable(id, name.clone(), variant, role, Size::Lg, cx)
        .px(tk.u(5.))
        .gap(tk.u(2.5))
        .rounded(tk.radius(Radius::Lg))
        .child(icon(glyph.path(), 17., ink))
        .child(text(Text::Name, name, cx).text_color(ink))
}
