//! Where the mini toolbar stands beside the right-click menu: above it, below it, or above it with the menu moved down.

use egui::{Pos2, Rect, Vec2, pos2};

/// The pixels between the strip and the menu.
pub(crate) const GAP: f32 = 15.0;

/// The pixels a strip with no menu keeps from the window's right edge when it is moved left.
pub(crate) const EDGE: f32 = 4.0;

/// Which side of the menu the strip stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The strip's bottom edge is [`GAP`] above the menu's top edge.
    Above,
    /// The strip's top edge is [`GAP`] below the menu's bottom edge.
    Below,
    /// There is room on neither side: the menu is moved down until the strip stands above it.
    Moved,
}

/// Where the strip is, and where the menu must be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    /// The strip's top left corner.
    pub strip: Pos2,
    pub side: Side,
    /// The top edge the menu is moved to, for [`Side::Moved`].
    pub menu_top: Option<f32>,
}

/// The left edge of a strip with no menu that starts at `left`: moved left until the strip is [`EDGE`] points inside the window's right edge, and never left of the window.
fn left_edge(window: Rect, left: f32, strip_width: f32) -> f32 {
    left.min(window.right() - EDGE - strip_width).max(window.left())
}

/// The strip's left edge beside a menu that spans `across` from left to right: the menu's left edge where the strip fits from there, else the one at which the right edges are
/// in line, inside the window.
fn beside_menu(window: Rect, across: (f32, f32), strip_width: f32) -> f32 {
    let (left, right) = across;
    if left + strip_width <= window.right() - EDGE {
        return left.max(window.left());
    }
    (right.min(window.right()) - strip_width).max(window.left())
}

/// Whether `rect` is a plain finite rectangle.
fn plain(rect: Rect) -> bool {
    rect.min.is_finite() && rect.max.is_finite() && rect.width() >= 0.0 && rect.height() >= 0.0
}

/// The place of a strip of `strip` points in a window `window` beside a menu at `menu`. With a window or a menu that is not a plain finite rectangle the strip stands in the window's
/// top left corner.
pub(crate) fn place(window: Rect, menu: Rect, strip: Vec2) -> Placed {
    if !plain(window) || !plain(menu) || !strip.is_finite() || strip.x < 0.0 || strip.y < 0.0 {
        return Placed { strip: window.min, side: Side::Above, menu_top: None };
    }
    let left = beside_menu(window, (menu.left(), menu.right()), strip.x);
    let above = menu.top() - GAP - strip.y;
    if above >= window.top() {
        return Placed { strip: pos2(left, above), side: Side::Above, menu_top: None };
    }
    let below = menu.bottom() + GAP;
    if below + strip.y <= window.bottom() {
        return Placed { strip: pos2(left, below), side: Side::Below, menu_top: None };
    }
    Placed { strip: pos2(left, window.top()), side: Side::Moved, menu_top: Some(window.top() + strip.y + GAP) }
}

/// The place of a strip of `strip` points that comes with no menu: [`GAP`] above `words`, below them where there is no room above, and `None` where neither side has room in the window, so that it
/// covers none of them and is seen: words that a person scrolled out of the window have none. Its left edge is the words', kept [`EDGE`] points inside the window's right edge.
pub(crate) fn over_words(window: Rect, words: Rect, strip: Vec2) -> Option<Pos2> {
    if !plain(window) || !plain(words) || !strip.is_finite() || strip.x < 0.0 || strip.y < 0.0 {
        return None;
    }
    let is_seen = |top: f32| top >= window.top() && top + strip.y <= window.bottom();
    let top = [words.top() - GAP - strip.y, words.bottom() + GAP].into_iter().find(|top| is_seen(*top))?;
    Some(pos2(left_edge(window, words.left(), strip.x), top))
}

/// The place of the strip once the menu was moved down to `menu_top`: the strip keeps standing above it, however the menu's size changes after (a pass that placed it afresh would see room
/// above the moved menu and let it go back).
pub(crate) fn kept(window: Rect, across: (f32, f32), menu_top: f32, strip: Vec2) -> Placed {
    if !plain(window) || !across.0.is_finite() || !across.1.is_finite() || !menu_top.is_finite() || !strip.is_finite() {
        return Placed { strip: window.min, side: Side::Moved, menu_top: Some(menu_top) };
    }
    Placed { strip: pos2(beside_menu(window, across, strip.x), menu_top - GAP - strip.y), side: Side::Moved, menu_top: Some(menu_top) }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/ribbon/mini_toolbar/place/kani_proofs.rs"]
mod kani_proofs;
