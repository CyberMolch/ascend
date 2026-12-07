//! A line of text on the stage: labels, group counts, heights.

use gpui_kit::{App, Bounds, Hsla, Pixels, SharedString, TextAlign, TextRun, Window, point, px, size};

use super::PaintLook;

#[derive(Clone, Copy)]
pub(super) struct LabelStyle {
    pub height: Pixels,
    pub color: Hsla,
    pub shadow: bool,
}

/// One line centered on `at`, unless it is off the view; a shadow keeps it readable on any tile.
pub(super) fn text(
    text: SharedString,
    at: gpui_kit::Point<Pixels>,
    style: LabelStyle,
    look: &PaintLook,
    window: &mut Window,
    cx: &mut App,
) {
    let line_height = style.height * 1.3;
    // Culled before shaping, as most of a map's labels are off the view: no line is wider than an em per byte.
    let reach = style.height * text.len() as f32;
    if !window.content_mask().bounds.intersects(&Bounds::new(at - point(reach, line_height / 2.), size(reach * 2., line_height + px(1.)))) {
        return;
    }
    // GPUI keeps shapes between frames, and a shape does not hold its color: the shadow's costs a lookup.
    let shape = |color: Hsla, window: &mut Window| {
        let run = TextRun { len: text.len(), font: look.font.clone(), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(text.clone(), style.height, &[run], None)
    };
    let line = shape(style.color, window);
    let origin = point(at.x - line.width / 2., at.y - line_height / 2.);
    if !window.content_mask().bounds.intersects(&Bounds::new(origin, size(line.width + px(1.), line_height + px(1.)))) {
        return;
    }
    if style.shadow {
        let _ = shape(look.shadow, window).paint(origin + point(px(1.), px(1.)), line_height, TextAlign::Left, None, window, cx);
    }
    let _ = line.paint(origin, line_height, TextAlign::Left, None, window, cx);
}
