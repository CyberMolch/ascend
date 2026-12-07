//! The APPEARANCE tab's folds: a surface's details, the color's fine knobs and ADVANCED (nose, fonts, the theme file).
//! A fold is made only while it is open, and a knob only while it does something.

use gpui_kit::{AnyElement, ClipboardItem, Context, Div, IntoElement, div, prelude::*, px};
use i18n::Key;
use tweak_theme::{Accent, CONTRAST, FROST, GROUND, Knobs, LENS, LIFT, Oklch, Surface, VEIL};
use tweak_ui::{
    Role, Text, look, tokens,
    widgets::{Press, Size, Variant, button, collapsible, hint, switch, text},
};

use super::{
    appearance::item,
    look::BASE,
    look_fields::COLORS,
    view::{Folds, SettingsView},
};
use crate::ui::{input::field, key, text::t};

impl SettingsView {
    /// A fold: its name with a chevron, and under it the rows `rows` makes while it is open.
    pub(super) fn fold(
        &self,
        id: &'static str,
        name: Key,
        open: bool,
        set: fn(&mut Folds, bool),
        rows: impl FnOnce(&Self, &mut Context<Self>) -> Vec<Div>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let header = text(Text::Eyebrow, t(cx, name), cx);
        let view = cx.weak_entity();
        let fold = collapsible(header).fold(id, t(cx, name), open, move |open, _, cx| {
            view.update(cx, |view, cx| {
                set(&mut view.folds, open);
                cx.notify();
            })
            .ok();
        });
        let body = if open { rows(self, cx) } else { Vec::new() };
        fold.py(tokens(cx).u(3.)).children(body).into_any_element()
    }

