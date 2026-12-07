//! The map itself: tiles, regions, labels, pins and the player, moved and zoomed, with what floats over it.
//! A view of its own, so what moves each frame (a glide, the player, a drag) repaints the map alone.

mod camera;
mod compare;
mod input;
mod label;
mod marker;
mod marks;
mod motion;
mod overlays;
mod paint;
mod pins;
mod rise;
mod spot;
mod tiles;

use crate::ui::{
    key,
    text::{failed, t},
};
use std::{ops::RangeInclusive, path::PathBuf, rc::Rc, sync::Arc, time::Instant};

use gpui_kit::{
    AnyElement, App, Bounds, Context, Entity, FocusHandle, Font, FontWeight, HitboxBehavior, Hsla, IntoElement, Pixels, Render,
    RenderImage, SharedString, Task, Window, canvas, div, prelude::*, px, rgb,
};
use model::{Map, Point};
use rustc_hash::FxHashMap as HashMap;
use tweak_ui::{
    Text, tokens,
    widgets::{panel, text as styled_text},
};

use super::{
    board::{Board, BoardEvent, plane},
    keys::STAGE,
    live::LiveMap,
    markers::{Images, MarkerPalette},
    more::More,
};
use crate::{Load, ui::Look};
use camera::{Camera, Glide, Pixel, extent};
use motion::Walk;
use pins::Marker;
use tiles::Tiles;

/// What the corner shows beside its buttons.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Menu {
    Closed,
    Layers,
    More,
}

struct Drag {
    last: gpui_kit::Point<Pixels>,
    moved: bool,
    // Alt on one of the user's pins: it moves, not the map.
    moving: Option<Moving>,
}

/// A pin of the user's on its way: its tip keeps its offset from the cursor on the view, under a moving camera too.
struct Moving {
    id: Rc<str>,
    // On the window: the stage may move under it.
    cursor: gpui_kit::Point<Pixels>,
    grab: Pixel,
}

/// What was worked out from the shown map's pins or points at them: forgotten with the map.
#[derive(Default)]
struct Shown {
    // By the zoom step they were grouped for.
    markers: Option<(i32, Rc<Vec<Marker>>)>,
    // Made once, not per frame: each label's line, each region ring's extent (a frame skips those off the view), group
    // counts, rises.
    labels: Vec<SharedString>,
    regions: Vec<Vec<Option<(Point, Point)>>>,
    counts: HashMap<usize, SharedString>,
    rises: HashMap<i64, SharedString>,
    hovered: Option<usize>,
    // The hovered pin once the cursor has rested on it.
    chip: Option<usize>,
    hovered_region: Option<usize>,
    hovered_mark: Option<Rc<str>>,
    // Where a right click opened its menu.
    target: Option<Point>,
}

impl Shown {
    fn of(map: &Map) -> Self {
        Self {
            labels: map.labels.iter().map(|label| label.text.replace('\n', " ").into()).collect(),
            regions: map.regions.iter().map(|region| region.outlines.iter().map(|ring| extent(ring.iter().copied())).collect()).collect(),
            ..Self::default()
        }
    }
}

/// Theme values taken once outside the stage's paint closure.
#[derive(Clone)]
pub(super) struct PaintLook {
    pub accent: Hsla,
    pub shadow: Hsla,
    pub count_size: Pixels,
    pub font: Font,
    pub palette: MarkerPalette,
}

