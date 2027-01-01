//! A lane saved as a `.drawio` file is draw.io's own `swimlane`, its title in its header (vectors

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{DrawioSave, text_block_place};
use diacraft_testkit::build::ShapeBuilder;
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, boxed, cell, flag, key_of, letter, lines, one_page, reopen, save, style_of};
use crate::run;
use crate::support::native_common::Dir;

const HEADER: &[(f64, f64)] = &[(0.0, 0.0), (0.3, 0.0), (0.3, 1.5), (0.0, 1.5), (0.0, 0.0)];
const WHOLE: &[(f64, f64)] = &[(0.0, 0.0), (4.0, 0.0), (4.0, 1.5), (0.0, 1.5), (0.0, 0.0)];
const DIVIDER: &[(f64, f64)] = &[(0.3, 0.0), (0.3, 1.5)];

/// A vertex `id` of `parent` with `style`, the label `value` and the box (`x`, `y`, `w`, `h`).
fn vertex(id: &str, parent: &str, value: &str, style: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// The draw.io file of one page holding `cells`.
fn file_of(cells: &str) -> String {
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    mxfile(&[page])
}

/// The drawing of a draw.io file of one page holding `cells`.
fn opened(cells: &str) -> Document {
    reopen(&file_of(cells))
}

/// The number of times the save counted `class`.
fn counted(saved: &DrawioSave, class: &str) -> u64 {
    saved.written.notes.iter().find(|note| note.class == class).map_or(0, |note| note.count)
}

/// Saves and opens `doc` three times over, handing each saved file and the drawing it opens as to `check`.
fn saved_three_times(mut doc: Document, mut check: impl FnMut(u32, &str, &DrawioSave, &Document)) {
    for round in 1..=3 {
        let (xml, saved) = save(&doc);
        doc = reopen(&xml);
        check(round, &xml, &saved, &doc);
    }
}

/// The id of the first shape of `doc`, and of the first member of it.
fn first_and_member(doc: &Document) -> (u32, Option<u32>) {
    let page = doc.first_foreground_page().expect("a page");
    let shape = page.shapes.iter().next().expect("a shape");
    (shape.id, shape.children.iter().next().map(|member| member.id))
}

fn number(doc: &Document, id: u32, name: &str) -> f64 {
    let page = doc.first_foreground_page().expect("a page").id;
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).expect("the shape"));
    let found = res.resolve(&sheet, &CellAddr::direct(name));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(f64::NAN)
}

/// The value of the key `key` of the cell of shape `id`.
fn key(xml: &str, id: u32, key: &str) -> Option<String> {
    key_of(xml, &format!("s{id}"), key)
}

fn style(xml: &str, id: u32) -> String {
    style_of(xml, &format!("s{id}"))
}

/// A shape `w` by 1.5 in filled #DAE8FC with a line and the text "Sales", and the sections `sections`, each a polyline with whether it is filled.
fn shape_of(w: f64, sections: &[(&[(f64, f64)], bool)]) -> ShapeBuilder {
    let shape = boxed(1, 4.0, 5.0, w, 1.5).cell("FillForegnd", "#DAE8FC").text("Sales");
    sections.iter().enumerate().fold(shape, |shape, (section, &(points, filled))| {
        let section = u32::try_from(section).expect("a few sections");
        let shape = lines(shape, section, points);
        if filled { shape } else { flag(shape, section, "NoFill") }
    })
}

/// The text block of V86: turned a quarter, `across` in from the left, as long as the box is high.
fn turned_heading(shape: ShapeBuilder, across: f64, angle: f64) -> ShapeBuilder {
    let block = [("TxtAngle", angle), ("TxtPinX", across), ("TxtPinY", 0.75), ("TxtWidth", 1.5), ("TxtHeight", 0.3)];
    block.into_iter().chain([("TxtLocPinX", 0.75), ("TxtLocPinY", 0.15)]).fold(shape, |shape, (name, value)| shape.cell(name, &value.to_string()))
}

/// The style of the only shape of the drawing of `shape`, saved, and the file and its notes.
fn saved_alone(shape: ShapeBuilder) -> (String, String, DrawioSave) {
    let (xml, saved) = save(&one_page(letter().shape(shape)));
    (style(&xml, 1), xml, saved)
}

