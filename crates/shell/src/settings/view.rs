//! The SETTINGS dialog: its tabs, APPEARANCE (`appearance.rs`) and APP here; the others are views of their own slices.

use std::rc::Rc;

use gpui_kit::{
    AnyView, App, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString, Window,
    component::{h_flex, input::InputState, scroll::ScrollableElement},
    div,
    prelude::*,
    px,
};
use i18n::Key;
use tweak_ui::{
    Role, Text, tokens,
    widgets::{DialogHandle, WithTip, badge, clipped, hint, icon, name, switch, tabs, tip},
};

use super::{Folders, Prefs, Settings, Shown, fonts::Face, look_fields::LookFields};
use crate::ui::{
    assets::Icon,
    dialog::{Kept, show, titled},
    key,
    text::t,
};
use client::looks::Refused;

/// A tab of the dialog: the title bar's navigation and the control center open one by name.
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Appearance,
    Overlay,
    Hotkeys,
    Sounds,
    App,
    Resources,
    Plugins,
    About,
}

const TABS: [(Key, Tab); 8] = [
    (key::SETTINGS_APPEARANCE, Tab::Appearance),
    (key::SETTINGS_OVERLAY, Tab::Overlay),
    (key::SETTINGS_HOTKEYS, Tab::Hotkeys),
    (key::SETTINGS_SOUNDS, Tab::Sounds),
    (key::SETTINGS_APP, Tab::App),
    (key::SETTINGS_RESOURCES, Tab::Resources),
    (key::SETTINGS_PLUGINS, Tab::Plugins),
    (key::SETTINGS_ABOUT, Tab::About),
];

/// The dialog's open list: a folder row's picks, the languages, the stages or a font picker's families.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Menu {
    Folder(usize),
    Language,
    Stage,
    Font(Face),
}

/// Which folds of the APPEARANCE tab are open.
#[derive(Default)]
pub(super) struct Folds {
    pub details: bool,
    pub color: bool,
    pub advanced: bool,
}

/// What opens a dialog of another slice, given from above.
type Opener = dyn Fn(&mut Window, &mut App);

/// The tabs other slices draw.
pub struct Tabs {
    pub overlay: AnyView,
    pub hotkeys: AnyView,
    pub sounds: AnyView,
    pub resources: AnyView,
    pub plugins: AnyView,
    pub about: AnyView,
}

/// The dialog opened or showed another tab: what it shows may be read again.
pub struct Looked;

pub struct SettingsView {
    pub(super) settings: Entity<Settings>,
    pub(super) folders: Entity<Folders>,
    // The folder rows' path fields, one per row of `folders`.
    pub(super) fields: Vec<Entity<InputState>>,
    pub(super) look_fields: LookFields,
    pub(super) menu: Option<Menu>,
    /// Why the last look was not saved or renamed.
    pub(super) refused: Option<Refused>,
    /// The id of the saved look whose name is being edited.
    pub(super) renaming: Option<u32>,
    pub(super) folds: Folds,
    tabs: Tabs,
    tab: Tab,
    dialog: Option<DialogHandle>,
    /// Opens the components dialog over this one.
    pub(super) setup: Rc<Opener>,
}

impl EventEmitter<Looked> for SettingsView {}

impl SettingsView {
    pub fn new(
        settings: Entity<Settings>,
        folders: Entity<Folders>,
        tabs: Tabs,
        setup: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.observe(&folders, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&folders, window, |view, folders, &Shown(at), window, cx| view.folder_shown(folders, at, window, cx)).detach();
        let look_fields = LookFields::new(window, cx);
        let view = Self {
            settings,
            folders,
            fields: Vec::new(),
            look_fields,
            menu: None,
            refused: None,
            renaming: None,
            folds: Folds::default(),
            tabs,
            tab: Tab::Appearance,
            dialog: None,
            setup: Rc::new(setup),
        };
        view.fields_follow(window, cx);
        view
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.dialog.is_open(cx)
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open(cx) {
            return;
        }
        // What the last look left open or refused is cleared as the next opens: the card drew it through its exit.
        (self.menu, self.refused, self.renaming) = (None, None, None);
        self.dialog = show(titled(key::SETTINGS, 640., cx.entity(), cx), window, cx);
        // An update may have installed a newer version since the last look.
        self.folders.update(cx, |folders, cx| folders.scan(cx));
        self.fields_follow(window, cx);
        cx.emit(Looked);
        cx.notify();
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.dialog.close(window, cx);
    }

    /// Opens the dialog at `tab`, or turns an open one to it.
    pub fn open_at(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = tab;
        self.open(window, cx);
        cx.notify();
    }

    pub(super) fn edit_prefs(&self, change: impl FnOnce(&mut Prefs), cx: &mut App) {
        self.settings.update(cx, |settings, cx| settings.edit(change, cx));
    }

