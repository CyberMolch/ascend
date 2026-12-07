//! What the user did on a map, a folder per map: `view.json` (filters, layers, the camera) and `views.json` (kept
//! filters), this device's; `progress.json` (found pins) and `presets/<id>.json` (the user's categories, groups, icons and
//! pins), whose records carry ids and change stamps and a delete leaves a tombstone, so two copies can merge record by record.

mod changes;
mod import;
mod layers;
mod legacy;
mod own;
mod packs;
mod records;
mod restore;
mod stack;
mod view;
mod views;

use std::rc::Rc;

use model::{Frame, Map, Pin, Point, Ref};
use serde::{Deserialize, Serialize};

use self::legacy::Parts;
use self::records::{Flags, delete, flip, is_on, stamp, touch};
use self::views::Views;
pub use self::{
    changes::{Added, Changes},
    import::Imported,
    layers::{Category, Face, Group, GroupDiff, Hide, Layers},
    own::{IconRef, Link, OwnCategory, OwnGroup, OwnIcon},
    packs::{Export, Pack, PackCounts, PackFile, PackFit, PackFound, PackInfo, PackShare},
    stack::pack_of,
    view::{Builtin, Filters, Look, View},
    views::{CurrentView, SavedView},
};
use crate::storage::{self, Paths, Stored};

/// Colors of the user's own pins, new ones taking the next.
pub const PALETTE: [u32; 6] = [0x10BDDB, 0xF5C542, 0xFF6B6B, 0x7BD88F, 0xB28DFF, 0xF2F5EE];

/// The palette's color for the `nth` of something, round again past its end.
pub fn palette(nth: usize) -> u32 {
    PALETTE[nth % PALETTE.len()]
}
/// The preset new pins go to.
const MINE: &str = "mine";

/// A map's state as its board holds it; changes wait for `flush`. The default is kept in memory only.
#[derive(Clone, Default)]
pub struct Saved {
    view: Stored<View>,
    views: Stored<Views>,
    progress: Stored<Progress>,
    mine: Stored<Preset>,
    /// By id; changed only by a whole pack.
    packs: Vec<Rc<Pack>>,
    /// ORIGINAL while comparing: no pack on; in memory only.
    original: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Progress {
    /// The map's pins.
    found: Flags,
    /// The map's pins the user hid (gone from the game, or moved to a copy).
    hidden: Flags,
    /// The user's pins made by hand: a record apart from the pin, so an edit made elsewhere does not undo it.
    #[serde(skip_serializing_if = "Flags::is_empty")]
    mine: Flags,
    /// The map's pins the user shows though a pack hides them (SHOW ANYWAY).
    #[serde(skip_serializing_if = "Flags::is_empty")]
    shown: Flags,
}

/// A layer of the user's over the map: own categories, groups and pins; its file's name is its id.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Preset {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    categories: Vec<OwnCategory>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    groups: Vec<OwnGroup>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    icons: Vec<OwnIcon>,
    pins: Vec<UserPin>,
    /// My map as last exported as a pack.
    #[serde(skip_serializing_if = "Option::is_none")]
    pack: Option<PackInfo>,
}

/// A change of a user's pin; its id, stamps and tombstone stay `Saved`'s.
pub enum PinEdit {
    Name(String),
    Description(String),
    Color(u32),
    /// A kept `map::media` name, once.
    AddMedia(String),
    RemoveMedia(String),
    /// `None`: MY PINS, the pins of no group.
    Group(Option<Link>),
    /// `None`: its group's.
    Icon(Option<IconRef>),
}

/// A pin of the user's own. One with a game `position` is there and `at` shows it; one without is at `at`.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct UserPin {
    pub id: Rc<str>,
    /// A plane point.
    pub at: (f64, f64),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f64; 3]>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Its color without a group; in one, the group's.
    pub color: u32,
    /// `None`, or a group gone: MY PINS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Link>,
    /// `None`: its group's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconRef>,
    /// Its pictures and clips, as `map::media` names them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub media: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    /// Imported: its id in the user's account at the map's source. A field of its own, so older builds still read the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// `stamp`s: the order pins show in, and which copy of a pin wins.
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub updated: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

