//! What floats over the map and moves with it: the hovered pin's chip, the corner's buttons and menus, the player's
//! readout.

use client::map::state::View;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, IntoElement, Role as Aria, SharedString, Stateful, Toggled, Window,
    component::{h_flex, v_flex},
    div, img,
    prelude::*,
    px,
};
use i18n::{Arg, Key};
use model::Map;
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Anchor, Press, Side, WithTip, anchor_if, control as kit_control, icon, pop, radio_group, rule, switch, text, tip},
};

use super::{Menu, Stage, input::KEY_ZOOM};
use crate::{
    map::{
        BUTTON, MARGIN,
        board::Board,
        kind,
        markers::HEAD_ABOVE,
        picture::{fill, picture, stand_in},
        plain,
    },
    ui::{
        anchor,
        assets::Icon,
        key,
        menu::{menu_row, menu_title},
        text::{failed, t, text as source_text, tf},
    },
};

const CHIP_WIDTH: f32 = 260.;
// 16:9 across the chip.
const CHIP_PICTURE: f32 = 146.;
// The chip's height below its picture, about.
const CHIP_TEXT: f32 = 76.;
const LAYERS_WIDTH: f32 = 260.;

impl Stage {
    /// The pin the cursor rests on, beside it: its picture across the top, then what it is.
    pub(super) fn chip(&mut self, map: &Map, board: &Board, window: &Window, cx: &App) -> Option<AnyElement> {
        let (index, camera) = (self.shown.chip.filter(|pin| board.selected != Some(*pin))?, self.camera?);
        let tk = tokens(cx);
        let pin = &map.pins[index];
        let ((x, y), (width, height)) = (camera.to_view(pin.at, self.size()), self.size());
        let (wide, tall) = (f64::from(CHIP_WIDTH), f64::from(CHIP_TEXT + if pin.image.is_some() { CHIP_PICTURE } else { 0. }));
        let left = if x + 24. + wide > width { x - 24. - wide } else { x + 24. };
        let top = (y - HEAD_ABOVE - 40.).min(height - tall - f64::from(MARGIN)).max(f64::from(MARGIN));
        let about = plain(&pin.description);
        let info = v_flex()
            .p(tk.u(2.5))
            .gap(tk.u(0.75))
            .child(text(Text::Name, pin.name.clone(), cx).truncate().text_color(tk.color.text_1))
            .child(text(Text::Tag, kind(&board.layers, pin.group), cx).truncate().text_color(tk.color.text_3))
            .when(!about.is_empty(), |info| {
                info.child(text(Text::Hint, about, cx).pt(tk.u(0.75)).line_clamp(2).text_color(tk.color.text_2))
            })
            .when(board.saved.found(&pin.id), |info| {
                let accent = tk.color.accent.ink;
                info.child(
                    h_flex()
                        .pt(tk.u(0.75))
                        .gap(tk.u(1.25))
                        .child(icon(Icon::Check.path(), 10., accent))
                        .child(text(Text::Tag, t(cx, key::MAP_FOUND), cx).text_color(accent)),
                )
            });
        let preview = pin.image.as_ref().map(|image| {
            let under = stand_in(pin.group, map, board, &mut self.images, window, cx);
            picture(
                ("pin-pictures", index),
                under,
                [fill(img(image.preview.clone()), ("pin-media", index))],
                (CHIP_WIDTH - 2., CHIP_PICTURE),
            )
        });
        let chip = pop(cx)
            .overflow_hidden()
            .absolute()
            .left(px(left as f32))
            .top(px(top as f32))
            .w(px(CHIP_WIDTH))
            .flex()
            .flex_col()
            .children(preview)
            .child(info);
        Some(chip.into_any_element())
    }

