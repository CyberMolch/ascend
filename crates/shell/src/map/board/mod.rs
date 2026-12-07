//! The shown map and what the user did with it, shared by the stage, the sidebar and the card.
//! They observe it; it notifies on what a person does (clicks, typing, the player's position), never per frame.

mod groups;
mod icons;
mod listing;
mod marks;
mod media;
mod packs;
mod teleport;

use std::{mem, path::PathBuf, rc::Rc, time::Duration};

use anyhow::Result;
use client::{
    map::{
        heading::Bearing,
        state::{Face, Layers, Saved, View},
    },
    storage::Paths,
};
use futures::{StreamExt, stream::BoxStream};
use gpui_kit::{App, AppContext as _, AsyncApp, Context, Entity, EventEmitter, Subscription, WeakEntity};
use image::RgbaImage;
use model::{Failure, Icon, Locale, Map, Point, Ref, Snapshot};
use rustc_hash::FxHashSet;

pub use groups::{GroupEdit, Home};
pub use listing::{Marks, Place};
pub use media::{Attach, Target};
pub use packs::{Changed, Compare};
pub use teleport::Abilities;

use listing::Scope;

use super::{icons::Icons, markers::GroupIcon};
use crate::{
    Load,
    run::{Fix, Lease, Run, Tracked},
};

// How often the open map wants the player's position, and the minimap, which follows the player.
const EVERY: Duration = Duration::from_secs(1);
const LIVE_EVERY: Duration = Duration::from_millis(250);

pub enum BoardEvent {
    /// A map went up; `first`: another map than the one shown, not a fresher copy of it; `retiled`: its tiles differ.
    Installed { first: bool, retiled: bool },
    /// The player moved; only the stage draws where. A notify tells whether there is a player at all.
    Moved,
    /// What shows changed: filters, layers, the search, found pins.
    Filtered,
    /// A pin or a mark of the user's was opened or closed.
    Selected,
    /// A new mark's card is open: its name takes the focus.
    MarkAdded,
    /// The open mark changed elsewhere than in its card: dragged, typed, imported.
    MarkMoved,
    /// The view should show `to`; `close`: near enough to tell pins apart.
    Bring { to: Point, close: bool },
    /// The trainer moved the player to `to`.
    Teleported { to: [f64; 3] },
    /// A pin of the user's was deleted.
    MarkDeleted,
    /// A word of a pin of the user's in a group changed: what a list or a search holds, not what the map counts.
    Relisted,
}

impl EventEmitter<BoardEvent> for Board {}

pub struct Board {
    paths: Paths,
    // The shown map's (its saved state is kept under it) and its locale: boards share a copy only when both match.
    id: Option<Ref>,
    locale: Option<Locale>,
    pub map: Load<Rc<Map>>,
    // The copy's picture icons, shared with a board that takes the copy; it notifies this board when they are in.
    icons: Option<(Entity<Icons>, Subscription)>,
    art: PathBuf,
    // The copy is its load's last word: a board taking it needs no load of its own.
    settled: bool,
    // Shared so a frame can hold it while it paints.
    pub saved: Rc<Saved>,
    /// The map's groups and the user's, counted; shared so a frame can hold it.
    pub layers: Rc<Layers>,
    // Each pin's name, group, category and description, lowercased; made on the map's first search.
    haystacks: Vec<String>,
    query: String,
    // The user's pins in groups the search finds, matched on every change while one runs.
    matched: Rc<FxHashSet<Rc<str>>>,
    pub selected: Option<usize>,
    // The group whose places the sidebar lists; the map dims the other groups' pins.
    scope: Option<Scope>,
    // FROM PACKS: the open group lists only what the enabled packs change.
    packs_only: bool,
    // The user's own pin whose card is open.
    pub mark: Option<Rc<str>>,
    run: Option<Run>,
    pub player: Option<[f64; 3]>,
    pub bearing: Option<Bearing>,
    // `player` is a current fix with its height: a pin can keep it.
    pub here: bool,
    // What went wrong last, shown on the map.
    pub note: Option<Failure>,
    // The open game's TELEPORT HEIGHT, which `Maps` keeps here.
    lift: f64,
    // What the open game's trainer can do, run or not; `Maps` keeps it here.
    abilities: Abilities,
    // The player's position is asked for only while the map is on screen, this often.
    open: bool,
    every: Duration,
    // Off for the minimap's board: the user's state of a map is written by the board they change it on.
    saves: bool,
    // A pack is on its way in.
    packing: bool,
    // COMPARE ON MAP, and what WITH PACKS marks.
    compare: Option<Compare>,
    pub changed: Option<Rc<Changed>>,
    _fixes: Option<(Lease, Subscription)>,
}

