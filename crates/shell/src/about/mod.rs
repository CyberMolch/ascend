//! The ABOUT tab and the links the app offers: Impulse's repository (the project ASCEND is built on), ASCEND's bug
//! reports when the build names its repository, Discord, support and the Impulse author's address.
//! `AboutView` reaches `settings` as one of its `Tabs`, so `settings` never names this slice; the update rows reach
//! it the same way.

mod links;
mod view;

pub use links::{Link, feed, issue, profile};
pub use view::{AboutView, stacked_row, tab_row};
