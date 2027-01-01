//! The connection points that another program gave a shape: a connector names them by number, so a shape that comes back has each of them again.

use diacraft_engine::ClipboardOffer;

use super::*;
use crate::draw::copy::clip_shapes::fragment_of;
use crate::support::odg_build::{Drawing, GR1, content_of, open_drawing};

/// Two points of its own: one from the middle, one by shares of the box.
const POINTS: &str = r#"<draw:glue-point draw:id="4" svg:x="0cm" svg:y="-1cm" draw:align="center" draw:escape-direction="auto"/><draw:glue-point draw:id="7" svg:x="25%" svg:y="-10%" draw:escape-direction="left"/>"#;

const ID1: &str = r#" xml:id="id1" draw:id="id1""#;

/// A rectangle, `x` and `y` cm from the corner of the page, that holds `inside`.
fn rect(id: &str, (x, y): (u32, u32), inside: &str) -> String {
    format!(r#"<draw:rect{id} draw:style-name="gr1" svg:width="2cm" svg:height="3cm" svg:x="{x}cm" svg:y="{y}cm">{inside}</draw:rect>"#)
}

/// A group of two rectangles with the points `points`, `x` cm from the left.
fn group(id: &str, x: u32, points: &str) -> String {
    format!("<draw:g{id}>{points}{}{}</draw:g>", rect("", (x, 2), ""), rect("", (x + 3, 4), ""))
}

/// A connector from the shape `id1` at `point` to a place on the page.
fn wire(point: u32) -> String {
    format!(
        r#"<draw:connector draw:style-name="gr1" draw:start-shape="id1" draw:start-glue-point="{point}" svg:x1="4.5cm" svg:y1="3.5cm" svg:x2="12cm" svg:y2="9cm" svg:d="M4500 3500h3750v5500h3750" svg:viewBox="0 0 7501 5501"/>"#
    )
}

fn drawing(shapes: &str) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto = GR1.to_owned();
    drawing.page(shapes)
}

/// The numbers that the connectors of `file` name points by.
fn named(file: &[u8]) -> Vec<String> {
    let parts = Parts::of(file);
    outermost(&parts.content, "draw:connector").into_iter().filter_map(|el| attr(el, "draw:start-glue-point").map(str::to_owned)).collect()
}

/// What the points of `file` say, of all its shapes.
fn points(file: &[u8]) -> Vec<String> {
    Parts::of(file).said("draw:glue-point")
}

fn delete(ids: &[u32]) -> (&'static str, Value) {
    ("shape.delete", json!({ "ids": ids }))
}

#[test]
fn a_group_comes_back_with_the_points_of_its_own() {
    let words = "<svg:title>Pier</svg:title><svg:desc>A pier</svg:desc>";
    let inner = format!("<draw:g>{}{}</draw:g>", group("", 2, POINTS), rect("", (9, 9), ""));
    for (what, shapes) in [
        ("a group", group("", 2, POINTS)),
        ("a group with a title", group("", 2, &(words.to_owned() + POINTS))),
        ("a group in a group", inner),
        ("two groups", group("", 2, POINTS) + &group("", 9, POINTS)),
    ] {
        let file = drawing(&shapes).bytes();
        comes_back(what, &file, "draw:glue-point", &delete(&[1]));
    }
}

/// The number that the connector names is that of the same point.
#[test]
fn a_connector_comes_back_to_the_point_of_the_group_that_it_had() {
    for point in [4, 7] {
        let file = drawing(&(group(ID1, 2, POINTS) + &wire(point))).bytes();
        for (what, ids) in [("the group", &[1][..]), ("the group and the connector", &[1, 4])] {
            let back = comes_back(what, &file, "draw:glue-point", &delete(ids));
            assert_eq!(named(&back), [point.to_string()], "{what}: {}", content_of(&back));
        }
    }
}

