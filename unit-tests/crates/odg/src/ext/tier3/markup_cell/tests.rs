use super::MarkupCell;

/// What a read finds of a cell that the shape's own style says as `own`, under styles that say `above`: it makes no cell of a value that the style above gives as well.
fn read(own: Option<u8>, above: Option<u8>) -> MarkupCell<Option<u8>> {
    MarkupCell::new(own.or(above), own.filter(|_| own != above), own.is_some(), None)
}

/// A stamp is of what the shape's own style says, and holds under any style.
#[test]
fn a_stamp_holds_whatever_style_stands_above() {
    for own in [None, Some(0), Some(1)] {
        for (above, later) in [None, Some(0), Some(1)].into_iter().flat_map(|above| [None, Some(0), Some(1)].map(|later| (above, later))) {
            assert_eq!(read(own, above).own, own);
            assert!(read(own, later).holds(own), "{own:?} under {above:?}, then under {later:?}");
        }
    }
}

/// Another program that writes another value, or takes away an attribute that the style above does not give, is seen; one that leaves out what the style above gives changes nothing that is shown.
#[test]
fn a_change_of_what_is_shown_is_seen() {
    assert!(!read(Some(2), None).holds(Some(1)));
    assert!(!read(Some(2), Some(1)).holds(Some(1)), "the style above says what the shape said");
    assert!(!read(None, Some(2)).holds(Some(1)));
    assert!(!read(None, None).holds(Some(1)));
    assert!(!read(Some(1), None).holds(None), "an attribute where there was none");
    assert!(read(None, Some(1)).holds(Some(1)), "left out, for the style above gives it");
    assert!(read(Some(1), Some(1)).holds(None), "a file may hold a stamp of nothing for a value that the style above gives");
}

/// An attribute that another program moved to the style above keeps its stamp, so that it goes with the value of that style.
#[test]
fn a_stamp_of_an_attribute_that_stands_above_stays_what_it_was() {
    let moved = read(None, Some(1));
    assert_eq!(moved.stamp(Some(Some(1))), Some(1));
    assert!(!read(None, Some(2)).holds(moved.stamp(Some(Some(1)))));
    for was in [None, Some(None), Some(Some(2))] {
        assert_eq!(moved.stamp(was), None, "{was:?}");
        assert_eq!(read(Some(3), Some(1)).stamp(was), Some(3), "{was:?}");
    }
}

#[test]
fn a_cell_that_no_style_above_is_asked_for_has_one_stamp() {
    let said = MarkupCell::alone(3);
    assert!(said.own == 3 && said.holds(3) && said.is_shown(3));
    assert!(!said.holds(4) && !said.is_shown(4));
}
