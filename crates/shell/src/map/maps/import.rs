//! IMPORT FROM: what the user's account at the shown map's source keeps of it, taken into its state.

use gpui_kit::{App, Context};
use model::Text;

use super::{Maps, MapsEvent};
use crate::Load;

impl Maps {
    /// The source of the map shown, when it keeps the user's record of it in their account: IMPORT FROM's name.
    pub(in crate::map) fn account_source(&self, cx: &App) -> Option<Text> {
        self.registry.account_maps_name(self.board.read(cx).id()?.source())
    }

    /// No import on its way, and the map is up: one loading again would drop the answer.
    pub(in crate::map) fn importable(&self, cx: &App) -> bool {
        self.importing.is_none() && matches!(self.board.read(cx).map, Load::Ready(_))
    }

    /// One at a time; choosing another map or closing it drops it.
    pub(in crate::map) fn import(&mut self, cx: &mut Context<Self>) {
        if !self.importable(cx) || self.account_source(cx).is_none() {
            return;
        }
        let Some(id) = self.board.read(cx).id().cloned() else { return };
        let asked = self.registry.account_map(&id);
        self.importing = Some(cx.spawn(async move |maps, cx| {
            let answer = asked.await;
            maps.update(cx, |maps, cx| {
                maps.importing = None;
                let result = match answer {
                    Ok(account) => maps.board.update(cx, |board, cx| board.import(&id, &account, cx)).map(Ok),
                    Err(failure) => maps.board.read(cx).on_screen(&id).then_some(Err(failure)),
                };
                if let Some(result) = result {
                    cx.emit(MapsEvent::Imported(result));
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}