#[test]
fn a_line_comes_back_with_the_points_of_its_own() {
    let line =
        |inside: &str| format!(r#"<draw:line{ID1} draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="5cm">{inside}</draw:line>"#);
    let points = r#"<draw:glue-point draw:id="4" svg:x="2.5cm" svg:y="2.5cm" draw:escape-direction="up"/><draw:glue-point draw:id="5" svg:x="1cm" svg:y="1cm" draw:align="top-left" draw:escape-direction="auto"/><draw:glue-point draw:id="9" svg:x="25%" svg:y="0%" draw:escape-direction="auto"/>"#;
    let file = drawing(&(line(points) + &wire(4))).bytes();
    let back = comes_back("a line", &file, "draw:glue-point", &delete(&[1]));
    assert_eq!(named(&back), ["4"], "{}", content_of(&back));
}

/// A rectangle and a text box come back as custom shapes, which list every point in their geometry: the four that each shape has, and its own past them.
#[test]
fn a_shape_that_comes_back_as_a_custom_shape_lists_its_points() {
    let frame = format!(
        r#"<draw:frame{ID1} draw:style-name="gr1" svg:width="2cm" svg:height="3cm" svg:x="2cm" svg:y="2cm"><draw:text-box><text:p>Pier</text:p></draw:text-box>{POINTS}</draw:frame>"#
    );
    let points = POINTS.replace(r#""7""#, r#""5""#);
    for (what, shape) in [("a rectangle", rect(ID1, (2, 2), &points)), ("a text box", frame.replace(POINTS, &points))] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(&(shape + &wire(5))));
        let rows = |s: &Session| s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.clone();
        let first = rows(&s);
        run(&mut s, "shape.delete", json!({ "ids": [1] }));
        save(&mut s);
        run(&mut s, "edit.undo", json!({}));
        let bytes = dir.read("a.odg");
        assert!(!content_of(&bytes).contains("glue-points="), "{what}");
        save(&mut s);
        let bytes = dir.read("a.odg");
        let content = content_of(&bytes);
        let listed = content.split(r#"draw:glue-points=""#).nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_default();
        assert_eq!(listed.split_ascii_whitespace().count(), 12, "{what}: {content}");
        assert_eq!(named(&bytes), ["9"], "{what}: {content}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        let again = open_bytes_in(&Dir::new(), "b.odg", &bytes);
        let places = |sections: Vec<_>| -> Vec<(Option<f64>, Option<f64>)> {
            let of = |section: &std::sync::Arc<diacraft_doc::Section>| section.rows.iter().map(|row| row.cells.clone()).collect::<Vec<_>>();
            let rows = sections.iter().filter(|section: &&std::sync::Arc<diacraft_doc::Section>| section.name.as_str() == "Connection").flat_map(of);
            let number = |cells: &diacraft_doc::Cells, name: &str| cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
            rows.map(|cells| (number(&cells, "X"), number(&cells, "Y"))).collect()
        };
        assert_eq!(places(rows(&again)), places(first), "{what}");
    }
}

#[test]
fn a_copy_has_the_points_of_what_it_is_a_copy_of() {
    let file = drawing(&(group(ID1, 2, POINTS) + &wire(4)));
    let first = points(&file.bytes());
    let twice = [first.clone(), first.clone()].concat();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &file);
    run(&mut s, "shape.duplicate", json!({ "ids": [1] }));
    let bytes = saved(&mut s, &dir, "a copy");
    assert_eq!((points(&bytes), named(&bytes)), (twice.clone(), vec!["4".to_owned()]));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.duplicate", json!({ "ids": [1, 4] }));
    // (The two connectors cross, and the save says that the file has no word for the jump of one over the other.)
    save(&mut s);
    let bytes = dir.read("a.odg");
    assert_eq!((points(&bytes), named(&bytes)), (twice, vec!["4".to_owned(), "4".to_owned()]));
}

/// Another drawing holds nothing of the file that the group came from: the connector that is pasted with it still finds the point that it is glued to.
#[test]
fn a_connector_that_is_pasted_into_another_drawing_finds_the_point_of_its_group() {
    let dir = Dir::new();
    let mut first = open_drawing(&dir, &drawing(&(group(ID1, 2, POINTS) + &wire(7))));
    run(&mut first, "edit.copy", json!({ "ids": [1, 4] }));
    let there = Dir::new();
    let mut s = open_drawing(&there, &drawing(&rect("", (9, 9), "")));
    s.receive_clipboard(ClipboardOffer::Shapes(&fragment_of(&first))).unwrap();
    run(&mut s, "edit.paste", json!({}));
    let bytes = saved(&mut s, &there, "another drawing");
    let named = named(&bytes);
    let found: Vec<String> =
        points(&bytes).into_iter().filter(|point| named.iter().any(|number| point.contains(&format!(" draw:id={number} ")))).collect();
    assert_eq!(found.len(), 1, "{named:?}: {}", content_of(&bytes));
    for said in [" svg:x=2.5cm", " svg:y=-1cm"] {
        assert!(found.iter().all(|point| point.contains(said)), "{said}: {found:?}");
    }
    assert_saves_again_as_no_edit(&there, &mut s, "a.odg");
}

/// Another page, and a background page, which stands in `styles.xml`.
#[test]
fn a_copy_elsewhere_has_the_points_of_what_it_is_a_copy_of() {
    let file = drawing(&group("", 2, POINTS)).page("");
    let first = points(&file.bytes());
    let twice = [first.clone(), first.clone()].concat();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &file);
    let second = s.document().unwrap().pages.get(1).unwrap().id;
    run(&mut s, "edit.copy", json!({ "ids": [1] }));
    run(&mut s, "edit.paste", json!({ "page": second }));
    assert_eq!(points(&saved(&mut s, &dir, "on another page")), twice);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "page.type", json!({ "page": second, "type": "background" }));
    save(&mut s);
    run(&mut s, "edit.paste", json!({ "page": second }));
    assert_eq!(points(&saved(&mut s, &dir, "on the background page")), twice);
}

