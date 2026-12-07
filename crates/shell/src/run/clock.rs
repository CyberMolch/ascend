//! The live run's time as its own view: its tick redraws it, not every view that reads `Runs`.

use std::time::{Duration, Instant};

use gpui_kit::{Context, IntoElement, Render, SharedString, Task, Window};

pub struct Clock {
    since: Instant,
    _tick: Task<()>,
}

impl Clock {
    pub fn new(since: Instant, cx: &mut Context<Self>) -> Self {
        let tick = cx.spawn(async move |clock, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if clock.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        Self { since, _tick: tick }
    }
}

impl Render for Clock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        print(self.since.elapsed())
    }
}

/// `01:02:03`.
pub fn print(time: Duration) -> SharedString {
    let secs = time.as_secs();
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60).into()
}
