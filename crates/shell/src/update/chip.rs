//! The status bar's mark that an update is on its way or waiting.

use gpui_kit::{App, Entity, IntoElement, div, prelude::*, px};
use i18n::Arg;
use tweak_ui::{
    Text, tokens,
    widgets::{Press, text},
};

use super::{Mode, Status, Updates};
use crate::ui::{
    key, status_button,
    text::{t, tf},
};

/// `None` while there is nothing to say; a click opens the offer's notes.
pub fn chip(updates: &Entity<Updates>, cx: &App) -> Option<impl IntoElement> {
    if !updates.read(cx).announces() {
        return None;
    }
    let label = match updates.read(cx).status() {
        Status::Available(version) => tf(cx, key::UPDATE_CHIP_AVAILABLE, &[("version", Arg::Str(&version.to_string()))]),
        Status::Downloading(_) => t(cx, key::UPDATE_CHIP_DOWNLOADING),
        Status::Ready(_) => t(cx, key::UPDATE_CHIP_READY),
        _ => return None,
    };
    let tk = tokens(cx);
    let updates = updates.clone();
    Some(
        status_button("update-chip", label.clone(), cx)
            .gap(tk.u(2.))
            .on_press(move |_, _, cx| updates.update(cx, |updates, cx| updates.present(Mode::Available, cx)))
            .child(div().size(px(7.)).flex_none().bg(tk.color.accent.base))
            .child(text(Text::Meta, label, cx).text_color(tk.color.accent.ink)),
    )
}
