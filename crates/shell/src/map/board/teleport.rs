//! What the trainer can do on the map, and moving the player through the live one: to a pin, a plane point or a spot
//! the player stood on.

use client::map::state::UserPin;
use gpui_kit::Context;
use model::{Map, Point};

use super::{Board, BoardEvent, plane};
use crate::Load;

/// What the open game's trainer can do, known before it runs.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Abilities {
    /// It tells where the player is.
    pub location: bool,
    pub teleport: bool,
}

impl Board {
    /// TELEPORTABLE ONLY filters by it: a change filters again.
    pub fn set_abilities(&mut self, abilities: Abilities, cx: &mut Context<Self>) {
        if self.abilities != abilities {
            self.abilities = abilities;
            cx.emit(BoardEvent::Filtered);
            cx.notify();
        }
    }

    /// Whether the trainer places the player on `map`, running or not: what needs it shows, off until a run.
    pub fn tracks(&self, map: &Map) -> bool {
        self.abilities().location && map.frame.is_some()
    }

    /// Whether the trainer teleports on `map`, running or not.
    pub fn teleports(&self, map: &Map) -> bool {
        self.abilities().teleport && map.teleport
    }

    /// A run's own, the minimap's board knowing no other.
    fn abilities(&self) -> Abilities {
        self.run.as_ref().map_or(self.abilities, |run| Abilities { location: run.tracker.is_some(), teleport: run.teleport })
    }

    /// Whether the open game runs: what tracking or a teleport needs works only then.
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    pub fn lift(&self) -> f64 {
        self.lift
    }

    pub fn set_lift(&mut self, lift: f64, cx: &mut Context<Self>) {
        if self.lift != lift {
            self.lift = lift;
            cx.notify();
        }
    }

    pub fn can_teleport(&self, map: &Map) -> bool {
        self.running() && self.teleports(map)
    }

    /// Where a map pin's TELEPORT goes, while it can.
    pub fn pin_teleport(&self, map: &Map, pin: usize) -> Option<[f64; 3]> {
        map.pins[pin].position.filter(|_| self.can_teleport(map))
    }

    /// Whether the player can be moved to a plane point: the height comes from where the player is.
    pub fn can_teleport_to_plane(&self, map: &Map) -> bool {
        self.player.is_some() && self.can_teleport(map)
    }

    /// Moves the player to `at` on the plane, at the height the player is at now.
    pub fn teleport_to_plane(&mut self, at: Point, cx: &mut Context<Self>) {
        let (Load::Ready(map), Some(player)) = (&self.map, self.player) else { return };
        let Some(frame) = &map.frame else { return };
        let to = frame.to_game(at, frame.height(player));
        self.teleport(to, cx);
    }

    /// Whether the user's pin can be reached; one of the player's position needs no fix of the player.
    pub fn can_teleport_to_mark(&self, map: &Map, mark: &UserPin) -> bool {
        if mark.position.is_some() { self.can_teleport(map) } else { self.can_teleport_to_plane(map) }
    }

    /// A pin of the player's position goes back there exactly, another to its point at the player's height.
    pub fn teleport_to_mark(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(&UserPin { at, position, .. }) = self.saved.pin(id) else { return };
        match position {
            Some(position) => self.teleport_exact(position, cx),
            None => self.teleport_to_plane(plane(at), cx),
        }
    }

    /// T: to the open card's pin or mark, as its TELEPORT would.
    pub fn teleport_to_selected(&mut self, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        if let Some(id) = self.mark.clone() {
            if self.saved.pin(&id).is_some_and(|mark| self.can_teleport_to_mark(map, mark)) {
                self.teleport_to_mark(&id, cx);
            }
        } else if let Some(to) = self.selected.and_then(|pin| self.pin_teleport(map, pin)) {
            self.teleport(to, cx);
        }
    }

    /// Moves the player to a height the map gives, raised by the lift.
    pub fn teleport(&mut self, to: [f64; 3], cx: &mut Context<Self>) {
        // A map teleports only with a frame.
        let Load::Ready(map) = &self.map else { return };
        let Some(frame) = &map.frame else { return };
        self.teleport_exact(frame.raised(to, self.lift), cx);
    }

    /// Moves the player to where a player stood: no lift.
    fn teleport_exact(&mut self, to: [f64; 3], cx: &mut Context<Self>) {
        let Some(run) = &self.run else { return };
        let session = run.session.clone();
        self.note = None;
        cx.spawn(async move |board, cx| {
            let moved = session.teleport(to).await;
            if let Err(e) = &moved {
                log::warn!("teleport: {e:#}");
            }
            board
                .update(cx, |board, cx| {
                    if moved.is_ok() {
                        cx.emit(BoardEvent::Teleported { to });
                    }
                    board.note = moved.err();
                    cx.notify();
                })
                .ok();
        })
        .detach();
        cx.notify();
    }
}
