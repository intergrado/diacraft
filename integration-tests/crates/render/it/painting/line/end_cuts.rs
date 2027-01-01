//! A line stops at the back edge of the box of the end it wears, wherever the figure reaches and wherever the pin stands in the box. The page stands
//! for the box of a master of several loose shapes, an upright end cuts nothing, and an older end of DiaCraft's own, whose box is square, is cut at its figure.

use diacraft_doc::{Document, LineMeasure, RowKey};
use diacraft_render::{END_ROW, SkipKind, View};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use crate::painting::fill::custom_patterns::with_masters;
use crate::support::*;

const PPI_FINE: f64 = 400.0;
/// 2.25 pt and 6 pt in inches.
const NARROW: f64 = 2.25 / 72.0;
const WIDE: f64 = 6.0 / 72.0;
/// The height of every master's box, in inches of the master: at the medium size it is as high as the line is thick.
const H: f64 = 0.1;

/// Where the pin stands along the box.
#[derive(Clone, Copy)]
enum Pin {
    Front,
    Middle,
    Back,
}

/// A hollow square 8 heights long that ends at the front edge of a box `long` heights long, as the only shape of a master.
fn square_end(long: f64, pin: Pin) -> MasterBuilder {
    let (w, side) = (long * H, 8.0 * H);
    let pin_x = match pin {
        Pin::Front => w,
        Pin::Middle => w / 2.0,
        Pin::Back => 0.0,
    };
    let (low, high) = (H / 2.0 - side / 2.0, H / 2.0 + side / 2.0);
    let rows: [(&str, &[(&str, f64)]); 5] = [
        ("MoveTo", &[("X", w - side), ("Y", low)]),
        ("LineTo", &[("X", w), ("Y", low)]),
        ("LineTo", &[("X", w), ("Y", high)]),
        ("LineTo", &[("X", w - side), ("Y", high)]),
        ("LineTo", &[("X", w - side), ("Y", low)]),
    ];
    let shape = with_geometry(shape_at(5, 0.0, 0.0, w, H), &rows)
        .cell("LocPinX", &pin_x.to_string())
        .cell("LocPinY", &(H / 2.0).to_string())
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineWeight", "0.001");
    MasterBuilder::new().name("End").shape(shape)
}

/// A black line through `points` (paper inches) with flat ends, `weight` thick, that ends in `End`.
fn line_through(points: &[(f64, f64)], weight: f64) -> ShapeBuilder {
    let rows: Vec<(&str, Vec<(&str, f64)>)> =
        points.iter().enumerate().map(|(i, (x, y))| (if i == 0 { "MoveTo" } else { "LineTo" }, vec![("X", *x), ("Y", *y)])).collect();
    geometry_of(shape_at(1, 0.0, 0.0, 4.0, 3.0), rows)
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineWeight", &weight.to_string())
        .cell("LineColor", "#000000")
        .cell("LineCap", "1")
        .formula("EndArrow", "USE(\"End\")", "254")
        .cell("EndArrowSize", "2")
}

fn drawn(line: ShapeBuilder, master: MasterBuilder, flags: u32) -> Pic {
    let doc: Document = with_masters(page(5.0, 3.0).shape(line), vec![(master, flags)]);
    let mut renderer = untimed();
    let view = View::fit_page(&doc, 1, PPI_FINE).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    assert_eq!(r.count(SkipKind::CustomLineEnd), 0, "drawn as its master: {:?}", r.skipped);
    Pic { r, ppi: PPI_FINE, page_h: f64::from(view.height) / PPI_FINE }
}

/// A level line from (0.5, 1.5) to (3.5, 1.5) that ends in `master`.
fn level(weight: f64, master: MasterBuilder, flags: u32) -> Pic {
    drawn(line_through(&[(0.5, 1.5), (3.5, 1.5)], weight), master, flags)
}

/// The line stops `cut` inches before (3.5, 1.5): ink half a width before that place, and none half a width past it.
#[track_caller]
fn stops_at(pic: &Pic, weight: f64, cut: f64, what: &str) {
    let (before, past) = (3.5 - cut - weight / 2.0, 3.5 - cut + weight / 2.0);
    assert!(pic.is_dark(before, 1.5), "{what}: the line reaches {before}: {:?}", pic.at(before, 1.5));
    assert!(pic.is_white(past, 1.5), "{what}: and not {past}: {:?}", pic.at(past, 1.5));
}