/// A board's copy of a map, as another board takes it.
pub struct Shared {
    pub map: Rc<Map>,
    icons: Entity<Icons>,
    settled: bool,
}

impl Board {
    /// `art`: the pictures' cache, which icon sheets come from.
    pub fn new(paths: Paths, art: PathBuf) -> Self {
        Self::with(paths, art, EVERY, true)
    }

    /// The minimap's: it follows the player closely and never writes the user's state.
    pub fn live(paths: Paths, art: PathBuf) -> Self {
        Self::with(paths, art, LIVE_EVERY, false)
    }

    fn with(paths: Paths, art: PathBuf, every: Duration, saves: bool) -> Self {
        Self {
            paths,
            id: None,
            locale: None,
            map: Load::Pending,
            icons: None,
            art,
            settled: false,
            saved: Rc::default(),
            layers: Rc::default(),
            haystacks: Vec::new(),
            query: String::new(),
            matched: Rc::default(),
            selected: None,
            scope: None,
            packs_only: false,
            mark: None,
            run: None,
            player: None,
            bearing: None,
            here: false,
            note: None,
            lift: 0.,
            abilities: Abilities::default(),
            open: false,
            every,
            saves,
            packing: false,
            compare: None,
            changed: None,
            _fixes: None,
        }
    }

    pub fn id(&self) -> Option<&Ref> {
        self.id.as_ref()
    }

    pub fn asked(&self) -> Option<(&Ref, &Locale)> {
        self.id.as_ref().zip(self.locale.as_ref())
    }

    pub fn loaded(&self, id: &Ref, locale: &Locale) -> Option<Shared> {
        let (Load::Ready(map), Some((icons, _))) = (&self.map, &self.icons) else { return None };
        (self.asked() == Some((id, locale))).then(|| Shared { map: map.clone(), icons: icons.clone(), settled: self.settled })
    }

    /// Shows another board's copy, if any; true when it is settled and needs no load of its own.
    pub fn take(&mut self, shared: Option<Shared>, cx: &mut Context<Self>) -> bool {
        let Some(shared) = shared else { return false };
        let settled = shared.settled;
        self.share(shared, cx);
        self.settled = settled;
        settled
    }

    /// Shows another board's copy while this board's own load may still be on its way.
    pub fn share(&mut self, shared: Shared, cx: &mut Context<Self>) {
        self.install(shared.map, Some(shared.icons), cx);
    }