/// A group's pins as counted, and those found.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Tally {
    pub found: usize,
    pub total: usize,
}

impl Tally {
    fn add(&mut self, found: bool) {
        self.total += 1;
        self.found += usize::from(found);
    }
}

impl<'a> std::iter::Sum<&'a Tally> for Tally {
    fn sum<I: Iterator<Item = &'a Tally>>(tallies: I) -> Self {
        tallies.fold(Self::default(), |sum, tally| Self { found: sum.found + tally.found, total: sum.total + tally.total })
    }
}

/// Where a user's pin came from, when not made by hand.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// A copy of the map's pin of this id, which it stands in for: that one is hidden and found through this one.
    Clone(String),
}

impl UserPin {
    fn new(at: Point, position: Option<[f64; 3]>, color: u32) -> Self {
        let (id, now) = (storage::random_hex::<16>().into(), stamp(0));
        Self { id, at: (at.x, at.y), position, color, created: now, updated: now, ..Self::default() }
    }

    /// The map's pin this one stands in for.
    pub fn stands_for(&self) -> Option<&str> {
        match &self.origin {
            Some(Origin::Clone(id)) => Some(id),
            None => None,
        }
    }
}

impl Saved {
    /// Map `id`'s state; one without any hides what its source hides by default. The first load of a map takes over
    /// the file older builds kept (blocking, tiny).
    pub fn load(paths: &Paths, id: &Ref, map: &Map) -> Self {
        let files = paths.map_files(id);
        if !files.dir().is_dir()
            && let Some(full) = paths.unbounded_map_dir(id).filter(|dir| dir.is_dir())
            && let Err(e) = std::fs::rename(&full, files.dir())
        {
            log::warn!("map state folder not moved to its shorter name: {e}");
        }
        if !files.dir().is_dir() {
            let failed = match legacy::read(&paths.map_state(), id) {
                Ok(None) => None,
                Ok(Some(parts)) => legacy::publish(&parts, &files).err().map(|e| (e, parts)),
                Err(e) => Some((e.into(), Parts { view: View::first(map), ..Parts::default() })),
            };
            // Kept in memory only: the older file stays for the next load to try again, nothing written over it.
            if let Some((e, parts)) = failed {
                log::warn!("map state not taken over: {e:#}");
                return Self::memory(parts);
            }
        }
        let first = !files.view().exists();
        let mut view = Stored::<View>::load(files.view());
        if first {
            *view.get_mut() = View::first(map);
        }
        let (views, progress, mine) = (Stored::load(files.views()), Stored::load(files.progress()), Stored::load(files.preset(MINE)));
        Self { view, views, progress, mine, packs: packs::load(&files, id), original: false }
    }

    fn memory(Parts { view, progress, mine }: Parts) -> Self {
        let mut saved = Self::default();
        *saved.view.get_mut() = view;
        *saved.progress.get_mut() = progress;
        *saved.mine.get_mut() = mine;
        saved
    }

    /// Writes what changed (blocking, tiny).
    pub fn flush(&mut self) {
        // A view before the file naming it as the one on.
        self.views.flush();
        self.view.flush();
        self.progress.flush();
        self.mine.flush();
    }

    pub fn view(&self) -> &View {
        &self.view
    }

    pub fn view_mut(&mut self) -> &mut View {
        self.view.get_mut()
    }

    /// Of the map's pin `id`.
    pub fn found(&self, id: &str) -> bool {
        is_on(&self.progress.found, id)
    }

    pub fn toggle_found(&mut self, id: &str) {
        flip(&mut self.progress.get_mut().found, id);
    }

    /// Marks the map's pin `id` found or not; a pin already so keeps its stamp. Whether it changed.
    pub fn set_found(&mut self, id: &str, on: bool) -> bool {
        let changes = self.found(id) != on;
        if changes {
            self.toggle_found(id);
        }
        changes
    }

    /// Whether the user hid the map's pin `id`; whether it shows: `hides`.
    pub fn hidden(&self, id: &str) -> bool {
        is_on(&self.progress.hidden, id)
    }