#[test]
fn a_line_stops_at_the_back_edge_of_the_ends_box_wherever_the_figure_and_the_pin_are() {
    for weight in [NARROW, WIDE] {
        for (long, pin, widths) in [
            (1.0, Pin::Front, 1.0),
            (4.0, Pin::Front, 4.0),
            (8.0, Pin::Front, 8.0),
            (16.0, Pin::Front, 16.0),
            (8.0, Pin::Middle, 4.0),
            (8.0, Pin::Back, 0.0),
        ] {
            let pic = level(weight, square_end(long, pin), 2);
            stops_at(&pic, weight, widths * weight, &format!("a box {long} long, a line of {weight}, {widths} widths"));
        }
    }
}

/// The end of a bent line: the last piece goes up, and the cut runs down it when the piece is longer than the box.
#[test]
fn an_end_of_a_bent_line_cuts_its_last_piece_alone_and_nothing_off_a_shorter_one() {
    let bent = |top: f64, long: f64| drawn(line_through(&[(0.5, 0.5), (3.0, 0.5), (3.0, top)], WIDE), square_end(long, Pin::Front), 2);
    let pic = bent(2.5, 16.0);
    assert!(pic.is_dark(3.0, 1.1) && pic.is_white(3.0, 1.25), "16 widths before 2.5: {:?} {:?}", pic.at(3.0, 1.1), pic.at(3.0, 1.25));
    let short_box = bent(1.0, 1.0);
    assert!(short_box.is_dark(3.0, 0.85) && short_box.is_white(3.0, 0.96), "one width before 1.0: {:?}", short_box.at(3.0, 0.96));
    // A box longer than the last piece cuts nothing: the piece is drawn whole, to its tip.
    let long_box = bent(1.0, 16.0);
    assert!(long_box.is_dark(3.0, 0.96) && long_box.is_dark(3.0, 0.62) && long_box.is_dark(2.9, 0.5), "{:?}", long_box.at(3.0, 0.96));
}

/// The line through `points` with `End` at its begin too.
fn both_ends(points: &[(f64, f64)]) -> Pic {
    let line = line_through(points, WIDE).formula("BeginArrow", "USE(\"End\")", "254").cell("BeginArrowSize", "2");
    drawn(line, square_end(8.0, Pin::Front), 2)
}

/// Each end cuts the length of its box from a part of the line that is longer, and nothing from a shorter one. What lies from one stop to the other is drawn, also when the stops have passed each
/// other.
#[test]
fn two_ends_of_masters_leave_the_piece_between_their_stops_also_when_the_stops_have_passed() {
    let at = |widths: f64| 1.0 + widths * WIDE;
    // A line of 14.4 widths and boxes of 8: the stops are 8 and 6.4 widths from the begin.
    let middle = both_ends(&[(at(0.0), 1.5), (at(14.4), 1.5)]);
    assert!(middle.is_dark(at(7.2), 1.5), "the piece between the stops: {:?}", middle.at(at(7.2), 1.5));
    assert!(
        middle.is_white(at(5.5), 1.5) && middle.is_white(at(9.0), 1.5),
        "and no more: {:?} {:?}",
        middle.at(at(5.5), 1.5),
        middle.at(at(9.0), 1.5)
    );
    // A line of 6 widths is shorter than either box: nothing is cut, and the line is seen whole.
    let whole = both_ends(&[(at(0.0), 1.5), (at(6.0), 1.5)]);
    for widths in [0.5, 3.0, 5.5] {
        assert!(whole.is_dark(at(widths), 1.5), "{widths} widths along: {:?}", whole.at(at(widths), 1.5));
    }
    assert!(whole.is_white(at(6.5), 1.5), "{:?}", whole.at(at(6.5), 1.5));
    // On a bent line each end looks at its own piece alone: two of 7.2 widths, the second going up, both shorter than the boxes, so all is drawn.
    let bent = both_ends(&[(at(0.0), 1.0), (at(7.2), 1.0), (at(7.2), 1.0 + 7.2 * WIDE)]);
    for (x, y) in [(at(0.5), 1.0), (at(5.5), 1.0), (at(7.2), 1.0 + 1.8 * WIDE), (at(7.2), 1.0 + 6.5 * WIDE)] {
        assert!(bent.is_dark(x, y), "({x}, {y}): {:?}", bent.at(x, y));
    }
}

