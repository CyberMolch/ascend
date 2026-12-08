//! The combined page: the title bar and the navigation, then the control center or the library (the installed games
//! and the open game's pane), and the status bar. It makes the slices' entities and lays out their views; over a game
//! the overlay's `Hud` takes its place.

mod control;
mod disclaimer;
mod header;
mod hero;
mod hosted;
mod nav;
mod setup_notice;
mod signed_out;
mod status;
mod update_notice;

use std::sync::Arc;

use client::{Registry, library::Game, storage::Paths};
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, IntoElement, KeystrokeEvent, Modifiers, Render, ScrollHandle, StyleRefinement, Window,
    component::{h_flex, scroll::ScrollableElement, v_flex},
    div,
    prelude::*,
    px,
};
use tweak_ui::widgets::Dialogs;

use crate::{
    about::AboutView,
    account::Account,
    cheats::CheatList,
    crash,
    help::{Bridge, Help},
    hotkeys::{HotkeySettings, Hotkeys, hotkeys_scope},
    input::Input,
    library::{GamePicker, Library, Marks, Sidebar, sidebar_edge, vacant},
    log_view::{LogEvent, LogView},
    map::{MapEvent, MapView, Maps, map_panel, paneled},
    overlay::{Entered, Hud, InGame, Layer, OverlaySettings, pin_caps},
    plugins::{Plugins, PluginsView},
    remote::{Remote, RemoteView, Serve},
    resources::{Resources, ResourcesEvent, ResourcesView},
    run::{Ask, Elevation, RunEvent, Runs, session_panel},
    settings::{Folders, Looked, Panels, Settings, SettingsView, Tabs},
    setup::Setup,
    sounds::{Cues, SoundsView},
    sources::Sources,
    systray::TrayIcon,
    trainer::{TrainerEvent, Trainers},
    update::{UpdatePanel, Updates},
};
use control::{ControlCenter, Owners, ToLibrary};
use disclaimer::Disclaimer;
pub(crate) use header::{BRAND, SUITE};
use header::{System, header, search_box};
use hero::{Hero, banner, pinned};
use hosted::HostedGame;
use nav::{View, nav};
use setup_notice::SetupNotice;
use signed_out::SignedOut;
use status::status_bar;
use update_notice::{Opened, Settled, UpdateNotice};

// Below this pane width the side panels drop under the cheat list.
const WIDE_PANE: f32 = 900.;
const SIDE_WIDTH: f32 = 280.;
const SESSION_WIDTH: f32 = 300.;

pub struct Page {
    view: View,
    control: Entity<ControlCenter>,
    setup: Entity<Setup>,
    account: Entity<Account>,
    library: Entity<Library>,
    trainers: Entity<Trainers>,
    runs: Entity<Runs>,
    hotkeys: Entity<Hotkeys>,
    sidebar: Entity<Sidebar>,
    picker: Entity<GamePicker>,
    settings: Entity<Settings>,
    settings_view: Entity<SettingsView>,
    /// None in a build without the remote panel's server.
    remote_view: Option<Entity<RemoteView>>,
    help: Entity<Help>,
    /// Impulse runs as administrator.
    elevated: bool,
    _tray: Entity<TrayIcon>,
    layer: Entity<Layer>,
    // Drawn in place of the page while over a game.
    hud: Entity<Hud>,
    log: Entity<LogView>,
    maps: Entity<Maps>,
    map: Entity<MapView>,
    resources: Entity<Resources>,
    cheat_list: Entity<CheatList>,
    hero: Entity<Hero>,
    /// The open game's pane: the hero's bar stays over it.
    scroll: ScrollHandle,
    updates: Entity<Updates>,
    // The notices open their own dialogs; the page keeps the last of the chain, which holds those before it. The
    // header opens the sign-in again.
    signed_out: Entity<SignedOut>,
    _update_notice: Entity<UpdateNotice>,
    _hosted: Option<Entity<HostedGame>>,
    _cues: Entity<Cues>,
    _sources: Entity<Sources>,
}

