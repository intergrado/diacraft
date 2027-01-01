//! A see-through gradient saved as a `.drawio` file stays see-through: the file holds one opacity for the fill, which
//! is the stops' own when they are all alike, and else the mean of the first and the last, counted as approximated.

use diacraft_doc::{Document, RowKey, Value};
use diacraft_testkit::build::ShapeBuilder;

use crate::io::formats::drawiofile::drawio_save_group_1d::counted;
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, letter, one_page, rect, reopen, save};

const APPROXIMATED: &str = "drawio_write_gradient_approximated";

/// A box with a two-stop gradient at `angle` degrees whose stops are see-through by `first` and `last` (0 to 1), and a solid foreground colour.
fn see_through(angle: f64, first: f64, last: f64) -> ShapeBuilder {
    let mut shape = rect(1, 2.0, 5.0, 1.0, 1.0)
        .cell("FillForegndTrans", "0")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientDir", "0")
        .cell("FillGradientAngle", &angle.to_radians().to_string());
    for (ix, colour, position, trans) in [(0, "#FFFFFF", "0", first), (1, "#336699", "1", last)] {
        shape = shape
            .row_cell("FillGradient", None, RowKey::Ix(ix), "GradientStopColor", colour)
            .row_cell("FillGradient", None, RowKey::Ix(ix), "GradientStopPosition", position)
            .row_cell("FillGradient", None, RowKey::Ix(ix), "GradientStopColorTrans", &trans.to_string());
    }
    shape
}

/// The transparency of the one shape of `doc`: its cell and each stop's.
fn transparencies(doc: &Document) -> (f64, Vec<f64>) {
    let shapes = &doc.first_foreground_page().expect("a page").shapes;
    let shape = shapes.iter().next().expect("a shape");
    let number = |value: Option<&Value>| value.and_then(Value::number).unwrap_or(0.0);
    let own = number(shape.sheet.cell("FillForegndTrans").and_then(|cell| cell.value.as_ref()));
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "FillGradient").expect("the stops");
    let stops = section.rows.iter().map(|row| number(row.cells.get("GradientStopColorTrans").and_then(|cell| cell.value.as_ref()))).collect();
    (own, stops)
}

#[test]
fn stops_that_are_alike_give_their_own_opacity() {
    let doc = one_page(letter().shape(see_through(0.0, 0.5, 0.5)));
    let (xml, _) = save(&doc);
    assert_eq!(key_of(&xml, "s1", "fillOpacity").as_deref(), Some("50"), "{xml}");
    assert_eq!(counted(&doc, APPROXIMATED), 0);
    let (own, stops) = transparencies(&reopen(&xml));
    assert!((own - 0.5).abs() < 1e-9 && stops.iter().all(|t| (t - 0.5).abs() < 1e-9) && stops.len() == 2, "{own} {stops:?}");
}

#[test]
fn stops_that_differ_give_the_mean_of_the_ends_and_are_counted() {
    for angle in [0.0, 45.0] {
        let doc = one_page(letter().shape(see_through(angle, 0.0, 1.0)));
        let (xml, _) = save(&doc);
        assert_eq!(key_of(&xml, "s1", "fillOpacity").as_deref(), Some("50"), "{angle}: {xml}");
        assert_eq!(counted(&doc, APPROXIMATED), 1, "{angle}: once for a shape");
        let (own, _) = transparencies(&reopen(&xml));
        assert!((own - 0.5).abs() < 1e-9, "{angle}: {own}");
    }
}

/// A gradient with no stops of its own keeps the opacity of the foreground colour.
#[test]
fn a_gradient_with_no_stops_keeps_the_foregrounds_opacity() {
    let shape = rect(1, 2.0, 5.0, 1.0, 1.0).cell("FillForegndTrans", "0.25").cell("FillGradientEnabled", "1");
    let (xml, _) = save(&one_page(letter().shape(shape)));
    assert_eq!(key_of(&xml, "s1", "fillOpacity").as_deref(), Some("75"), "{xml}");
}
