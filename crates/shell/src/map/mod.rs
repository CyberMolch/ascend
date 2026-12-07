//! The open game's map: a toolbar over the sidebar, the stage and the card. Each is a view of its own
//! that observes the shared board, so what moves on the map repaints the map alone.

mod board;
mod card;
mod groups;
mod icons;
mod keys;
mod link;
mod live;
mod maps;
mod markers;
mod more;
mod packs;
mod panel;
mod picture;
mod sidebar;
mod stage;
mod titles;
mod views;

use client::{
    map::state::{Imported, Layers},
    media::Media,
    storage::Paths,
};
use gpui_kit::{
    AnyView, App, Context, Entity, EventEmitter, FocusHandle, IntoElement, Render, StyleRefinement, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use model::{Group, Map, MapOffer, Pin, Ref, Region};
use rustc_hash::FxHashSet;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Edge, Press, Size, Toasts, Variant, bar, button, icon, icon_button, note, text, toast, toggle},
};

use crate::{
    Load,
    library::{Library, LibraryEvent},
    ui::{
        assets::Icon,
        key,
        text::{failed, t, tf},
    },
};
use board::{Board, BoardEvent};
use card::Card;
pub use keys::bind_keys;
use keys::{CONTEXT, CloseMap, FindPlace, NextMedia, PreviousMedia, ToggleSidebar};
pub use link::TitlePicker;
pub use live::LiveMap;
pub use maps::{Maps, MapsEvent, NewPin};
use more::{More, TourAsked};
use packs::CompareBar;
use panel::{linkable, linked, unlink};
pub use panel::{map_panel, paneled};
use sidebar::Sidebar;
use stage::Stage;
use views::Reminder;

const CARD_WIDTH: f32 = 340.;
// Between the map's edges and what floats over it.
const MARGIN: f32 = 12.;
// The stage's buttons at the bottom right. The card ends above their tallest stack: follow, the zoom pair, layers and
// `⋯`, three plates.
const BUTTON: f32 = 34.;
const CONTROLS: f32 = BUTTON * 5. + 16.;

pub enum MapEvent {
    Close,
    /// A map is up in the modal.
    Up,
    /// MAP TOUR, from `⋯`.
    Tour,
}

impl EventEmitter<MapEvent> for MapView {}

/// The window's parts of `Maps`.
pub struct MapView {
    maps: Entity<Maps>,
    library: Entity<Library>,
    board: Entity<Board>,
    stage: Entity<Stage>,
    sidebar: Entity<Sidebar>,
    card: Entity<Card>,
    reminder: Entity<Reminder>,
    compare: Entity<CompareBar>,
    more: Entity<More>,
    linker: Entity<TitlePicker>,
    sidebar_open: bool,
    // In a dock, whose frame closes it.
    docked: bool,
    // The map `MapEvent::Up` was told for.
    up: Option<Ref>,
    focus: FocusHandle,
}

