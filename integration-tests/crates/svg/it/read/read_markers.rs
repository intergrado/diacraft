//! What the reader makes of `marker` (SVG 2, 13.7): the arrowheads and other marks of lines become shapes grouped with their line.
//! `markers/markers.svg` holds thirty elements of every kind, `markers-expanded.svg` the same drawing with each mark written out,
//! and `markers.tsv` where each mark stands, how far it is turned and by what it is scaled.

use diacraft_doc::{Owner, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_svg::read::{Limits, NoteKind, ReadError, Selection, read};
use kurbo::{Affine, Point};

use crate::read_support::*;

const MARKERS: &str = include_str!("markers/markers.svg");
const EXPANDED: &str = include_str!("markers/markers-expanded.svg");
const TABLE: &str = include_str!("markers/markers.tsv");
const EXPORTED_FORM: &str = include_str!("markers/marker-use.svg");
/// A line whose end asks for a marker that holds nothing.
const EMPTY_MARKER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="90"><marker id="hollow"/><path d="M12 40H130" stroke="#111" marker-end="url(#hollow)"/></svg>"##;
/// A line whose end asks for a marker that the file does not hold.
const MISSING_MARKER: &str =
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="90"><path d="M12 55H130" stroke="#111" marker-end="url(#not-here)"/></svg>"##;

/// A tenth of a pixel, in pixels: how near two drawings have to be.
const NEAR: f64 = 0.1;

const HEAD: &str = "<marker id=\"m\" markerWidth=\"6\" markerHeight=\"6\" refX=\"3\" refY=\"3\"><rect width=\"6\" height=\"6\"/></marker>";

/// How a shape looks: each cell that says so, with the number or the words it holds.
type Look = Vec<(&'static str, Option<String>, Option<f64>)>;

/// Every shape that is no group, with the groups it is in before it, in the order they paint.
fn leaves(s: &Selection) -> Vec<Vec<&Shape>> {
    fn walk<'s>(above: &[&'s Shape], shape: &'s Shape, out: &mut Vec<Vec<&'s Shape>>) {
        let mut path = above.to_vec();
        path.push(shape);
        if shape.kind == ShapeType::Group {
            for child in shape.children.iter() {
                walk(&path, child, out);
            }
        } else {
            out.push(path);
        }
    }
    let mut out = Vec::new();
    for shape in top(s) {
        walk(&[], shape, &mut out);
    }
    out
}

/// The points a shape's rows name, in the pixels of the viewport.
fn pixels(s: &Selection, path: &[&Shape]) -> Vec<(f64, f64)> {
    page_ends(path).into_iter().map(|(x, y)| (x * 96.0, (s.size.1 - y) * 96.0)).collect()
}

fn close_points(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= NEAR && (a.1 - b.1).abs() <= NEAR
}

/// Whether the two sets of points are the same to a tenth of a pixel, whatever their order and however often each is named.
fn same_points(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.iter().all(|p| b.iter().any(|q| close_points(*p, *q))) && b.iter().all(|q| a.iter().any(|p| close_points(*p, *q)))
}

/// The corners (or the centre) of a mark's drawing and its reference point, in the marker's own units.
fn drawing_of(marker: &str) -> (Vec<(f64, f64)>, (f64, f64)) {
    let arrow = |w: f64, h: f64| vec![(0.0, 0.0), (w, h / 2.0), (0.0, h)];
    match marker {
        "tri" => (arrow(10.0, 8.0), (9.0, 4.0)),
        "user" => (arrow(20.0, 16.0), (20.0, 8.0)),
        "vb" | "rev" => (arrow(10.0, 10.0), (10.0, 5.0)),
        "zero" => (arrow(10.0, 10.0), (5.0, 5.0)),
        "ang" => (vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)], (5.0, 5.0)),
        "dot" => (vec![(5.0, 5.0)], (5.0, 5.0)),
        "vis" => (vec![(0.0, 0.0), (-6.0, -3.0), (-6.0, 3.0)], (0.0, 0.0)),
        "open" => (vec![(1.0, 1.0), (11.0, 6.0), (1.0, 11.0)], (11.0, 6.0)),
        other => panic!("no drawing for the marker {other}"),
    }
}

