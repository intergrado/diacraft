//! Kani proofs of the space between two paragraphs ([`space_between`]): the larger of the two spaces in a block whose lines are measured by the font, and their sum in any other.
//! A sum of any two lengths rounds, so the exact law is proved on a grid that no sum of it leaves, and the order for every length.

use super::*;
use crate::formats::Align;
use crate::limits::MAX_LENGTH;

/// The step of the grid, in inches: a power of two, so that the grid's numbers and their sums are exact.
const STEP: f64 = 1.0 / 1024.0;

/// A space as a style holds it: any finite number up to the longest length (`Sanitizer::len`), below 0 too.
fn any_space() -> f64 {
    let space: f64 = kani::any();
    kani::assume(space.is_finite() & (space.abs() <= MAX_LENGTH));
    space
}

fn para(sp_before: f64, sp_after: f64) -> ParaStyle {
    ParaStyle { align: Align::Left, rtl: false, ind_first: 0.0, ind_left: 0.0, ind_right: 0.0, sp_before, sp_after, sp_line: 0.0, tabs: Vec::new() }
}

/// The space between a paragraph with the space `after` it and one with the space `before` it. What the two ask for on their other sides is any number, and no law below speaks of it.
fn between(after: f64, before: f64, font_lines: bool) -> f64 {
    let block = BlockStyle {
        left: 0.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
        valign: 0,
        default_tab: 0.0,
        height: None,
        background: None,
        whole_words: false,
        font_lines,
    };
    space_between(&para(any_space(), after), &para(before, any_space()), &block)
}

/// In lines measured by the font the space is one of the two, and neither is larger.
#[kani::proof]
fn the_space_by_the_font_is_the_larger_of_the_two() {
    let (after, before) = (any_space(), any_space());
    let space = between(after, before, true);
    assert!((space == after) | (space == before));
    assert!((space >= after) & (space >= before));
    kani::cover!(space > after, "the paragraph below asks for more");
    kani::cover!(space > before, "the paragraph above asks for more");
    kani::cover!((after < 0.0) & (before < 0.0), "two spaces below 0");
}

/// In lines measured by the size the space is the sum, exactly, for every two spaces of the grid: up to 32 inches, below 0 too.
#[kani::proof]
fn the_space_by_the_size_is_the_sum_of_the_two() {
    let (after, before): (i16, i16) = (kani::any(), kani::any());
    let space = between(f64::from(after) * STEP, f64::from(before) * STEP, false);
    assert!(space == f64::from(i32::from(after) + i32::from(before)) * STEP);
    kani::cover!((after > 0) & (before > 0), "two spaces that add up");
    kani::cover!((after > 0) & (before < 0), "a space that takes from the other");
}

/// For every two lengths, a space over 0 makes the sum no smaller than the other, one below 0 no larger, and none leaves the other as it is.
#[kani::proof]
fn a_space_by_the_size_moves_the_sum_its_own_way() {
    let (after, before) = (any_space(), any_space());
    let space = between(after, before, false);
    assert!((before < 0.0) | (space >= after));
    assert!((before > 0.0) | (space <= after));
    assert!((after < 0.0) | (space >= before));
    assert!((after > 0.0) | (space <= before));
    kani::cover!((before == 0.0) & (after > 0.0), "one of the two alone");
    kani::cover!((before > 0.0) & (after < 0.0), "one of each sign");
}