impl MapView {
    /// `pin_caps`: PIN HERE's and WITH A SHOT's hotkey caps, for `⋯`.
    pub fn new(
        maps: Entity<Maps>,
        library: &Entity<Library>,
        paths: &Paths,
        pin_caps: [AnyView; 2],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // The open map is the open game's.
        cx.subscribe_in(library, window, |view, _, event: &LibraryEvent, window, cx| {
            if matches!(event, LibraryEvent::Opened) {
                view.hide(window, cx);
            }
        })
        .detach();
        let board = maps.read(cx).board().clone();
        cx.observe_in(&maps, window, |view, maps, window, cx| {
            // A map whose offer was withdrawn while open closes; a dock's is the overlay's to close.
            if !view.docked && !maps.read(cx).mapped() {
                view.hide(window, cx);
            }
            cx.notify();
        })
        .detach();
        cx.observe(&board, |view, _, cx| {
            view.tell_up(cx);
            cx.notify();
        })
        .detach();
        // What the map did where no view shows it.
        cx.subscribe_in(&board, window, |_, _, event: &BoardEvent, window, cx| {
            let note = match event {
                BoardEvent::Teleported { to } => toast(t(cx, key::MAP_TELEPORTED)).description(position_text(*to, whole, cx)),
                BoardEvent::MarkDeleted => toast(t(cx, key::MAP_PIN_DELETED)),
                _ => return,
            };
            if let Some(toasts) = Toasts::of(window, cx) {
                toasts.push(note, cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        let more = cx.new(|cx| More::new(maps.clone(), pin_caps, focus.clone(), window, cx));
        cx.subscribe(&more, |_, _, _: &TourAsked, cx| cx.emit(MapEvent::Tour)).detach();
        let stage = cx.new(|cx| Stage::new(board.clone(), Media::Tiles.dir(paths), more.clone(), cx));
        cx.subscribe_in(&maps, window, |view, _, event: &MapsEvent, window, cx| match event {
            MapsEvent::Retile => view.stage.update(cx, |stage, cx| stage.retile(cx)),
            MapsEvent::PinWithShot => {}
            MapsEvent::Imported(result) => {
                let note = match result {
                    Ok(Imported { found, added, updated }) => {
                        let count = |n: &usize| Arg::Num(*n as f64);
                        let counts = [("found", count(found)), ("added", count(added)), ("updated", count(updated))];
                        toast(t(cx, key::MAP_IMPORTED)).description(tf(cx, key::MAP_IMPORT_COUNTS, &counts)).role(Role::Success)
                    }
                    Err(failure) => note(failed(cx, key::MAP_IMPORT_FAILED, failure)).role(Role::Danger),
                };
                if let Some(toasts) = Toasts::of(window, cx) {
                    toasts.push(note, cx);
                }
            }
        })
        .detach();
        let sidebar = cx.new(|cx| Sidebar::new(maps.clone(), window, cx));
        let card = cx.new(|cx| Card::new(board.clone(), Media::Videos.dir(paths), paths.map_media(), window, cx));
        let reminder = cx.new(|cx| Reminder::new(board.clone(), focus.clone(), cx));
        let compare = cx.new(|cx| CompareBar::new(board.clone(), focus.clone(), cx));
        let linker = cx.new(|cx| TitlePicker::new(maps.clone(), library.clone(), cx));
        // The camera lives with the stage.
        let camera = stage.downgrade();
        maps.update(cx, |maps, _| maps.set_camera(move |cx| camera.upgrade().and_then(|stage| stage.read(cx).view())));
        let library = library.clone();
        Self {
            maps,
            library,
            board,
            stage,
            sidebar,
            card,
            reminder,
            compare,
            more,
            linker,
            sidebar_open: true,
            docked: false,
            up: None,
            focus,
        }
    }

    /// Where the map's tour starts: the stage's menu closed, the sidebar shown.
    pub fn make_room(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stage.update(cx, |stage, cx| stage.close_top(window, cx));
        self.sidebar_open = true;
        cx.notify();
    }

    /// `MapEvent::Up` once per map up in the modal.
    fn tell_up(&mut self, cx: &mut Context<Self>) {
        let board = self.board.read(cx);
        let shown = !self.docked && self.maps.read(cx).is_open(cx) && matches!(board.map, Load::Ready(_));
        let up = board.id().filter(|_| shown).cloned();
        if up.is_some() && up != self.up {
            cx.emit(MapEvent::Up);
        }
        self.up = up;
    }

    /// Whether `⋯` offers PIN HERE on the map shown.
    pub fn offers_pin_here(&self, cx: &App) -> bool {
        more::abilities(self.board.read(cx)).0
    }

    /// The LINK A MAP dialog; whoever draws the page draws it while it is open.
    pub fn linker(&self) -> &Entity<TitlePicker> {
        &self.linker
    }

    pub fn set_docked(&mut self, docked: bool, cx: &mut Context<Self>) {
        self.docked = docked;
        self.more.update(cx, |more, cx| more.set_docked(docked, cx));
        cx.notify();
    }

    pub fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
        self.maps.update(cx, |maps, cx| maps.open(cx));
        self.tell_up(cx);
    }

    /// Lets go of what only an open map needs.
    pub fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.maps.read(cx).is_open(cx) {
            return;
        }
        self.up = None;
        // First: what the card's fields hold goes to the map while it still shows.
        self.card.update(cx, |card, cx| card.hide(window, cx));
        self.maps.update(cx, |maps, cx| maps.close(cx));
        self.stage.update(cx, |stage, _| stage.hide(window));
        self.sidebar.update(cx, |sidebar, cx| sidebar.hide(window, cx));
    }

    fn toolbar(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let maps = self.maps.read(cx);
        let chosen = maps.chosen();
        let tab = |(index, offer): (usize, &MapOffer)| {
            toggle(("map-tab", index), offer.name.clone(), index == chosen, Size::Sm, cx).on_press(cx.listener(move |view, _, _, cx| {
                if view.maps.read(cx).chosen() != index {
                    view.maps.update(cx, |maps, cx| maps.choose(index, cx));
                }
            }))
        };
        bar(Edge::Bottom, cx)
            .h(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .px(tk.u(1.5))
            .gap(tk.u(2.5))
            .child(
                icon_button("map-sidebar", t(cx, key::MAP_SIDEBAR), icon(Icon::Sidebar.path(), 14., tk.color.text_3), 32., cx)
                    .on_press(cx.listener(|view, _, window, cx| view.toggle_sidebar(&ToggleSidebar, window, cx))),
            )
            .child(text(Text::Meta, t(cx, key::MAP_TITLE), cx).text_color(tk.color.text_3))
            .child(
                h_flex()
                    .id("map-tabs")
                    .flex_1()
                    .min_w_0()
                    .gap(tk.u(1.5))
                    .overflow_x_scroll()
                    .children(maps.offers().iter().enumerate().map(tab)),
            )
            // A game with maps of its own takes a plugin's by hand only.
            .when(!self.docked && linkable(maps, cx), |bar| {
                bar.child(button("map-toolbar-link", t(cx, key::MAP_LINK), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(
                    cx.listener(|view, _, window, cx| {
                        let Some(game) = view.library.read(cx).opened().cloned() else { return };
                        view.linker.update(cx, |linker, cx| linker.open(&game, window, cx));
                    }),
                ))
            })
            .when(!self.docked && linked(&self.library, cx), |bar| {
                bar.child(
                    button("map-toolbar-unlink", t(cx, key::MAP_UNLINK), Variant::Outline, Role::Neutral, Size::Sm, cx)
                        .on_press(cx.listener(|view, _, _, cx| unlink(&view.library, cx))),
                )
            })
            .when(!self.docked, |bar| {
                bar.child(
                    icon_button("map-close", t(cx, key::CLOSE), icon(Icon::Close.path(), 12., tk.color.text_3), 32., cx)
                        .on_press(cx.listener(|_, _, _, cx| cx.emit(MapEvent::Close))),
                )
            })
    }

    /// Escape: the innermost open thing closes first, then COMPARE ON MAP, the map last.
    fn back(&mut self, _: &CloseMap, window: &mut Window, cx: &mut Context<Self>) {
        let closed =
            self.card.update(cx, |card, cx| card.close_top(window, cx)) || self.stage.update(cx, |stage, cx| stage.close_top(window, cx));
        if closed {
            return;
        }
        // A card's field may have held the focus: the next Escape must still reach the map.
        if self.board.update(cx, |board, cx| board.deselect(cx)) {
            self.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
        } else if !self.sidebar.update(cx, |sidebar, cx| sidebar.back(window, cx)) {
            if self.board.read(cx).compare().is_some() {
                self.board.update(cx, |board, cx| board.set_compare(None, cx));
            } else {
                cx.emit(MapEvent::Close);
            }
        }
    }

    fn toggle_sidebar(&mut self, _: &ToggleSidebar, window: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open ^= true;
        // A focused search leaving the tree would take the map's keys with it.
        if !self.sidebar_open && self.sidebar.read(cx).has_focus(window, cx) {
            self.stage.update(cx, |stage, cx| stage.take_focus(window, cx));
        }
        if !self.sidebar_open {
            self.sidebar.update(cx, |sidebar, cx| sidebar.hide(window, cx));
        }
        cx.notify();
    }

    fn find_place(&mut self, _: &FindPlace, window: &mut Window, cx: &mut Context<Self>) {
        if !self.sidebar_open {
            self.sidebar_open = true;
            cx.notify();
        }
        self.sidebar.update(cx, |sidebar, cx| sidebar.focus_search(window, cx));
    }
}

/// The live map following the player, small: in the HUD over the game and in the overlay's dock. Each
/// window keeps its own tiles and images.
pub struct Minimap {
    stage: Entity<Stage>,
}

impl Minimap {
    pub fn new(live: Entity<LiveMap>, cx: &mut Context<Self>) -> Self {
        Self { stage: cx.new(|cx| Stage::mini(live, cx)) }
    }

    /// Lets go of its tiles and images; `window` is the one it was drawn in.
    pub fn hide(&self, window: &mut Window, cx: &mut App) {
        self.stage.update(cx, |stage, _| stage.hide(window));
    }
}

impl Render for Minimap {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.stage.clone()
    }
}

/// A game position: X, Y and Z, each as `number` writes it.
fn position_text(position: [f64; 3], number: fn(f64) -> String, cx: &App) -> String {
    let [ax, ay, az] = key::MAP_AXES.map(|axis| t(cx, axis));
    let [x, y, z] = position.map(number);
    format!("{ax} {x}  {ay} {y}  {az} {z}")
}

/// As the map prints a position.
fn whole(value: f64) -> String {
    format!("{value:.0}")
}

/// As typed: two decimals at most, no trailing zeros.
fn axis(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A typed number, `,` as the decimal point too; never infinite.
fn decimal(typed: &str) -> Option<f64> {
    typed.trim().replace(',', ".").parse::<f64>().ok().filter(|value| value.is_finite())
}

fn group<'a>(map: &'a Map, pin: &Pin) -> &'a Group {
    &map.categories[pin.group.0].groups[pin.group.1]
}

/// `Category / Group` of a group by its category and place in it.
fn kind(layers: &Layers, (category, group): (usize, usize)) -> String {
    let category = &layers.categories[category];
    format!("{} / {}", category.name, category.groups[group].name)
}

/// The map's named regions, one per name (a region in parts): its first part and the ids of all.
fn named_regions(map: &Map) -> Vec<(&Region, Vec<String>)> {
    let mut seen = FxHashSet::default();
    let parts = |name: &str| map.regions.iter().filter(|part| part.name == name).map(|part| part.id.clone()).collect();
    map.regions
        .iter()
        .filter(|region| !region.name.is_empty() && seen.insert(region.name.as_str()))
        .map(|region| (region, parts(&region.name)))
        .collect()
}

/// The first paragraph of markdown as plain text.
fn plain(markdown: &str) -> String {
    let mut rest = markdown.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
    // Links keep their text.
    let mut text = String::new();
    while let Some(at) = rest.find("](") {
        text.push_str(&rest[..at]);
        rest = closing(&rest[at + 1..]).map_or("", |end| &rest[at + end + 2..]);
    }
    text.push_str(rest);
    // An underscore between letters is the text's own (`red_key`); one at a word's edge marks emphasis.
    let chars: Vec<char> = text.chars().collect();
    let inner = |at: usize| at > 0 && chars[at - 1].is_alphanumeric() && chars.get(at + 1).is_some_and(|next| next.is_alphanumeric());
    let kept = chars.iter().enumerate().filter(|&(at, &c)| if c == '_' { inner(at) } else { !"*#>`[".contains(c) });
    kept.map(|(_, c)| c).collect::<String>().trim().to_owned()
}

/// The `)` closing the `(` that `text` starts with, past pairs inside it.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0;
    text.char_indices().find_map(|(at, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        (depth == 0).then_some(at)
    })
}

impl Render for MapView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar =
            self.sidebar_open.then(|| self.sidebar.clone().cached(StyleRefinement::default().w(px(sidebar::WIDTH)).h_full().flex_none()));
        let map = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(self.stage.clone().cached(StyleRefinement::default().size_full()))
            .child(self.reminder.clone().cached(StyleRefinement::default().absolute().top(px(MARGIN)).left(px(MARGIN))))
            .child(self.compare.clone().cached(StyleRefinement::default().absolute().top(px(MARGIN)).left_0().right_0()))
            .child(self.card.clone().cached(StyleRefinement::default().absolute().top_0().left_0().size_full()));
        // No fill: the modal's or the dock's pop is the surface.
        v_flex()
            .size_full()
            .track_focus(&self.focus)
            .key_context(CONTEXT)
            .on_action(cx.listener(Self::back))
            .on_action(cx.listener(Self::find_place))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(|view, _: &PreviousMedia, _, cx| view.card.update(cx, |card, cx| card.turn(false, cx))))
            .on_action(cx.listener(|view, _: &NextMedia, _, cx| view.card.update(cx, |card, cx| card.turn(true, cx))))
            .child(self.toolbar(cx))
            .child(h_flex().flex_1().min_h_0().items_start().children(sidebar).child(map))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain_text_keeps_what_links_say() {
        assert_eq!(
            super::plain(
                "
**Read** [Fallout](https://w/Fallout_(series)) or [Gate](pin:a).
More"
            ),
            "Read Fallout or Gate."
        );
        assert_eq!(super::plain("Use the red_key, _not_ this"), "Use the red_key, not this");
    }
}
