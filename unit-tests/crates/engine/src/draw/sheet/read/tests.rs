use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

#[test]
fn a_scale_cell_that_is_no_positive_number_counts_as_one_on_its_own() {
    // Drawing over paper, each cell that is no positive number read as 1 by itself.
    assert_eq!(scale_ratio(1.0, 50.0), 50.0);
    assert_eq!(scale_ratio(4.0, 1.0), 0.25);
    for bad in [0.0, -0.0, -2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(scale_ratio(bad, 50.0), 50.0, "paper {bad}");
        assert_eq!(scale_ratio(4.0, bad), 0.25, "drawing {bad}");
        assert_eq!(scale_ratio(bad, bad), 1.0, "both {bad}");
    }
    // A ratio past the largest number, or below the smallest, is 1.
    assert_eq!(scale_ratio(f64::MIN_POSITIVE, f64::MAX), 1.0);
    assert_eq!(scale_ratio(f64::MAX, f64::MIN_POSITIVE), 1.0);
}

/// The four corners of a member go up through the same groups, whose poses are read once: over the width and the height they cost what one point costs.
#[test]
fn the_corners_of_a_member_read_the_poses_of_its_groups_once() {
    let framed = |id: u32, angle: &str| {
        let shape = ShapeBuilder::new(id).cell("PinX", "3").cell("PinY", "2").cell("LocPinX", "0.5").cell("LocPinY", "0.25");
        shape.cell("Width", "2").cell("Height", "1").cell("Angle", angle)
    };
    let group = framed(1, "0.5").group().child(framed(2, "-0.25").group().child(framed(3, "1")));
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0, 0, 0] };
    let sheet = SheetRef::Shape(at.clone());
    let cost = |ask: &dyn Fn(&Reader<'_>)| {
        let reader = Reader::new(&doc);
        diacraft_doc::work::reset();
        ask(&reader);
        diacraft_doc::work::list_reads()
    };
    let sides = cost(&|r| {
        r.number(&sheet, "Width");
        r.number(&sheet, "Height");
    });
    let point = cost(&|r| {
        r.to_page(&at, (0.0, 0.0));
    });
    let corners = cost(&|r| {
        r.corners(&at);
    });
    assert!(point > 0, "a point is carried through the cells of three shapes");
    assert!(corners <= sides + point, "the corners read {corners} elements, the sides {sides} and one point {point}");
    let reader = Reader::new(&doc);
    assert_eq!(reader.corners(&at), [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)].map(|p| reader.to_page(&at, p)));
}