pub struct Stage {
    board: Entity<Board>,
    tile_dir: PathBuf,
    // Counts the tile sets shown: a tile loaded for an earlier one is dropped.
    epoch: usize,
    // The index of the map's tile set drawn last.
    set: usize,
    tiles: Tiles,
    images: Images,
    // Images to drop from the atlas when the map is next drawn.
    stale: Vec<Arc<RenderImage>>,
    // `None` until the map is first painted: the view's size decides it.
    camera: Option<Camera>,
    glide: Option<Glide>,
    // A pin brought before the camera was made, and whether close.
    brought: Option<(Point, bool)>,
    // When the last frame that moved something was painted.
    clock: Option<Instant>,
    // As last painted: the map's place in the window and a tile's side in its pixels.
    bounds: Bounds<Pixels>,
    tile: f64,
    shown: Shown,
    // A region ring's corners on the view and the tiles to load (backdrop or not, distance, tile), kept so a frame
    // allocates none.
    corners: Vec<gpui_kit::Point<Pixels>>,
    wanted: Vec<(bool, u32, tiles::Key)>,
    drag: Option<Drag>,
    menu: Menu,
    // The `⋯` menu's body; the minimap has none.
    more: Option<Entity<More>>,
    // The corner's buttons and menus.
    corner_focus: FocusHandle,
    spot_focus: FocusHandle,
    follow: bool,
    // The player as drawn, easing toward the board's fixes.
    player: Option<Walk>,
    // A minimap: it only follows the player at the live map's zoom, which the wheel changes.
    live: Option<Entity<LiveMap>>,
    focus: FocusHandle,
    _chip: Task<()>,
}

impl Stage {
    pub fn new(board: Entity<Board>, tile_dir: PathBuf, more: Entity<More>, cx: &mut Context<Self>) -> Self {
        Self { more: Some(more), ..Self::with(board, tile_dir, None, cx) }
    }

    pub fn mini(live: Entity<LiveMap>, cx: &mut Context<Self>) -> Self {
        cx.observe(&live, |_, _, cx| cx.notify()).detach();
        let (board, tile_dir) = (live.read(cx).board.clone(), live.read(cx).tile_dir.clone());
        Self { tiles: Tiles::small(), follow: true, ..Self::with(board, tile_dir, Some(live), cx) }
    }

    fn with(board: Entity<Board>, tile_dir: PathBuf, live: Option<Entity<LiveMap>>, cx: &mut Context<Self>) -> Self {
        cx.observe(&board, |stage, board, cx| {
            stage.followed(board.read(cx));
            cx.notify();
        })
        .detach();
        cx.subscribe(&board, |stage, board, event: &BoardEvent, cx| match event {
            BoardEvent::Installed { first, retiled } => stage.installed(*first, *retiled, board.read(cx)),
            BoardEvent::Moved => {
                stage.followed(board.read(cx));
                cx.notify();
            }
            BoardEvent::Filtered => {
                stage.shown.markers = None;
                stage.hover(None, cx);
            }
            BoardEvent::Selected => {
                (stage.shown.target, stage.shown.hovered_mark) = (None, None);
                let board = board.read(cx);
                if let Load::Ready(map) = &board.map {
                    let at = board.selected.map(|pin| map.pins[pin].at).or_else(|| board.open_mark().map(|mark| plane(mark.at)));
                    if let Some(at) = at {
                        stage.clear_card(at, &board.saved.view().tile_set_of(map).1.tiles);
                    }
                }
            }
            BoardEvent::MarkAdded
            | BoardEvent::MarkMoved
            | BoardEvent::Teleported { .. }
            | BoardEvent::MarkDeleted
            | BoardEvent::Relisted => {}
            BoardEvent::Bring { to, close } => {
                let board = board.read(cx);
                if let Load::Ready(map) = &board.map {
                    stage.bring(*to, *close, &board.saved.view().tile_set_of(map).1.tiles);
                }
            }
        })
        .detach();
        // Markers are drawn in the accent.
        cx.observe_global::<Look>(|stage, _| stage.stale.extend(stage.images.clear())).detach();
        // A minimap made for a map already up missed its `Installed`.
        let shown = match &board.read(cx).map {
            Load::Ready(map) => Shown::of(map),
            _ => Shown::default(),
        };
        Self {
            board,
            tile_dir,
            epoch: 0,
            set: 0,
            tiles: Tiles::default(),
            images: Images::default(),
            stale: Vec::new(),
            camera: None,
            glide: None,
            brought: None,
            clock: None,
            bounds: Bounds::default(),
            tile: 256.,
            shown,
            corners: Vec::new(),
            wanted: Vec::new(),
            drag: None,
            menu: Menu::Closed,
            more: None,
            corner_focus: cx.focus_handle(),
            spot_focus: cx.focus_handle(),
            follow: false,
            player: None,
            live,
            focus: cx.focus_handle(),
            _chip: Task::ready(()),
        }
    }