    /// Bottom right: follow the player, zoom, layers and `⋯`, whose REFRESH stays while no map shows; the menu open
    /// beside them. None on the minimap.
    pub(super) fn corner(&self, map: Option<&Map>, board: &Board, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let more = self.more.as_ref()?;
        let tk = tokens(cx);
        // Where the trainer places the player: off, saying why, until there is a player to follow.
        let follow = map.filter(|map| board.tracks(map)).map(|_| {
            let name = t(cx, key::MAP_FOLLOW);
            let hint = match board.running() {
                true => tf(cx, key::MAP_WITH_KEY, &[("name", Arg::Str(&name)), ("key", Arg::Str(&t(cx, key::MAP_FOLLOW_KEY)))]),
                false => t(cx, key::MAP_FOLLOW_OFF),
            };
            let follow = control("map-follow", name, Icon::Player, self.follow, Corner::All, cx)
                .aria_toggled(if self.follow { Toggled::True } else { Toggled::False })
                // Off, it stays focusable: a focus that goes with it would leave the map's keys.
                .on_press(cx.listener(|stage, _, _, cx| stage.toggle_follow(cx)))
                .when(board.player.is_none(), |follow| follow.unavailable());
            plate(self.follow, vec![(follow, hint, None)], cx)
        });
        let zoom = map.map(|_| {
            let (zoom_in, zoom_out) = (t(cx, key::MAP_ZOOM_IN), t(cx, key::MAP_ZOOM_OUT));
            let zoom_in = (
                control("map-zoom-in", zoom_in.clone(), Icon::Plus, false, Corner::Top, cx)
                    .on_press(cx.listener(|stage, _, _, cx| stage.key_zoom(KEY_ZOOM, cx))),
                zoom_in,
                None,
            );
            let zoom_out = (
                control("map-zoom-out", zoom_out.clone(), Icon::Minus, false, Corner::Bottom, cx)
                    .on_press(cx.listener(|stage, _, _, cx| stage.key_zoom(1. / KEY_ZOOM, cx))),
                zoom_out,
                None,
            );
            plate(false, vec![zoom_in, zoom_out], cx)
        });
        let (layers_open, more_open) = (self.menu == Menu::Layers, self.menu == Menu::More);
        let layers = map.map(|_| {
            let name = t(cx, key::MAP_LAYERS);
            let button = control("map-layers", name.clone(), Icon::Layers, layers_open, Corner::Top, cx)
                .aria_expanded(layers_open)
                .on_press(cx.listener(|stage, _, window, cx| stage.toggle_menu(Menu::Layers, window, cx)));
            (button, name, Some(anchor::MAP_LAYERS))
        });
        let name = t(cx, key::MAP_MORE);
        let corner = if map.is_some() { Corner::Bottom } else { Corner::All };
        let dots = control("map-more", name.clone(), Icon::More, more_open, corner, cx)
            .aria_expanded(more_open)
            .on_press(cx.listener(|stage, _, window, cx| stage.toggle_menu(Menu::More, window, cx)));
        let dots = (dots, name, Some(anchor::MAP_MORE));
        let menus = plate(layers_open || more_open, layers.into_iter().chain([dots]).collect(), cx);
        let menu = match (self.menu, map) {
            (Menu::Layers, Some(map)) => Some(layers_menu(map, board, cx).into_any_element()),
            (Menu::More, _) => Some(more.clone().into_any_element()),
            _ => None,
        };
        // A short stage, a small MAP dock's, scrolls the menu rather than cutting its top; unpainted, it has no height.
        let room = self.bounds.size.height - px(2. * MARGIN);
        let menu =
            menu.map(|menu| div().id("map-corner-menu").when(room > px(0.), |scroll| scroll.max_h(room)).overflow_y_scroll().child(menu));
        Some(
            h_flex()
                .track_focus(&self.corner_focus)
                .occlude()
                .absolute()
                .right(px(MARGIN))
                .bottom(px(MARGIN))
                .items_end()
                .gap(tk.u(2.))
                .children(menu)
                .child(v_flex().gap(tk.u(2.)).children(follow).children(zoom).child(menus)),
        )
    }

    /// Where the player is, and what went wrong last.
    pub(super) fn readout(&self, board: &Board, cx: &App) -> impl IntoElement {
        let tk = tokens(cx);
        let chip = |role: Text, content: SharedString, ink: Hsla, edge: Hsla| {
            text(role, content, cx)
                .px(tk.u(2.))
                .py(tk.u(1.))
                .rounded(tk.radius(Radius::Base))
                .border_1()
                .border_color(edge)
                .bg(tk.color.scrim)
                .text_color(ink)
        };
        h_flex()
            .absolute()
            .left(px(MARGIN))
            .bottom(px(MARGIN))
            .gap(tk.u(2.))
            .when_some(board.player, |strip, [x, y, z]| {
                strip.child({
                    let (ax, ay, az) = (t(cx, key::MAP_AXIS_X), t(cx, key::MAP_AXIS_Y), t(cx, key::MAP_AXIS_Z));
                    chip(Text::Code, format!("{ax} {x:.0} · {ay} {y:.0} · {az} {z:.0}").into(), tk.color.accent.ink, tk.color.accent.edge)
                })
            })
            .when_some(board.note.as_ref(), |strip, failure| {
                strip.child(chip(Text::Meta, failed(cx, key::TELEPORT_FAILED, failure), tk.color.warning.ink, tk.color.warning.edge))
            })
    }
}