#[test]
fn every_marker_of_the_thirty_elements_stands_where_the_table_says() {
    let s = ok(MARKERS);
    let mut left: Vec<Vec<(f64, f64)>> = leaves(&s).iter().map(|path| pixels(&s, path)).collect();
    let rows = diacraft_testkit_base::tsv::rows(TABLE);
    assert_eq!(rows.len(), 36, "the table");
    for row in &rows {
        let (name, at) = (row.get("marker"), row.get("at"));
        let (x, y) = at.split_once(',').expect("a point");
        let (x, y): (f64, f64) = (x.parse().expect("x"), y.parse().expect("y"));
        // Two elements of the drawing stand in a group of their own transform.
        let around = match at {
            "60,0" => Affine::translate((360.0, 220.0)) * Affine::scale(2.0),
            "120,0" => Affine::translate((360.0, 260.0)) * Affine::rotate(20f64.to_radians()),
            _ => Affine::IDENTITY,
        };
        let (points, (rx, ry)) = drawing_of(name);
        let placed = around
            * Affine::translate((x, y))
            * Affine::rotate(row.f64("turned").to_radians())
            * Affine::scale(row.f64("scale"))
            * Affine::translate((-rx, -ry));
        let want: Vec<(f64, f64)> = points
            .iter()
            .map(|&(px, py)| {
                let p = placed * Point::new(px, py);
                (p.x, p.y)
            })
            .collect();
        let found = left.iter().position(|have| same_points(have, &want));
        let found = found.unwrap_or_else(|| panic!("no shape for {name} at {at}: {want:?}"));
        left.swap_remove(found);
    }
    // What is left are the lines: the same drawing with no mark at all has that many shapes.
    let bare = ok(&MARKERS.replace("url(#", "url(#gone-"));
    assert_eq!(left.len(), leaves(&bare).len(), "one shape a mark and one a line, and no more");
}

/// The cells that say how a shape looks.
fn look(shape: &Shape) -> Look {
    ["FillPattern", "FillForegnd", "FillForegndTrans", "LinePattern", "LineColor", "LineColorTrans", "LineWeight", "LineCap"]
        .into_iter()
        .map(|name| {
            let value = shape.sheet.cells.get(name).and_then(|c| c.value.as_ref());
            let number = value.and_then(diacraft_doc::Value::number);
            (name, number.is_none().then(|| value.map(|v| v.text().to_owned())).flatten(), number)
        })
        .collect()
}

#[test]
fn a_drawing_with_markers_looks_like_the_same_drawing_with_each_mark_written_out() {
    let (with, written) = (ok(MARKERS), ok(EXPANDED));
    assert_eq!(with.size, written.size);
    let (a, b) = (leaves(&with), leaves(&written));
    assert_eq!(a.len(), b.len(), "the number of shapes");
    for (i, (one, two)) in a.iter().zip(&b).enumerate() {
        let (shape, expected) = (one.last().expect("a leaf"), two.last().expect("a leaf"));
        let kinds = |s: &Shape| rows(&s.sheet).into_iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(kinds(shape), kinds(expected), "shape {i}: the rows");
        let (got, want) = (pixels(&with, one), pixels(&written, two));
        assert!(got.iter().zip(&want).all(|(p, q)| close_points(*p, *q)), "shape {i}: {got:?}, wanted {want:?}");
        for dimension in ["Width", "Height"] {
            let (got, want) = (num(&shape.sheet, dimension), num(&expected.sheet, dimension));
            assert!((got - want).abs() * 96.0 <= NEAR, "shape {i}: {dimension} {got}, wanted {want}");
        }
        for ((name, words, number), (_, expected_words, expected_number)) in look(shape).into_iter().zip(look(expected)) {
            assert_eq!(words, expected_words, "shape {i}: {name}");
            match (number, expected_number) {
                (Some(n), Some(e)) => assert!((n - e).abs() < 1e-3, "shape {i}: {name} {n}, wanted {e}"),
                (n, e) => assert_eq!(n, e, "shape {i}: {name}"),
            }
        }
    }
}

