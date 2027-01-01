//! Kani harness for the side a paragraph's lines stand on in a copy of label text ([`Para::side`]).

use super::*;

/// Every alignment, for a pick by a symbolic place.
const ALIGNS: [Align; 5] = [Align::Left, Align::Center, Align::Right, Align::Justify, Align::Distributed];

/// [`Para::side`], for **every** alignment and direction: a paragraph that reads left to right stands as aligned; one that reads right to left swaps left and right and
/// keeps the rest; so taking the side twice in one direction gives the alignment back.
#[kani::proof]
fn the_side_swaps_left_and_right_only_right_to_left_and_twice_is_the_alignment() {
    let at: usize = kani::any();
    kani::assume(at < ALIGNS.len());
    let align = ALIGNS[at];
    let rtl: bool = kani::any();
    let side = Para { align, rtl, ..Para::default() }.side();
    let twice = Para { align: side, rtl, ..Para::default() }.side();
    assert!(twice == align);
    if !rtl || !matches!(align, Align::Left | Align::Right) {
        assert!(side == align);
    } else {
        assert!(side != align);
    }
    kani::cover!(rtl & (align == Align::Left) & (side == Align::Right), "the start of a right-to-left line is its right");
    kani::cover!(rtl & (align == Align::Center) & (side == Align::Center), "a centred right-to-left line stays centred");
}

/// [`Para::own_line`], for **every** line spacing: none for the 120 percent a paragraph has without a cell, and the spacing as it is where it is 0.02 percent or more from that, or a height.
#[kani::proof]
fn a_line_spacing_is_written_unless_it_is_the_one_a_paragraph_has_without_a_cell() {
    let amount: f64 = kani::any();
    kani::assume(amount.is_finite());
    let is_points: bool = kani::any();
    let line = if is_points { LineSpacing::Points(amount) } else { LineSpacing::Percent(amount) };
    let got = std::mem::ManuallyDrop::new(Para { line, ..Para::default() }).own_line();
    assert!(got.is_none() || got == Some(line));
    if is_points || amount <= 119.98 || amount >= 120.02 {
        assert!(got.is_some());
    }
    assert!(is_points || amount != 120.0 || got.is_none());
    kani::cover!(got.is_none() & (amount != 120.0), "a hair from 120 percent");
}
