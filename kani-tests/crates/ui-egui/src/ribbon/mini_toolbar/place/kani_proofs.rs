//! Where the mini toolbar stands beside a menu (`beside_menu`), by words with no menu (`left_edge`, `over_words`) and over a menu that was moved (`kept`).
//!
//! The harnesses draw places in eighths of a point as far as 4,096 points: sums of such numbers are exact, so that the laws need no hair. For any other number `plain` is the guard: a
//! rectangle that is not finite, or is turned inside out, gives the window's corner or no place. The last harness proves that for every number.
use egui::vec2;

use super::*;

/// A place on the screen in eighths of a point, up to 4,096 points either way.
fn eighths() -> f32 {
    f32::from(kani::any::<i16>()) / 8.0
}

/// A width or a height in eighths of a point, up to 1,024 points.
fn length() -> f32 {
    f32::from(kani::any::<u16>() & 8191) / 8.0
}

/// A plain rectangle.
fn plain_rect() -> Rect {
    let rect = Rect::from_min_max(pos2(eighths(), eighths()), pos2(eighths(), eighths()));
    kani::assume((rect.left() <= rect.right()) & (rect.top() <= rect.bottom()));
    rect
}

/// `left_edge` for words anywhere: the strip begins in the window, and ends 4 points inside its right edge where the window has room for it. It is moved no farther than that asks.
#[kani::proof]
fn a_strip_by_words_begins_in_the_window_and_ends_in_it() {
    let (window, left, wide) = (plain_rect(), eighths(), length());
    let found = left_edge(window, left, wide);
    assert!(found >= window.left());
    assert!((found + wide + EDGE <= window.right()) | (found == window.left()));
    assert!((found == left) | (found == window.left()) | (found + wide + EDGE == window.right()));
    kani::cover!(found < left, "words near the right edge");
    kani::cover!(found > left, "words that begin left of the window");
    kani::cover!((found == left) & (wide > 100.0), "a strip that fits from the words");
}

/// `beside_menu` for a menu anywhere: the strip begins in the window, at the menu's left edge where it fits from there, and else ends with the menu or at the window's edge.
#[kani::proof]
fn a_strip_beside_a_menu_begins_in_the_window_and_ends_in_it() {
    let (window, menu, wide) = (plain_rect(), (eighths(), eighths()), length());
    kani::assume(menu.0 <= menu.1);
    let found = beside_menu(window, menu, wide);
    assert!(found >= window.left());
    assert!((found + wide <= window.right()) | (found == window.left()));
    assert!((found == menu.0) | (found == window.left()) | (found + wide == menu.1) | (found + wide == window.right()));
    kani::cover!((found == menu.0) & (wide > 100.0), "a strip that fits from the menu");
    kani::cover!((found + wide == menu.1) & (found < menu.0), "a strip that ends with the menu");
}

/// `over_words` for words on whole points from 256 above a window to 67 under it, and a strip of up to 255 points: the strip lies in the window up and down, its gap above the words, or
/// below them where it has no room above. No place where neither side has room in the window, as by words that a person scrolled out of it.
#[kani::proof]
#[kani::unwind(4)]
fn a_strip_by_words_covers_none_of_them() {
    let whole = || f32::from((kani::any::<i16>() & 1023) - 256);
    let (top, bottom, first, last, high) = (0.0, 700.0, whole(), whole(), f32::from(kani::any::<u8>()));
    kani::assume(first <= last);
    let window = Rect::from_min_max(pos2(0.0, top), pos2(800.0, bottom));
    let words = Rect::from_min_max(pos2(100.0, first), pos2(180.0, last));
    let above = (first - top >= GAP + high) & (first - GAP <= bottom);
    let below = (bottom - last >= GAP + high) & (last + GAP >= top);
    match over_words(window, words, vec2(300.0, high)) {
        Some(at) => {
            assert!((at.x == 100.0) & (at.y >= top) & (at.y + high <= bottom));
            assert!(if above { at.y + high + GAP == first } else { below & (at.y == last + GAP) });
        }
        None => {
            assert!(!above & !below);
        }
    }
    kani::cover!(above & (high > 50.0), "room above");
    kani::cover!(!above & below & (high > 50.0), "room below alone");
    kani::cover!(!above & !below & (first > top) & (last < bottom), "no room");
    kani::cover!(!above & !below & (last < top), "words that lie above the window");
    kani::cover!(!above & !below & (first > bottom), "words that lie under it");
}

/// `kept` over a menu that was moved down to anywhere: the strip stands its gap above the menu, and the menu stays where it was moved to.
#[kani::proof]
fn a_strip_over_a_moved_menu_stands_on_it() {
    let (window, across, top) = (plain_rect(), (eighths(), eighths()), eighths());
    let strip = vec2(length(), length());
    let placed = kept(window, across, top, strip);
    assert!((placed.side == Side::Moved) & (placed.menu_top == Some(top)));
    assert!((placed.strip.y + strip.y + GAP == top) & (placed.strip.x >= window.left()));
}

/// `over_words` for **any** window, words and strip, NaN, both infinities and rectangles turned inside out included: no panic, and a place that is there is a number, with the strip in the
/// window up and down and not left of it.
#[kani::proof]
#[kani::unwind(4)]
fn a_strip_never_stands_at_no_number() {
    let window = Rect::from_min_max(pos2(kani::any(), kani::any()), pos2(kani::any(), kani::any()));
    let words = Rect::from_min_max(pos2(kani::any(), kani::any()), pos2(kani::any(), kani::any()));
    let strip = vec2(kani::any(), kani::any());
    let found = over_words(window, words, strip);
    if let Some(at) = found {
        assert!(at.x.is_finite() & at.y.is_finite());
        assert!((at.x >= window.left()) & (at.y >= window.top()) & (at.y + strip.y <= window.bottom()));
    }
    kani::cover!(found.is_some(), "a place");
    kani::cover!(found.is_none() & window.left().is_nan(), "a window that is nowhere");
}