    fn tabs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let at = TABS.iter().position(|&(_, tab)| tab == self.tab).unwrap_or_default();
        let plugins = TABS.iter().position(|&(_, tab)| tab == Tab::Plugins).unwrap_or_default();
        let (alpha, view) = (t(cx, key::ALPHA), cx.weak_entity());
        let strip = tabs("settings-tabs", t(cx, key::SETTINGS), TABS.map(|(name, _)| t(cx, name)), at, move |at, _, cx| {
            view.update(cx, |view, cx| {
                view.tab = TABS[at].1;
                cx.emit(Looked);
                cx.notify();
            })
            .ok();
        })
        .vertical()
        .badge(plugins, alpha.clone(), badge(alpha, Role::Warning, cx));
        let tk = tokens(cx);
        div().w(px(168.)).flex_none().py(tk.u(2.)).border_r_1().border_color(tk.color.stroke_1).child(strip)
    }

    fn app(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let folders = self.folder_rows(cx);
        let setup = self.setup_row(cx);
        let language = self.language_row(cx);
        let prefs = self.settings.read(cx).prefs();
        let (close_to_tray, hidden, ask_unconfirmed) = (!prefs.quit_on_close, prefs.hide_from_capture, !prefs.skip_unconfirmed_warning);
        let in_game = prefs.overlay_in_game() || client::wine();
        let toggle = |id: &'static str, name: Key, about: Key, note: Option<Key>, on: bool, set: fn(&mut Prefs, bool)| {
            noted(t(cx, name), t(cx, about), note.map(|note| t(cx, note)), cx).child(
                switch(id, t(cx, name), on, cx).on_press(cx.listener(move |view, _, _, cx| view.edit_prefs(|prefs| set(prefs, !on), cx))),
            )
        };
        // The in-game overlay is drawn in the game's own picture, which a capture takes whole.
        let inside = in_game.then_some(key::HIDE_FROM_CAPTURE_INSIDE);
        let tk = tokens(cx);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .px(tk.u(4.5))
            .py(tk.u(1.5))
            .children(folders)
            .child(setup)
            .child(language)
            .child(toggle("close-to-tray", key::CLOSE_TO_TRAY, key::CLOSE_TO_TRAY_HINT, None, close_to_tray, |p, on| p.quit_on_close = !on))
            // On until ALWAYS PLAY was pressed in the question itself.
            .child(toggle("unconfirmed-ask", key::RUN_UNCONFIRMED_ASK, key::RUN_UNCONFIRMED_ASK_HINT, None, ask_unconfirmed, |p, on| {
                p.skip_unconfirmed_warning = !on
            }))
            .child(
                toggle("hide-from-capture", key::HIDE_FROM_CAPTURE, key::HIDE_FROM_CAPTURE_HINT, inside, hidden, |p, on| {
                    p.hide_from_capture = on
                })
                .border_b_0(),
            )
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().items_stretch().min_h(px(300.)).child(self.tabs(cx)).child(
            div().id("settings-page").flex_1().min_w_0().overflow_y_scrollbar().child(match self.tab {
                Tab::Appearance => self.appearance(cx).into_any_element(),
                Tab::Overlay => self.tabs.overlay.clone().into_any_element(),
                Tab::Hotkeys => self.tabs.hotkeys.clone().into_any_element(),
                Tab::Sounds => self.tabs.sounds.clone().into_any_element(),
                Tab::App => self.app(cx).into_any_element(),
                Tab::Resources => self.tabs.resources.clone().into_any_element(),
                Tab::Plugins => self.tabs.plugins.clone().into_any_element(),
                Tab::About => self.tabs.about.clone().into_any_element(),
            }),
        )
    }
}

/// A setting's name over what it does (none: no line).
pub fn label(title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    described(title, about.into(), None, false, cx)
}

/// `note`: a yellow (i) after the name, the text in its tip.
/// `cut`: the hint stays on one line, cut where the box ends, its whole in a tip.
fn described(title: impl Into<SharedString>, about: SharedString, note: Option<SharedString>, cut: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    // Ids of their own: a tab's rows share one id scope, and a tip is keyed by its id.
    let note = note.map(|note| div().id(note.clone()).child(icon(Icon::Info.path(), 13., tk.color.warning.ink)).tip(tip(note)));
    let label = div().flex().flex_col().child(h_flex().gap(tk.u(1.5)).child(name(title, cx)).children(note));
    if about.is_empty() {
        return label;
    }
    // A pixel over the kit's hint: the HUD's mono hint reads small in a settings row.
    let size = tk.text(tk.character.of_text(Text::Hint).size) + px(1.);
    let about = match cut {
        true => clipped(about.clone(), Text::Hint, about).text_color(tk.color.text_3).text_size(size).into_any_element(),
        false => hint(about, cx).text_size(size).into_any_element(),
    };
    // A caps title starts lower in its line than a hint ends, so the pair sits 2 px low in its row: the pad lifts it.
    label.pb(px(4.)).child(about)
}

/// A setting's row: the control the caller adds keeps its width; the hint takes one line. Without one the row is tighter.
pub fn row(title: impl Into<SharedString>, about: impl Into<SharedString>, cx: &App) -> Div {
    noted(title, about, None, cx)
}

/// A `row` whose name carries a note: what matters to some of its users only.
pub fn noted(title: impl Into<SharedString>, about: impl Into<SharedString>, note: Option<SharedString>, cx: &App) -> Div {
    let tk = tokens(cx);
    let about = about.into();
    let (least, pad) = if about.is_empty() { (0., 1.) } else { (56., 2.5) };
    div()
        .flex()
        .items_center()
        .min_h(px(least))
        .py(tk.u(pad))
        .gap(tk.u(4.))
        .border_b_1()
        .border_color(tk.color.stroke_1)
        .child(described(title, about, note, true, cx).flex_1().min_w_0())
}
