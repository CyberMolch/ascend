//! The trainer's notes over its cheats: what to read before playing, folded like a section.

use client::trainer::{NOTES, Sheet};
use gpui_kit::{Context, IntoElement, SharedString, component::h_flex, prelude::*};
use tweak_ui::{
    Text, tokens,
    widgets::{collapsible, icon, markdown, panel, text},
};

use super::CheatList;
use crate::ui::{assets::Icon, key, text::t};

impl CheatList {
    pub(super) fn notes(&self, notes: &SharedString, sheet: &Sheet, cx: &Context<Self>) -> impl IntoElement {
        let tk = tokens(cx);
        let folded = sheet.folded.contains(NOTES);
        let header = h_flex().gap(tk.u(2.5)).child(icon(Icon::Info.path(), 13., tk.color.accent.ink)).child(text(
            Text::Heading,
            t(cx, key::CHEATS_NOTES),
            cx,
        ));
        let list = cx.weak_entity();
        let body = markdown("notes", notes.clone(), cx).on_link_click(|url, _, _, cx| {
            // Links into other apps are not followed from here.
            if url.starts_with("https://") || url.starts_with("http://") {
                cx.open_url(url);
            }
        });
        panel(cx).px(tk.u(3.5)).py(tk.u(2.)).child(
            collapsible(header)
                .fold("fold-notes", t(cx, key::CHEATS_NOTES), !folded, move |_, _, cx| {
                    list.update(cx, |list, cx| list.toggle_fold(NOTES, cx)).ok();
                })
                .glyphs(Icon::ChevronRight.path(), Icon::ChevronDown.path())
                .child(body),
        )
    }
}