/// The box of a shape's points in the pixels of the viewport: left, top, right and bottom.
fn pixel_box(s: &Selection, path: &[&Shape]) -> [f64; 4] {
    pixels(s, path).into_iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[l, t, r, b], (x, y)| [l.min(x), t.min(y), r.max(x), b.max(y)])
}

#[track_caller]
fn boxed(got: [f64; 4], want: [f64; 4]) {
    assert!(got.iter().zip(&want).all(|(g, w)| (g - w).abs() <= NEAR), "{got:?}, wanted {want:?}");
}

#[test]
fn the_heads_of_a_drawing_in_the_form_of_an_exported_svg_stand_where_a_browser_has_them() {
    let s = ok(EXPORTED_FORM);
    let found = leaves(&s);
    // The line, its start head and end head; the second line and its head; the dashed line and its head.
    assert_eq!(found.len(), 7);
    boxed(pixel_box(&s, &found[1]), [20.0, 22.5, 35.0, 37.5]);
    boxed(pixel_box(&s, &found[2]), [250.0, 22.5, 265.0, 37.5]);
    boxed(pixel_box(&s, &found[4]), [192.5, 130.0, 207.5, 145.0]);
    let along = kurbo::Vec2::new(115.0, 40.0).normalize();
    let tip = Point::new(150.0, 140.0) + along * 15.0;
    assert!(pixels(&s, &found[6]).iter().any(|p| close_points(*p, (tip.x, tip.y))), "the head of the slanted line ends at {tip:?}");
    for head in [&found[1], &found[2], &found[4], &found[6]] {
        let sheet = &head.last().expect("a leaf").sheet;
        assert_eq!(txt(sheet, "FillForegnd"), "#336699");
        close(num(sheet, "LinePattern"), 0.0, "the head's path says it has no line");
    }
}

/// The shapes of a drawing as they are, for two that must be the same.
fn whole(s: &Selection) -> Vec<(Vec<(f64, f64)>, Look)> {
    leaves(s).iter().map(|path| (pixels(s, path), look(path.last().expect("a leaf")))).collect()
}

#[test]
fn a_marker_that_is_missing_empty_or_none_is_as_no_marker() {
    let line = "<line x2=\"50\" stroke=\"black\"";
    let plain = ok(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\">{line}/></svg>"));
    for drawing in [EMPTY_MARKER, MISSING_MARKER] {
        let s = ok(drawing);
        assert_eq!((s.ids.len(), top(&s)[0].kind == ShapeType::Group), (1, false), "one line and no group");
    }
    for marked in [
        format!("<marker id=\"m\"/>{line} marker-end=\"url(#m)\"/>"),
        format!("<marker id=\"m\"><title>nothing</title></marker>{line} marker-end=\"url(#m)\"/>"),
        format!("{line} marker-end=\"url(#gone)\"/>"),
        format!("{line} marker-end=\"none\"/>"),
        format!("<g id=\"m\"><rect width=\"9\" height=\"9\" fill=\"none\"/></g>{line} marker-end=\"url(#m)\"/>"),
    ] {
        let s = ok(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\">{marked}</svg>"));
        assert_eq!(whole(&s), whole(&plain), "{marked}");
    }
}

/// A drawing of 200 by 100 pixels.
fn drawn(body: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"200\" height=\"100\">{body}</svg>")
}