    pub fn take_focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    /// The camera's center and span, to keep with the map's state.
    pub fn view(&self) -> Option<(f64, f64, f64)> {
        self.camera.map(|camera| (camera.center.x, camera.center.y, camera.span))
    }

    /// Lets go of what only an open map needs.
    pub fn hide(&mut self, window: &mut Window) {
        // Markers are grouped again on the next frame.
        (self.drag, self.menu, self.shown.markers, self.player) = (None, Menu::Closed, None, None);
        self.drop_tiles();
        self.stale.extend(self.images.clear());
        for image in self.stale.drain(..) {
            let _ = window.drop_image(image);
        }
    }

    /// Escape: the corner's menu or THIS SPOT; false when neither was open.
    pub fn close_top(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.menu != Menu::Closed {
            self.set_menu(Menu::Closed, window, cx);
        } else if self.shown.target.is_some() {
            self.close_spot(window, cx);
        } else {
            return false;
        }
        true
    }

    /// A focus in THIS SPOT, a Tab's, goes back to the map with it.
    fn close_spot(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.spot_focus.contains_focused(window, cx) {
            self.focus.focus(window, cx);
        }
        self.shown.target = None;
        cx.notify();
    }

    /// FOLLOW ME, while the map places the player.
    fn toggle_follow(&mut self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        if board.player.is_some() && matches!(&board.map, Load::Ready(map) if map.frame.is_some()) {
            self.follow ^= true;
            self.center_on_player();
            cx.notify();
        }
    }

    /// Opens `menu`, or closes it when it shows already.
    fn toggle_menu(&mut self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        self.set_menu(if self.menu == menu { Menu::Closed } else { menu }, window, cx);
    }

    /// One menu at a time, the right click one too. A menu going with the focus in the corner gives the focus to the
    /// map, where Escape and the map's keys still reach.
    fn set_menu(&mut self, menu: Menu, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu != menu && self.menu != Menu::Closed && self.corner_focus.contains_focused(window, cx) {
            self.focus.focus(window, cx);
        }
        if menu != Menu::Closed {
            self.shown.target = None;
        }
        self.menu = menu;
        cx.notify();
    }

    /// A fresher copy of the same map keeps its tiles; its icons may have changed.
    fn installed(&mut self, first: bool, retiled: bool, board: &Board) {
        let Load::Ready(map) = &board.map else { return };
        if retiled {
            self.drop_tiles();
        }
        self.stale.extend(self.images.clear());
        // A gesture begun on another map ends with it.
        (self.shown, self.glide, self.brought, self.clock, self.drag) = (Shown::of(map), None, None, None, None);
        if first {
            self.camera = board.saved.view().camera.map(|(x, y, span)| Camera { center: Point { x, y }, span });
        }
    }

    /// Asks for every tile again, those it gave up on included.
    pub fn retile(&mut self, cx: &mut Context<Self>) {
        self.drop_tiles();
        cx.notify();
    }

    // Loads on their way report to an epoch that is gone.
    fn drop_tiles(&mut self) {
        self.epoch += 1;
        self.stale.extend(self.tiles.clear());
    }

    // A run that ended leaves nothing to follow; the next frame moves the view with the player.
    fn followed(&mut self, board: &Board) {
        self.follow = self.live.is_some() || self.follow && board.player.is_some();
    }

    fn center_on_player(&mut self) {
        if let (Some(camera), Some(player)) = (&mut self.camera, self.player) {
            camera.center = player.at;
        }
    }

    fn map(&self, cx: &App) -> Option<Rc<Map>> {
        match &self.board.read(cx).map {
            Load::Ready(map) => Some(map.clone()),
            _ => None,
        }
    }

