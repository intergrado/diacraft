use super::{Place, TipWord, handle_at};

/// Each place held, whether letting go glues there, and the word: "Glue" only where letting go makes a glue, else "Snap", and no word where none was read.
#[test]
fn a_place_takes_glue_where_letting_go_glues_it_and_snap_where_it_only_takes_the_place() {
    let table = [
        (Place::ConnectionPoint, true, Some("Glue to Connection Point")),
        (Place::Vertex, true, Some("Glue to Vertex")),
        (Place::Corner, true, Some("Glue to Vertex")),
        (Place::SegmentEnd, true, Some("Glue to Vertex")),
        (Place::SideMiddle, true, Some("Glue to Handle")),
        (Place::SegmentMiddle, true, Some("Glue to Handle")),
        (Place::Handle, true, Some("Glue to Handle")),
        (Place::Centre, true, Some("Glue to Handle")),
        (Place::Guide, true, Some("Glue to Guide")),
        // Ours: no word was read for a glue to an edge elsewhere, so it is the twin of "Snap to Geometry".
        (Place::Edge, true, Some("Glue to Geometry")),
        (Place::AlignmentBox, true, None),
        (Place::ConnectionPoint, false, None),
        (Place::Vertex, false, Some("Snap to Vertex")),
        // A handle at which the end would be left free has no tip, a corner of the box and the middle of a side among them.
        (Place::Corner, false, None),
        (Place::SideMiddle, false, None),
        (Place::SegmentEnd, false, Some("Snap to Endpoint")),
        (Place::SegmentMiddle, false, Some("Snap to Midpoint")),
        (Place::Centre, false, Some("Snap to Center")),
        (Place::Edge, false, Some("Snap to Geometry")),
        (Place::AlignmentBox, false, Some("Snap to Alignment Box")),
        (Place::Handle, false, None),
        (Place::Guide, false, None),
    ];
    for (place, glues, words) in table {
        assert_eq!(TipWord::of(place, glues).map(TipWord::words), words, "{place:?}, glues: {glues}");
    }
}

/// Of the words that hold at once, the glue comes first, then the places in their order, then the outline, then the alignment box.
#[test]
fn of_two_words_that_hold_the_glue_comes_first_and_the_alignment_box_last() {
    let order = [
        TipWord::GlueConnectionPoint,
        TipWord::GlueVertex,
        TipWord::GlueHandle,
        TipWord::GlueGuide,
        TipWord::GlueGeometry,
        TipWord::SnapVertex,
        TipWord::SnapEndpoint,
        TipWord::SnapMidpoint,
        TipWord::SnapCenter,
        TipWord::SnapGeometry,
        TipWord::SnapAlignmentBox,
    ];
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
}

/// A handle of a shape's box is a corner, the middle of a side or some other handle, turned or not.
#[test]
fn a_handle_of_a_box_is_a_corner_a_side_middle_or_another() {
    // A box turned by 45 degrees about (2, 2): its corners.
    let turned = [(2.0, 1.0), (3.0, 2.0), (2.0, 3.0), (1.0, 2.0)];
    assert_eq!(handle_at(&turned, (3.0, 2.0)), Place::Corner);
    assert_eq!(handle_at(&turned, (2.5, 1.5)), Place::SideMiddle);
    assert_eq!(handle_at(&turned, (1.5, 2.5)), Place::SideMiddle);
    assert_eq!(handle_at(&turned, (2.0, 2.0)), Place::Handle);
    assert_eq!(handle_at(&turned, (9.0, 9.0)), Place::Handle);
    assert_eq!(handle_at(&turned, (f64::NAN, 2.0)), Place::Handle);
}