impl Page {
    pub fn new(
        registry: Arc<Registry>,
        plugins: Arc<client::plugins::Plugins>,
        paths: Paths,
        serve: Option<Serve>,
        elevation: Elevation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let sources = cx.new(|cx| Sources::new(&registry, cx));
        let settings = cx.new(|cx| Settings::new(&paths, registry.clone(), &sources, cx));
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        let disclaimer = cx.new(|cx| Disclaimer::new(settings.clone(), registry.clone(), window, cx));
        let setup = cx.new(|cx| Setup::new(registry.clone(), &sources, cx));
        let folders = cx.new(|cx| Folders::new(registry.clone(), &setup, cx));
        let library = cx.new(|cx| Library::new(registry.clone(), &paths, settings.clone(), cx));
        cx.observe(&library, |_, _, cx| cx.notify()).detach();
        let account = cx.new(|cx| Account::new(registry.clone(), &library, &setup, cx));
        cx.observe(&account, |_, _, cx| cx.notify()).detach();
        cx.observe(&setup, |_, _, cx| cx.notify()).detach();
        let setup_notice = cx.new(|cx| SetupNotice::new(setup.clone(), disclaimer, window, cx));
        let signed_out = cx.new(|cx| SignedOut::new(account.clone(), setup_notice.clone(), registry.clone(), window, cx));
        let trainers = cx.new(|cx| Trainers::new(registry.clone(), &paths, library.clone(), &account, cx));
        cx.observe(&trainers, |_, _, cx| cx.notify()).detach();
        let runs = cx.new(|cx| Runs::new(library.clone(), trainers.clone(), elevation.resume, elevation.restart, cx));
        cx.observe(&runs, |_, _, cx| cx.notify()).detach();
        let hosted = elevation.hosted.map(|game| cx.new(|cx| HostedGame::new(game, signed_out.clone(), account.clone(), runs.clone(), cx)));
        crash::watch(&runs, cx);
        let log = cx.new(|cx| LogView::new(window, cx));
        cx.subscribe(&log, |_, _, _: &LogEvent, cx| cx.notify()).detach();
        let maps = cx.new(|cx| Maps::new(registry.clone(), &paths, library.clone(), runs.clone(), trainers.clone(), &sources, cx));
        // The map panel reads the open game's offers and the titles to link.
        cx.observe(&maps, |_, _, cx| cx.notify()).detach();
        let resources = cx.new(|cx| Resources::new(registry.clone(), &paths, &sources, cx));
        let plugins = cx.new(|cx| Plugins::new(plugins, cx));
        // Only a source the page reads from reloads it: a plugin's answer cache must not stop a live trainer.
        let plays = registry.clone();
        cx.subscribe(&resources, move |page, _, event: &ResourcesEvent, cx| match event {
            ResourcesEvent::Cleared(sources) if sources.iter().any(|source| plays.plays(source)) => page.reload(cx),
            ResourcesEvent::Cleared(_) => {}
        })
        .detach();
        let picker = cx.new(|_| GamePicker::new(library.clone()));
        let in_game = cx.new(|cx| InGame::new(registry.clone(), &runs, &settings, &trainers, cx));
        let input = cx.new(|cx| Input::new(&runs, cx));
        let layer = cx.new(|cx| Layer::new(&paths, &runs, &settings, input.clone(), in_game.clone(), window, cx));
        let ask = cx.new(|cx| Ask::new(runs.clone(), settings.clone(), window, cx));
        let hero = cx.new(|cx| {
            Hero::new(library.clone(), trainers.clone(), runs.clone(), ask.clone(), layer.clone(), picker.clone(), settings.clone(), cx)
        });
        let hotkeys = cx.new(|cx| Hotkeys::new(&paths, &library, trainers.clone(), runs.clone(), input, window, cx));
        cx.observe(&hotkeys, |_, _, cx| cx.notify()).detach();
        let pin_caps = pin_caps(&layer, &hotkeys, &trainers, cx);
        let map = cx.new(|cx| MapView::new(maps.clone(), &library, &paths, pin_caps, window, cx));
        cx.subscribe_in(&map, window, |page, map, event: &MapEvent, window, cx| match event {
            MapEvent::Up => page.help.update(cx, |help, cx| help.map_tour(false, window, cx)),
            MapEvent::Tour => page.help.update(cx, |help, cx| help.map_tour(true, window, cx)),
            // Over a game the map is a dock, and Escape's last step leaves the overlay.
            MapEvent::Close if page.layer.read(cx).is_over() => page.layer.read(cx).leave(),
            MapEvent::Close => map.update(cx, |map, cx| map.hide(window, cx)),
        })
        .detach();
        let cheat_list =
            cx.new(|cx| CheatList::new(library.clone(), trainers.clone(), runs.clone(), hotkeys.clone(), picker.clone(), window, cx));
        cx.observe(&cheat_list, |_, _, cx| cx.notify()).detach();
        let cues = cx.new(|cx| Cues::new(&runs, &trainers, &settings, cx));
        let updates = cx.new(|cx| Updates::new(settings.clone(), runs.clone(), &paths, cx));
        cx.observe(&updates, |_, _, cx| cx.notify()).detach();
        let update_notice = cx.new(|cx| UpdateNotice::new(updates.clone(), signed_out.clone(), window, cx));
        let update_panel = cx.new(|cx| UpdatePanel::new(updates.clone(), settings.clone(), cx));
        let tabs = Tabs {
            overlay: cx.new(|cx| OverlaySettings::new(layer.clone(), hotkeys.clone(), trainers.clone(), settings.clone(), cx)).into(),
            hotkeys: cx.new(|cx| HotkeySettings::new(hotkeys.clone(), cx)).into(),
            sounds: cx.new(|cx| SoundsView::new(settings.clone(), cues.clone(), cx)).into(),
            resources: cx.new(|cx| ResourcesView::new(resources.clone(), cx)).into(),
            plugins: cx.new(|cx| PluginsView::new(plugins.clone(), window, cx)).into(),
            about: cx.new(|_| AboutView::new(update_panel.into())).into(),
        };
        let open_setup = move |window: &mut Window, cx: &mut App| setup_notice.update(cx, |notice, cx| notice.open(window, cx));
        let settings_view = cx.new(|cx| SettingsView::new(settings.clone(), folders, tabs, open_setup, window, cx));
        let remote_view = serve.map(|serve| {
            let owners = (library.clone(), trainers.clone(), runs.clone());
            let remote = cx.new(|cx| Remote::new(serve, settings.clone(), owners, &paths, cx));
            cx.new(|cx| RemoteView::new(remote, settings.clone(), window, cx))
        });
        // A dialog over Settings would leave it mounted beneath.
        cx.subscribe_in(&update_notice, window, |page, _, _: &Opened, window, cx| {
            page.settings_view.update(cx, |view, cx| view.close(window, cx));
        })
        .detach();
        let bridge = Bridge {
            library: library.clone(),
            trainers: trainers.clone(),
            map: map.clone(),
            remote: remote_view.is_some(),
            clear: Box::new({
                let page = cx.weak_entity();
                move |window: &mut Window, cx: &mut App| _ = page.update(cx, |page, cx| page.clear(window, cx))
            }),
        };
        let help = cx.new(|cx| Help::new(bridge, settings.clone(), window, cx));
        let control = {
            let (ask, hotkeys, settings_view, remote, updates) =
                (ask.clone(), hotkeys.clone(), settings_view.clone(), remote_view.clone(), updates.clone());
            let owners = Owners {
                library: library.clone(),
                trainers: trainers.clone(),
                runs: runs.clone(),
                ask,
                hotkeys,
                settings: settings.clone(),
                settings_view,
                remote,
                updates,
            };
            let (setup, account) = (setup.clone(), account.clone());
            cx.new(|cx| ControlCenter::new(owners, move |cx| System::of(setup.read(cx), account.read(cx)), window, cx))
        };
        cx.subscribe(&control, |page, _, _: &ToLibrary, cx| page.show(View::Library, cx)).detach();
        let marks = {
            let (trainers, runs) = (trainers.clone(), runs.clone());
            move |cx: &App| Marks { favorites: trainers.read(cx).favorites().cloned().collect(), live: runs.read(cx).live().cloned() }
        };
        let touring = {
            let help = help.clone();
            move |cx: &App| help.read(cx).touring(cx)
        };
        let sidebar = cx.new(|cx| {
            // What `marks` and `touring` read: a cheat's value or key leaves the list alone.
            cx.subscribe(&trainers, |sidebar: &mut Sidebar, _, event: &TrainerEvent, cx| {
                if matches!(event, TrainerEvent::Changed(_)) {
                    sidebar.remark(cx);
                }
            })
            .detach();
            cx.subscribe(&runs, |sidebar: &mut Sidebar, _, event: &RunEvent, cx| {
                if !matches!(event, RunEvent::Pressed(_)) {
                    sidebar.remark(cx);
                }
            })
            .detach();
            cx.observe(&help, |_, _, cx| cx.notify()).detach();
            Sidebar::new(library.clone(), settings.clone(), picker.clone(), marks, touring, window, cx)
        });
        cx.subscribe_in(&update_notice, window, |page, _, _: &Settled, window, cx| {
            page.help.update(cx, |help, cx| help.onboard(window, cx));
        })
        .detach();
        cx.subscribe(&settings_view, move |page, _, _: &Looked, cx| {
            page.resources.update(cx, |resources, cx| resources.measure(cx));
            plugins.update(cx, |plugins, cx| plugins.refresh(cx));
        })
        .detach();
        let hud = cx.new(|cx| {
            let (library, trainers, runs, hotkeys) = (library.clone(), trainers.clone(), runs.clone(), hotkeys.clone());
            Hud::new(
                layer.clone(),
                library,
                trainers,
                runs,
                ask.clone(),
                hotkeys,
                maps.clone(),
                map.clone(),
                cheat_list.clone(),
                picker.clone(),
                in_game,
                &settings,
                &paths,
                window,
                cx,
            )
        });
        cx.observe(&layer, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&hud, window, |page, _, _: &Entered, window, cx| {
            page.help.update(cx, |help, cx| help.exit(cx));
            page.clear(window, cx);
        })
        .detach();
        cx.observe_keystrokes(Self::keys).detach();
        let tray = cx.new(|cx| TrayIcon::new(library.clone(), runs.clone(), layer.clone(), settings.clone(), window, cx));
        Self {
            view: View::default(),
            control,
            setup,
            hotkeys,
            sidebar,
            picker,
            account,
            library,
            trainers,
            runs,
            settings,
            settings_view,
            remote_view,
            help,
            elevated: elevation.elevated,
            _tray: tray,
            layer,
            hud,
            log,
            maps,
            map,
            resources,
            cheat_list,
            hero,
            scroll: ScrollHandle::new(),
            updates,
            signed_out,
            _update_notice: update_notice,
            _hosted: hosted,
            _cues: cues,
            _sources: sources,
        }
    }