    /// HIDE, or UNHIDE; a pin the user hides no longer shows despite a pack.
    pub fn toggle_hidden(&mut self, id: &str) {
        let progress = self.progress.get_mut();
        flip(&mut progress.hidden, id);
        if progress.hidden[id].on && is_on(&progress.shown, id) {
            flip(&mut progress.shown, id);
        }
    }

    /// `toggle_hidden` unless it is so already, keeping its stamp.
    fn set_hidden(&mut self, id: &str, on: bool) {
        if self.hidden(id) != on {
            self.toggle_hidden(id);
        }
    }

    /// A pin of the user's at `at`, of the player's game `position` if given, shown with the rest; its id.
    /// In `group`, or of none (MY PINS).
    pub fn add_pin(&mut self, at: Point, position: Option<[f64; 3]>, name: String, group: Option<Link>) -> Rc<str> {
        let color = palette(self.my_pins().count());
        let group = group.filter(|group| group.pack().is_none());
        self.push(UserPin { name, group, ..UserPin::new(at, position, color) })
    }

    /// `map`'s `pin` as one of the user's in its group, standing in for it: the original hides. Its id.
    pub fn clone_pin(&mut self, map: &Map, pin: &Pin) -> Rc<str> {
        let (name, description, origin) = (pin.name.clone(), pin.description.clone(), Some(Origin::Clone(pin.id.clone())));
        let category = &map.categories[pin.group.0];
        let group = Some(Link::Map(category.groups[pin.group.1].id.clone()));
        self.set_hidden(&pin.id, true);
        self.push(UserPin { name, description, group, origin, ..UserPin::new(pin.at, pin.position, category.color) })
    }

    fn push(&mut self, pin: UserPin) -> Rc<str> {
        let id = pin.id.clone();
        let loose = pin.group.is_none();
        self.mine.get_mut().pins.push(pin);
        // MY PINS shows the new one; a pin in a group shows with it.
        if loose && !self.view.pins_shown() {
            self.view.get_mut().toggle_pins();
        }
        id
    }

    /// Puts pin `id` at the game `position`: the one way its height changes.
    pub fn place_pin(&mut self, id: &str, position: [f64; 3], frame: &Frame) {
        let at = frame.to_map(position);
        self.touch_pin(id, |pin| (pin.at, pin.position) = ((at.x, at.y), Some(position)));
    }

    /// Moves pin `id` to `at` on the plane: its game position keeps its height, and needs `frame` for the rest.
    pub fn move_pin(&mut self, id: &str, at: Point, frame: Option<&Frame>) {
        self.touch_pin(id, |pin| {
            pin.at = (at.x, at.y);
            pin.position = pin.position.zip(frame).map(|(position, frame)| frame.to_game(at, frame.height(position)));
        });
    }

    /// A pack's group or icon is never one of My map's: a pack may go.
    pub fn edit_pin(&mut self, id: &str, edit: PinEdit) {
        self.touch_pin(id, |pin| match edit {
            PinEdit::Name(name) => pin.name = name,
            PinEdit::Description(text) => pin.description = text,
            PinEdit::Color(color) => pin.color = color,
            PinEdit::AddMedia(name) if !pin.media.contains(&name) => pin.media.push(name),
            PinEdit::AddMedia(_) => {}
            PinEdit::RemoveMedia(name) => pin.media.retain(|kept| *kept != name),
            PinEdit::Group(Some(group)) if group.pack().is_some() => {}
            PinEdit::Icon(Some(IconRef::Own(icon))) if pack_of(&icon).is_some() => {}
            PinEdit::Group(group) => pin.group = group,
            PinEdit::Icon(icon) => pin.icon = icon,
        });
    }

    pub fn delete_pin(&mut self, id: &str) {
        delete(&mut self.mine.get_mut().pins, id);
    }

    fn touch_pin(&mut self, id: &str, change: impl FnOnce(&mut UserPin)) {
        touch(&mut self.mine.get_mut().pins, id, change);
    }
}

#[cfg(test)]
pub(crate) mod tests;
