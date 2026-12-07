//! The open mark's pictures and clips on its card: the one shown, a strip to pick another (a right click drops it), ADD
//! MEDIA, a paste of a picture or files, and the shown one full size.

use std::{rc::Rc, sync::Arc};

use anyhow::Result;
use blocking::unblock;
use client::map::{media, state::UserPin};
use gpui_kit::{
    AnyElement, App, ClipboardEntry, ClipboardItem, Context, Div, Entity, IntoElement, PathPromptOptions, RenderImage, Role as Aria,
    Stateful, Task, Window, component::h_flex, div, img, prelude::*, px,
};
use image::Frame;
use tweak_ui::{
    Radius, Role, Text, tokens,
    widgets::{ContextMenu, Item as MenuItem, Pager, Press, Size, Variant, context_menu, control, icon, pressable, text},
};

use super::{Card, PICTURE, Playing};
use crate::{
    map::{
        CARD_WIDTH,
        board::{Attach, Board},
        picture::{fill, picture},
    },
    ui::{art, assets::Icon, key, text::t},
};

const THUMB: (f32, f32) = (56., 32.);
// The card's and the strip's copy of a picture: the full one is decoded only for the lightbox.
const SMALL: u32 = 640;
const LARGEST: u32 = 16384;

/// The open mark's media as the card draws them, made again when its list changes (the card redraws with each frame
/// of its clip): its pictures small, decoded off the UI thread.
#[derive(Default)]
pub(super) struct Kept {
    mark: Option<Rc<str>>,
    items: Vec<Item>,
    _loads: Vec<Task<()>>,
}

struct Item {
    name: Rc<str>,
    clip: bool,
    small: Option<Arc<RenderImage>>,
}

/// The clipboard's pictures and files go to the open mark; text still goes into the field.
pub(super) fn paste_into(board: Entity<Board>) -> impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static {
    move |item, _, cx| {
        let mut text = false;
        let mut items = Vec::new();
        for entry in item.entries() {
            match entry {
                ClipboardEntry::Image(image) => items.push(Attach::Bytes(image.bytes.clone())),
                ClipboardEntry::ExternalPaths(paths) => items.extend(paths.paths().iter().cloned().map(Attach::File)),
                ClipboardEntry::String(_) => text = true,
            }
        }
        let Some(target) = board.read(cx).mark_target().filter(|_| !items.is_empty()) else { return false };
        board.update(cx, |board, cx| board.attach(target, items, cx));
        !text
    }
}

impl Card {
    /// Whether the projection is the open `mark`'s list as it is.
    pub(super) fn kept_follows(&self, mark: Option<&UserPin>) -> bool {
        match mark {
            Some(mark) => {
                self.kept.mark.as_deref() == Some(&*mark.id)
                    && self.kept.items.iter().map(|item| &*item.name).eq(mark.media.iter().map(String::as_str))
            }
            None => self.kept.mark.is_none(),
        }
    }

    /// Made again for the open mark (its id and list); a picture no longer in it leaves the atlas.
    pub(super) fn follow_kept(&mut self, mark: Option<(Rc<str>, Vec<String>)>, cx: &mut Context<Self>) {
        let old = self.forget_kept();
        self.stale.extend(old);
        let Some((id, names)) = mark else { return };
        let items = names.iter().map(|name| Item { name: name.as_str().into(), clip: media::is_clip(name), small: None });
        self.kept.items = items.collect();
        self.kept.mark = Some(id);
        let pictures: Vec<Rc<str>> = self.kept.items.iter().filter(|item| !item.clip).map(|item| item.name.clone()).collect();
        self.kept._loads = pictures.into_iter().map(|name| self.load(name, cx)).collect();
    }

    /// Drops the projection and its loads: its pictures, for the atlas to let go of.
    pub(super) fn forget_kept(&mut self) -> impl Iterator<Item = Arc<RenderImage>> + use<> {
        std::mem::take(&mut self.kept).items.into_iter().filter_map(|item| item.small)
    }

