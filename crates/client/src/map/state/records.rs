//! What merges record by record (a later sync, an import): records stamped, a delete kept as a tombstone, and flags
//! whose later stamp wins.

use std::time::{SystemTime, UNIX_EPOCH};

// Looked up per drawn pin each frame.
use rustc_hash::FxHashMap as HashMap;
use serde::{Deserialize, Serialize};

use super::{OwnCategory, OwnGroup, OwnIcon, UserPin};

/// A yes or no that merges: the later `updated` wins.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(super) struct Flag {
    pub(super) on: bool,
    pub(super) updated: u64,
}

pub(super) type Flags = HashMap<String, Flag>;

pub(super) fn is_on(flags: &Flags, id: &str) -> bool {
    flags.get(id).is_some_and(|flag| flag.on)
}

pub(super) fn flip(flags: &mut Flags, id: &str) {
    let flag = flags.entry(id.to_owned()).or_default();
    (flag.on, flag.updated) = (!flag.on, stamp(flag.updated));
}

pub(super) fn ids_on(flags: &Flags) -> impl Iterator<Item = &String> {
    flags.iter().filter(|(_, flag)| flag.on).map(|(id, _)| id)
}

/// Now in milliseconds, and past `previous`: an edit wins over what it changed even when the clock went back.
pub(super) fn stamp(previous: u64) -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
    now.max(previous + 1)
}

/// A record of a layer: kept by id, stamped, deleted as a tombstone.
pub(super) trait Record {
    fn id(&self) -> &str;
    fn updated(&self) -> u64;
    fn deleted(&self) -> bool;
    fn mark(&mut self, updated: u64, deleted: bool);
}

macro_rules! record {
    ($($kind:ty),*) => {$(
        impl Record for $kind {
            fn id(&self) -> &str {
                &self.id
            }
            fn updated(&self) -> u64 {
                self.updated
            }
            fn deleted(&self) -> bool {
                self.deleted
            }
            fn mark(&mut self, updated: u64, deleted: bool) {
                (self.updated, self.deleted) = (updated, deleted);
            }
        }
    )*};
}

record!(OwnCategory, OwnGroup, OwnIcon, UserPin);

pub(super) fn live<T: Record>(records: &[T]) -> impl DoubleEndedIterator<Item = &T> + Clone {
    records.iter().filter(|record| !record.deleted())
}

fn live_mut<'a, T: Record>(records: &'a mut [T], id: &str) -> Option<&'a mut T> {
    records.iter_mut().find(|record| record.id() == id && !record.deleted())
}

/// Changes the live record `id` and stamps it.
pub(super) fn touch<T: Record>(records: &mut [T], id: &str, change: impl FnOnce(&mut T)) {
    if let Some(record) = live_mut(records, id) {
        change(record);
        record.mark(stamp(record.updated()), false);
    }
}

pub(super) fn delete<T: Record>(records: &mut [T], id: &str) {
    if let Some(record) = live_mut(records, id) {
        tombstone(record);
    }
}

pub(super) fn tombstone<T: Record>(record: &mut T) {
    record.mark(stamp(record.updated()), true);
}
