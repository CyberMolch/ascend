//! How docks look: the frame around a dock's content, the toolbar of toggles, and the window's mouse while
//! one is moved or sized.

use gpui_kit::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, Div, Entity, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Role as Aria, SharedString, Stateful, Toggled, Window, canvas, component::h_flex, div, prelude::*, px,
};
use tweak_ui::{
    Radius, Text, tokens,
    widgets::{Press, WithTip, control, icon, icon_button, pop, text, tip},
};

use super::{Docks, Spec};
use crate::ui::{assets::Icon, key, text::t};

pub(super) const HEADER: f32 = 32.;
const GRIP: f32 = 14.;
const TOGGLE: f32 = 40.;

/// The frames around `docked`, the shown docks back to front with their content.
pub fn frame(docks: &Entity<Docks>, docked: Vec<(&'static Spec, AnyElement)>, window: &Window, cx: &App) -> Vec<AnyElement> {
    let tk = tokens(cx);
    let state = docks.read(cx);
    let screen = window.viewport_size();
    let grab = |spec: &'static Spec, resize| {
        let docks = docks.clone();
        move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
            let screen = window.viewport_size();
            docks.update(cx, |docks, cx| docks.grab(spec, resize, event.position, screen, cx));
        }
    };
    docked
        .into_iter()
        .map(|(spec, content)| {
            let bounds = state.bounds(spec, screen);
            let hide = docks.clone();
            pop(cx)
                .id(spec.id)
                .occlude()
                .absolute()
                .left(bounds.origin.x)
                .top(bounds.origin.y)
                .w(bounds.size.width)
                .h(bounds.size.height)
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(
                    h_flex()
                        .id("header")
                        .h(px(HEADER))
                        .flex_none()
                        .pl(tk.u(3.))
                        .pr(tk.u(0.5))
                        .gap(tk.u(2.5))
                        .border_b_1()
                        .border_color(tk.color.stroke_1)
                        .on_mouse_down(MouseButton::Left, grab(spec, false))
                        .child(div().size(px(7.)).flex_none().bg(tk.color.accent.base))
                        .child(text(Text::Label, t(cx, spec.title), cx).text_color(tk.color.text_1))
                        .child(div().flex_1())
                        // Occluding, it keeps its press from the header's drag.
                        .child(
                            icon_button("close", t(cx, key::CLOSE), icon(Icon::Close.path(), 11., tk.color.text_3), 28., cx)
                                .occlude()
                                .on_press(move |_, _, cx| hide.update(cx, |docks, cx| docks.hide(spec, cx))),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .when(spec.body_moves, |body| body.on_mouse_down(MouseButton::Left, grab(spec, false)))
                        .child(content),
                )
                .when(spec.smallest.is_some(), |frame| {
                    frame.child(
                        // Occluding, it keeps its press from a body that moves the dock.
                        div()
                            .id("grip")
                            .occlude()
                            .absolute()
                            .right_0()
                            .bottom_0()
                            .size(px(GRIP))
                            .cursor(CursorStyle::ResizeUpLeftDownRight)
                            .on_mouse_down(MouseButton::Left, grab(spec, true)),
                    )
                })
                .into_any_element()
        })
        .collect()
}

/// A dock's frame below its header, the border it shares with the header included.
pub fn below_header(mut bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    bounds.origin.y += px(HEADER);
    bounds.size.height -= px(HEADER);
    bounds
}

/// The scrim frame around a HUD bar button.
pub fn bar_slot(active: bool, cx: &App) -> Div {
    let tk = tokens(cx);
    div()
        .size(px(TOGGLE))
        .rounded(tk.radius(Radius::Base))
        .border_1()
        .border_color(if active { tk.color.accent.edge } else { tk.color.stroke_2 })
        .bg(tk.color.scrim)
}

/// A HUD bar's icon button, filling its `bar_slot`.
pub fn bar_button(id: &'static str, name: SharedString, glyph: Icon, cx: &App) -> Stateful<Div> {
    let tk = tokens(cx);
    icon_button(id, name, icon(glyph.path(), 14., tk.color.text_3), TOGGLE - 2., cx).rounded((tk.radius(Radius::Base) - px(1.)).max(px(0.)))
}

/// One dock toggle per dock; `usable` says which may show for what is open.
pub fn toggles(docks: &Entity<Docks>, cx: &App, usable: impl Fn(&Spec) -> bool) -> Vec<Div> {
    let tk = tokens(cx);
    let state = docks.read(cx);
    let inside = (tk.radius(Radius::Base) - px(1.)).max(px(0.));
    let hover = tk.color.hover;
    state
        .specs
        .iter()
        .copied()
        .map(|spec| {
            let (usable, shown) = (usable(spec), state.is_shown(spec));
            let docks = docks.clone();
            let title = t(cx, spec.title);
            let color = match (usable, shown) {
                (false, _) => tk.color.text_4,
                (true, true) => tk.color.accent.ink,
                (true, false) => tk.color.text_3,
            };
            let inner = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(inside)
                .when(usable, |inner| inner.hover(move |style| style.bg(hover)))
                .child(icon(spec.icon.path(), 17., color));
            let face = div().id(spec.id).size_full().rounded(inside).cursor_pointer().child(inner);
            let toggle = control(face, Aria::Button, title.clone(), cx)
                .aria_toggled(if usable && shown { Toggled::True } else { Toggled::False })
                .on_press_unless(!usable, move |_, _, cx| docks.update(cx, |docks, cx| docks.toggle(spec, cx)))
                .tip(tip(title));
            bar_slot(usable && shown, cx).child(toggle)
        })
        .collect()
}

/// On the window, not an element: a press over any dock raises it, and a moved or sized one follows the
/// pointer past its own edges.
pub fn input(docks: &Entity<Docks>) -> impl IntoElement {
    let docks = docks.clone();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            let pressed = docks.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let screen = window.viewport_size();
                    pressed.update(cx, |docks, cx| docks.press(event.position, screen, cx));
                }
            });
            let moved = docks.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && moved.read(cx).grab.is_some() {
                    let screen = window.viewport_size();
                    moved.update(cx, |docks, cx| docks.follow(event, screen, cx));
                }
            });
            let released = docks.clone();
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    released.update(cx, |docks, cx| docks.release(cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}