    /// The map `Root` shows over the page.
    pub fn map(&self) -> &Entity<MapView> {
        &self.map
    }

    /// HELP, whose tours `Root` draws over everything.
    pub fn help(&self) -> &Entity<Help> {
        &self.help
    }

    /// Whether the page is over a game: `Root` draws no stage then.
    pub fn layer(&self) -> &Entity<Layer> {
        &self.layer
    }

    fn game(&self, cx: &App) -> Option<Arc<Game>> {
        self.library.read(cx).opened().cloned()
    }

    /// The open map shows over the page; over a game it is in a dock.
    pub fn map_modal(&self, cx: &App) -> bool {
        !self.layer.read(cx).is_over() && self.maps.read(cx).is_open(cx)
    }

    /// Closes what lies over the page: its menus, dialogs and the log. The library comes up: a tour and the HUD's
    /// return lead to its game.
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.view = View::Library;
        self.hero.update(cx, |hero, cx| hero.close(cx));
        self.help.update(cx, |help, cx| help.close(window, cx));
        self.picker.update(cx, |picker, cx| picker.dismiss(window, cx));
        self.settings_view.update(cx, |view, cx| view.close(window, cx));
        if let Some(remote) = &self.remote_view {
            remote.update(cx, |view, cx| view.close(window, cx));
        }
        self.log.update(cx, |log, cx| log.close(cx));
        cx.notify();
    }

    /// Fills the page anew after a source's caches were cleared. The session stays: it is not a cache, but it
    /// is asked for again.
    fn reload(&mut self, cx: &mut Context<Self>) {
        log::info!("caches cleared");
        self.library.update(cx, |library, cx| library.reload(cx));
        self.account.update(cx, |account, cx| account.reload(cx));
        // The run keeps what it leaves on first, from the trainers about to go.
        self.runs.update(cx, |runs, cx| runs.stop(cx));
        self.trainers.update(cx, |trainers, cx| trainers.clear(cx));
        cx.notify();
    }

    fn pane(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let tk = tweak_ui::tokens(cx);
        let Some(game) = self.game(cx) else {
            return div().flex_1().p(tk.u(6.)).child(vacant(self.library.read(cx), cx)).into_any_element();
        };
        let cheats = self.cheat_list.clone().into_any_element();
        let mapped = paneled(&self.map, cx);
        // A game not installed has no session.
        let installed = game.installed();
        let body = div().flex().gap(tk.u(5.)).px(tk.u(6.)).pt(tk.u(5.)).pb(tk.u(7.));
        let body = match self.settings.read(cx).prefs().panels {
            // Without a map the session takes the row alone, as a strip.
            Panels::Top if !mapped => body.flex_col().when(installed, |body| body.child(self.session(&game, true, cx))).child(cheats),
            Panels::Top => {
                let map = map_panel(&self.map, &game, cx).flex_1().min_w_0();
                let row = h_flex().items_stretch().gap(tk.u(4.)).child(map);
                let row = row.when(installed, |row| row.child(self.session(&game, false, cx).w(px(SESSION_WIDTH)).flex_none()));
                body.flex_col().child(row).child(cheats)
            }
            Panels::Side => {
                let wide = window.viewport_size().width >= px(self.sidebar.read(cx).width(cx) + WIDE_PANE);
                let side = match wide {
                    true => v_flex().flex_none(),
                    false => h_flex().items_start(),
                };
                let side = side.gap(tk.u(4.)).child(map_panel(&self.map, &game, cx).w(px(SIDE_WIDTH)).flex_none());
                let side = side.when(installed, |side| side.child(self.session(&game, false, cx).when(!wide, |panel| panel.flex_1())));
                body.when(!wide, |body| body.flex_col()).when(wide, |body| body.items_start()).child(cheats).child(side)
            }
        };
        let banner = banner(&game, self.trainers.read(cx), !self.settings.read(cx).prefs().no_banner, cx);
        let pane = v_flex().id("pane").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(banner).child(body.flex_none());
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(pane)
            .child(pinned(&self.hero, &self.scroll, cx))
            .vertical_scrollbar(&self.scroll)
            .into_any_element()
    }

    /// Ctrl+K (the search) and F1 (HELP), seen whatever has the focus (a key nobody binds reaches no element then); not
    /// over the game, a dialog or a tour.
    fn keys(&mut self, event: &KeystrokeEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let search = keystroke.key == "k" && keystroke.modifiers == Modifiers::control();
        if !search && (keystroke.key != "f1" || keystroke.modifiers.modified()) {
            return;
        }
        let covered = Dialogs::of(window, cx).is_some_and(|dialogs| dialogs.any_open(cx))
            || self.help.read(cx).touring(cx)
            || self.log.read(cx).is_open()
            || self.layer.read(cx).is_over()
            || self.map_modal(cx);
        match (covered, search) {
            (true, _) => {}
            (false, true) => self.picker.update(cx, |picker, cx| picker.find(window, cx)),
            (false, false) => self.help.update(cx, |help, cx| help.open(window, cx)),
        }
    }

    fn session(&self, game: &Game, strip: bool, cx: &App) -> Div {
        session_panel(self.runs.read(cx), self.trainers.read(cx), game, strip, hotkeys_scope(&self.hotkeys, cx), cx)
    }
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.layer.read(cx).is_over() {
            return self.hud.clone().into_any_element();
        }
        v_flex()
            .relative()
            .size_full()
            .child(header(
                search_box(self.library.read(cx), &self.picker, cx),
                System::of(self.setup.read(cx), self.account.read(cx)),
                self.account.read(cx),
                &self.signed_out,
                &self.settings_view,
                self.remote_view.as_ref(),
                &self.help,
                self.elevated,
                window,
                cx,
            ))
            .child(nav(self.view, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .map(|body| match self.view {
                        View::Control => body.child(self.control.clone()),
                        View::Library => body
                            .child(
                                self.sidebar
                                    .clone()
                                    .cached(StyleRefinement::default().w(px(self.sidebar.read(cx).width(cx))).h_full().flex_none()),
                            )
                            .child(self.pane(window, cx))
                            // After the pane, whose hitboxes would cover it.
                            .children(sidebar_edge(&self.sidebar, cx)),
                    })
                    .when(self.log.read(cx).is_open(), |body| {
                        body.child(div().occlude().absolute().top_0().left_0().size_full().child(self.log.clone()))
                    }),
            )
            .child(status_bar(
                &self.log,
                &self.updates,
                self.runs.read(cx),
                self.library.read(cx),
                self.trainers.read(cx),
                self.hotkeys.read(cx),
                cx,
            ))
            .into_any_element()
    }
}