    fn load(&self, name: Rc<str>, cx: &mut Context<Self>) -> Task<()> {
        let (dir, kept) = (self.media_dir.clone(), name.to_string());
        cx.spawn(async move |card, cx| {
            let small = match unblock(move || small(&media::read(&dir, &kept)?)).await {
                Ok(small) => small,
                Err(e) => return log::warn!("pin picture not shown: {e:#}"),
            };
            card.update(cx, |card, cx| match card.kept.items.iter_mut().find(|item| item.name == name) {
                Some(item) => {
                    item.small = Some(small);
                    cx.notify();
                }
                None => card.stale.push(small),
            })
            .ok();
        })
    }

    /// The page of the open mark's media that shows: the one picked, else the first.
    pub(super) fn mark_page(&self) -> usize {
        self.kept.items.iter().position(|item| Some(&item.name) == self.mark_shown.as_ref()).unwrap_or(0)
    }

    pub(super) fn show_media(&mut self, at: usize) {
        self.mark_shown = self.kept.items.get(at).map(|item| item.name.clone());
    }

    fn shown_item(&self) -> Option<&Item> {
        self.kept.items.get(self.mark_page())
    }

    pub(super) fn media_count(&self) -> usize {
        self.kept.items.len()
    }

    /// The open mark's clip due on its card, by its name.
    pub(super) fn mark_clip(&self) -> Option<&str> {
        self.shown_item().filter(|item| item.clip).map(|item| &*item.name)
    }

    /// The shown picture or clip across the card's top, paged through the media; a right click on it offers REMOVE when
    /// `editable`.
    pub(super) fn mark_picture(&self, mark: &UserPin, editable: bool, cx: &Context<Self>) -> Option<Pager> {
        let item = self.shown_item()?;
        let layer = self.layer(item, !self.lightbox, || item.small.clone().map(|small| fill(img(small), "mark-small")));
        let picture = div().id("mark-picture").h(px(PICTURE)).flex_none().cursor_pointer().child(framed(
            ("mark-pictures", mark.created as usize),
            layer,
            (CARD_WIDTH - 2., PICTURE),
            cx,
        ));
        let open = control(picture, Aria::Button, t(cx, key::MAP_MEDIA), cx)
            .on_press(cx.listener(|card, _, window, cx| card.open_lightbox(window, cx)));
        let open = match editable {
            true => self.removable(mark, item.name.clone(), open, cx).into_any_element(),
            false => open.into_any_element(),
        };
        Some(self.pages("mark-pages", self.mark_page(), self.media_count(), Self::show_media, cx).child(open))
    }

    /// A thumb per picture or clip, to show it (when `editable`, a right click offers REMOVE), then ADD MEDIA.
    pub(super) fn mark_strip(&self, mark: &UserPin, editable: bool, cx: &Context<Self>) -> Div {
        let tk = tokens(cx);
        let add = editable.then(|| self.add_media(self.kept.items.is_empty(), cx));
        let thumbs = self.kept.items.iter().enumerate().map(|(index, item)| self.thumb(mark, index, item, editable, cx));
        h_flex().flex_wrap().gap(tk.u(1.5)).children(thumbs).children(add)
    }

    /// ADD MEDIA: a plus tile as big as a thumb after the thumbs; with none yet, wide and in words.
    fn add_media(&self, empty: bool, cx: &Context<Self>) -> Stateful<Div> {
        let tk = tokens(cx);
        let name = t(cx, key::MAP_ADD_MEDIA);
        let tile = pressable("mark-add-media", name.clone(), Variant::Outline, Role::Neutral, Size::Sm, cx)
            .keeps_focus()
            .gap(tk.u(1.5))
            .child(icon(Icon::Plus.path(), 12., tk.color.text_3))
            .on_press(cx.listener(|card, _, _, cx| card.pick(cx)));
        match empty {
            true => tile.flex_1().child(text(Text::Label, name, cx).whitespace_nowrap()),
            false => tile.w(px(THUMB.0)).h(px(THUMB.1)),
        }
    }

