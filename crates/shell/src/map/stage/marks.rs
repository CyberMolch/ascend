//! The user's own pins on the stage: their order, look and drawing over the map's.

use std::rc::Rc;

use client::map::state::UserPin;
use gpui_kit::{App, Window};
use model::Point;

use super::{
    Moving, Stage,
    camera::{Camera, Pixel},
};
use crate::map::{
    board::{Marks, plane},
    markers::{Look, Marker, MarkerPalette},
};

impl Stage {
    #[expect(clippy::too_many_arguments, reason = "the marks, the moving one, the camera and the palette over the window")]
    pub(super) fn paint_marks(
        &mut self,
        marks: &Marks,
        open: Option<&str>,
        moving: Option<&Held>,
        camera: &Camera,
        palette: MarkerPalette,
        window: &mut Window,
        cx: &App,
    ) {
        let area = self.size();
        for mark in marks.order(open) {
            let (look, found) = (self.mark_look(&mark.id, open), marks.saved.found_mine(mark));
            let marker = Marker { fill: marks.layers.color_of(mark), look, found, level: None };
            let tip = camera.to_view(drawn_at(mark, moving), area);
            self.paint_grouped(marker, marks.layers.face_of(mark), tip, palette, window, cx);
        }
    }

    /// The user's pin on its way, and where it is now.
    pub(super) fn moving(&self, camera: &Camera) -> Option<Held> {
        let moving = self.drag.as_ref()?.moving.as_ref()?;
        Some((moving.id.clone(), camera.to_plane(self.tip(moving), self.size())))
    }

    pub(super) fn tip(&self, moving: &Moving) -> Pixel {
        let cursor = self.pixel(moving.cursor);
        (cursor.0 + moving.grab.0, cursor.1 + moving.grab.1)
    }

    pub(super) fn mark_look(&self, id: &str, open: Option<&str>) -> Look {
        match Some(id) {
            id if id == open => Look::Selected,
            id if id == self.shown.hovered_mark.as_deref() => Look::Hovered,
            _ => Look::Plain,
        }
    }
}

pub(super) type Held = (Rc<str>, Point);

/// Where `mark` is drawn: under the cursor while it moves.
pub(super) fn drawn_at(mark: &UserPin, moving: Option<&Held>) -> Point {
    match moving {
        Some((id, at)) if *id == mark.id => *at,
        _ => plane(mark.at),
    }
}