#[test]
fn a_line_and_its_marks_are_one_group_that_has_the_lines_alt_text() {
    let s = ok(&drawn(&format!(
        "{HEAD}<path d=\"M10 10H100\" stroke=\"black\" marker-start=\"url(#m)\" marker-end=\"url(#m)\"><title>road</title></path>"
    )));
    let shapes = top(&s);
    assert_eq!(shapes.len(), 1);
    assert_eq!((shapes[0].kind.clone(), shapes[0].children.len()), (ShapeType::Group, 3));
    let alt = diacraft_doc::alt_text::read_in(&s.document, &SheetRef::Shape(ShapeRef::top(Owner::Page(s.page), 0)));
    assert_eq!(alt.title.text, "road", "the group has the line's title");
}

#[test]
fn a_mark_shows_without_a_line_and_takes_the_lines_paint_only_where_it_asks_for_it() {
    let bare = ok(&drawn(&format!("{HEAD}<path d=\"M10 10H100\" fill=\"none\" marker-end=\"url(#m)\"/>")));
    assert_eq!(leaves(&bare).len(), 1, "no stroke and no fill, and the mark stands");
    let s = ok(&drawn(
        "<marker id=\"m\" refX=\"2\" refY=\"2\"><rect width=\"4\" height=\"4\" fill=\"context-stroke\" stroke=\"context-fill\"/></marker>\
         <path d=\"M10 10H100\" fill=\"#00ff00\" stroke=\"#ff0000\" marker-end=\"url(#m)\"/>",
    ));
    let found = leaves(&s);
    let mark = &found[1].last().expect("a leaf").sheet;
    assert_eq!((txt(mark, "FillForegnd"), txt(mark, "LineColor")), ("#FF0000".to_owned(), "#00FF00".to_owned()));
}

#[test]
fn a_marker_cut_to_its_tile_is_left_out_when_nothing_of_it_is_inside_and_said_when_much_of_it_is_past() {
    let line = "<path d=\"M10 50H100\" stroke=\"black\" marker-end=\"url(#m)\"/>";
    let outside = format!("<marker id=\"m\"><rect x=\"-9\" y=\"-9\" width=\"9\" height=\"9\"/></marker>{line}");
    assert_eq!(leaves(&ok(&drawn(&outside))).len(), 1, "the line alone");
    let far = format!("<marker id=\"m\"><rect width=\"30\" height=\"30\"/></marker>{line}");
    let s = ok(&drawn(&far));
    assert_eq!(leaves(&s).len(), 2);
    assert!(s.notes.iter().any(|n| n.kind == NoteKind::ViewportClip), "{:?}", s.notes);
    let shown = format!("<marker id=\"m\" overflow=\"visible\"><rect x=\"-9\" y=\"-9\" width=\"9\" height=\"9\"/></marker>{line}");
    let s = ok(&drawn(&shown));
    assert_eq!(leaves(&s).len(), 2, "nothing is cut");
    assert!(!s.notes.iter().any(|n| n.kind == NoteKind::ViewportClip));
}

fn refusal(body: &str) -> ReadError {
    refused(&drawn(body))
}

#[test]
fn a_marker_that_leads_to_itself_ends_and_a_use_that_points_back_is_refused() {
    let itself = "<marker id=\"m\"><path d=\"M0 0H3\" stroke=\"black\" marker-end=\"url(#m)\"/></marker>\
                  <line x2=\"50\" stroke=\"black\" marker-end=\"url(#m)\"/>";
    assert_eq!(leaves(&ok(&drawn(itself))).len(), 2, "the line and the line in the mark, with no mark of its own");
    let inherited = "<g marker-end=\"url(#m)\"><marker id=\"m\"><path d=\"M0 0H3\" stroke=\"black\"/></marker><line x2=\"50\" stroke=\"black\"/></g>";
    assert_eq!(leaves(&ok(&drawn(inherited))).len(), 2, "a marker that inherits itself is not drawn inside itself");
    let back = "<marker id=\"m\"><use href=\"#m\"/></marker><line x2=\"50\" stroke=\"black\" marker-end=\"url(#m)\"/>";
    assert!(matches!(refusal(back), ReadError::Unsupported { .. }));
}