    /// `area` with REMOVE at a right click: the media leaves the pin, its file stays.
    fn removable(&self, mark: &UserPin, name: Rc<str>, area: Stateful<Div>, cx: &Context<Self>) -> ContextMenu {
        let (board, id) = (self.board.downgrade(), mark.id.clone());
        let remove = [MenuItem::new(t(cx, key::MAP_MEDIA_REMOVE)).danger()];
        context_menu(t(cx, key::MAP_MEDIA), area, remove, move |_, _, cx| {
            board.update(cx, |board, cx| board.detach(&id, &name, cx)).ok();
        })
    }

    /// The open mark's shown picture full size, or its clip, over the whole map, paged through the media.
    pub(super) fn mark_lightbox(&self, board: &Board, cx: &Context<Self>) -> Option<AnyElement> {
        let mark = board.open_mark().filter(|_| self.lightbox)?;
        let item = self.shown_item()?;
        let full = || Some(fill(img(media::path(&self.media_dir, &item.name)), "mark-full"));
        // Its own cache: the full picture goes once the lightbox closes.
        let shown = framed(("mark-full-pictures", mark.created as usize), self.layer(item, true, full), self.lightbox_size(), cx);
        Some(self.lightbox_frame(shown, self.mark_page(), self.media_count(), None, Self::show_media, cx))
    }

    /// A clip while it plays here (`here`), else `picture`'s.
    fn layer(&self, item: &Item, here: bool, picture: impl FnOnce() -> Option<AnyElement>) -> Option<AnyElement> {
        match &self.clip {
            Some(clip) if here && matches!(&clip.playing, Playing::Kept(name) if **name == *item.name) => {
                Some(clip.view.clone().into_any_element())
            }
            _ if item.clip => None,
            _ => picture(),
        }
    }

    fn thumb(&self, mark: &UserPin, index: usize, item: &Item, editable: bool, cx: &Context<Self>) -> AnyElement {
        let tk = tokens(cx);
        let (name, picked) = (item.name.clone(), self.shown_item().is_some_and(|shown| shown.name == item.name));
        let content = match (&item.small, item.clip) {
            (_, true) => h_flex().size_full().justify_center().child(icon(Icon::Play.path(), 12., tk.color.text_3)).into_any_element(),
            (Some(small), _) => fill(img(small.clone()), ("mark-thumb-media", index)),
            (None, _) => div().into_any_element(),
        };
        let thumb = div()
            .id(("mark-thumb", index))
            .relative()
            .w(px(THUMB.0))
            .h(px(THUMB.1))
            .overflow_hidden()
            .cursor_pointer()
            .rounded(tk.radius(Radius::Sm))
            .bg(tk.color.sunken)
            .border_1()
            .border_color(if picked { tk.color.accent.base } else { tk.color.stroke_2 })
            .child(content);
        let shown = name.clone();
        let thumb = control(thumb, Aria::Button, name.to_string(), cx).on_press(cx.listener(move |card, _, _, cx| {
            card.mark_shown = Some(shown.clone());
            cx.notify();
        }));
        match editable {
            true => self.removable(mark, name, thumb, cx).into_any_element(),
            false => thumb.into_any_element(),
        }
    }

    /// The target is taken before the picker opens: what lands goes to the mark it was asked for.
    fn pick(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.board.read(cx).mark_target() else { return };
        let prompt = Some(t(cx, key::MAP_ADD_MEDIA));
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: true, prompt, filter: None });
        let board = self.board.downgrade();
        cx.spawn(async move |_, cx| {
            let Ok(Ok(Some(files))) = picked.await else { return };
            board.update(cx, |board, cx| board.attach(target, files.into_iter().map(Attach::File).collect(), cx)).ok();
        })
        .detach();
    }
}

/// `layer` cut to `size` over the sunken stand-in; `id` keeps its pictures while drawn.
fn framed(id: (&'static str, usize), layer: Option<AnyElement>, size: (f32, f32), cx: &App) -> Div {
    let under = div().absolute().size_full().bg(tokens(cx).color.sunken).into_any_element();
    picture(id, under, layer, size)
}

/// A kept picture at most `SMALL` across.
fn small(bytes: &[u8]) -> Result<Arc<RenderImage>> {
    let mut small = art::picture(bytes, LARGEST)?.thumbnail(SMALL, SMALL).into_rgba8();
    for texel in small.pixels_mut() {
        texel.0.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new([Frame::new(small)])))
}