#[test]
fn the_page_stands_for_the_box_of_several_loose_shapes() {
    // Two squares ahead of the middle of a page of 0.5 by 0.25 inch, which stands at the end of the line: the page is as high as the line is thick, and its back edge is
    // a width before the end.
    let square = |id: u32, x: f64| {
        let shape = shape_at(id, x, 0.1, 0.05, 0.05);
        geometry_of(shape, rect_rows(0.05, 0.05)).cell("FillPattern", "1").cell("FillForegnd", "#000000").cell("LinePattern", "0")
    };
    let master = MasterBuilder::new().name("End").cell("PageWidth", "0.5").cell("PageHeight", "0.25").shape(square(5, 0.35)).shape(square(6, 0.42));
    stops_at(&level(WIDE, master, 2), WIDE, WIDE, "a page of two widths");
}

#[test]
fn an_upright_end_cuts_nothing() {
    let pic = level(WIDE, square_end(16.0, Pin::Front), 258);
    assert!(pic.is_dark(3.5 - WIDE / 2.0, 1.5), "the line runs to its end: {:?}", pic.at(3.45, 1.5));
}

#[test]
fn an_end_longer_than_its_line_cuts_nothing() {
    let pic = drawn(line_through(&[(3.3, 1.5), (3.5, 1.5)], WIDE), square_end(16.0, Pin::Front), 2);
    assert!(pic.is_dark(3.4, 1.5), "{:?}", pic.at(3.4, 1.5));
}

/// A filled triangle whose tip is on the pin and whose back is 4 heights behind it, in a box `long` heights long with its pin at its front, under the row of DiaCraft's
/// own ends.
fn own_end(long: f64) -> MasterBuilder {
    let (w, back) = (long * H, 4.0 * H);
    let rows: [(&str, &[(&str, f64)]); 4] = [
        ("MoveTo", &[("X", w), ("Y", H / 2.0)]),
        ("LineTo", &[("X", w - back), ("Y", H / 2.0 + 2.0 * H)]),
        ("LineTo", &[("X", w - back), ("Y", H / 2.0 - 2.0 * H)]),
        ("LineTo", &[("X", w), ("Y", H / 2.0)]),
    ];
    let shape = with_geometry(shape_at(5, 0.0, 0.0, w, H), &rows)
        .cell("LocPinX", &w.to_string())
        .cell("LocPinY", &(H / 2.0).to_string())
        .cell("FillPattern", "1")
        .cell("LinePattern", "0")
        .row_cell("User", None, RowKey::name(END_ROW), "Value", "own");
    MasterBuilder::new().name("End").shape(shape)
}

/// The older form, whose box is square, and the newer one, whose box reaches back to where the line stops, draw the same.
#[test]
fn an_older_end_of_diacrafts_own_is_cut_at_its_figure_as_the_newer_form_is_at_its_box() {
    let see_through = |master: MasterBuilder| drawn(line_through(&[(0.5, 1.5), (3.5, 1.5)], WIDE).cell("LineColorTrans", "0.5"), master, 2);
    let (older, newer) = (see_through(own_end(1.0)), see_through(own_end(4.0)));
    assert!(older.r.rgba_premul == newer.r.rgba_premul, "the two forms draw the same");
    // Under the half clear triangle there is no shaft: one layer of black.
    let grey = older.at(3.5 - 0.1, 1.5)[0];
    assert!((110..=146).contains(&grey), "{grey}");
}

/// An OpenDocument drawing of another program cuts along the whole path under an end, a master's end at the back of its figure, as the program that wrote it does.
#[test]
fn in_a_drawing_measured_by_the_font_a_masters_end_cuts_along_the_path_at_the_back_of_its_figure() {
    let bent = |top: f64| {
        let line = line_through(&[(0.5, 0.5), (3.0, 0.5), (3.0, top)], WIDE);
        let mut doc: Document = with_masters(page(5.0, 3.0).shape(line), vec![(square_end(16.0, Pin::Front), 2)]);
        doc.line_measure = LineMeasure::Font;
        let mut renderer = untimed();
        let view = View::fit_page(&doc, 1, PPI_FINE).expect("the page has a size");
        let r = renderer.render(&doc, 1, &view);
        Pic { r, ppi: PPI_FINE, page_h: f64::from(view.height) / PPI_FINE }
    };
    // The figure is 8 widths long, 0.667 inch, in a box of 16: 0.5 inch of it on the last piece and 0.167 back from the corner, to x 2.833.
    let pic = bent(1.0);
    assert!(pic.is_dark(2.75, 0.5) && pic.is_white(2.9, 0.5), "{:?} {:?}", pic.at(2.75, 0.5), pic.at(2.9, 0.5));
}