#[test]
fn markers_inside_one_another_are_drawn_and_end() {
    let chain = |n: usize| {
        let mut body = String::new();
        for i in 0..n {
            body.push_str(&format!("<marker id=\"m{i}\"><path d=\"M0 0H3\" stroke=\"black\" marker-end=\"url(#m{})\"/></marker>", i + 1));
        }
        body.push_str("<line x2=\"50\" stroke=\"black\" marker-end=\"url(#m0)\"/>");
        body
    };
    assert_eq!(leaves(&ok(&drawn(&chain(3)))).len(), 4);
    assert!(matches!(refusal(&chain(40)), ReadError::TooLarge { .. }), "a chain too long is refused in words");
}

#[test]
fn ten_thousand_marks_pass_the_budget_of_shapes_and_say_so() {
    let points: String = (0..10_500).map(|i| format!(" {i} 1")).collect();
    let body = format!("{HEAD}<polyline points=\"0 0{points}\" fill=\"none\" stroke=\"black\" marker-mid=\"url(#m)\"/>");
    let big = refusal(&body);
    assert!(matches!(big, ReadError::TooLarge { what: "shapes" | "elements to draw", .. }), "{big}");
}

#[test]
fn a_marker_of_no_size_draws_nothing_and_one_of_a_size_past_use_is_refused() {
    let line = "<line x2=\"50\" stroke=\"black\" marker-end=\"url(#m)\"/>";
    let marker = |attributes: &str| format!("<marker id=\"m\" {attributes}><rect width=\"3\" height=\"3\"/></marker>{line}");
    for nothing in ["markerWidth=\"0\"", "markerHeight=\"0\"", "viewBox=\"0 0 0 0\"", "viewBox=\"0 0 5 0\""] {
        assert_eq!(leaves(&ok(&drawn(&marker(nothing)))).len(), 1, "{nothing}");
    }
    for past in [
        "markerWidth=\"1e300\"",
        "markerWidth=\"-1\"",
        "viewBox=\"0 0 1e-300 1e-300\"",
        "refX=\"nine\"",
        "orient=\"north\"",
        "markerUnits=\"inches\"",
    ] {
        assert!(matches!(refusal(&marker(past)), ReadError::Malformed { .. }), "{past}: {}", refusal(&marker(past)));
    }
    assert!(matches!(refusal("<line x2=\"NaN\" stroke=\"black\"/>"), ReadError::Malformed { .. }), "a vertex that is no number");
    let wide =
        "<marker id=\"m\"><rect width=\"3\" height=\"3\"/></marker><line x2=\"50\" stroke=\"black\" stroke-width=\"1e300\" marker-end=\"url(#m)\"/>";
    assert!(matches!(refusal(wide), ReadError::Malformed { .. }), "a line width past use");
}

#[test]
fn a_marker_outside_the_drawing_is_an_outside_reference() {
    let body = "<line x2=\"50\" stroke=\"black\" marker-end=\"url(arrows.svg#m)\"/>";
    assert!(matches!(refusal(body), ReadError::Unsupported { .. }));
}

#[test]
fn a_drawing_with_markers_keeps_within_its_budgets_when_the_caller_lowers_them() {
    let body = drawn(&format!("{HEAD}<path d=\"M0 0H20H40H60\" stroke=\"black\" marker-mid=\"url(#m)\"/>"));
    let limits = Limits { max_shapes: 2, ..Limits::default() };
    assert!(matches!(read(body.as_bytes(), &limits), Err(ReadError::TooLarge { what: "shapes", limit: 2 })));
}

/// A line that names the marker `id` at its end.
fn naming(id: &str) -> String {
    format!("<line x2=\"5\" stroke=\"black\" marker-end=\"url(#{id})\"/>")
}

