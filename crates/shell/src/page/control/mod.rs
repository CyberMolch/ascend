//! The control center: the page's first view. A session's start for a chosen game, cards that lead to the slices
//! (collections and favorites, the overlay, the remote panel, hotkeys, updates) and the installed games as tiles. It
//! holds no state of theirs: it reads the owners and sends their commands; LIBRARY is the page's (`ControlEvent`).

mod games;
mod tiles;

use std::sync::Arc;

use client::library::{Game, GameId};
use gpui_kit::{
    App, Context, Entity, EventEmitter, IntoElement, Render, ScrollHandle, SharedString, Subscription, Window,
    base::Align,
    component::{h_flex, input::InputState, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use i18n::Arg;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{Dropdown, MenuEvent, Press, Size, Variant, WithTip, icon, icon_button, panel, pressable, switch, text, tip},
};

use super::header::System;
use crate::{
    hotkeys::Hotkeys,
    library::Library,
    remote::RemoteView,
    run::{Ask, Runs, State},
    settings::{Settings, SettingsView, Tab},
    trainer::Trainers,
    ui::{
        assets::Icon,
        input::filter_input,
        key,
        text::{t, tf},
    },
    update::{Status, Updates},
};
use games::Filter;
use tiles::{card, leads, well};

/// Below this width the session's card sits over the other cards instead of beside them.
const WIDE: f32 = 1180.;
const SESSION_WIDTH: f32 = 400.;

/// The title bar's word on the PC, as the page reads it.
type SystemOf = Box<dyn Fn(&App) -> Option<System>>;

/// The control center asks the page for the library: a game opened or started from here shows its trainer there.
pub struct ToLibrary;

/// The owners the control center reads and commands, as the page made them.
pub struct Owners {
    pub library: Entity<Library>,
    pub trainers: Entity<Trainers>,
    pub runs: Entity<Runs>,
    pub ask: Entity<Ask>,
    pub hotkeys: Entity<Hotkeys>,
    pub settings: Entity<Settings>,
    pub settings_view: Entity<SettingsView>,
    pub remote: Option<Entity<RemoteView>>,
    pub updates: Entity<Updates>,
}

pub struct ControlCenter {
    owners: Owners,
    system: SystemOf,
    search: Entity<InputState>,
    filter: Filter,
    /// The games as a list instead of tiles.
    listed: bool,
    /// The session's game menu is open.
    menu: bool,
    scroll: ScrollHandle,
    _typed: Subscription,
}

impl EventEmitter<ToLibrary> for ControlCenter {}

impl ControlCenter {
    pub fn new(owners: Owners, system: impl Fn(&App) -> Option<System> + 'static, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&owners.library, |_, _, cx| cx.notify()).detach();
        cx.observe(&owners.trainers, |_, _, cx| cx.notify()).detach();
        cx.observe(&owners.runs, |_, _, cx| cx.notify()).detach();
        cx.observe(&owners.hotkeys, |_, _, cx| cx.notify()).detach();
        cx.observe(&owners.settings, |_, _, cx| cx.notify()).detach();
        cx.observe(&owners.updates, |_, _, cx| cx.notify()).detach();
        if let Some(remote) = &owners.remote {
            cx.observe(remote, |_, _, cx| cx.notify()).detach();
        }
        let (search, typed) = filter_input(key::CONTROL_SEARCH, window, cx);
        Self {
            owners,
            system: Box::new(system),
            search,
            filter: Filter::All,
            listed: false,
            menu: false,
            scroll: ScrollHandle::new(),
            _typed: typed,
        }
    }

    /// Opens `game` in the library and shows it there.
    fn open(&mut self, id: GameId, cx: &mut Context<Self>) {
        self.owners.library.update(cx, |library, cx| library.open(id, cx));
        cx.emit(ToLibrary);
    }

    /// Starts `game` with its trainer, as LAUNCH + ATTACH does, and shows it in the library.
    fn launch(&mut self, game: &Game, window: &mut Window, cx: &mut Context<Self>) {
        let (id, support) = (game.id.clone(), game.support);
        self.owners.library.update(cx, |library, cx| library.open(id.clone(), cx));
        self.owners.ask.update(cx, |ask, cx| ask.launch(id, support, window, cx));
        cx.emit(ToLibrary);
    }

    fn installed(&self, cx: &App) -> Vec<Arc<Game>> {
        self.owners.library.read(cx).games().iter().filter(|game| game.installed()).cloned().collect()
    }

    /// SESSION: the game to start, its button and the PC's state.
    fn session(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let games = self.installed(cx);
        let open = self.owners.library.read(cx).open_id().cloned();
        let chosen = open.as_ref().and_then(|id| games.iter().position(|game| game.id == *id));
        let game = chosen.map(|at| games[at].clone());
        let pick_label = t(cx, key::CONTROL_PICK);
        let shown: SharedString = game.as_ref().map_or(pick_label.clone(), |game| SharedString::from(game.name.to_string()));
        let trigger = pressable("session-game", pick_label.clone(), Variant::Outline, Role::Neutral, Size::Lg, cx)
            .w_full()
            .justify_start()
            .px(tk.u(4.))
            .gap(tk.u(3.))
            .child(icon(Icon::Gamepad.path(), 18., tk.color.text_2))
            .child(text(Text::Field, shown, cx).flex_1().min_w_0().truncate().text_color(tk.color.text_1))
            .child(icon(Icon::ChevronDown.path(), 14., tk.color.text_3));
        let options: Vec<SharedString> = games.iter().map(|game| SharedString::from(game.name.to_string())).collect();
        let view = cx.weak_entity();
        let picked = games.iter().map(|game| game.id.clone()).collect::<Vec<_>>();
        let on_event = move |event, _: &mut Window, cx: &mut App| {
            view.update(cx, |view, cx| {
                match event {
                    MenuEvent::Pick(at) => {
                        view.menu = false;
                        if let Some(id) = picked.get(at) {
                            view.owners.library.update(cx, |library, cx| library.open(id.clone(), cx));
                        }
                    }
                    MenuEvent::Open(open) => view.menu = open,
                    MenuEvent::PickIn(..) => {}
                }
                cx.notify();
            })
            .ok();
        };
        let menu = Dropdown::new(move |_| trigger, pick_label, options, chosen.unwrap_or(usize::MAX), on_event)
            .align(Align::Start)
            .width(px(SESSION_WIDTH - 48.))
            .open(self.menu);
        let start = self.start_button(game.as_ref(), cx);
        let app: &App = cx;
        let system = (self.system)(app);
        let (dot, said) = match system {
            Some(System::Ready) => (tk.color.success.base, t(cx, key::CONTROL_READY)),
            Some(System::Missing) => (tk.color.warning.base, t(cx, key::CONTROL_MISSING)),
            None => (tk.color.text_4, t(cx, key::CONTROL_WAITING)),
        };
        let count = tf(cx, key::CONTROL_GAMES, &[("count", Arg::Num(games.len() as f64))]);
        // `min_w_0`: a text's widest line is not the card's least width; the card is as wide as its place.
        panel(cx)
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(tk.u(4.))
            .p(tk.u(6.))
            .child(
                h_flex().gap(tk.u(4.)).child(well(Icon::Gamepad, 72., tk.color.accent.ink, cx)).child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(tk.u(1.5))
                        .child(text(Text::Headline, t(cx, key::CONTROL_SESSION), cx).text_color(tk.color.text_1))
                        .child(text(Text::Body, t(cx, key::CONTROL_SESSION_ABOUT), cx).text_color(tk.color.text_2)),
                ),
            )
            .child(menu)
            .child(start)
            .child(
                h_flex()
                    .justify_center()
                    .gap(tk.u(2.))
                    .child(div().size(px(8.)).flex_none().rounded_full().bg(dot))
                    .child(text(Text::Meta, said, cx).text_color(tk.color.text_2))
                    .child(text(Text::Meta, "·", cx).text_color(tk.color.text_4))
                    .child(text(Text::Meta, count, cx).text_color(tk.color.text_2)),
            )
    }

    /// START WITH TRAINER for the chosen game; its trainer while it runs; nothing to press without a game.
    fn start_button(&self, game: Option<&Arc<Game>>, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let runs = self.owners.runs.read(cx);
        let busy = game.is_some_and(|game| matches!(runs.state(&game.id), State::Starting(_) | State::Live | State::Stopping));
        if let Some(game) = game.filter(|_| busy) {
            let id = game.id.clone();
            let label = t(cx, key::CONTROL_OPEN_TRAINER);
            return pressable("session-start", label.clone(), Variant::Soft, Role::Accent, Size::Lg, cx)
                .w_full()
                .gap(tk.u(3.))
                .on_press(cx.listener(move |view, _, _, cx| view.open(id.clone(), cx)))
                .child(icon(Icon::ChevronRight.path(), 14., tk.color.accent.ink))
                .child(label);
        }
        let launchable = game.is_some_and(|game| runs.can_start(game, cx));
        let label = t(cx, key::RUN_LAUNCH);
        let game = game.cloned();
        pressable("session-start", label.clone(), Variant::Solid, Role::Accent, Size::Lg, cx)
            .w_full()
            .gap(tk.u(3.))
            .on_press_unless(
                !launchable,
                cx.listener(move |view, _, window, cx| {
                    if let Some(game) = &game {
                        view.launch(game, window, cx);
                    }
                }),
            )
            .child(icon(Icon::Play.path(), 14., tk.color.accent.fg))
            .child(label)
    }

    /// The cards beside the session: two rows of two, then the updates across.
    fn cards(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let favorites = self.owners.trainers.read(cx).favorites().count();
        let collections = card(
            "card-collections",
            Icon::Star,
            t(cx, key::CONTROL_COLLECTIONS),
            t(cx, key::CONTROL_COLLECTIONS_ABOUT),
            leads(Some((tf(cx, key::CONTROL_FAVORITES, &[("count", Arg::Num(favorites as f64))]), Role::Accent)), cx),
            cx,
        )
        .on_press(cx.listener(|view, _, _, cx| {
            view.filter = Filter::Favorites;
            cx.notify();
        }));
        let in_game = self.owners.settings.read(cx).prefs().overlay_in_game();
        let mode = t(cx, if in_game { key::OVERLAY_MODE_IN_GAME } else { key::OVERLAY_MODE_OVER });
        let overlay = card(
            "card-overlay",
            Icon::Monitor,
            t(cx, key::CONTROL_OVERLAY),
            t(cx, key::CONTROL_OVERLAY_ABOUT),
            leads(Some((mode, Role::Accent)), cx),
            cx,
        )
        .on_press(cx.listener(|view, _, window, cx| view.settings_at(Tab::Overlay, window, cx)));
        let enabled = self.owners.hotkeys.read(cx).enabled();
        let keys = (t(cx, if enabled { key::ON } else { key::OFF }), if enabled { Role::Success } else { Role::Neutral });
        let hotkeys =
            card("card-hotkeys", Icon::Keyboard, t(cx, key::CONTROL_HOTKEYS), t(cx, key::CONTROL_HOTKEYS_ABOUT), leads(Some(keys), cx), cx)
                .on_press(cx.listener(|view, _, window, cx| view.settings_at(Tab::Hotkeys, window, cx)));
        let version = SharedString::new_static(env!("CARGO_PKG_VERSION"));
        let state = match self.owners.updates.read(cx).status() {
            Status::NoFeed => Some((t(cx, key::CONTROL_UPDATE_NONE), Role::Neutral)),
            Status::Current => Some((t(cx, key::CONTROL_UPDATE_CURRENT), Role::Success)),
            Status::Available(_) | Status::Downloading(_) | Status::Ready(_) => Some((t(cx, key::CONTROL_UPDATE_NEW), Role::Accent)),
            Status::CheckFailed | Status::InstallFailed => Some((t(cx, key::CONTROL_UPDATE_FAILED), Role::Warning)),
            Status::Idle | Status::Checking | Status::Skipped(_) => None,
        };
        let updates = card(
            "card-updates",
            Icon::Refresh,
            t(cx, key::CONTROL_UPDATES),
            tf(cx, key::CONTROL_UPDATES_ABOUT, &[("version", Arg::Str(&version))]),
            leads(state, cx),
            cx,
        )
        .on_press(cx.listener(|view, _, window, cx| view.settings_at(Tab::About, window, cx)));
        let remote = self.owners.remote.as_ref().map(|remote| self.remote_card(remote, cx));
        v_flex()
            .flex_1()
            .min_w_0()
            .gap(tk.u(4.))
            .child(h_flex().items_stretch().gap(tk.u(4.)).child(collections).child(overlay))
            .child(h_flex().items_stretch().gap(tk.u(4.)).children(remote).child(hotkeys))
            .child(updates)
    }

    /// REMOTE ACCESS: the phone access switch on the card, the panel's dialog on the rest of it.
    fn remote_card(&self, remote: &Entity<RemoteView>, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let on = self.owners.settings.read(cx).prefs().remote;
        let serving = remote.read(cx).serving(cx);
        let state = match serving {
            true => (t(cx, key::CONTROL_ACTIVE), Role::Success),
            false => (t(cx, key::OFF), Role::Neutral),
        };
        let settings = self.owners.settings.clone();
        let toggle = switch("card-remote-switch", t(cx, key::REMOTE_SWITCH), on, cx).on_press(move |_, _, cx| {
            // The card under it opens the dialog.
            cx.stop_propagation();
            settings.update(cx, |settings, cx| settings.edit(|prefs| prefs.remote = !on, cx));
        });
        let trail = v_flex().items_end().gap(tk.u(2.)).child(toggle).child(tweak_ui::widgets::badge(state.0, state.1, cx));
        let open = remote.clone();
        card(
            "card-remote",
            Icon::Wifi,
            t(cx, key::CONTROL_REMOTE),
            t(cx, key::CONTROL_REMOTE_ABOUT),
            h_flex().gap(tk.u(3.)).child(trail).child(icon(Icon::ChevronRight.path(), 16., tk.color.text_3)),
            cx,
        )
        .on_press(move |_, window, cx| open.update(cx, |view, cx| view.open(window, cx)))
    }

    fn settings_at(&self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        self.owners.settings_view.update(cx, |view, cx| view.open_at(tab, window, cx));
    }

    /// The grid's and the list's switch.
    fn layout_buttons(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let button = |id: &'static str, glyph: Icon, name: SharedString, on: bool, listed: bool, cx: &Context<Self>| {
            let ink = if on { tk.color.accent.ink } else { tk.color.text_3 };
            icon_button(id, name.clone(), icon(glyph.path(), 18., ink), 36., cx)
                .when(on, |button| button.bg(tk.color.accent.soft))
                .on_press(cx.listener(move |view, _, _, cx| {
                    view.listed = listed;
                    cx.notify();
                }))
                .tip(tip(name))
        };
        let (tiles, list) = (t(cx, key::CONTROL_TILES), t(cx, key::CONTROL_LIST));
        let listed = self.listed;
        h_flex().gap(tk.u(1.5)).child(button("games-tiles", Icon::Grid, tiles, !listed, false, cx)).child(button(
            "games-list",
            Icon::List,
            list,
            listed,
            true,
            cx,
        ))
    }
}

impl Render for ControlCenter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let wide = window.viewport_size().width >= px(WIDE);
        let session = self.session(cx).into_any_element();
        let cards = self.cards(cx).into_any_element();
        let overview = match wide {
            true => h_flex()
                .items_stretch()
                .gap(tk.u(5.))
                .child(div().w(px(SESSION_WIDTH)).flex_none().min_w_0().flex().child(session))
                .child(cards),
            false => v_flex().gap(tk.u(5.)).child(session).child(cards),
        };
        let games = self.games(cx);
        let body = v_flex().px(tk.u(6.)).pt(tk.u(4.)).pb(tk.u(8.)).gap(tk.u(8.)).child(overview).child(games);
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(v_flex().id("control").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(body))
            .vertical_scrollbar(&self.scroll)
    }
}
