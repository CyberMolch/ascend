//! GAME LIBRARY on the control center: the installed games as tiles or rows, filtered by the chips and the search.
//! A tile opens its game in the library; its star and its start are the hero's own commands.

use std::sync::Arc;

use client::library::{Game, GameId, Support};
use gpui_kit::{
    AnyElement, App, Context, Hsla, IntoElement, ObjectFit, Role as Aria, SharedString,
    component::{h_flex, v_flex},
    div, image_cache, img,
    prelude::*,
    px, retain_all,
};
use i18n::Arg;
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{Press, Size, WithTip, badge, clipped, control, icon, icon_button, panel, text, text_field, tip, toggle},
};

use super::ControlCenter;
use crate::{
    library::vacant,
    ui::{
        assets::Icon,
        key,
        text::{t, tf},
    },
};

/// A tile's width; the row wraps as many as fit.
const TILE: f32 = 232.;
const COVER: f32 = 120.;

/// Which games the chips let through.
#[derive(Clone, Copy, PartialEq)]
pub enum Filter {
    All,
    Trainer,
    Favorites,
}

/// What a game's tile says of its trainer, and in which tone.
fn state(game: &Game, live: bool, cx: &App) -> (SharedString, Hsla) {
    let tk = tokens(cx);
    if live {
        return (t(cx, key::LIBRARY_LIVE), tk.color.accent.base);
    }
    match game.support {
        Support::Ready => (t(cx, key::CONTROL_STATE_READY), tk.color.success.base),
        Support::UpdatePending => (t(cx, key::CONTROL_STATE_UPDATE), tk.color.warning.base),
        Support::Unverified => (t(cx, key::CONTROL_STATE_UNVERIFIED), tk.color.text_4),
        Support::NoTrainer => (t(cx, key::CONTROL_STATE_NONE), tk.color.text_4),
    }
}