#[test]
fn what_it_takes_to_find_a_marker_is_counted_and_refused_past_the_budget() {
    // A marker with much in it and nothing drawn, which many lines name.
    let empty = format!("<marker id=\"m\">{}</marker>{}", "<!---->".repeat(100_000), naming("m").repeat(1_000));
    assert!(matches!(refusal(&empty), ReadError::TooLarge { .. }), "an empty marker read again and again");
    // A long name that many lines inherit and each looks up.
    let long = "a".repeat(1_000_000);
    let inherited = format!("<g marker-end=\"url(#{long})\">{}</g>", "<line x2=\"5\" stroke=\"black\"/>".repeat(100));
    assert!(matches!(refusal(&inherited), ReadError::TooLarge { .. }), "a long reference looked up again and again");
}

#[test]
fn the_styles_of_the_elements_around_markers_are_counted_and_refused_past_the_budget() {
    let mut body = format!("<g style=\"x-pad: {}\">", "a".repeat(300_000));
    for i in 0..300 {
        body.push_str(&format!("<marker id=\"m{i}\"><rect width=\"2\" height=\"2\"/></marker>"));
    }
    body.push_str("</g>");
    for i in 0..300 {
        body.push_str(&naming(&format!("m{i}")));
    }
    assert!(matches!(refusal(&body), ReadError::TooLarge { .. }));
}

#[test]
fn a_mark_with_context_stroke_takes_its_lines_gradient_colour_at_its_vertex() {
    let stops = r##"<stop offset="0" stop-color="#ff0000"/><stop offset="1" stop-color="#0000ff"/>"##;
    for units in ["userSpaceOnUse", "objectBoundingBox"] {
        let gradient = if units == "userSpaceOnUse" {
            format!(r##"<linearGradient id="g" gradientUnits="{units}" x1="20" y1="0" x2="180" y2="0">{stops}</linearGradient>"##)
        } else {
            format!(r##"<linearGradient id="g" x1="0%" y1="0%" x2="100%" y2="0%">{stops}</linearGradient>"##)
        };
        let body = format!(
            r##"<defs>{gradient}</defs>
            <marker id="m" markerWidth="6" markerHeight="6" refX="0" refY="0"><rect width="6" height="6" fill="context-stroke"/></marker>
            <path d="M20 80 L100 40 L180 80" fill="none" stroke="url(#g)" stroke-width="4" marker-start="url(#m)" marker-mid="url(#m)" marker-end="url(#m)"/>"##
        );
        let s = ok(&drawn(&body));
        let found = leaves(&s);
        assert_eq!(found.len(), 4, "{units}: the line and its three marks");
        let colours: Vec<String> = found[1..].iter().map(|path| txt(&path.last().expect("a leaf").sheet, "FillForegnd")).collect();
        assert_eq!(colours, ["#FF0000", "#800080", "#0000FF"], "{units}");
        for path in &found[1..] {
            let sheet = &path.last().expect("a leaf").sheet;
            assert_eq!(num(sheet, "FillGradientEnabled"), 0.0, "{units}: one colour in each mark");
        }
    }
}

#[test]
fn each_line_has_its_own_paint_in_the_marker_it_shares() {
    let body = "<marker id=\"m\" refX=\"2\" refY=\"2\"><rect width=\"4\" height=\"4\" fill=\"context-stroke\"/></marker>\
                <path d=\"M10 10H50\" stroke=\"#ff0000\" marker-end=\"url(#m)\"/><path d=\"M10 40H50\" stroke=\"#0000ff\" marker-end=\"url(#m)\"/>";
    let s = ok(&drawn(body));
    let fills: Vec<String> = leaves(&s).iter().skip(1).step_by(2).map(|path| txt(&path.last().expect("a leaf").sheet, "FillForegnd")).collect();
    assert_eq!(fills, ["#FF0000", "#0000FF"]);
}
