//! `views.json`: the user's views of a map, kept filters on this device only; never merged, so no stamps. A pack's own
//! views show while it is on, never changed here.

use model::Map;
use serde::{Deserialize, Serialize};

use super::{Builtin, Filters, Layers, Look, Saved, View, pack_of};
use crate::storage;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Views {
    views: Vec<SavedView>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedView {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub filters: Filters,
    /// The layers too, when the user kept them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
}

/// What the filters are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurrentView {
    /// The user's view applied last, at its place in `views`; `changed` since.
    Own {
        at: usize,
        changed: bool,
    },
    /// A pack's view applied last: the pack at its place in `packs`, the view at its own among the pack's.
    Pack {
        pack: usize,
        at: usize,
        changed: bool,
    },
    Builtin(Builtin),
    Custom,
}

impl SavedView {
    fn differs(&self, view: &View) -> bool {
        self.filters != view.filters || self.look.is_some_and(|look| look != view.look)
    }

    /// As a pack carries it: no other pack's groups.
    pub(super) fn shared(&self) -> Self {
        let mut view = self.clone();
        view.filters.hidden_mine.retain(|id| pack_of(id).is_none());
        view
    }
}

impl Saved {
    pub fn views(&self) -> &[SavedView] {
        &self.views.views
    }

    pub fn current(&self, map: &Map, layers: &Layers, teleports: bool) -> CurrentView {
        let view = self.view();
        if let Some(at) = self.active() {
            return CurrentView::Own { at, changed: self.views()[at].differs(view) };
        }
        if let Some((pack, at)) = self.active_in_pack() {
            return CurrentView::Pack { pack, at, changed: self.packs[pack].views[at].differs(view) };
        }
        view.builtin(map, layers, teleports).map_or(CurrentView::Custom, CurrentView::Builtin)
    }

    /// The view on, the user's or a pack's, changed or not.
    pub fn active_view(&self) -> Option<&SavedView> {
        match self.active() {
            Some(at) => Some(&self.views()[at]),
            None => self.active_in_pack().map(|(pack, at)| &self.packs[pack].views[at]),
        }
    }

    fn active(&self) -> Option<usize> {
        let id = self.view().active.as_ref()?;
        self.views().iter().position(|saved| saved.id == *id)
    }

    /// The pack's view on, of a pack that is on.
    fn active_in_pack(&self) -> Option<(usize, usize)> {
        let id = self.view().active.as_deref()?;
        let pack = self.packs.iter().position(|pack| pack_of(id) == Some(&*pack.about.id) && self.pack_on(&pack.about.id))?;
        Some((pack, self.packs[pack].views.iter().position(|view| view.id == id)?))
    }

    pub fn apply_view(&mut self, at: usize) {
        if let Some(view) = self.views().get(at).cloned() {
            self.apply_saved(view);
        }
    }

    /// The view `at` of the pack at `pack`, while that pack is on.
    pub fn apply_pack_view(&mut self, pack: usize, at: usize) {
        let view = self.packs.get(pack).filter(|pack| self.pack_on(&pack.about.id)).and_then(|pack| pack.views.get(at));
        if let Some(view) = view.cloned() {
            self.apply_saved(view);
        }
    }

    fn apply_saved(&mut self, SavedView { id, filters, look, .. }: SavedView) {
        let view = self.view.get_mut();
        view.set_filters(filters);
        if let Some(look) = look {
            view.look = look;
        }
        view.active = Some(id);
    }

    /// The active view as it was kept.
    pub fn reset_view(&mut self) {
        if let Some(view) = self.active_view().cloned() {
            self.apply_saved(view);
        }
    }

    /// The filters as a new view, with the layers if `look`; it becomes the active one.
    pub fn save_view(&mut self, name: String, look: bool) {
        let view = self.view();
        let id = storage::random_hex::<8>();
        let saved = SavedView { id: id.clone(), name, filters: view.filters.clone(), look: look.then_some(view.look) };
        self.views.get_mut().views.push(saved);
        self.view.get_mut().active = Some(id);
    }

    /// The user's view on keeps the filters, and the layers if it kept them.
    pub fn update_view(&mut self) {
        let Some(at) = self.active() else { return };
        let (filters, look) = (self.view().filters.clone(), self.view().look);
        let saved = &mut self.views.get_mut().views[at];
        saved.filters = filters;
        saved.look = saved.look.map(|_| look);
    }

    pub fn rename_view(&mut self, id: &str, name: String) {
        if let Some(view) = self.views.get_mut().views.iter_mut().find(|view| view.id == id) {
            view.name = name;
        }
    }

    /// Deletes the user's view on; the filters stay.
    pub fn delete_view(&mut self) {
        if let Some(at) = self.active() {
            self.views.get_mut().views.remove(at);
            self.view.get_mut().active = None;
        }
    }

    /// `views` the user has no view of the same id of, after theirs.
    pub(super) fn add_views(&mut self, views: Vec<SavedView>) {
        let fresh: Vec<SavedView> = views.into_iter().filter(|view| !self.views().iter().any(|kept| kept.id == view.id)).collect();
        if !fresh.is_empty() {
            self.views.get_mut().views.extend(fresh);
        }
    }
}
