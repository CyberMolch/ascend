//! A press-only button's confirmation: shown for a moment, then cleared.

use std::time::Duration;

use gpui_kit::{Context, Task};

const FLASH: Duration = Duration::from_millis(900);

/// Runs `clear` once the confirmation has been shown; dropping the task cancels it.
pub fn flash<T: 'static>(cx: &mut Context<T>, clear: impl FnOnce(&mut T) + 'static) -> Task<()> {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(FLASH).await;
        this.update(cx, |this, cx| {
            clear(this);
            cx.notify();
        })
        .ok();
    })
}
