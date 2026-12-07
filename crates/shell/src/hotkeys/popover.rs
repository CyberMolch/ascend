//! What stands over a slot's cap while it is bound: the keys that end the binding, or the chord another hotkey holds.

use client::{
    bindings::{Clash, Resolution},
    library::GameId,
};
use gpui_kit::{AnyElement, App, Div, Entity, KeyBinding, MouseButton, Stateful, actions, component::h_flex, prelude::*, px, relative};
use i18n::{Arg, Key};
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Size, Variant, button, overlay, pop, text},
};

use super::{Hotkeys, clash::Conflict};
use crate::ui::{
    key,
    text::{t, tf},
};

actions!(hotkeys, [DismissConflict]);

const CONTEXT: &str = "Conflict";
/// A definite width: text that wraps inside an absolute box with no width is measured against its cap and breaks per letter.
const QUESTION_WIDTH: f32 = 300.;

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", DismissConflict, Some(CONTEXT))]);
}

/// Over the cap of a slot: the question about the chord just pressed, or while `binding` the keys that end it.
pub fn popover(hotkeys: &Entity<Hotkeys>, game: &GameId, cheat: &str, slot: usize, binding: bool, cx: &App) -> Option<AnyElement> {
    let tk = tokens(cx);
    let frame = pop(cx)
        .id(("popover", slot))
        .occlude()
        .absolute()
        .bottom(relative(1.))
        .right_0()
        .mb(tk.u(1.5))
        .px(tk.u(2.5))
        .py(tk.u(2.))
        .flex()
        .flex_col()
        .gap(tk.u(2.));
    let popover = match hotkeys.read(cx).conflict_at(game, cheat, slot) {
        Some(asked) => question(frame, hotkeys, asked, cx).into_any_element(),
        None if binding => frame
            .child(text(Text::Tag, t(cx, key::HOTKEYS_BIND_HINT), cx).text_color(tk.color.text_3).whitespace_nowrap())
            .into_any_element(),
        None => return None,
    };
    Some(overlay(popover).into_any_element())
}

/// The chord and who holds it over what may be done: the overlay's key cannot be taken, a slot of the cheat itself cannot be kept.
fn question(frame: Stateful<Div>, hotkeys: &Entity<Hotkeys>, asked: &Conflict, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let keys = Arg::Str(&asked.keys);
    let (msg, keep, rebind) = match &asked.clash {
        Clash::Reserved => (tf(cx, key::HOTKEYS_CLASH_OVERLAY, &[("keys", keys)]), false, false),
        Clash::Slots { keep, .. } => (tf(cx, key::HOTKEYS_CLASH, &[("keys", keys), ("name", Arg::Str(&asked.names))]), *keep, true),
    };
    let dismiss = hotkeys.clone();
    let answers = h_flex()
        .gap(tk.u(2.))
        .justify_end()
        .when(keep, |row| row.child(answer("keep", key::HOTKEYS_KEEP, Resolution::Keep, hotkeys, cx)))
        .when(rebind, |row| row.child(answer("rebind", key::HOTKEYS_REBIND, Resolution::Take, hotkeys, cx)));
    // Grows to the left of its cap: a long list of holders wraps instead of leaving the window.
    frame
        .w(px(QUESTION_WIDTH))
        .key_context(CONTEXT)
        .track_focus(hotkeys.read(cx).focus())
        .on_action(move |_: &DismissConflict, window, cx| dismiss.update(cx, |hotkeys, cx| hotkeys.dismiss(window, cx)))
        .child(text(Text::Meta, msg, cx).text_color(tk.color.text_2))
        .when(rebind, |frame| frame.child(answers))
}

/// Mouse down, not click: the cap's press-outside handler runs first and a click would find the question gone.
fn answer(id: &'static str, label: Key, resolution: Resolution, hotkeys: &Entity<Hotkeys>, cx: &App) -> Stateful<Div> {
    let hotkeys = hotkeys.clone();
    let role = match resolution {
        Resolution::Take => Role::Accent,
        Resolution::Keep => Role::Neutral,
    };
    button(id, t(cx, label), Variant::Outline, role, Size::Sm, cx).on_mouse_down(MouseButton::Left, move |_, window, cx| {
        // The question's box would take the focus on this press, right after the answer gave it back.
        window.prevent_default();
        hotkeys.update(cx, |hotkeys, cx| hotkeys.answer(resolution, window, cx));
    })
}
