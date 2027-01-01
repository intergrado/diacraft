use diacraft_doc::{Cell, CellName, Held, HeldGroup, Passthrough, Value};

use super::*;
use crate::read::{Boxed, Place};

/// A box of 4 by 2 inches, upright on the page.
fn frame() -> GlueFrame {
    GlueFrame { place: Place { angle: 0.0, flip: (false, false), boxed: Boxed::Frame }, size: (4.0, 2.0) }
}

/// The attributes of an element with the id `id` at `x` and `y`, whose way out is `way`.
fn attrs(id: &str, x: &str, y: &str, way: &str) -> RawAttrs {
    RawAttrs::from_pairs([("draw:id", id), ("svg:x", x), ("svg:y", y), ("draw:escape-direction", way)])
}

/// A row with the number `ix` that the element `of` made.
fn row(ix: u32, of: &RawAttrs) -> Row {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    row.cells.insert(CellName::new("X"), Cell { value: Some(Value::number9(1.0)), ..Cell::default() });
    let held = Held { group: HeldGroup::Glue, stamp: Some(diacraft_doc::stamp_row(&row)), attrs: of.clone(), kept: Passthrough::new() };
    row.ext.make_mut().odf.held = Some(held);
    row
}

/// What is written for `of`, the element of `row`, whose point is at `at`.
fn again(of: &RawAttrs, row: &Row, at: GluePoint, stands: bool) -> Again {
    let points = [GlueRow { row: 4, point: at }];
    Rows { rows: HashMap::from([(4, row)]), points: &points, frame: &frame(), stands, is_line: false }.again(of, &pfx())
}

fn pfx() -> Pfx {
    Pfx { draw: "d".into(), svg: "s".into(), fo: "f".into(), style: "st".into(), text: "t".into(), declare: String::new(), scope: 0 }
}

fn point(x: f64, y: f64) -> GluePoint {
    GluePoint { x, y, way: None }
}

#[test]
fn an_element_that_says_where_the_point_is_is_written_as_it_was() {
    let by_shares = attrs("4", "25%", "-10%", "auto");
    assert_eq!(again(&by_shares, &row(4, &by_shares), point(0.75, 0.6), false), Again::AsItWas);
    let mut by_a_side = attrs("4", "1cm", "0cm", "auto");
    by_a_side.push("draw:align", "top-left");
    assert_eq!(again(&by_a_side, &row(4, &by_a_side), point(1.0 / 2.54 / 4.0, 1.0), false), Again::AsItWas);
}

#[test]
fn an_element_that_says_another_place_is_written_anew() {
    let by_shares = attrs("4", "25%", "-10%", "auto");
    let made = r#"<d:glue-point d:id="4" s:x="-5cm" s:y="5cm" d:escape-direction="auto"/>"#;
    assert_eq!(again(&by_shares, &row(4, &by_shares), point(0.0, 0.0), false), Again::Anew(made.to_owned()));
    // The shape stands as the reader makes it: the element is the row it made, whatever the rounding of the box is.
    assert_eq!(again(&by_shares, &row(4, &by_shares), point(0.0, 0.0), true), Again::AsItWas);
}

/// A shape that was turned half round has its middle where it was, and the way out of it on the other side.
#[test]
fn an_element_that_says_another_way_out_is_written_anew() {
    let middle = attrs("4", "0%", "0%", "left");
    let at = |way| GluePoint { way: Some(way), ..point(0.5, 0.5) };
    assert_eq!(again(&middle, &row(4, &middle), at((-2.0, 0.0)), false), Again::AsItWas);
    let made = again(&middle, &row(4, &middle), at((0.0, 2.0)), false);
    assert!(matches!(&made, Again::Anew(text) if text.contains(r#"d:escape-direction="up""#)), "{made:?}");
}

#[test]
fn a_row_that_was_edited_has_an_element_of_its_own() {
    let was = attrs("4", "25%", "-10%", "auto");
    let mut edited = row(4, &was);
    edited.cells.insert(CellName::new("X"), Cell { value: Some(Value::number9(2.0)), ..Cell::default() });
    assert!(matches!(again(&was, &edited, point(0.5, 0.6), true), Again::Anew(text) if text.contains(r#"s:x="0cm""#)));
}

/// The engine works a row out again, and the last digits of a number may be others: the element says the point as before.
#[test]
fn a_row_that_differs_from_its_element_in_nothing_a_reader_sees_keeps_the_element() {
    let mut by_a_side = attrs("4", "1cm", "0cm", "auto");
    by_a_side.push("draw:align", "top-left");
    let mut worked_out = row(4, &by_a_side);
    worked_out.cells.insert(CellName::new("X"), Cell { value: Some(Value::number9(1.000_000_001)), ..Cell::default() });
    let there = point(1.0 / 2.54 / 4.0, 1.0);
    assert_eq!(again(&by_a_side, &worked_out, there, false), Again::AsItWas);
    // It was given a way out that the element does not say.
    let made = again(&by_a_side, &worked_out, GluePoint { way: Some((1.0, 0.0)), ..there }, false);
    assert!(matches!(&made, Again::Anew(text) if text.contains(r#"d:escape-direction="right""#)), "{made:?}");
}

/// A line stands in its box from corner to corner, and a quarter of its length from the middle is a quarter of the box each way.
#[test]
fn a_percentage_on_a_line_is_read_along_the_line() {
    let along = attrs("4", "25%", "-10%", "auto");
    let by_shares = |x: &str| {
        let mut made = row(4, &along);
        for (name, formula) in [("X", x), ("Y", "Height*(0.5--10/100)")] {
            made.cells.insert(CellName::new(name), Cell::read(Some(formula), Some("1"), None, None, &mut 1_000));
        }
        let points = [GlueRow { row: 4, point: point(0.75, 0.25) }];
        Rows { rows: HashMap::from([(4, &made)]), points: &points, frame: &frame(), stands: false, is_line: true }.again(&along, &pfx())
    };
    assert_eq!(by_shares("Width*(0.5+25/100)"), Again::AsItWas);
    assert!(matches!(by_shares("Width*(0.5+20/100)"), Again::Anew(text) if text.contains(r#"s:x="2.5cm" s:y="2.5cm""#)));
}

#[test]
fn an_element_with_no_row_is_gone_and_one_that_never_made_one_stays() {
    let of = |id: &str| attrs(id, "0cm", "0cm", "auto");
    let four = row(4, &of("4"));
    assert_eq!(again(&of("5"), &four, point(0.5, 0.5), true), Again::Gone);
    for id in ["2", "one", "", "99999999999", "400000"] {
        assert_eq!(again(&of(id), &four, point(0.5, 0.5), true), Again::AsItWas, "{id}");
    }
    // A place that no element can say.
    let far = Rows { rows: HashMap::from([(4, &four)]), points: &[], frame: &frame(), stands: true, is_line: false };
    assert_eq!(far.again(&of("4"), &pfx()), Again::Unsaid);
}