    /// What a surface that is not flat has: its veil and blur, the menus' own, and the glass's bend.
    pub(super) fn details(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Option<AnyElement> {
        if knobs.surface == Surface::Flat {
            return None;
        }
        let glass = knobs.surface == Surface::Glass;
        Some(self.fold(
            "look-details",
            key::LOOK_DETAILS,
            self.folds.details,
            |folds, open| folds.details = open,
            move |view, cx| {
                let mut rows = vec![
                    view.slider([key::LOOK_VEIL, key::LOOK_VEIL_HINT], knobs.veil, VEIL, 2, |k, v| k.veil = v, cx),
                    view.slider([key::LOOK_FROST, key::LOOK_FROST_HINT], knobs.frost, FROST, 0, |k, v| k.frost = v, cx),
                    view.slider([key::LOOK_POP_VEIL, key::LOOK_POP_VEIL_HINT], knobs.pop_veil, VEIL, 2, |k, v| k.pop_veil = v, cx),
                    view.slider([key::LOOK_POP_FROST, key::LOOK_POP_FROST_HINT], knobs.pop_frost, FROST, 0, |k, v| k.pop_frost = v, cx),
                ];
                if glass {
                    rows.push(view.slider([key::LOOK_LENS, key::LOOK_LENS_HINT], knobs.lens, LENS, 0, |k, v| k.lens = v, cx));
                }
                rows
            },
            cx,
        ))
    }

    /// The color's fine knobs: the accent's own (`Auto` follows the theme and has none), the greys and the colors by hand.
    pub(super) fn tuning(&self, knobs: &Knobs, cx: &mut Context<Self>) -> Vec<Div> {
        let accent = look::accent(cx);
        let mut rows = Vec::new();
        if knobs.accent != Accent::AUTO {
            rows.extend([
                self.slider(
                    [key::LOOK_LIGHTNESS, key::LOOK_LIGHTNESS_HINT],
                    accent.l,
                    (0.3, 0.95),
                    2,
                    move |k, v| k.accent = Accent::Set(accent.with_l(v)),
                    cx,
                ),
                self.slider(
                    [key::LOOK_CHROMA, key::LOOK_CHROMA_HINT],
                    accent.c,
                    (0., 0.37),
                    3,
                    move |k, v| k.accent = Accent::Set(accent.with_c(v)),
                    cx,
                ),
                self.slider(
                    [key::LOOK_HUE, key::LOOK_HUE_HINT],
                    accent.h,
                    (0., 360.),
                    0,
                    move |k, v| k.accent = Accent::Set(Oklch { h: v, ..accent }),
                    cx,
                ),
            ]);
        }
        rows.extend([
            self.slider([key::LOOK_CONTRAST, key::LOOK_CONTRAST_HINT], knobs.contrast, CONTRAST, 2, |k, v| k.contrast = v, cx),
            self.slider([key::LOOK_GROUND, key::LOOK_GROUND_HINT], knobs.ground, GROUND, 3, |k, v| k.ground = v, cx),
            self.slider([key::LOOK_LIFT, key::LOOK_LIFT_HINT], knobs.lift, LIFT, 2, |k, v| k.lift = v, cx),
            self.slider([key::LOOK_POP_LIFT, key::LOOK_POP_LIFT_HINT], knobs.pop_lift, LIFT, 2, |k, v| k.pop_lift = v, cx),
            self.slider([key::LOOK_TINT, key::LOOK_TINT_HINT], knobs.tint, (0., 1.), 2, |k, v| k.tint = v, cx),
            self.colors(cx),
        ]);
        rows
    }

    /// What is not color: the pointers, the fonts and the theme file.
    pub(super) fn advanced(&self, knobs: &Knobs, cx: &mut Context<Self>) -> AnyElement {
        let nose = knobs.nose;
        self.fold(
            "look-advanced",
            key::LOOK_ADVANCED,
            self.folds.advanced,
            |folds, open| folds.advanced = open,
            move |view, cx| {
                let [ui, mono] = view.fonts(cx);
                vec![
                    item(t(cx, key::LOOK_NOSE), t(cx, key::LOOK_NOSE_HINT), cx).child(
                        switch("look-nose", t(cx, key::LOOK_NOSE), nose, cx).on_press(view.tweaker(move |knobs| knobs.nose = !nose)),
                    ),
                    ui,
                    mono,
                    item(t(cx, key::LOOK_FILE), t(cx, key::LOOK_FILE_HINT), cx).child(view.theme_file(cx)),
                ]
            },
            cx,
        )
    }

    /// The colors set by hand, as `#RRGGBB`.
    fn colors(&self, cx: &mut Context<Self>) -> Div {
        let tk = tokens(cx);
        let fields = COLORS.iter().zip(&self.look_fields.colors).map(|(&(_, name, _), state)| {
            div().flex().items_center().gap(tk.u(2.)).child(hint(t(cx, name), cx).w(px(90.))).child(field(state, t(cx, name), cx).flex_1())
        });
        let fields: Vec<_> = fields.collect();
        item(t(cx, key::LOOK_COLORS), t(cx, key::LOOK_COLORS_HINT), cx)
            .items_start()
            .py(tk.u(3.))
            .child(div().w(px(260.)).flex().flex_col().gap(tk.u(1.5)).children(fields))
    }

    /// The theme file to the clipboard, from it, or back to the base preset.
    fn theme_file(&self, cx: &mut Context<Self>) -> Div {
        let copy = button("look-copy", t(cx, key::LOOK_COPY), Variant::Soft, Role::Accent, Size::Sm, cx).on_press(|_, _, cx| {
            if let Some(json) = look::json(cx) {
                cx.write_to_clipboard(ClipboardItem::new_string(json));
            }
        });
        let paste = button("look-paste", t(cx, key::LOOK_PASTE), Variant::Outline, Role::Neutral, Size::Sm, cx).on_press(cx.listener(
            |view, _, window, cx| {
                if let Some(json) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    view.settings.update(cx, |settings, cx| settings.paste(&json, cx));
                    view.fields_follow(window, cx);
                }
            },
        ));
        let reset = button("look-reset", t(cx, key::LOOK_RESET), Variant::Ghost, Role::Danger, Size::Sm, cx).on_press(cx.listener(
            |view, _, window, cx| {
                view.settings.update(cx, |settings, cx| settings.pick(BASE, cx));
                view.fields_follow(window, cx);
            },
        ));
        div().flex().flex_wrap().gap(tokens(cx).u(1.5)).child(copy).child(paste).child(reset)
    }
}
