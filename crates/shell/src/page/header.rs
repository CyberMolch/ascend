//! The custom title bar: ASCEND's mark and name, the search, the system's state, the remote panel, help, the account
//! and the window's buttons; the places of the app are the navigation under it (`nav`). Gaps drag the window, controls
//! occlude the drag area.

use super::signed_out::SignedOut;
use crate::{
    account::Account,
    help::Help,
    library::{GamePicker, Library},
    remote::RemoteView,
    settings::SettingsView,
    setup::Setup,
    ui::{
        anchor,
        assets::Icon,
        key,
        text::{digits, t, tf},
    },
};
use client::Load;
use gpui_kit::{App, Div, Entity, IntoElement, SharedString, Stateful, Window, WindowControlArea, component::h_flex, div, prelude::*, px};
use i18n::Arg;
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{Edge, Press, Size, Variant, WithTip, anchor, bar, clipped, icon, icon_button, keycap, pressable, text, tip},
};

/// The brand, as the title bar and ABOUT write it.
pub const BRAND: &str = "ASCEND";
/// What ASCEND is, after its name.
pub const SUITE: &str = "Game Control Suite";
/// The name and what it is, as the title bar writes them where there is room.
const FULL: &str = "ASCEND – Game Control Suite";
/// From this window width the brand has room for `SUITE` too.
const SUITED: f32 = 1280.;

/// What the title bar says of the PC: the sources' parts in place and an account signed in, or a part missing.
#[derive(Clone, Copy, PartialEq)]
pub enum System {
    Ready,
    Missing,
}

impl System {
    /// Nothing while the parts are probed or no account is known yet.
    pub fn of(setup: &Setup, account: &Account) -> Option<Self> {
        if setup.probing() {
            return None;
        }
        if setup.missing() {
            return Some(Self::Missing);
        }
        (account.user().is_some() && !account.signed_out()).then_some(Self::Ready)
    }
}

#[expect(clippy::too_many_arguments, reason = "the slices the title bar draws")]
pub fn header(
    search: impl IntoElement,
    system: Option<System>,
    account: &Account,
    signed_out: &Entity<SignedOut>,
    settings: &Entity<SettingsView>,
    remote: Option<&Entity<RemoteView>>,
    help: &Entity<Help>,
    elevated: bool,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let tk = tokens(cx);
    let maximized = window.is_maximized();
    let (maximize_icon, maximize_name) = match maximized {
        true => (Icon::WinRestore, t(cx, key::PAGE_RESTORE)),
        false => (Icon::WinMax, t(cx, key::PAGE_MAXIMIZE)),
    };
    // A kept name is no session: NOT SIGNED IN wins, and opens the sign-in again.
    let sign_in = account.signed_out().then(|| sign_in_button(signed_out, cx));
    let name = account.user().filter(|_| sign_in.is_none()).map(|user| SharedString::from(user.name.clone()));
    let (settings, help) = (settings.clone(), help.clone());
    let help_label = t(cx, key::HELP);
    let suited = window.viewport_size().width >= px(SUITED);
    bar(Edge::Bottom, cx)
        .flex()
        .items_center()
        .h(px(52.))
        .flex_none()
        .pl(tk.u(5.))
        .gap(tk.u(6.))
        .window_control_area(WindowControlArea::Drag)
        .child(
            h_flex()
                .flex_none()
                .gap(tk.u(2.5))
                .child(brand_mark(cx))
                // The brand keeps its size and tracking: a role's are close but not the same.
                .child(
                    text(Text::Title, if suited { FULL } else { BRAND }, cx)
                        .text_size(tk.text(17.))
                        .letter_spacing(0.04)
                        .text_color(tk.color.text_1),
                ),
        )
        .child(search)
        .child(div().flex_1())
        .child(
            h_flex()
                .h_full()
                .gap(tk.u(3.5))
                .when(elevated, |row| row.child(elevated_mark(cx)))
                .children(system.map(|system| system_chip(system, cx)))
                .children(remote.map(|remote| anchor(anchor::REMOTE, remote_button(remote, cx))))
                .child(anchor(
                    anchor::HELP,
                    header_control("help", help_label.clone(), Icon::Help, cx)
                        .on_press(move |_, window, cx| help.update(cx, |help, cx| help.open(window, cx)))
                        .tip(tip(help_label)),
                ))
                .children(sign_in)
                // The account opens SETTINGS, as its name did beside the gear.
                .when_some(name.filter(|name| !name.is_empty()), |row, name| {
                    let label = t(cx, key::SETTINGS);
                    row.child(
                        pressable("account", label.clone(), Variant::Ghost, Role::Neutral, Size::Md, cx)
                            .occlude()
                            .px(tk.u(2.25))
                            .on_press(move |_, window, cx| settings.update(cx, |view, cx| view.open(window, cx)))
                            .child(clipped("account-name", Text::Name, name).max_w(px(160.)).text_color(tk.color.text_1))
                            .tip(tip(label)),
                    )
                })
                .child(
                    h_flex()
                        .h_full()
                        .child(caption("minimize", t(cx, key::PAGE_MINIMIZE), Icon::WinMin, WindowControlArea::Min, cx))
                        .child(caption("maximize", maximize_name, maximize_icon, WindowControlArea::Max, cx))
                        .child(caption("close", t(cx, key::CLOSE), Icon::Close, WindowControlArea::Close, cx)),
                ),
        )
}

