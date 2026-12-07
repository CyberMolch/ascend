//! A hotkey's cap, the OVERLAY tab's, the HUD cog's and the map's: the key, PRESS KEYS while it is being bound, a press binds it. A
//! chord the overlay, another extra or a cheat holds is refused: the old key stays.

use gpui_kit::{AnyView, App, AppContext as _, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use i18n::Key as Message;
use keyhook::{Key, Outcome};
use model::Chord;
use tweak_ui::{
    tokens,
    widgets::{Press, keycap_button},
};

use super::{Layer, Slot, keys};
use crate::{
    hotkeys::{Hotkeys, Target},
    trainer::Trainers,
    ui::{key, text::t},
};

pub struct KeyCap {
    layer: Entity<Layer>,
    hotkeys: Entity<Hotkeys>,
    trainers: Entity<Trainers>,
    // `None`: the overlay's own.
    slot: Option<Slot>,
    small: bool,
}

impl KeyCap {
    /// `small`: the kit's own size, as a menu's keycaps; else a Settings row's.
    pub(super) fn make(
        slot: Option<Slot>,
        small: bool,
        layer: &Entity<Layer>,
        hotkeys: &Entity<Hotkeys>,
        trainers: &Entity<Trainers>,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| {
            cx.observe(layer, |_, _, cx| cx.notify()).detach();
            cx.observe(hotkeys, |_, _, cx| cx.notify()).detach();
            Self { layer: layer.clone(), hotkeys: hotkeys.clone(), trainers: trainers.clone(), slot, small }
        })
    }

    fn bind(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = spec(self.slot).0;
        let Some(outcome) = self.hotkeys.update(cx, |hotkeys, cx| hotkeys.capture(target, window, cx)) else { return };
        cx.spawn(async move |cap, cx| {
            let Ok(outcome) = outcome.await else { return };
            cap.update(cx, |cap, cx| cap.rebind(outcome, cx)).ok();
        })
        .detach();
    }

    fn rebind(&mut self, outcome: Outcome, cx: &mut Context<Self>) {
        let key = match (outcome, self.slot) {
            (Outcome::Bound(chord), _) => match Key::from_vks(chord.vks()) {
                Some(key) => Some(key),
                None => return,
            },
            (Outcome::Reset, None) => Some(keys::DEFAULT),
            (Outcome::Reset, Some(slot)) => Some(slot.default_key()),
            // The overlay's own is required.
            (Outcome::Unbound, Some(_)) => None,
            (Outcome::Unbound | Outcome::Cancelled, _) => return,
        };
        let layer = self.layer.read(cx);
        let taken = key.is_some_and(|key| {
            let others = Slot::ALL.into_iter().any(|slot| Some(slot) != self.slot && layer.key(slot) == Some(key));
            let overlay = self.slot.is_some() && key == layer.hotkey();
            let cheats =
                self.trainers.read(cx).sheets().any(|sheet| sheet.hotkeys.iter().flatten().flatten().any(|&bound| key.clashes(bound)));
            others || overlay || cheats
        });
        if taken {
            return;
        }
        match (self.slot, key) {
            (None, Some(key)) => self.layer.update(cx, |layer, cx| layer.set_hotkey(key, cx)),
            (Some(slot), key) => self.layer.update(cx, |layer, cx| layer.set_key(slot, key, cx)),
            (None, None) => {}
        }
    }
}

impl Render for KeyCap {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (target, id, name) = spec(self.slot);
        let layer = self.layer.read(cx);
        let key = self.slot.map_or(Some(layer.hotkey()), |slot| layer.key(slot));
        let held = self.hotkeys.read(cx).held(&target);
        let text: SharedString = match held {
            Some(held) => held.map_or_else(|| t(cx, key::HOTKEYS_PRESS_KEYS), |chord| chord.to_string().into()),
            None => key_text(key),
        };
        let tk = tokens(cx);
        let (accent_edge, accent_ink) = (tk.color.accent.base, tk.color.accent.ink);
        keycap_button(id, text, t(cx, name), cx)
            // A long preview while binding truncates instead of covering the label.
            .max_w(px(220.))
            .when(!self.small, |cap| cap.px(tk.u(2.5)).py(tk.u(1.25)))
            .when(held.is_some(), |cap| {
                cap.border_color(accent_edge)
                    .text_color(accent_ink)
                    .on_mouse_down_out(cx.listener(|cap, _, _, cx| cap.hotkeys.update(cx, |hotkeys, cx| hotkeys.cancel(cx))))
            })
            .on_press(cx.listener(|cap, _, window, cx| cap.bind(window, cx)))
    }
}

/// A cap's capture target, id and name.
pub(super) fn spec(slot: Option<Slot>) -> (Target, &'static str, Message) {
    let target = |name| Target::Key { name, required: slot.is_none() };
    match slot {
        None => (target("overlay"), "overlay-hotkey", key::OVERLAY_HOTKEY),
        Some(Slot::Minimap) => (target("minimap"), "minimap-hotkey", key::OVERLAY_MINIMAP_HOTKEY),
        Some(Slot::ZoomIn) => (target("zoom-in"), "zoom-in-hotkey", key::OVERLAY_ZOOM_IN_HOTKEY),
        Some(Slot::ZoomOut) => (target("zoom-out"), "zoom-out-hotkey", key::OVERLAY_ZOOM_OUT_HOTKEY),
        Some(Slot::PinHere) => (target("pin-here"), "pin-here-hotkey", key::MAP_PIN_HERE),
        Some(Slot::PinShot) => (target("pin-shot"), "pin-shot-hotkey", key::MAP_PIN_SHOT),
    }
}

/// PIN HERE's and PIN HERE WITH A SHOT's caps, for the map's `⋯`.
pub fn pin_caps(layer: &Entity<Layer>, hotkeys: &Entity<Hotkeys>, trainers: &Entity<Trainers>, cx: &mut App) -> [AnyView; 2] {
    [Slot::PinHere, Slot::PinShot].map(|slot| KeyCap::make(Some(slot), true, layer, hotkeys, trainers, cx).into())
}

/// The overlay's hotkey as the hero shows it.
pub fn overlay_hotkey(layer: &Layer) -> SharedString {
    key_text(Some(layer.hotkey()))
}

fn key_text(key: Option<Key>) -> SharedString {
    let vks: Vec<u16> = key.map(|key| key.vks().map(u16::from).collect()).unwrap_or_default();
    Chord::from_vks(&vks).map_or_else(|| "-".into(), |chord| chord.to_string().into())
}
