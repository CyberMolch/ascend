//! PIN HERE's keys: a pin where the player stands, with a shot or not; from the game, the overlay comes over it with the
//! MAP dock on the pin's card.

use futures::future;
use gpui_kit::{Context, Task, Window};

use super::{Hud, MAP_DOCK};
use crate::{map::NewPin, overlay::shot};

impl Hud {
    /// The shot is the overlay's, given to the map, which never names the overlay.
    pub(super) fn pin_here(&mut self, with_shot: bool, cx: &mut Context<Self>) -> Task<Option<NewPin>> {
        let (pid, in_game) = (self.runs.read(cx).pid(), self.in_game.clone());
        self.maps.update(cx, |maps, cx| match (with_shot, pid) {
            (false, _) => maps.pin_here(|_| future::ready(None), cx),
            (true, Some(pid)) => maps.pin_here(move |cx| shot::shot(pid, &in_game, cx), cx),
            (true, None) => Task::ready(None),
        })
    }

    /// A key's pin wants a name: once it lands, its card shows over the game.
    pub(super) fn pin_from_key(&mut self, with_shot: bool, window: &mut Window, cx: &mut Context<Self>) {
        let pin = self.pin_here(with_shot, cx);
        cx.spawn_in(window, async move |hud, cx| {
            let Some(pin) = pin.await else { return };
            hud.update_in(cx, |hud, window, cx| hud.show_pin(pin, window, cx)).ok();
        })
        .detach();
    }

    fn show_pin(&mut self, pin: NewPin, window: &mut Window, cx: &mut Context<Self>) {
        self.new_pin = Some(pin);
        if !self.docks.read(cx).is_shown(&MAP_DOCK) {
            self.docks.update(cx, |docks, cx| docks.toggle(&MAP_DOCK, cx));
        }
        // Coming over the game places the map, and the pin with it.
        if self.over {
            self.place_map(window, cx);
        } else {
            self.layer.read(cx).enter();
        }
    }

    /// The key's pin opens once its map shows in the dock.
    pub(super) fn open_new_pin(&mut self, cx: &mut Context<Self>) {
        if !self.docked(cx) || !self.maps.read(cx).is_open(cx) {
            return;
        }
        if let Some(pin) = self.new_pin.take() {
            self.maps.update(cx, |maps, cx| maps.open_new_pin(&pin, cx));
        }
    }
}