impl ControlCenter {
    pub(super) fn games(&self, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let library = self.owners.library.read(cx);
        let trainers = self.owners.trainers.read(cx);
        let installed = self.installed(cx);
        let favorite = |id: &GameId| trainers.game_profile(id).favorite;
        let counts = (
            installed.len(),
            installed.iter().filter(|game| game.support != Support::NoTrainer).count(),
            installed.iter().filter(|game| favorite(&game.id)).count(),
        );
        let query = self.search.read(cx).value().trim().to_lowercase();
        let shown: Vec<Arc<Game>> = installed
            .iter()
            .filter(|game| match self.filter {
                Filter::All => true,
                Filter::Trainer => game.support != Support::NoTrainer,
                Filter::Favorites => favorite(&game.id),
            })
            .filter(|game| query.is_empty() || game.search.contains(&query))
            .cloned()
            .collect();
        let chip = |id: &'static str, said: SharedString, filter: Filter| {
            toggle(id, said, self.filter == filter, Size::Md, cx).on_press(cx.listener(move |view, _, _, cx| {
                view.filter = filter;
                cx.notify();
            }))
        };
        let number = |key, count: usize| tf(cx, key, &[("count", Arg::Num(count as f64))]);
        let head = h_flex()
            .gap(tk.u(3.))
            .child(icon(Icon::Gamepad.path(), 24., tk.color.text_1))
            .child(text(Text::Title, t(cx, key::CONTROL_LIBRARY), cx).text_color(tk.color.text_1))
            .child(text(Text::Hint, t(cx, key::CONTROL_LIBRARY_ABOUT), cx).text_color(tk.color.text_3));
        let tools = h_flex()
            .flex_wrap()
            .justify_between()
            .gap(tk.u(3.))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(tk.u(2.5))
                    .child(chip("games-all", number(key::CONTROL_ALL, counts.0), Filter::All))
                    .child(chip("games-trainer", number(key::CONTROL_WITH_TRAINER, counts.1), Filter::Trainer))
                    .child(chip("games-favorites", number(key::CONTROL_FAVORITE_GAMES, counts.2), Filter::Favorites)),
            )
            .child(
                h_flex()
                    .gap(tk.u(3.))
                    .child(text_field(&self.search, t(cx, key::CONTROL_SEARCH)).w(px(320.)).leading(icon(
                        Icon::Search.path(),
                        16.,
                        tk.color.text_3,
                    )))
                    .child(self.layout_buttons(cx)),
            );
        let live = self.owners.runs.read(cx).live().cloned();
        let body: AnyElement = if installed.is_empty() {
            div().py(tk.u(6.)).child(vacant(library, cx)).into_any_element()
        } else if shown.is_empty() {
            text(Text::Hint, t(cx, key::LIBRARY_NO_MATCH), cx).py(tk.u(6.)).text_color(tk.color.text_3).into_any_element()
        } else if self.listed {
            let rows =
                shown.iter().enumerate().map(|(at, game)| self.row(at, game, favorite(&game.id), live.as_ref() == Some(&game.id), cx));
            panel(cx).flex().flex_col().p(tk.u(2.)).children(rows).into_any_element()
        } else {
            let tiles =
                shown.iter().enumerate().map(|(at, game)| self.tile(at, game, favorite(&game.id), live.as_ref() == Some(&game.id), cx));
            // The covers' own cache: they go as the control center does, where `img`'s global one keeps all until quit.
            image_cache(retain_all("control-covers"))
                .child(h_flex().flex_wrap().items_start().gap(tk.u(4.)).children(tiles))
                .into_any_element()
        };
        v_flex().gap(tk.u(4.)).child(head).child(tools).child(body)
    }

    /// A game's tile: its art with the star, its name, the trainer's tags and state, and START.
    fn tile(&self, at: usize, game: &Arc<Game>, favorite: bool, live: bool, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let radius = tk.radius(Radius::Base);
        // The catalog's wide picture (460 px), sharp at a tile's width; the 100 px thumbnail is the rows'.
        let art = game.source.cover.clone().or_else(|| game.thumbnail.clone());
        let cover = div()
            .relative()
            .h(px(COVER))
            .w_full()
            .rounded(radius)
            .bg(tk.color.sunken)
            .when_some(art.clone(), |cover, url| cover.child(img(url).size_full().rounded(radius).object_fit(ObjectFit::Cover)))
            .when(art.is_none(), |cover| {
                cover.flex().items_center().justify_center().child(icon(Icon::Gamepad.path(), 32., tk.color.text_4))
            })
            .child(div().absolute().top(tk.u(2.)).right(tk.u(2.)).child(self.star(at, game, favorite, cx)));
        let (said, tone) = state(game, live, cx);
        let foot = h_flex()
            .justify_between()
            .gap(tk.u(2.))
            .child(
                h_flex()
                    .min_w_0()
                    .gap(tk.u(2.))
                    .child(div().size(px(8.)).flex_none().rounded_full().bg(tone))
                    .child(clipped(("game-state", at), Text::Meta, said).text_color(tk.color.text_2)),
            )
            .child(self.play(at, game, cx));
        let face = panel(cx)
            .id(("game-tile", at))
            .w(px(TILE))
            .flex_none()
            .flex()
            .flex_col()
            .gap(tk.u(2.5))
            .p(tk.u(2.))
            .pb(tk.u(3.))
            .child(cover)
            .child(
                v_flex()
                    .px(tk.u(1.5))
                    .gap(tk.u(2.5))
                    .child(clipped(("game-name", at), Text::Name, SharedString::from(game.name.to_string())).text_color(tk.color.text_1))
                    .child(self.tags(game, cx))
                    .child(foot),
            );
        let id = game.id.clone();
        control(face, Aria::Button, tf(cx, key::CONTROL_OPEN, &[("game", Arg::Str(&game.name))]), cx)
            .cursor_pointer()
            .on_press(cx.listener(move |view, _, _, cx| view.open(id.clone(), cx)))
    }

    /// A game in the list: its thumbnail, name, tags, state and START in one row.
    fn row(&self, at: usize, game: &Arc<Game>, favorite: bool, live: bool, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let radius = tk.radius(Radius::Sm);
        let thumb =
            div().size(px(40.)).flex_none().rounded(radius).bg(tk.color.sunken).when_some(game.thumbnail.clone(), |thumb, url| {
                thumb.child(img(url).size_full().rounded(radius).object_fit(ObjectFit::Cover))
            });
        let (said, tone) = state(game, live, cx);
        let hover = tk.color.hover;
        let face = div()
            .id(("game-row", at))
            .flex()
            .items_center()
            .gap(tk.u(3.))
            .h(px(56.))
            .px(tk.u(2.))
            .rounded(tk.radius(Radius::Base))
            .hover(move |style| style.bg(hover))
            .child(thumb)
            .child(
                clipped(("game-row-name", at), Text::Name, SharedString::from(game.name.to_string()))
                    .flex_1()
                    .min_w_0()
                    .text_color(tk.color.text_1),
            )
            .child(self.tags(game, cx))
            .child(
                h_flex()
                    .w(px(220.))
                    .flex_none()
                    .gap(tk.u(2.))
                    .child(div().size(px(8.)).flex_none().rounded_full().bg(tone))
                    .child(clipped(("game-row-state", at), Text::Meta, said).text_color(tk.color.text_2)),
            )
            .child(self.star(at, game, favorite, cx))
            .child(self.play(at, game, cx));
        let id = game.id.clone();
        control(face, Aria::Button, tf(cx, key::CONTROL_OPEN, &[("game", Arg::Str(&game.name))]), cx)
            .cursor_pointer()
            .on_press(cx.listener(move |view, _, _, cx| view.open(id.clone(), cx)))
    }

    /// TRAINER and the count of its mods.
    fn tags(&self, game: &Game, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let trainer = game.support != Support::NoTrainer;
        h_flex()
            .flex_none()
            .gap(tk.u(1.5))
            .when(trainer, |tags| tags.child(badge(t(cx, key::CONTROL_TAG_TRAINER), Role::Accent, cx)))
            .when(trainer && game.mods > 0, |tags| {
                tags.child(badge(tf(cx, key::TRAINER_MODS, &[("count", Arg::Num(f64::from(game.mods)))]), Role::Neutral, cx))
            })
    }

    /// The star, as the hero's.
    fn star(&self, at: usize, game: &Game, favorite: bool, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let label = t(cx, key::PAGE_STAR);
        let (glyph, ink) = match favorite {
            true => (Icon::StarFill, tk.color.warning.base),
            false => (Icon::Star, tk.color.text_3),
        };
        let id = game.id.clone();
        icon_button(("game-star", at), label.clone(), icon(glyph.path(), 16., ink), 30., cx)
            .rounded_full()
            .bg(tk.color.scrim)
            .on_press(cx.listener(move |view, _, _, cx| {
                // The tile under it opens the game.
                cx.stop_propagation();
                view.owners.trainers.update(cx, |trainers, cx| trainers.toggle_favorite(&id, cx));
            }))
            .tip(tip(label))
    }

    /// START WITH TRAINER; a game that cannot start now opens in the library instead.
    fn play(&self, at: usize, game: &Arc<Game>, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let launchable = self.owners.runs.read(cx).can_start(game, cx);
        let label = t(cx, if launchable { key::RUN_LAUNCH } else { key::CONTROL_OPEN_TRAINER });
        let game = game.clone();
        icon_button(("game-play", at), label.clone(), icon(Icon::Play.path(), 14., tk.color.accent.ink), 32., cx)
            .rounded_full()
            .bg(tk.color.accent.soft)
            .on_press(cx.listener(move |view, _, window, cx| {
                cx.stop_propagation();
                match launchable {
                    true => view.launch(&game, window, cx),
                    false => view.open(game.id.clone(), cx),
                }
            }))
            .tip(tip(label))
    }
}