/// The points go with the group: one that is made larger has them at the same shares of it.
#[test]
fn a_group_that_is_changed_after_it_came_back_has_its_points_where_they_are_then() {
    let points = r#"<draw:glue-point draw:id="4" svg:x="2.5cm" svg:y="-1cm" draw:escape-direction="right"/>"#;
    let file = drawing(&(group(ID1, 2, points) + &wire(4))).bytes();
    for (what, edit) in [
        ("moved", ("shape.move", json!({ "ids": [1], "dx": 1.0, "dy": 0.5 }))),
        ("made larger", ("shape.size", json!({ "ids": [1], "width": 4.0, "height": 3.0 }))),
    ] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &file);
        run(&mut s, "shape.delete", json!({ "ids": [1] }));
        save(&mut s);
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, edit.0, edit.1);
        let bytes = saved(&mut s, &dir, what);
        let content = content_of(&bytes);
        assert!(content.contains(r#"draw:id="4" svg:x="2.5cm" svg:y="-1cm" draw:escape-direction="right""#), "{what}: {content}");
        assert_eq!(named(&bytes), ["4"], "{what}: {content}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// A flat drawing has no document file: what a group's elements say is all that it says of its points.
#[test]
fn the_points_of_a_group_of_a_flat_drawing_come_back() {
    let file = drawing(&(group(ID1, 2, POINTS) + &wire(4))).flat_bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &file);
    run(&mut s, "shape.delete", json!({ "ids": [1] }));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(save(&mut s)["warnings"], json!([]));
    let text = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert!(text.contains(r#"draw:id="4" svg:x="0cm" svg:y="-1cm""#) && text.contains(r#"draw:id="7" svg:x="25%" svg:y="-10%""#), "{text}");
    assert!(text.contains(r#"draw:start-glue-point="4""#), "{text}");
}
