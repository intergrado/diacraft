//! The places of one scroll bar (`Bar::arrow`, `Bar::part`).
//!
//! `Bar::part` is proved with a stand-in for `Bar::arrow`, any side in eighths of a point that goes twice into the bar. The first proof says that of the real one, but for a third of a bar, which may
//! be no whole number of eighths. Those, in every bar to 500 points, are held by `the_parts_of_a_bar_follow_one_another_at_every_length` of the unit tests: both laws in one had no answer in 300
//! seconds.
use super::*;

/// A place on the screen in eighths of a point, up to 4,096 points either way.
fn eighths() -> f32 {
    f32::from(kani::any::<i16>()) / 8.0
}

/// How long `bar` is.
fn length(bar: &Bar) -> f32 {
    if bar.dir == Dir::Across { bar.rect.width() } else { bar.rect.height() }
}

/// Any side in eighths of a point that goes twice into the bar.
fn any_arrow(bar: &Bar) -> f32 {
    let side = f32::from(kani::any::<u16>()) / 8.0;
    kani::assume(2.0 * side <= length(bar));
    side
}

/// `Bar::arrow` for a bar either way in **any** rectangle on the screen, one of no size and one turned inside out included: as thick as the bar or less, a third of its length at the most, and
/// never under nothing.
#[kani::proof]
fn an_arrow_takes_a_third_of_its_bar_at_the_most() {
    let place = || {
        let at: f32 = kani::any();
        kani::assume((-65_536.0 <= at) & (at <= 65_536.0));
        at
    };
    let rect = Rect::from_min_max(pos2(place(), place()), pos2(place(), place()));
    let bar = Bar { dir: if kani::any() { Dir::Across } else { Dir::Down }, rect };
    let thick = if bar.dir == Dir::Across { rect.height() } else { rect.width() };
    let side = bar.arrow();
    assert!(side >= 0.0);
    assert!((side == 0.0) | ((side <= thick) & (side <= length(&bar) / 3.0)));
    kani::cover!((side == 16.0) & (thick == 16.0), "a bar with room");
    kani::cover!((side > 0.0) & (side < thick), "a short bar");
}

/// `Bar::part` for a bar either way in **any** rectangle on a grid of eighths of a point, one of no size included: the arrow at the start, the track and the arrow at the end lie in the bar and are
/// not turned inside out, the first at its start and the last at its end.
#[kani::proof]
#[kani::stub(crate::canvas::scroll::bar::Bar::arrow, any_arrow)]
fn the_arrows_stand_at_the_ends_of_a_bar_and_the_track_between_them() {
    let rect = Rect::from_min_max(pos2(eighths(), eighths()), pos2(eighths(), eighths()));
    kani::assume((rect.left() <= rect.right()) & (rect.top() <= rect.bottom()));
    let bar = Bar { dir: if kani::any() { Dir::Across } else { Dir::Down }, rect };
    let along = |r: Rect| if bar.dir == Dir::Across { (r.left(), r.right()) } else { (r.top(), r.bottom()) };
    let part = match kani::any::<u8>() % 3 {
        0 => Part::Less,
        1 => Part::Track,
        _ => Part::More,
    };
    let (found, whole) = (along(bar.part(part)), along(rect));
    assert!((whole.0 <= found.0) & (found.0 <= found.1) & (found.1 <= whole.1));
    assert!((part != Part::Less) | (found.0 == whole.0));
    assert!((part != Part::More) | (found.1 == whole.1));
    kani::cover!((part == Part::Track) & (found.1 - found.0 > 500.0), "a long track");
    kani::cover!((part == Part::More) & (whole.0 == whole.1), "a bar of no length");
}