/// `> SEARCH 3,654 TRAINERS  CTRL K`: opens the picker's search.
pub fn search_box(library: &Library, picker: &Entity<GamePicker>, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let search = match library.list() {
        Load::Ready(library) => {
            let count = library.trainers;
            let trainers = digits(cx, &format!("{},{:03}", count / 1000, count % 1000));
            tf(cx, key::PAGE_SEARCH, &[("trainers", Arg::Str(&trainers)), ("count", Arg::Num(count as f64))])
        }
        _ => t(cx, key::PAGE_SEARCH_NONE),
    };
    let picker = picker.clone();
    // The kit's text field rule: the keycap is as far from the right edge as from the top and bottom.
    let inset = tk.u(1.25);
    let button = pressable("search", search.clone(), Variant::Outline, Role::Neutral, Size::Md, cx)
        .occlude()
        .flex_initial()
        .justify_start()
        .w(px(380.))
        .min_w(px(220.))
        .pl(tk.u(3.))
        .pr(inset)
        .gap(tk.u(2.5))
        .text_color(tk.color.text_3)
        .on_press(move |_, window, cx| picker.update(cx, |picker, cx| picker.find(window, cx)))
        .child(text(Text::Field, ">", cx).text_color(tk.color.accent.ink))
        .child(text(Text::Field, search, cx).flex_1().min_w_0().truncate())
        .child(div().h_full().py(inset).child(keycap("search-key", t(cx, key::PAGE_SEARCH_KEY), cx).h_full()));
    anchor(anchor::SEARCH, button)
}

/// A shield while Impulse runs as administrator.
fn elevated_mark(cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let label = t(cx, key::PAGE_ADMIN);
    let h = tk.character.controls[Size::Md as usize].height;
    h_flex().id("elevated").occlude().h(px(h)).px(tk.u(2.25)).child(icon(Icon::Shield.path(), 16., tk.color.warning.ink)).tip(tip(label))
}

/// NOT SIGNED IN, a press away from the sign-in a closed notice left.
fn sign_in_button(signed_out: &Entity<SignedOut>, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let (signed_out, label) = (signed_out.clone(), t(cx, key::SIGNED_OUT_SIGN_IN));
    pressable("sign-in", label.clone(), Variant::Ghost, Role::Accent, Size::Md, cx)
        .occlude()
        .px(tk.u(2.25))
        .child(text(Text::Name, t(cx, key::PAGE_SIGNED_OUT), cx).text_color(tk.color.accent.ink))
        .on_press(move |_, window, cx| signed_out.update(cx, |notice, cx| notice.open(window, cx)))
        .tip(tip(label))
}

/// SYSTEM READY in the success tone, or what is missing in the warning's.
fn system_chip(system: System, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let (tone, glyph, said) = match system {
        System::Ready => (tk.color.success, Icon::Check, t(cx, key::CONTROL_READY)),
        System::Missing => (tk.color.warning, Icon::Warn, t(cx, key::CONTROL_MISSING)),
    };
    h_flex()
        .flex_none()
        .h(px(30.))
        .px(tk.u(3.))
        .gap(tk.u(2.))
        .rounded(tk.radius(Radius::Full))
        .bg(tone.soft)
        .child(icon(glyph.path(), 14., tone.ink))
        .child(text(Text::Name, said, cx).text_color(tone.ink))
}

/// The phone opens the REMOTE PANEL dialog; the mark shows the server is on.
fn remote_button(remote: &Entity<RemoteView>, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    let (remote, label) = (remote.clone(), t(cx, key::REMOTE_OPEN));
    header_control("remote", label.clone(), Icon::Phone, cx)
        .gap(tk.u(1.75))
        .when(remote.read(cx).serving(cx), |button| button.child(div().size(px(6.)).flex_none().rounded_full().bg(tk.color.success.base)))
        .on_press(move |_, window, cx| remote.update(cx, |view, cx| view.open(window, cx)))
        .tip(tip(label))
}

/// ASCEND's mark: the peak, in the accent's rounded tile.
fn brand_mark(cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    div()
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(tk.radius(Radius::Sm))
        .bg(tk.color.accent.base)
        .child(icon(Icon::Logo.path(), 18., tk.color.accent.fg))
}

/// A title bar button: its glyph lights on hover; the caller adds the rest.
fn header_control(id: &'static str, name: SharedString, glyph: Icon, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let lit = tk.color.text_1;
    pressable(id, name, Variant::Ghost, Role::Neutral, Size::Md, cx)
        .group(id)
        .occlude()
        .px(tk.u(2.25))
        .child(icon(glyph.path(), 16., tk.color.text_3).group_hover(id, move |style| style.text_color(lit)))
}

fn caption(id: &'static str, name: SharedString, glyph: Icon, area: WindowControlArea, cx: &App) -> impl IntoElement {
    let tk = tokens(cx);
    icon_button(id, name, icon(glyph.path(), 12., tk.color.text_3), 12., cx)
        .w(px(44.))
        .h_full()
        .rounded_none()
        .occlude()
        .window_control_area(area)
}