/// A heading at the left with a header, the box and a divider is `swimlane;horizontal=0;`, and opens with its header at the left.
#[test]
fn a_heading_at_the_left_of_a_box_is_a_swimlane_with_its_title_in_the_header() {
    let sections: [(&[(f64, f64)], bool); 3] = [(HEADER, true), (WHOLE, false), (DIVIDER, false)];
    let (style, xml, saved) = saved_alone(turned_heading(shape_of(4.0, &sections), 0.15, FRAC_PI_2));
    assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "{style}");
    assert_eq!((key(&xml, 1, "fillColor").as_deref(), key(&xml, 1, "fontStyle").as_deref()), (Some("#DAE8FC"), Some("0")), "{style}");
    assert_eq!((key(&xml, 1, "swimlaneFillColor"), key(&xml, 1, "swimlaneLine"), key(&xml, 1, "labelPosition")), (None, None, None), "{style}");
    assert!(!style.contains("shape=stencil("), "{style}");
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);
    let back = reopen(&xml);
    let (id, _) = first_and_member(&back);
    assert!((number(&back, id, "TxtAngle") - FRAC_PI_2).abs() < 1e-9, "read from bottom to top");
    assert!((number(&back, id, "TxtPinX") - 0.15).abs() < 1e-3, "in the header at the left: {}", number(&back, id, "TxtPinX"));
}

/// A filled box with a divider and no header section fills the body too, and with no divider nothing inside has a line.
#[test]
fn a_filled_body_and_a_lane_with_no_inner_line_are_said() {
    let (style, xml, _) = saved_alone(turned_heading(shape_of(4.0, &[(WHOLE, true), (DIVIDER, false)]), 0.15, FRAC_PI_2));
    assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "{style}");
    assert_eq!(key(&xml, 1, "swimlaneFillColor").as_deref(), Some("#DAE8FC"), "{style}");
    assert_eq!(key(&xml, 1, "swimlaneLine"), None, "{style}");
    let (style, xml, _) = saved_alone(turned_heading(shape_of(4.0, &[(WHOLE, true)]), 0.15, FRAC_PI_2));
    assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "{style}");
    assert_eq!((key(&xml, 1, "swimlaneFillColor").as_deref(), key(&xml, 1, "swimlaneLine").as_deref()), (Some("#DAE8FC"), Some("0")), "{style}");
}

/// A heading at the right of a shape that is no group, and an outline with one section more, are no lane.
#[test]
fn a_heading_at_the_far_side_of_a_shape_and_an_outline_with_one_section_more_are_no_lane() {
    let right_header: &[(f64, f64)] = &[(3.7, 0.0), (4.0, 0.0), (4.0, 1.5), (3.7, 1.5), (3.7, 0.0)];
    let right_divider: &[(f64, f64)] = &[(3.7, 0.0), (3.7, 1.5)];
    let middle: &[(f64, f64)] = &[(0.0, 0.75), (4.0, 0.75)];
    let shapes = [
        turned_heading(shape_of(4.0, &[(right_header, true), (WHOLE, false), (right_divider, false)]), 3.85, -FRAC_PI_2),
        turned_heading(shape_of(4.0, &[(HEADER, true), (WHOLE, false), (DIVIDER, false), (middle, false)]), 0.15, FRAC_PI_2),
    ];
    for shape in shapes {
        let (style, _, saved) = saved_alone(shape);
        assert!(style.contains("shape=stencil("), "{style}");
        assert_eq!(counted(&saved, "drawio_write_text_moved"), 1, "{style}");
    }
}