/// MAP STYLE, the map's tile sets when it has more than one, then SHOW ON MAP: its layers, grouping on the minimap for a
/// map it shows, the rises while the player's height is told.
fn layers_menu(map: &Map, board: &Board, cx: &Context<Stage>) -> Div {
    let (tk, view) = (tokens(cx), board.saved.view());
    let title = |label: Key| menu_title(label, cx);
    let layer = |slot: usize, label: Key, on: bool, flip: fn(&mut View)| {
        let label = t(cx, label);
        let switch = switch(("map-layer", slot), label.clone(), on, cx)
            .on_press(cx.listener(move |stage, _, _, cx| stage.board.update(cx, |board, cx| board.filter(flip, cx))));
        menu_row(("map-layer-name", slot), label, switch, cx)
    };
    let style = (map.tile_sets.len() > 1).then(|| {
        let ids: Vec<String> = map.tile_sets.iter().map(|set| set.id.clone()).collect();
        let names = map.tile_sets.iter().map(|set| source_text(cx, &set.name));
        let stage = cx.weak_entity();
        let pick = move |at: usize, _: &mut Window, cx: &mut App| {
            let id = ids[at].clone();
            stage.update(cx, |stage, cx| stage.board.update(cx, |board, cx| board.filter(|view| view.tile_set = Some(id), cx))).ok();
        };
        let sets = radio_group("map-style", t(cx, key::MAP_STYLE), names, view.tile_set_of(map).0, pick).px(tk.u(2.5)).pb(tk.u(1.5));
        v_flex().child(title(key::MAP_STYLE)).child(sets).child(rule(cx))
    });
    pop(cx)
        .w(px(LAYERS_WIDTH))
        .p(tk.u(1.))
        .flex()
        .flex_col()
        .children(style)
        .child(title(key::MAP_SHOW_ON_MAP))
        .when(!map.labels.is_empty(), |menu| menu.child(layer(0, key::MAP_LAYER_LABELS, view.look.labels, |view| view.look.labels ^= true)))
        .when(!map.regions.is_empty(), |menu| {
            menu.child(layer(1, key::MAP_LAYER_REGIONS, view.look.regions, |view| view.look.regions ^= true))
        })
        .child(layer(2, key::MAP_LAYER_CLUSTERS, view.look.clusters, |view| view.look.clusters ^= true))
        .when(view.look.clusters && map.frame.is_some(), |menu| {
            let mini = layer(3, key::MAP_LAYER_MINI_CLUSTERS, view.look.mini_clusters, |view| view.look.mini_clusters ^= true);
            menu.child(mini)
        })
        .when(board.here, |menu| menu.child(layer(4, key::MAP_LAYER_RISES, view.look.rises, |view| view.look.rises ^= true)))
}

#[derive(Clone, Copy)]
enum Corner {
    All,
    Top,
    Bottom,
}

/// A map button without a panel, for a `plate`; `on` lights it in the accent, `corner` rounds its wash to the plate's.
fn control(id: &'static str, name: SharedString, glyph: Icon, on: bool, corner: Corner, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    let hover = tk.color.hover;
    let inner = (tk.radius(Radius::Base) - px(1.)).max(px(0.));
    let shape = |el: Stateful<Div>| match corner {
        Corner::All => el.rounded(inner),
        Corner::Top => el.rounded_t(inner),
        Corner::Bottom => el.rounded_b(inner),
    };
    let face = shape(div().id(id))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .when(on, |el| el.bg(tk.color.accent.soft))
        .hover(move |style| style.bg(hover))
        .child(icon(glyph.path(), 15., if on { tk.color.accent.ink } else { tk.color.text_2 }));
    kit_control(face, Aria::Button, name, cx)
}

/// One panel for its buttons, a hairline between them: a panel each would be a glass each, seamed where they meet. Each
/// button's tip opens toward the map; a tour finds one by its anchor.
fn plate(on: bool, buttons: Vec<(Stateful<Div>, SharedString, Option<Anchor>)>, cx: &App) -> Div {
    let tk = tokens(cx);
    let hairline = tk.material.pop.stroke;
    pop(cx)
        .rounded(tk.radius(Radius::Base))
        .when(on, |el| el.border_color(tk.color.accent.edge))
        .w(px(BUTTON))
        .h(px(BUTTON * buttons.len() as f32))
        .flex()
        .flex_col()
        .children(buttons.into_iter().enumerate().map(|(at, (button, hint, target))| {
            let button = button.flex_1().w_full().when(at > 0, |button| button.border_t_1().border_color(hairline));
            anchor_if(target, button.tip(tip(hint).side(Side::Left)))
        }))
}