    fn size(&self) -> Pixel {
        (self.bounds.size.width.into(), self.bounds.size.height.into())
    }

    fn pixel(&self, position: gpui_kit::Point<Pixels>) -> Pixel {
        ((position.x - self.bounds.origin.x).into(), (position.y - self.bounds.origin.y).into())
    }

    /// From half the smallest level, or as far out as the bounds need to fit the view (smallest level's tiles drawn
    /// at an eighth at least, so a deep set still draws few), to twice the largest.
    fn spans(&self, tiles: &model::Tiles) -> RangeInclusive<f64> {
        let level = |zoom: u8| self.tile * 2f64.powi(zoom.into());
        let (width, height) = self.size();
        let whole = tiles.bounds.map_or(f64::MAX, |[low, high]| (width / (high.x - low.x)).min(height / (high.y - low.y)) * 0.9);
        let lowest = level(tiles.min_zoom);
        (lowest / 2.).min(whole.max(lowest / 8.))..=level(tiles.max_zoom) * 2.
    }
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for image in self.tiles.begin_frame().into_iter().chain(self.stale.drain(..)) {
            let _ = window.drop_image(image);
        }
        let tk = tokens(cx);
        let board = self.board.clone();
        let board = board.read(cx);
        // Keeps the focus in the map, so Escape still closes it; the corner stays, for REFRESH.
        let corner = |stage: &Self, map: Option<&Map>| stage.corner(map, board, cx);
        let waiting = |tag: SharedString, heading: SharedString, body: SharedString| -> AnyElement {
            div()
                .relative()
                .size_full()
                .p(tk.u(6.))
                .track_focus(&self.focus)
                .child(
                    panel(cx)
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(tk.u(3.5))
                        .px(tk.u(6.))
                        .py(tk.u(14.))
                        .child(styled_text(Text::Eyebrow, tag, cx).text_color(tk.color.text_3))
                        .child(styled_text(Text::Title, heading, cx).text_center().text_color(tk.color.text_1))
                        .child(styled_text(Text::Body, body, cx).max_w(px(420.)).text_center().text_color(tk.color.text_2)),
                )
                .children(corner(self, None))
                .into_any_element()
        };
        let map = match &board.map {
            Load::Ready(map) => map.clone(),
            Load::Pending => {
                return waiting(t(cx, key::MAP_LOADING_TAG), t(cx, key::MAP_LOADING), t(cx, key::MAP_LOADING_BODY));
            }
            Load::Failed(failure) => {
                let body = failed(cx, key::MAP_FAILED_BODY, failure);
                return waiting(t(cx, key::MAP_FAILED_TAG), t(cx, key::MAP_FAILED), body);
            }
        };
        let palette = MarkerPalette::of(cx);
        let look = PaintLook {
            accent: tk.color.accent.base,
            shadow: Hsla { a: 0.9, ..if tk.dark { tk.stage.base } else { tk.color.text_1 } },
            count_size: tk.text(tk.character.of_text(Text::Meta).size),
            font: Font { weight: FontWeight::BOLD, ..tk.ui_font() },
            palette,
        };
        let view = cx.entity();
        let stage = div().id("map-stage").relative().size_full().overflow_hidden().bg(rgb(map.background));
        let canvas = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| view.update(cx, |stage, cx| stage.paint(bounds, hitbox, &look, window, cx)),
        )
        .size_full();
        if self.live.is_some() {
            return stage.on_scroll(cx.listener(Self::mini_wheel)).child(canvas).into_any_element();
        }
        // The stage's keys (`-`, the arrows) reach the map itself only, never the corner's fields.
        let layer = div().id("map-canvas").relative().size_full().track_focus(&self.focus).key_context(STAGE);
        let layer =
            self.bind_keys(layer, cx).child(canvas).children(self.chip(&map, board, window, cx)).children(self.spot(&map, board, cx));
        stage.child(layer).child(self.readout(board, cx)).children(corner(self, Some(&map))).into_any_element()
    }
}
