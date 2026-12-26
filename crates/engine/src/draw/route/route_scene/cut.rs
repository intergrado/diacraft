//! What a scene could not read in full, and the words for it.

use super::MAX_SCENE_SHAPES;
use super::caps::{MAX_SCENE_CONNECT_ROWS, MAX_SCENE_LINES, MAX_SCENE_ROUTE_ROWS, MAX_SCENE_ROWS_EACH};

/// How the words of a page read in part for routing begin, so that a window tells them from the other notes of an answer.
pub const PAGE_CUT_START: &str = "the page was read in part for routing";

/// What a scene could not read in full: an edit's answer says it once (`kept/notices.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cut {
    /// A two-dimensional top-level shape or a group member past [`Caps::shapes`](crate::draw::route::route_scene::Caps::shapes) was not read.
    pub shapes: bool,
    /// A one-dimensional top-level shape past [`Caps::lines`](crate::draw::route::route_scene::Caps::lines) was not read: a connector among them has no wire.
    pub lines: bool,
    /// A connector past [`Caps::route_rows`](crate::draw::route::route_scene::Caps::route_rows) rows of routes has no wire.
    pub route_rows: bool,
    /// A connector of more than [`Caps::rows_each`](crate::draw::route::route_scene::Caps::rows_each) rows has no wire.
    pub long_routes: bool,
    /// `Connect` rows past [`Caps::connect_rows`](crate::draw::route::route_scene::Caps::connect_rows) were not read.
    pub connects: bool,
}

impl Cut {
    /// Whether anything was left unread.
    pub(crate) fn any(&self) -> bool {
        self.shapes || self.lines || self.route_rows || self.long_routes || self.connects
    }

    /// What was left unread, in words for the command's answer, with the counts of the program's caps.
    pub(crate) fn words(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.shapes {
            parts.push(format!("the shapes past the first {} of the page", grouped(MAX_SCENE_SHAPES)));
        }
        if self.lines {
            parts.push(format!("the connectors past the first {} of the page", grouped(MAX_SCENE_LINES)));
        }
        if self.route_rows {
            parts.push(format!("the routes of the connectors past the first {} rows of routes", grouped(MAX_SCENE_ROUTE_ROWS)));
        }
        if self.long_routes {
            parts.push(format!("the routes of the connectors of more than {} rows", grouped(MAX_SCENE_ROWS_EACH)));
        }
        if self.connects {
            parts.push(format!("the glue past the first {} rows", grouped(MAX_SCENE_CONNECT_ROWS)));
        }
        if parts.is_empty() {
            return String::new();
        }
        format!("{PAGE_CUT_START}: {} were not read, so a route may go through what they hold", parts.join(" and "))
    }
}

/// `n` with a comma between each three digits.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