    /// `face` as drawn; a picture not in yet, or none, the default mark.
    pub fn icon<'a>(&'a self, face: Option<&'a Face>, cx: &'a App) -> GroupIcon<'a> {
        let (Load::Ready(map), Some(face)) = (&self.map, face) else { return GroupIcon::Default };
        let icons = self.icons.as_ref().map(|(icons, _)| icons.read(cx));
        let picture = |picture: Option<&'a RgbaImage>| picture.map_or(GroupIcon::Default, |picture| GroupIcon::Picture(face, picture));
        match face {
            Face::Map(at) => {
                match map.categories.get(at.0).and_then(|category| category.groups.get(at.1)).and_then(|group| group.icon.as_ref()) {
                    Some(Icon::Glyph(glyph)) => GroupIcon::Glyph(*at, glyph),
                    Some(Icon::Image { .. }) => picture(icons.and_then(|icons| icons.get(*at))),
                    None => GroupIcon::Default,
                }
            }
            Face::Mine(name) => picture(icons.and_then(|icons| icons.mine(name))),
        }
    }

    /// Waits for the map `id` in `locale`; the one shown keeps its state on disk first.
    pub fn pending(&mut self, id: Ref, locale: Locale, cx: &mut Context<Self>) {
        self.save();
        // The same map again (a revision, a language) keeps its open group.
        if self.id.as_ref() != Some(&id) {
            self.scope = None;
        }
        self.unload();
        (self.id, self.locale, self.compare) = (Some(id), Some(locale), None);
        if self.saved.original() {
            self.saved_mut().set_original(false);
        }
        self.watch(cx);
        cx.notify();
    }

    /// A fresh copy of the map on screen keeps the user's state, not what refers to its pins.
    /// `icons`: those of another board's copy; `None` cuts this copy's own.
    fn install(&mut self, map: Rc<Map>, icons: Option<Entity<Icons>>, cx: &mut Context<Self>) {
        let icons = icons.unwrap_or_else(|| cx.new(|cx| Icons::new(&map, self.art.clone(), cx)));
        self.icons = Some((icons.clone(), cx.observe(&icons, |_, _, cx| cx.notify())));
        // A copy shared after this board's own load failed is a first one too.
        let first = !matches!(self.map, Load::Ready(_));
        let retiled = !matches!(&self.map, Load::Ready(shown) if shown.tile_sets == map.tile_sets);
        if first {
            self.saved = Rc::new(self.id.as_ref().map_or_else(Saved::default, |id| Saved::load(&self.paths, id, &map)));
        }
        // Titles an older build saved turn into ids once a copy names them.
        if !self.saved.view().hidden_labels.is_empty() {
            self.saved_mut().view_mut().resolve(&map.regions);
        }
        (self.map, self.selected, self.mark, self.haystacks) = (Load::Ready(map), None, None, Vec::new());
        self.index();
        self.recount();
        self.want_icons(cx);
        self.watch(cx);
        cx.emit(BoardEvent::Installed { first, retiled });
        cx.notify();
    }

    /// The map could not be loaded; a copy on screen stays.
    pub fn fail(&mut self, why: Failure, cx: &mut Context<Self>) {
        if matches!(self.map, Load::Pending) {
            self.map = Load::Failed(why);
            cx.notify();
        }
    }

    /// Keeps what changed of the user's state of the map on screen; blocking, so saves land in order (small, on a click).
    pub fn save(&mut self) {
        if self.saves && matches!(self.map, Load::Ready(_)) {
            self.saved_mut().flush();
        }
    }

    /// The user's state of this map as another board changed it.
    pub fn adopt(&mut self, mut saved: Rc<Saved>, cx: &mut Context<Self>) {
        // ORIGINAL is the comparing board's alone.
        if saved.original() {
            Rc::make_mut(&mut saved).set_original(false);
        }
        self.saved = saved;
        self.recount();
        self.want_icons(cx);
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    fn saved_mut(&mut self) -> &mut Saved {
        Rc::make_mut(&mut self.saved)
    }

    /// The stage's camera, kept with the map at the next save.
    pub fn keep_camera(&mut self, camera: Option<(f64, f64, f64)>) {
        if self.saved.view().camera != camera {
            self.saved_mut().view_mut().camera = camera;
        }
    }

    /// Changes what the user set (filters, layers) and keeps it.
    pub fn filter(&mut self, change: impl FnOnce(&mut View), cx: &mut Context<Self>) {
        change(self.saved_mut().view_mut());
        self.filtered(cx);
    }

    /// Changes the user's views or applies one, and keeps it.
    pub fn views(&mut self, change: impl FnOnce(&mut Saved, &Layers), cx: &mut Context<Self>) {
        let layers = self.layers.clone();
        change(self.saved_mut(), &layers);
        self.filtered(cx);
    }

    fn filtered(&mut self, cx: &mut Context<Self>) {
        self.save();
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    pub fn toggle_found(&mut self, pin: usize, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let id = map.pins[pin].id.clone();
        self.saved_mut().toggle_found(&id);
        self.recount();
        self.filtered(cx);
    }

    /// After any change of the state: its groups and counts, and the open group, whose place may change.
    fn recount(&mut self) {
        if let Load::Ready(map) = &self.map {
            self.layers = Rc::new(Layers::new(map, &self.saved));
            let with_packs = self.compare == Some(Compare::WithPacks);
            self.changed = with_packs.then(|| Rc::new(packs::changed(map, &self.saved, &self.layers)));
            self.rescope();
            self.match_marks();
        }
    }

    /// Marks `places` found or not: a list's MARK ALL AS FOUND and CLEAR FOUND.
    pub fn set_found(&mut self, places: &[Place], on: bool, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        let map = map.clone();
        let saved = self.saved_mut();
        for place in places {
            match place {
                Place::Map(pin) => saved.set_found(&map.pins[*pin].id, on),
                Place::Mine(id) => saved.set_found_mine(id, on),
            };
        }
        self.recount();
        self.filtered(cx);
    }

    /// Opens a pin's card; `bring` also shows the pin up close.
    pub fn select(&mut self, pin: usize, bring: bool, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        if bring {
            cx.emit(BoardEvent::Bring { to: map.pins[pin].at, close: true });
        }
        (self.selected, self.mark) = (Some(pin), None);
        cx.emit(BoardEvent::Selected);
        cx.notify();
    }

    /// A pin a description links to.
    pub fn select_id(&mut self, id: &str, cx: &mut Context<Self>) {
        let Load::Ready(map) = &self.map else { return };
        if let Some(index) = map.pins.iter().position(|pin| pin.id == id) {
            self.select(index, true, cx);
        }
    }

    /// Closes the open card; false when none was open.
    pub fn deselect(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.selected.is_some() || self.mark.is_some();
        if open {
            (self.selected, self.mark) = (None, None);
            cx.emit(BoardEvent::Selected);
            cx.notify();
        }
        open
    }

    pub fn set_run(&mut self, run: Option<Run>, cx: &mut Context<Self>) {
        self.run = run;
        if self.run.is_none() {
            (self.player, self.bearing, self.here) = (None, None, false);
        }
        self.watch(cx);
        cx.notify();
    }

    pub fn on_screen(&self, id: &Ref) -> bool {
        self.open && self.id.as_ref() == Some(id)
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether showing the map has to load it: it failed, or it was let go of.
    pub fn unloaded(&self) -> bool {
        matches!(self.map, Load::Failed(_)) || self.id.is_none()
    }

    /// Lets go of the map, closed for a while; the user's state of it was saved when it closed.
    pub fn forget(&mut self) {
        self.unload();
        (self.id, self.locale, self.saved, self.layers) = (None, None, Rc::default(), Rc::default());
    }

    /// Lets go of the copy shown and of what points into it.
    fn unload(&mut self) {
        (self.map, self.icons, self.settled, self.haystacks) = (Load::Pending, None, false, Vec::new());
        (self.selected, self.mark) = (None, None);
    }

    /// The map up, and its id.
    fn shown(&self) -> Option<(&Rc<Map>, &Ref)> {
        let Load::Ready(map) = &self.map else { return None };
        Some((map, self.id.as_ref()?))
    }

    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        if !open {
            self.set_compare(None, cx);
        }
        self.watch(cx);
    }

    /// Asks the run's tracker for fixes while the map is open and both the trainer and the map can place the player;
    /// closed, it shows where the player last was.
    fn watch(&mut self, cx: &mut Context<Self>) {
        let frame = match &self.map {
            Load::Ready(map) => map.frame.clone(),
            _ => None,
        };
        let tracker = self.run.as_ref().and_then(|run| run.tracker.clone());
        let (Some(tracker), Some(frame)) = (tracker, frame) else {
            self._fixes = None;
            return;
        };
        let lease = self.open.then(|| tracker.update(cx, |tracker, cx| tracker.lease(self.every, &frame, cx)));
        // Where the player was and the way they last went, before the next fix.
        match tracker.read(cx).last() {
            Some(fix) => self.fixed(fix, cx),
            None => self.lost(cx),
        }
        let Some(lease) = lease else {
            self._fixes = None;
            return;
        };
        let fixes = cx.subscribe(&tracker, |board, _, tracked: &Tracked, cx| match tracked {
            Tracked::Fix(fix) => board.fixed(*fix, cx),
            Tracked::Lost => board.lost(cx),
        });
        self._fixes = Some((lease, fixes));
    }

    /// The last position stays, to teleport from at its height; the way is no longer known.
    fn lost(&mut self, cx: &mut Context<Self>) {
        let here = mem::take(&mut self.here);
        if self.bearing.take().is_some() || here {
            cx.emit(BoardEvent::Moved);
        }
    }

    /// Tells the stage only when the player, the bearing or `here` changed.
    fn fixed(&mut self, fix: Fix, cx: &mut Context<Self>) {
        if self.player == Some(fix.position) && self.bearing == fix.bearing && self.here == fix.height {
            return;
        }
        if self.player.replace(fix.position).is_none() {
            cx.notify();
        }
        (self.bearing, self.here) = (fix.bearing, fix.height);
        cx.emit(BoardEvent::Moved);
    }
}

pub fn plane((x, y): (f64, f64)) -> Point {
    Point { x, y }
}

/// Shows each copy on `board`, then marks it settled; a cached one only when the board holds none, as the other board
/// may have shared its own.
pub async fn show(board: &WeakEntity<Board>, mut snapshots: BoxStream<'static, Snapshot<Map>>, cx: &mut AsyncApp) -> Result<()> {
    while let Some(snapshot) = snapshots.next().await {
        board.update(cx, |board, cx| match snapshot {
            Snapshot::Cached(Some(_)) if matches!(board.map, Load::Ready(_)) => {}
            Snapshot::Cached(Some(map)) | Snapshot::Fresh(Ok(map)) => board.install(Rc::new(map), None, cx),
            // The network is next.
            Snapshot::Cached(None) => {}
            Snapshot::Fresh(Err(e)) => board.fail(e, cx),
        })?;
    }
    board.update(cx, |board, _| board.settled = true)
}
