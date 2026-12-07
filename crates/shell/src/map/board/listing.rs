//! What the sidebar lists and the map shows: the filters, the search and the open group.

use std::rc::Rc;

use client::map::state::{Group, Hide, Layers, Link, Saved, Tally, UserPin, View, pack_of};
use gpui_kit::Context;
use model::Map;
use rustc_hash::FxHashSet;

use super::{Board, BoardEvent};
use crate::{Load, map::group};

/// A place a list shows: the map's pin by index, or the user's by id.
#[derive(Clone, PartialEq)]
pub enum Place {
    Map(usize),
    Mine(Rc<str>),
}

/// An open group: its category and place in it, and its id, which outlives a copy of the map or of the state.
pub(super) struct Scope {
    at: (usize, usize),
    id: Link,
}

impl Board {
    pub fn set_query(&mut self, query: String, cx: &mut Context<Self>) {
        self.query = query;
        self.index();
        self.match_marks();
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    pub fn searching(&self) -> bool {
        !self.query.is_empty()
    }

    /// The open group's category and place in it.
    pub fn scope(&self) -> Option<(usize, usize)> {
        self.scope.as_ref().map(|scope| scope.at)
    }

    /// The open group's tally, else the map's.
    pub fn tally(&self) -> Tally {
        self.scope().map_or_else(|| self.layers.total(), |at| self.layers.group(at).tally)
    }

    pub fn scoped_group(&self) -> Option<&Group> {
        self.scope().map(|at| self.layers.group(at))
    }

    /// Opens a group's list, `None` the tree; the search starts over.
    pub fn set_scope(&mut self, at: Option<(usize, usize)>, cx: &mut Context<Self>) {
        self.scope = at.map(|at| Scope { at, id: self.layers.group(at).id.clone() });
        self.packs_only = false;
        self.set_query(String::new(), cx);
    }

    /// FROM PACKS, which goes with its group however the group goes (a reload, another map); ORIGINAL sets it aside.
    pub fn packs_only(&self) -> bool {
        self.packs_only && self.scope.is_some() && !self.saved.original()
    }

    /// FROM PACKS or ALL in the open group's list.
    pub fn set_packs_only(&mut self, on: bool, cx: &mut Context<Self>) {
        self.packs_only = on && self.scope.is_some();
        cx.emit(BoardEvent::Filtered);
        cx.notify();
    }

    /// The open group by its id, in fresher layers.
    pub(super) fn rescope(&mut self) {
        self.scope = self.scope.take().and_then(|Scope { id, .. }| self.layers.at(&id).map(|at| Scope { at, id }));
    }

    // Most maps are never searched: the lowercased copy of every description waits for the first query.
    pub(super) fn index(&mut self) {
        let Load::Ready(map) = &self.map else { return };
        if self.query.is_empty() || !self.haystacks.is_empty() {
            return;
        }
        self.haystacks = map
            .pins
            .iter()
            .map(|pin| {
                format!("{}\n{}\n{}\n{}", pin.name, group(map, pin).name, map.categories[pin.group.0].name, pin.description).to_lowercase()
            })
            .collect();
    }

    /// Whether pin `index` is in the sidebar's list: the filters, the search and the open group, whether its group
    /// shows or not; a hidden pin only in its group's list, when a pack hides it; FROM PACKS only those.
    pub fn listed(&self, map: &Map, index: usize) -> bool {
        let pin = &map.pins[index];
        let seen = match self.layers.hider(index) {
            Hide::No => !self.packs_only(),
            Hide::Packs => self.scope.is_some(),
            Hide::User => false,
        };
        seen && self.passes(map, index)
            && self.scope().is_none_or(|scope| pin.group == scope)
            && (self.query.is_empty() || self.haystacks[index].contains(&self.query))
    }

    /// Whether pin `index` shows on the map: what the sidebar lists and nothing hides, of the shown groups unless a
    /// search runs.
    pub fn shows(&self, map: &Map, index: usize) -> bool {
        !self.layers.hides(index)
            && self.listed(map, index)
            && (self.searching() || !self.saved.view().hides(&self.layers.group(map.pins[index].group).id))
    }

    /// What tells which of the user's pins are listed and shown.
    pub fn marks(&self, map: &Map) -> Marks {
        Marks {
            saved: self.saved.clone(),
            layers: self.layers.clone(),
            scope: self.scope(),
            matched: self.searching().then(|| self.matched.clone()),
            teleports: self.teleports(map),
            packs_only: self.packs_only(),
        }
    }

    /// The search's finds among the user's pins: by name, group, category and description, as the map's.
    pub(super) fn match_marks(&mut self) {
        let query = &self.query;
        let finds = |pin: &&UserPin| {
            let (group, category) = match self.layers.group_of(pin) {
                Some((category, group)) => {
                    let category = &self.layers.categories[category];
                    (category.groups[group].name.as_str(), category.name.as_str())
                }
                None => ("", ""),
            };
            [pin.name.as_str(), group, category, &pin.description].iter().any(|words| words.to_lowercase().contains(query.as_str()))
        };
        let matched =
            if query.is_empty() { FxHashSet::default() } else { self.saved.pins().filter(finds).map(|pin| pin.id.clone()).collect() };
        self.matched = Rc::new(matched);
    }

    /// The places the groups `within` takes count, by place: what a group's or a category's MARK ALL AS FOUND marks.
    pub fn places_in(&self, map: &Map, within: impl Fn((usize, usize)) -> bool) -> Vec<Place> {
        let mut places: Vec<Place> =
            (0..map.pins.len()).filter(|&index| self.layers.counts(index) && within(map.pins[index].group)).map(Place::Map).collect();
        let mine = self.saved.pins().filter(|pin| self.layers.group_of(pin).is_some_and(&within));
        places.extend(mine.map(|pin| Place::Mine(pin.id.clone())));
        places
    }

    /// How many places show: the map's and the user's in groups, or any a search finds.
    pub fn shown_places(&self, map: &Map) -> usize {
        let marks = self.marks(map);
        let counts = |pin: &&UserPin| marks.matched.is_some() || self.layers.group_of(pin).is_some();
        let mine = self.saved.pins().filter(counts).filter(|pin| marks.shows(pin)).count();
        (0..map.pins.len()).filter(|&index| self.shows(map, index)).count() + mine
    }

    /// The filters; TELEPORTABLE ONLY counts where the trainer teleports.
    fn passes(&self, map: &Map, index: usize) -> bool {
        let pin = &map.pins[index];
        !filtered(self.saved.view(), self.saved.found(&pin.id), pin.position.is_some(), self.teleports(map))
    }

    /// Whether a place is found by its name (a map pin's haystack's first line), not its group or description.
    pub fn named(&self, place: &Place) -> bool {
        match place {
            Place::Map(index) => self.haystacks[*index].lines().next().is_some_and(|name| name.contains(&self.query)),
            Place::Mine(id) => self.saved.pin(id).is_some_and(|pin| pin.name.to_lowercase().contains(&self.query)),
        }
    }
}

/// What UNFOUND ONLY, FOUND ONLY and TELEPORTABLE ONLY (where the trainer `teleports`) leave out.
fn filtered(view: &View, found: bool, placed: bool, teleports: bool) -> bool {
    view.filters.unfound_only && found || view.filters.found_only && !found || view.filters.teleport_only && teleports && !placed
}

/// What tells which of the user's pins are listed and shown, as the map's are: a frame holds one while it paints.
#[derive(Clone)]
pub struct Marks {
    pub saved: Rc<Saved>,
    pub layers: Rc<Layers>,
    scope: Option<(usize, usize)>,
    // While a search runs, the pins it finds.
    matched: Option<Rc<FxHashSet<Rc<str>>>>,
    teleports: bool,
    packs_only: bool,
}

impl Marks {
    /// In the sidebar's list as the map's are (`Board::listed`): by the filters, the search and the open group, whether
    /// its group shows or not; one of no group only in a search; FROM PACKS a pack's only.
    pub fn listed(&self, pin: &UserPin) -> bool {
        let at = self.layers.group_of(pin);
        let found = self.saved.found_mine(pin);
        (at.is_some() || self.matched.is_some())
            && (!self.packs_only || pack_of(&pin.id).is_some())
            && !filtered(self.saved.view(), found, pin.position.is_some(), self.teleports)
            && self.scope.is_none_or(|scope| Some(scope) == at)
            && self.matched.as_ref().is_none_or(|matched| matched.contains(&pin.id))
    }

    /// On the map: what a search or an open group lists; else one of My map's of no group while MY PINS shows, a
    /// pack's while its pack is on, one in a group as the map's (`Board::shows`).
    pub fn shows(&self, pin: &UserPin) -> bool {
        match self.layers.group_of(pin) {
            _ if self.matched.is_some() => self.listed(pin),
            None => self.scope.is_none() && (pack_of(&pin.id).is_some() || self.saved.view().pins_shown()),
            Some(at) => self.listed(pin) && !self.saved.view().hides(&self.layers.group(at).id),
        }
    }

    /// As drawn, bottom to top: the oldest first, the open one last, which shows whatever hides the rest.
    pub fn order<'a>(&'a self, open: Option<&'a str>) -> impl DoubleEndedIterator<Item = &'a UserPin> {
        let saved = &self.saved;
        saved.pins().filter(move |pin| Some(&*pin.id) != open && self.shows(pin)).chain(open.and_then(|id| saved.pin(id)))
    }
}
