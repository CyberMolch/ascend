//! Administrator rights: whether this process and a game have them. A game run as administrator cannot be entered
//! from a plain process, so a run is refused before it attaches.

use std::{mem, ptr};

use anyhow::Error;
use model::{Failure, FailureKind, Process};
use windows_sys::Win32::{
    Foundation::HANDLE,
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

use crate::{handle::Handle, process};

/// This process runs as administrator: it loads into a game run as administrator itself.
pub fn elevated() -> bool {
    // SAFETY: the pseudo handle of this process is always valid and needs no closing.
    token_elevated(unsafe { GetCurrentProcess() }) == Some(true)
}

/// The game runs as administrator and this process does not: hotkeys and the overlay cannot reach it (blocking).
/// A process whose token cannot be read does not count.
pub fn needs_elevation(target: &Process) -> bool {
    !elevated() && process::open(target, 0).is_ok_and(|process| token_elevated(process.0) == Some(true))
}

/// `error`, a refused open of `target` for a load, as `Elevation` when it is administrator's doing: this process is
/// not elevated and the target's token is, or cannot be read (blocking).
pub(crate) fn denied(target: &Process, error: Error) -> Error {
    if !process::marked(&error, FailureKind::Protected) || elevated() {
        return error;
    }
    remark(error, process::open(target, 0).ok().and_then(|process| token_elevated(process.0)))
}

/// `target`: whether the process's token is elevated, `None` when unreadable. A known plain one stays `Protected`.
fn remark(error: Error, target: Option<bool>) -> Error {
    // The outermost mark wins.
    if target == Some(false) { error } else { error.context(Failure::new(FailureKind::Elevation)) }
}

/// `None`: the token cannot be read.
fn token_elevated(process: HANDLE) -> Option<bool> {
    let mut token = ptr::null_mut();
    // SAFETY: `process` is a live process handle; the token is closed by its guard.
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let token = Handle(token);
    let (mut elevation, mut size) = (TOKEN_ELEVATION::default(), 0);
    let wanted = mem::size_of::<TOKEN_ELEVATION>() as u32;
    // SAFETY: `elevation` is `wanted` bytes; both outputs outlive the call.
    let read = unsafe { GetTokenInformation(token.0, TokenElevation, (&raw mut elevation).cast(), wanted, &mut size) } != 0;
    read.then_some(elevation.TokenIsElevated != 0)
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;

    use super::*;

    fn protected() -> Error {
        anyhow!("denied").context(Failure::new(FailureKind::Protected))
    }

    #[test]
    fn a_denial_by_an_elevated_or_unreadable_target_asks_for_elevation() {
        for target in [Some(true), None] {
            assert!(process::marked(&remark(protected(), target), FailureKind::Elevation), "{target:?}");
        }
        assert!(process::marked(&remark(protected(), Some(false)), FailureKind::Protected), "a plain process's protection is its own");
    }

    #[test]
    fn this_process_does_not_need_elevation_to_enter_itself() {
        let me = process::of(std::process::id()).unwrap();
        assert!(!needs_elevation(&me));
        assert!(process::marked(&denied(&me, protected()), FailureKind::Protected));
        let gone = anyhow!("gone").context(Failure::new(FailureKind::GameExited));
        assert!(process::marked(&denied(&me, gone), FailureKind::GameExited), "only a denial is reread");
    }
}
