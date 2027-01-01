//! Kani proofs of the judgement of a cell by its stamp under the styles above the shape ([`MarkupCell`]): any value of the attribute and none, in the shape's own style and in the nearest one above it.
//!
//! **Not proved here:** the read that finds the two in the styles of a file, and the fingerprint of a value, which stands for the value here. The integration tests of a save go over both.

use super::*;

/// What a read finds of a cell that the shape's own style says as `own`, under styles that say `above`: it makes no cell of a value that the style above gives as well.
fn read(own: Option<u8>, above: Option<u8>) -> MarkupCell<Option<u8>> {
    let left = if own == above { None } else { own };
    let shown = if own.is_some() { own } else { above };
    MarkupCell::new(shown, left, own.is_some(), None)
}

/// **The stamp of a cell is what the shape's own style says of it, and it holds whatever style stands above and whatever style comes in its place**, for every value of each and none, and every stamp that the cell had before.
#[kani::proof]
fn a_stamp_of_a_cell_holds_under_every_style() {
    let (own, above, later): (Option<u8>, Option<u8>, Option<u8>) = (kani::any(), kani::any(), kani::any());
    let was: Option<Option<u8>> = kani::any();
    let said = read(own, above);
    let stamp = said.stamp(was);
    assert!(said.holds(stamp));
    assert!(said.is_from_above() == own.is_none());
    if own.is_some() {
        assert!(stamp == own);
        assert!(read(own, later).holds(stamp));
    }
    // An attribute that stands in the style above alone: the cell has the stamp of its value, or none, and one of its value goes with it.
    if own.is_none() {
        assert!(stamp.is_none() | ((stamp == above) & (was == Some(above))));
        assert!(read(own, later).holds(stamp) == (stamp.is_none() | (later == above)));
    }
    kani::cover!(own.is_some() & (own == above) & (own != later), "a value that the style above gave too");
    kani::cover!(own.is_some() & (own != above) & (own == later), "one that a new style above gives too");
    kani::cover!(own.is_none() & stamp.is_some() & (above != later), "an attribute that was moved to a style that changes");
    kani::cover!(own.is_none() & above.is_some() & stamp.is_none(), "an attribute that the shape's own style never said");
}

/// **A stamp of a value holds just while the shape shows the value, and a stamp of nothing just while a read makes no cell**: another program that gives the shape another value is seen, and one that leaves out what the style
/// above gives as well is not.
#[kani::proof]
fn a_stamp_of_a_cell_holds_just_while_the_shape_shows_it() {
    let (stamp, own, above): (Option<u8>, Option<u8>, Option<u8>) = (kani::any(), kani::any(), kani::any());
    let said = read(own, above);
    let shown = if own.is_some() { own } else { above };
    let expected = if stamp.is_some() { shown == stamp } else { own.is_none() | (own == above) };
    assert!(said.holds(stamp) == expected);
    assert!(said.is_shown(stamp) == (shown == stamp));
    // A cell that is stamped by the whole of what the styles say has one stamp, whichever of them says it.
    let whole = MarkupCell::whole(own, kani::any());
    let was: Option<Option<u8>> = kani::any();
    assert!((whole.own == own) & (whole.stamp(was) == own) & (whole.holds(stamp) == (own == stamp)));
    kani::cover!(expected & stamp.is_some() & own.is_none(), "an attribute left out under a style that gives it");
    kani::cover!(expected & stamp.is_none() & own.is_some(), "a stamp of nothing over a value that the style above gives too");
    kani::cover!(!expected & stamp.is_some(), "another value");
    kani::cover!(!expected & stamp.is_none(), "a value where there was none");
}
