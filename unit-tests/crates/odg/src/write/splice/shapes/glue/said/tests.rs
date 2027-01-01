use super::*;
use crate::read::Place;
use crate::write::elements::geometry::GlueFrame;

/// A frame of 3 by 2 inches turned by `degrees`, flipped by `flip`.
fn frame(degrees: f64, flip: (bool, bool)) -> GlueFrame {
    GlueFrame { place: Place { angle: degrees.to_radians(), flip, boxed: Boxed::Frame }, size: (3.0, 2.0) }
}

fn said(x: &str, y: &str, align: Option<&str>) -> Said {
    Said { x: x.to_owned(), y: y.to_owned(), align: align.map(str::to_owned), way: None }
}

/// The point `said` gives a shape standing as `was`, as shares of the frame.
fn point(said: &Said, was: &GlueFrame) -> GluePoint {
    let (x, y) = place_said((&said.x, &said.y, said.align.as_deref()), was.size, was.place).unwrap();
    GluePoint { x: x / was.size.0, y: y / was.size.1, way: None }
}

/// Every side and corner, through every quarter turn and flip, from a frame that stood upright and from one that was turned: the words written are read back as the same point of the shape.
#[test]
fn a_point_by_a_side_keeps_its_form_through_every_quarter_turn_and_flip() {
    let flips = [(false, false), (true, false), (false, true), (true, true)];
    for word in ["top-left", "top", "top-right", "left", "center", "right", "bottom-left", "bottom", "bottom-right"] {
        for start in [0.0, 33.0] {
            for quarters in 0..4 {
                for flip in flips {
                    let (was, now) = (frame(start, (false, false)), frame(start + 90.0 * f64::from(quarters), flip));
                    // A flip of a turned shape is a quarter turn of the page only where its turn is one.
                    if flip.0 != flip.1 && start != 0.0 {
                        continue;
                    }
                    let given = said("1cm", "-0.25in", Some(word));
                    let at = point(&given, &was);
                    let made =
                        given.turned(&at, &Frames { now: &now, was: Some(&was) }).unwrap_or_else(|| panic!("{word}, {quarters} quarters, {flip:?}"));
                    let read = place_said((&made.x, &made.y, made.align), now.size, now.place).unwrap();
                    assert!(
                        (read.0 - at.x * 3.0).abs() < 1e-9 && (read.1 - at.y * 2.0).abs() < 1e-9,
                        "{word}, {quarters} quarters, {flip:?}: {made:?}"
                    );
                    let lengths: Vec<&str> = vec![made.x.trim_start_matches('-'), made.y.trim_start_matches('-')];
                    assert!(lengths == ["1cm", "0.25in"] || lengths == ["0.25in", "1cm"], "the lengths stay as they were written: {made:?}");
                }
            }
        }
    }
}

/// Nothing keeps its form but a point by a side or a percentage, after whole quarter turns, that is still the row's.
#[test]
fn a_point_by_lengths_or_after_another_turn_or_that_reads_elsewhere_has_no_form_to_keep() {
    let was = frame(0.0, (false, false));
    let by_side = said("1cm", "1cm", Some("top-left"));
    let at = point(&by_side, &was);
    let turned = |given: &Said, at: &GluePoint, degrees: f64| given.turned(at, &Frames { now: &frame(degrees, (false, false)), was: Some(&was) });
    assert!(turned(&by_side, &at, 90.0).is_some() && turned(&by_side, &at, 89.0).is_none());
    let lengths = said("1cm", "1cm", None);
    assert_eq!(turned(&lengths, &point(&lengths, &was), 90.0), None);
    let share = said("25%", "-10%", None);
    assert_eq!(turned(&share, &point(&share, &was), 270.0), Some(Position { x: "25%".to_owned(), y: "-10%".to_owned(), align: None }));
    assert_eq!(turned(&share, &point(&share, &was), 45.0), None);
    assert_eq!(turned(&by_side, &GluePoint { x: 0.9, ..at }, 90.0), None, "the row is not where the words put it");
    assert_eq!(by_side.turned(&at, &Frames { now: &was, was: None }), None, "nothing says how it stood");
    for bad in [said("", "", Some("top")), said("wide", "1cm", Some("top")), said("1cm", "10%", Some("left"))] {
        assert_eq!(turned(&bad, &at, 90.0), None, "{bad:?}");
    }
}

#[test]
fn a_way_out_goes_to_the_nearest_side_and_to_none_between_two() {
    let was = frame(0.0, (false, false));
    let out = |way: Option<(f64, f64)>, word: Option<&str>, degrees: f64| {
        let given = Said { way: word.map(str::to_owned), ..said("1cm", "1cm", None) };
        way_out(&GluePoint { x: 0.5, y: 0.5, way }, Some(&given), &Frames { now: &frame(degrees, (false, false)), was: Some(&was) })
    };
    let right = Some((1.0, 0.0));
    let turned = [0.0, 44.0, 45.0, 46.0, 170.0, 226.0].map(|degrees| out(right, None, degrees));
    assert_eq!(turned, ["right", "right", "auto", "up", "left", "down"]);
    assert_eq!([0.0, 44.0, 45.0, 90.0].map(|degrees| out(None, Some("vertical"), degrees)), ["vertical", "vertical", "auto", "horizontal"]);
    assert_eq!(out(None, Some("auto"), 90.0), "auto");
    assert_eq!(out(None, None, 90.0), "auto");
    assert_eq!(nearest((f64::NAN, 1.0)), None);
}

/// A word of the file that goes through the shape stands, turned with it, though the place of the point and its cells read as the other way along the line.
#[test]
fn a_word_of_the_file_that_goes_through_the_shape_is_turned_as_it_is() {
    let was = frame(0.0, (false, false));
    let out = |word: &str, degrees: f64| {
        let given = Said { way: Some(word.to_owned()), ..said("-3cm", "2cm", None) };
        let by_cells = GluePoint { x: 0.2, y: 0.3, way: Some((-1.0, 0.0)) };
        way_out(&by_cells, Some(&given), &Frames { now: &frame(degrees, (false, false)), was: Some(&was) })
    };
    assert_eq!([0.0, 30.0, 45.0, 60.0, 90.0, 180.0].map(|degrees| out("right", degrees)), ["right", "right", "auto", "up", "up", "left"]);
    assert_eq!([0.0, 30.0, 45.0, 60.0, 90.0, 180.0].map(|degrees| out("left", degrees)), ["left", "left", "auto", "down", "down", "right"]);
    let own = |boxed: Boxed| GlueFrame { place: Place { boxed, ..frame(90.0, (false, false)).place }, ..frame(90.0, (false, false)) };
    let given = Said { way: Some("right".to_owned()), ..said("-3cm", "2cm", None) };
    let by_cells = GluePoint { x: 0.2, y: 0.3, way: Some((-1.0, 0.0)) };
    assert_eq!(way_out(&by_cells, Some(&given), &Frames { now: &own(Boxed::Own), was: Some(&was) }), "right", "in the shape's own frame");
    assert_eq!(way_out(&by_cells, None, &Frames { now: &own(Boxed::Own), was: None }), "left", "a point no element said");
}