/// A heading at the top over a line is a swimlane, and a box whose text stands there with no line stays a box with margins.
#[test]
fn a_heading_at_the_top_is_a_swimlane_only_with_a_line_under_it() {
    let top = |divider: bool| {
        let whole: &[(f64, f64)] = &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5), (0.0, 0.0)];
        let line: &[(f64, f64)] = &[(0.0, 1.24), (2.0, 1.24)];
        let mut sections: Vec<(&[(f64, f64)], bool)> = vec![(whole, true)];
        if divider {
            sections.push((line, false));
        }
        let block = [("TxtPinX", 1.0), ("TxtPinY", 1.37), ("TxtWidth", 2.0), ("TxtHeight", 0.26), ("TxtLocPinX", 1.0), ("TxtLocPinY", 0.13)];
        block.into_iter().fold(shape_of(2.0, &sections), |shape, (name, value)| shape.cell(name, &value.to_string()))
    };
    let (style, xml, saved) = saved_alone(top(true));
    assert!(style.starts_with("swimlane;startSize=26;"), "{style}");
    assert_eq!(key(&xml, 1, "horizontal"), None, "{style}");
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0);
    let (style, xml, _) = saved_alone(top(false));
    assert!(style.starts_with("rounded=0;"), "{style}");
    let below: f64 = key(&xml, 1, "spacingBottom").and_then(|v| v.parse().ok()).unwrap_or_default();
    assert!((124.0..136.0).contains(&below), "{style}");
}

/// A `swimlane` of a file, opened and saved with no edit three times, is one again, its child where it was.
#[test]
fn a_swimlane_of_a_file_is_a_swimlane_again_three_times_over() {
    let cells = [
        vertex("s", "1", "Lane", "swimlane;horizontal=0;startSize=30;html=1;whiteSpace=wrap;fillColor=#dae8fc;", (100.0, 100.0, 400.0, 150.0)),
        vertex("c", "s", "", "rounded=0;", (50.0, 20.0, 60.0, 30.0)),
    ]
    .concat();
    saved_three_times(opened(&cells), |round, xml, saved, back| {
        let (lane, member) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;horizontal=0;startSize=30;"), "round {round}: {style}");
        assert_eq!(attr(cell(xml, &format!("s{lane}")), "value").as_deref(), Some("Lane"), "round {round}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "round {round}");
        let held = cell(xml, &format!("s{}", member.expect("the child")));
        assert!(held.contains(r#"<mxGeometry x="50" y="20" width="60" height="30""#), "round {round}: {held}");
    });
}

/// A lane with a child and its heading at the bottom keeps `flipV` through three saves.
#[test]
fn a_lane_with_its_header_at_the_bottom_and_a_child_keeps_its_flip_three_times_over() {
    let cells = [
        vertex("s", "1", "Group lane", "swimlane;startSize=30;html=1;whiteSpace=wrap;flipV=1;", (100.0, 100.0, 300.0, 100.0)),
        vertex("c", "s", "", "rounded=0;", (120.0, 40.0, 60.0, 30.0)),
    ]
    .concat();
    saved_three_times(opened(&cells), |round, xml, saved, back| {
        let (lane, member) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;startSize=30;"), "round {round}: {style}");
        assert_eq!((key(xml, lane, "flipV").as_deref(), key(xml, lane, "horizontal")), (Some("1"), None), "round {round}: {style}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "round {round}");
        let held = cell(xml, &format!("s{}", member.expect("the child")));
        assert!(held.contains(r#"<mxGeometry x="120" y="40" width="60" height="30""#) && !held.contains("flip"), "round {round}: {held}");
    });
}

/// A flipped lane with no child keeps its keys.
#[test]
fn a_flipped_swimlane_of_a_file_keeps_its_keys() {
    let cells = vertex("s", "1", "Up", "swimlane;startSize=20;horizontal=0;flipH=1;", (100.0, 100.0, 100.0, 60.0));
    saved_three_times(opened(&cells), |round, xml, saved, back| {
        let (lane, _) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;horizontal=0;startSize=20;"), "round {round}: {style}");
        assert_eq!(key(xml, lane, "flipH").as_deref(), Some("1"), "round {round}: {style}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "round {round}");
    });
}

/// A title longer than its header comes back aligned as it was, not wrapped, and at the same place through three saves.
#[test]
fn a_title_longer_than_its_header_stays_where_it_was_through_three_saves() {
    let rows = [
        ("align=left;", "left", None, None),
        ("align=right;", "right", None, None),
        ("align=center;", "center", None, None),
        ("horizontal=0;align=left;", "left", None, Some("0")),
        ("horizontal=0;align=right;", "right", None, Some("0")),
        ("align=left;flipH=1;", "left", Some("flipH"), None),
        ("horizontal=0;align=left;flipV=1;", "left", Some("flipV"), Some("0")),
    ];
    for (keys, align, flip, horizontal) in rows {
        let style_in = format!("swimlane;startSize=30;html=1;{keys}");
        let title = "A title that is much longer than its short header";
        let doc = opened(&vertex("s", "1", title, &style_in, (100.0, 100.0, 100.0, 100.0)));
        let place = |doc: &Document| ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtWidth"].map(|name| number(doc, first_and_member(doc).0, name));
        let at = place(&doc);
        saved_three_times(doc, |round, xml, saved, back| {
            let (lane, _) = first_and_member(back);
            let style = style(xml, lane);
            assert!(style.starts_with("swimlane;") && key(xml, lane, "startSize").as_deref() == Some("30"), "{keys} round {round}: {style}");
            assert_eq!(key(xml, lane, "horizontal").as_deref(), horizontal, "{keys} round {round}: {style}");
            assert_eq!(key(xml, lane, "align").as_deref().unwrap_or("center"), align, "{keys} round {round}: {style}");
            if let Some(flip) = flip {
                assert_eq!(key(xml, lane, flip).as_deref(), Some("1"), "{keys} round {round}: {style}");
            }
            assert_eq!(key(xml, lane, "whiteSpace").as_deref(), Some("nowrap"), "{keys} round {round}: {style}");
            assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "{keys} round {round}");
            let now = place(back);
            assert!(now.iter().zip(&at).all(|(a, b)| (a - b).abs() < 1e-3), "{keys} round {round}: the title at {now:?}, not {at:?}");
        });
    }
}

fn rounded_lane(cells: &str, what: &str, start: &str, arc: &str, horizontal: Option<&str>, fill: &str, body: Option<&str>) {
    saved_three_times(opened(cells), |round, xml, saved, back| {
        let (lane, _) = first_and_member(back);
        let style = style(xml, lane);
        assert!(style.starts_with("swimlane;"), "{what} round {round}: {style}");
        assert!(!style.contains("shape=stencil("), "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "rounded").as_deref(), Some("1"), "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "absoluteArcSize").as_deref(), Some("1"), "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "arcSize").as_deref(), Some(arc), "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "startSize").as_deref(), Some(start), "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "horizontal").as_deref(), horizontal, "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "swimlaneCorners"), None, "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "fillColor").as_deref(), Some(fill), "{what} round {round}: {style}");
        assert_eq!(key(xml, lane, "swimlaneFillColor").as_deref(), body, "{what} round {round}: {style}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "{what} round {round}");
    });
}

#[test]
fn rounded_lanes_of_a_file_are_swimlanes_again_three_times_over() {
    let v144 = "swimlane;rounded=1;arcSize=20;startSize=40;fillColor=#1ba1e2;swimlaneFillColor=#d5e8d4;strokeColor=#000000;strokeWidth=2;html=1;";
    rounded_lane(&vertex("s", "1", "Lane", v144, (100.0, 100.0, 220.0, 200.0)), "four corners", "40", "48", None, "#1BA1E2", None);
    let v145 = "swimlane;horizontal=0;rounded=1;startSize=40;fillColor=#dae8fc;";
    rounded_lane(&vertex("s", "1", "Lane", v145, (100.0, 100.0, 220.0, 200.0)), "the header at the left", "40", "36", Some("0"), "#DAE8FC", None);
    let v147 = "swimlane;rounded=1;startSize=30;arcSize=30;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    rounded_lane(&vertex("s", "1", "Lane", v147, (100.0, 100.0, 200.0, 150.0)), "a filled body", "30", "54", None, "#DAE8FC", Some("#DAE8FC"));
}

#[test]
fn a_lane_with_no_title_is_a_swimlane_again_with_its_text_and_colours() {
    let check = |style_in: &str, horizontal: Option<&str>, fill: Option<&str>, body: Option<&str>, child: bool| {
        let mut cells = vertex("s", "1", "Lane", style_in, (100.0, 100.0, 200.0, 120.0));
        if child {
            cells.push_str(&vertex("c", "s", "", "rounded=0;", (50.0, 20.0, 60.0, 30.0)));
        }
        saved_three_times(opened(&cells), |round, xml, saved, back| {
            let (lane, member) = first_and_member(back);
            let written = style(xml, lane);
            assert!(written.starts_with("swimlane;"), "{style_in} round {round}: {written}");
            assert!(!written.contains("shape=stencil("), "{style_in} round {round}: {written}");
            assert_eq!(key(xml, lane, "startSize").as_deref(), Some("0"), "{style_in} round {round}: {written}");
            assert_eq!(key(xml, lane, "horizontal").as_deref(), horizontal, "{style_in} round {round}: {written}");
            assert_eq!(key(xml, lane, "fillColor").as_deref(), fill, "{style_in} round {round}: {written}");
            assert_eq!(key(xml, lane, "swimlaneFillColor").as_deref(), body, "{style_in} round {round}: {written}");
            assert_eq!(attr(cell(xml, &format!("s{lane}")), "value").as_deref(), Some("Lane"), "{style_in} round {round}");
            assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "{style_in} round {round}: {:?}", saved.written.notes);
            assert_eq!(member.is_some(), child, "{style_in} round {round}");
            if let Some(member) = member {
                let held = cell(xml, &format!("s{member}"));
                assert!(held.contains(r#"<mxGeometry x="50" y="20" width="60" height="30""#), "round {round}: {held}");
            }
        });
    };
    check("swimlane;startSize=0;html=1;fillColor=#dae8fc;", None, Some("#DAE8FC"), None, false);
    check("swimlane;horizontal=0;startSize=0;html=1;fillColor=#dae8fc;", Some("0"), Some("#DAE8FC"), None, false);
    check("swimlane;startSize=0;html=1;fillColor=#dae8fc;", None, Some("#DAE8FC"), None, true);
    check("swimlane;startSize=0;html=1;fillColor=#dae8fc;swimlaneFillColor=#d5e8d4;", None, Some("none"), Some("#D5E8D4"), false);

    let style_in = "swimlane;startSize=0;html=1;fillColor=#dae8fc;";
    let cells = vertex("s", "1", "Lane", style_in, (100.0, 100.0, 200.0, 120.0));
    let dir = Dir::new();
    let path = dir.write("lane.drawio", file_of(&cells).as_bytes());
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": path}));
    let id = first_and_member(session.document().expect("a document")).0;
    run(&mut session, "sheet.set_cells", json!({"id": id, "writes": [{"cell": "Width", "formula": "4"}, {"cell": "Height", "formula": "3"}]}));
    let (xml, saved) = save(session.document().expect("a document"));
    let back = reopen(&xml);
    let (lane, _) = first_and_member(&back);
    let written = style(&xml, lane);
    assert!(written.starts_with("swimlane;"), "{written}");
    assert_eq!(key(&xml, lane, "startSize").as_deref(), Some("0"), "{written}");
    assert_eq!(key(&xml, lane, "fillColor").as_deref(), Some("#DAE8FC"), "{written}");
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);
}

fn cornered_lane(cells: &str, what: &str, start: &str, arc: &str, horizontal: Option<&str>, fill: Option<&str>, body: Option<&str>) {
    saved_three_times(opened(cells), |round, xml, saved, back| {
        let (lane, _) = first_and_member(back);
        let written = style(xml, lane);
        assert!(written.starts_with("swimlane;"), "{what} round {round}: {written}");
        assert!(!written.contains("shape=stencil("), "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "rounded").as_deref(), Some("1"), "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "absoluteArcSize").as_deref(), Some("1"), "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "arcSize").as_deref(), Some(arc), "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "startSize").as_deref(), Some(start), "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "horizontal").as_deref(), horizontal, "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "swimlaneCorners").as_deref(), Some("1"), "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "fillColor").as_deref(), fill, "{what} round {round}: {written}");
        assert_eq!(key(xml, lane, "swimlaneFillColor").as_deref(), body, "{what} round {round}: {written}");
        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "{what} round {round}: {:?}", saved.written.notes);
    });
}

#[test]
fn a_lane_with_corners_larger_than_its_header_is_a_swimlane_again_three_times_over() {
    let short = "swimlane;rounded=1;swimlaneCorners=1;absoluteArcSize=1;arcSize=60;startSize=20;html=1;";
    cornered_lane(
        &vertex("s", "1", "Lane", short, (100.0, 100.0, 200.0, 150.0)),
        "an absolute corner over its title",
        "20",
        "60",
        None,
        Some("#FFFFFF"),
        None,
    );
    let filled = "swimlane;rounded=1;swimlaneCorners=1;absoluteArcSize=1;arcSize=60;startSize=20;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;html=1;";
    cornered_lane(
        &vertex("s", "1", "Lane", filled, (100.0, 100.0, 200.0, 150.0)),
        "an absolute corner over a filled body",
        "20",
        "60",
        None,
        Some("#DAE8FC"),
        Some("#DAE8FC"),
    );
    let share = "swimlane;rounded=1;swimlaneCorners=1;startSize=24;arcSize=40;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;html=1;";
    cornered_lane(
        &vertex("s", "1", "Lane", share, (100.0, 100.0, 200.0, 150.0)),
        "a corner by arcSize",
        "24",
        "57.6",
        None,
        Some("#DAE8FC"),
        Some("#DAE8FC"),
    );
    let left = "swimlane;horizontal=0;rounded=1;swimlaneCorners=1;startSize=24;arcSize=40;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;html=1;";
    cornered_lane(
        &vertex("s", "1", "Lane", left, (100.0, 100.0, 200.0, 150.0)),
        "a corner at the left",
        "24",
        "57.6",
        Some("0"),
        Some("#DAE8FC"),
        Some("#DAE8FC"),
    );
    let no_title = "swimlane;rounded=1;swimlaneCorners=1;startSize=0;arcSize=40;fillColor=#dae8fc;swimlaneFillColor=#d5e8d4;html=1;";
    cornered_lane(
        &vertex("s", "1", "Lane", no_title, (100.0, 100.0, 200.0, 200.0)),
        "a corner with no title",
        "0",
        "48",
        None,
        Some("none"),
        Some("#D5E8D4"),
    );
    let no_title_fill = "swimlane;rounded=1;swimlaneCorners=1;startSize=0;arcSize=40;fillColor=#dae8fc;html=1;";
    cornered_lane(
        &vertex("s", "1", "Lane", no_title_fill, (100.0, 100.0, 200.0, 200.0)),
        "a corner with no title and one fill",
        "0",
        "48",
        None,
        Some("#DAE8FC"),
        None,
    );

    let cells = vertex("s", "1", "Lane", share, (100.0, 100.0, 200.0, 150.0));
    let dir = Dir::new();
    let path = dir.write("lane.drawio", file_of(&cells).as_bytes());
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": path}));
    let id = first_and_member(session.document().expect("a document")).0;
    run(&mut session, "sheet.set_cells", json!({"id": id, "writes": [{"cell": "Width", "formula": "4"}, {"cell": "Height", "formula": "3"}]}));
    let (xml, saved) = save(session.document().expect("a document"));
    let back = reopen(&xml);
    let (lane, _) = first_and_member(&back);
    let written = style(&xml, lane);
    assert!(written.starts_with("swimlane;"), "{written}");
    assert_eq!(key(&xml, lane, "startSize").as_deref(), Some("24"), "{written}");
    assert_eq!(key(&xml, lane, "arcSize").as_deref(), Some("57.6"), "{written}");
    assert_eq!(key(&xml, lane, "swimlaneCorners").as_deref(), Some("1"), "{written}");
    assert_eq!(key(&xml, lane, "fillColor").as_deref(), Some("#DAE8FC"), "{written}");
    assert_eq!(key(&xml, lane, "swimlaneFillColor").as_deref(), Some("#DAE8FC"), "{written}");
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0, "{:?}", saved.written.notes);
}

#[test]
fn a_lane_with_no_words_comes_back_as_a_swimlane_with_its_style_and_child_three_times_over() {
    let starts = [("", "23"), ("startSize=0;", "0"), ("startSize=30;", "30")];
    let fills =
        ["", "fillColor=#dae8fc;", "fillColor=none;", "fillColor=#dae8fc;swimlaneFillColor=#dae8fc;", "fillColor=#dae8fc;swimlaneFillColor=#d5e8d4;"];
    let directions = ["", "horizontal=0;"];
    let html = ["", "html=1;"];
    for (start_key, start_want) in starts {
        for fill in fills {
            for direction in directions {
                for html_key in html {
                    let style_in = format!("swimlane;{start_key}{direction}{fill}{html_key}");
                    let horizontal = (!direction.is_empty()).then_some("0");
                    let lane_cells = |value: &str| {
                        [
                            vertex("s", "1", value, &style_in, (100.0, 100.0, 200.0, 120.0)),
                            vertex("c", "s", "", "rounded=0;", (50.0, 20.0, 60.0, 30.0)),
                        ]
                        .concat()
                    };
                    let (titled_xml, _) = save(&opened(&lane_cells("T")));
                    let (titled_lane, _) = first_and_member(&reopen(&titled_xml));
                    let fill_want = key(&titled_xml, titled_lane, "fillColor");
                    let body_want = key(&titled_xml, titled_lane, "swimlaneFillColor");
                    saved_three_times(opened(&lane_cells("")), |round, xml, saved, back| {
                        let (lane, member) = first_and_member(back);
                        let written = style(xml, lane);
                        assert!(written.starts_with("swimlane;"), "{style_in} round {round}: {written}");
                        assert_eq!(key(xml, lane, "startSize").as_deref(), Some(start_want), "{style_in} round {round}: {written}");
                        assert_eq!(key(xml, lane, "horizontal").as_deref(), horizontal, "{style_in} round {round}: {written}");
                        assert_eq!(key(xml, lane, "fillColor"), fill_want, "{style_in} round {round}: {written}");
                        assert_eq!(key(xml, lane, "swimlaneFillColor"), body_want, "{style_in} round {round}: {written}");
                        assert_eq!(counted(saved, "drawio_write_text_moved"), 0, "{style_in} round {round}: {:?}", saved.written.notes);
                        let Some(member) = member else { panic!("{style_in} round {round}: the child is gone") };
                        let held = cell(xml, &format!("s{member}"));
                        assert!(held.contains(r#"<mxGeometry x="50" y="20" width="60" height="30""#), "{style_in} round {round}: {held}");
                    });
                }
            }
        }
    }
}

#[test]
fn a_title_typed_into_a_lane_without_one_is_saved_as_a_swimlane_with_its_words_in_the_heading() {
    let starts = [("", "23", 0.23), ("startSize=0;", "0", 0.0), ("startSize=30;", "30", 0.3)];
    let directions = ["", "horizontal=0;"];
    let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
    for (start_key, start_want, header) in starts {
        for direction in directions {
            let style_in = format!("swimlane;{start_key}{direction}html=1;whiteSpace=wrap;fillColor=#dae8fc;");
            let cells = vertex("s", "1", "", &style_in, (100.0, 100.0, 200.0, 120.0));
            let dir = Dir::new();
            let path = dir.write("lane.drawio", file_of(&cells).as_bytes());
            let mut session = Session::isolated();
            run(&mut session, "file.open", json!({"path": path}));
            let doc = session.document().expect("a document");
            let page = doc.first_foreground_page().expect("a page").id;
            let (id, _) = first_and_member(doc);
            run(&mut session, "shape.set_text", json!({"page": page, "id": id, "text": "Title"}));
            let typed = session.document().expect("a document");
            let typed_block = text_block_place(typed, page, id).expect("the text block");
            let reference = opened(&vertex("s", "1", "Title", &style_in, (100.0, 100.0, 200.0, 120.0)));
            let ref_page = reference.first_foreground_page().expect("a page").id;
            let (ref_id, _) = first_and_member(&reference);
            let reference_block = text_block_place(&reference, ref_page, ref_id).expect("the text block");
            assert!(near(typed_block.height, header), "{style_in}: the block is in the heading: height {} against {header}", typed_block.height);
            for (got, want) in typed_block.corners.into_iter().zip(reference_block.corners) {
                assert!(near(got.0, want.0) && near(got.1, want.1), "{style_in}: the words at {got:?}, not {want:?}");
            }
            assert!(
                near(typed_block.pin.0, reference_block.pin.0) && near(typed_block.pin.1, reference_block.pin.1),
                "{style_in}: pin {:?}",
                typed_block.pin
            );
            let (xml, saved) = save(typed);
            let back = reopen(&xml);
            let (lane, _) = first_and_member(&back);
            let written = style(&xml, lane);
            assert!(written.starts_with("swimlane;"), "{style_in}: {written}");
            assert_eq!(key(&xml, lane, "startSize").as_deref(), Some(start_want), "{style_in}: {written}");
            let horizontal = (!direction.is_empty()).then_some("0");
            assert_eq!(key(&xml, lane, "horizontal").as_deref(), horizontal, "{style_in}: {written}");
            assert_eq!(attr(cell(&xml, &format!("s{lane}")), "value").as_deref(), Some("Title"), "{style_in}");
            assert_eq!(counted(&saved, "drawio_write_text_moved"), 0, "{style_in}: {:?}", saved.written.notes);
            let back_page = back.first_foreground_page().expect("a page").id;
            let back_block = text_block_place(&back, back_page, lane).expect("the text block");
            for (got, want) in back_block.corners.into_iter().zip(reference_block.corners) {
                assert!(near(got.0, want.0) && near(got.1, want.1), "{style_in}: after the save the words at {got:?}, not {want:?}");
            }
        }
    }
}

#[test]
fn an_opened_file_with_a_lane_without_words_saved_with_no_change_keeps_its_bytes() {
    let cells = [
        vertex("s", "1", "", "swimlane;startSize=30;html=1;whiteSpace=wrap;fillColor=#dae8fc;", (100.0, 100.0, 200.0, 120.0)),
        vertex("c", "s", "", "rounded=0;", (50.0, 20.0, 60.0, 30.0)),
    ]
    .concat();
    let (first, _) = save(&opened(&cells));
    let (lane, _) = first_and_member(&reopen(&first));
    let written = style(&first, lane);
    assert!(written.starts_with("swimlane;"), "{written}");
    let (second, _) = save(&reopen(&first));
    assert_eq!(second, first, "the bytes of the second save");
}

#[test]
fn a_rounded_lane_made_larger_keeps_its_header_and_its_corner_in_px() {
    let v144 = "swimlane;rounded=1;arcSize=20;startSize=40;fillColor=#1ba1e2;swimlaneFillColor=#d5e8d4;strokeColor=#000000;strokeWidth=2;html=1;";
    let cells = vertex("s", "1", "Lane", v144, (100.0, 100.0, 220.0, 200.0));
    let dir = Dir::new();
    let path = dir.write("lane.drawio", file_of(&cells).as_bytes());
    let mut session = Session::isolated();
    run(&mut session, "file.open", json!({"path": path}));
    let id = first_and_member(session.document().expect("a document")).0;
    run(&mut session, "sheet.set_cells", json!({"id": id, "writes": [{"cell": "Width", "formula": "4.4"}, {"cell": "Height", "formula": "4"}]}));
    let out = dir.path("larger.drawio");
    run(&mut session, "file.save_as", json!({"path": out}));
    let xml = std::fs::read_to_string(&out).expect("the saved file");
    let back = reopen(&xml);
    let (lane, _) = first_and_member(&back);
    let style = style(&xml, lane);
    assert!(style.starts_with("swimlane;"), "{style}");
    assert_eq!(key(&xml, lane, "startSize").as_deref(), Some("40"), "{style}");
    assert_eq!(key(&xml, lane, "arcSize").as_deref(), Some("48"), "{style}");
    assert_eq!(key(&xml, lane, "swimlaneCorners"), None, "{style}");
    assert!(!style.contains("shape=stencil("), "{style}");
}
