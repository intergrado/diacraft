//! The connection points that a file gave a group and a line, when an undo brings the shape back after a save took it out of the file, and in a copy of it: each
//! has its `draw:glue-point` element again, by whose number a connector names it.

use std::sync::Arc;

use diacraft_doc::{Document, Section, Shape};
use diacraft_odg::SaveNote;

use crate::support::drawing::Drawing;
use crate::write::package::write_picture::save;
use crate::write::plan::write_core::{Open, open, open_bytes, part, set_num_new, shape_mut};

/// A `draw:rect`, `x` and `y` cm from the corner of the page.
fn rect(x: u32, y: u32) -> String {
    format!(r#"<draw:rect svg:x="{x}cm" svg:y="{y}cm" svg:width="2cm" svg:height="3cm"/>"#)
}

/// A group of two rectangles, 5 cm wide and 5 cm high, with `points`.
fn group(points: &str) -> String {
    format!("<draw:g draw:name=\"pier\">{points}{}{}</draw:g>", rect(2, 2), rect(5, 4))
}

/// A line, 5 cm wide and 3 cm high, with `points`.
fn line(points: &str) -> String {
    format!(r#"<draw:line svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="5cm">{points}</draw:line>"#)
}

fn point(id: &str, more: &str) -> String {
    format!(r#"<draw:glue-point draw:id="{id}" {more}/>"#)
}

fn opened(shape: &str) -> Open {
    open(&Drawing::a4().page(shape))
}

/// The elements of `content` from the first point to the last.
fn points(content: &str) -> Vec<&str> {
    content.split("<draw:glue-point ").skip(1).map(|rest| rest.split_once("/>").unwrap().0).collect()
}

/// The file of `o` after a save of it as `doc`, and how many elements of the new shapes the note counts. Another save is no edit.
#[track_caller]
fn saved(doc: &Document, o: &Open) -> (Open, usize) {
    let done = save(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let left = done.notes.iter().map(|note| if let SaveNote::NewShapeUnwritten { elements, .. } = note { *elements } else { 0 }).sum();
    assert!(!save(doc, &done.bytes, &done.index).unwrap().edited, "a second save is no edit");
    (Open { bytes: done.bytes, doc: doc.clone(), index: done.index }, left)
}

/// `o` saved without its shapes, and then as `doc`, with how many elements the note of that save counts.
#[track_caller]
fn back_as(doc: &Document, o: &Open) -> (Open, usize) {
    let mut empty = o.doc.clone();
    Arc::make_mut(empty.pages.get_mut(0).unwrap()).shapes = Default::default();
    let (gone, _) = saved(&empty, o);
    assert!(points(&part(&gone.bytes, "content.xml")).is_empty());
    saved(doc, &gone)
}

fn first(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(0).unwrap()
}

fn connection(shape: &Shape) -> Option<&Arc<Section>> {
    shape.sheet.sections.iter().find(|section| section.name.as_str() == "Connection")
}

/// What the rows of the first shape of `doc` say: the number, the place and the way out of each.
fn rows(doc: &Document) -> Vec<(Option<u32>, Vec<Option<f64>>)> {
    let of = |name: &'static str| move |row: &Arc<diacraft_doc::Row>| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
    let rows = connection(first(doc)).into_iter().flat_map(|section| section.rows.iter());
    // (To the ten-thousandth of an inch, which is less than a file says of a place.)
    let round = |n: Option<f64>| n.map(|n| (n * 1e4).round() + 0.0);
    rows.map(|row| (row.ix, ["X", "Y", "DirX", "DirY"].map(|name| round(of(name)(row))).to_vec())).collect()
}

/// Three points as a file may say them, with an attribute that DiaCraft does not know.
fn three() -> String {
    point("4", r#"svg:x="0cm" svg:y="-1cm" draw:align="center" draw:escape-direction="auto""#)
        + &point("5", r#"svg:x="25%" svg:y="-10%" draw:escape-direction="left" draw:mark="north""#)
        + &point("11", r#"svg:x="0.5cm" svg:y="0.25cm" draw:align="top-left" draw:escape-direction="vertical""#)
}

#[test]
fn the_points_of_a_group_and_of_a_line_come_back_as_the_file_had_them() {
    let title = "<svg:title>Pier</svg:title>";
    for shape in [
        group(&three()),
        group(&(title.to_owned() + &three())),
        format!("<draw:g draw:name=\"harbour\">{}{}</draw:g>", group(&three()), rect(9, 9)),
        line(&three()),
    ] {
        let o = opened(&shape);
        let (back, left) = back_as(&o.doc, &o);
        let content = part(&back.bytes, "content.xml");
        assert_eq!((left, points(&content)), (0, points(&shape)), "{content}");
        assert_eq!(rows(&open_bytes(back.bytes.clone()).doc), rows(&o.doc), "{content}");
    }
}

/// The number of such a point is below 4, or no number, or past what a section has rows for.
#[test]
fn a_point_that_made_no_row_is_written_as_it_was() {
    let place = r#"svg:x="1cm" svg:y="1cm""#;
    for id in ["2", "one", "4294967300", ""] {
        let shape = group(&(point("4", place) + &point(id, place)));
        let o = opened(&shape);
        let (back, left) = back_as(&o.doc, &o);
        let content = part(&back.bytes, "content.xml");
        assert_eq!((left, points(&content)), (0, points(&shape)), "{id}: {content}");
    }
}

/// Values that name no place, and a number said twice: the save works, and the file says of the rows what it said.
#[test]
fn points_that_say_nonsense_do_no_harm() {
    let more = r#"svg:x="1cm" svg:y="1cm""#;
    for points in [
        point("4", r#"svg:x="1e999cm" svg:y="NaN""#),
        point("4", r#"svg:x="99999999999999999999cm" svg:y="-1e30%""#),
        point("4", ""),
        point("4", more) + &point("4", r#"svg:x="-1cm" svg:y="0cm""#),
        point("999999", more),
    ] {
        for shape in [group(&points), line(&points)] {
            let o = opened(&shape);
            let (back, _) = back_as(&o.doc, &o);
            assert_eq!(rows(&open_bytes(back.bytes.clone()).doc), rows(&o.doc), "{shape}: {}", part(&back.bytes, "content.xml"));
        }
    }
}

#[test]
fn a_row_that_was_taken_away_has_no_element() {
    let o = opened(&group(&three()));
    let mut doc = o.doc.clone();
    let id = first(&doc).id;
    let sheet = Arc::make_mut(&mut shape_mut(&mut doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Connection").unwrap();
    Arc::make_mut(section).rows.retain(|row| row.ix != Some(5));
    let (back, left) = back_as(&doc, &o);
    let content = part(&back.bytes, "content.xml");
    assert_eq!((left, points(&content).len()), (0, 2), "{content}");
    assert!(!content.contains("draw:mark"), "{content}");
}

/// A turned group has another box: its points are said anew in that one, and stand on the group where they stood.
#[test]
fn the_points_of_a_group_that_was_turned_go_with_it() {
    let o = opened(&group(&point("4", r#"svg:x="2.5cm" svg:y="0cm" draw:escape-direction="right""#)));
    let mut doc = o.doc.clone();
    let id = first(&doc).id;
    set_num_new(shape_mut(&mut doc, 0, id), "Angle", std::f64::consts::FRAC_PI_2);
    let (back, left) = back_as(&doc, &o);
    let content = part(&back.bytes, "content.xml");
    // A quarter turn against the clock takes the middle of the right side to the middle of the top.
    let [said] = points(&content)[..] else { panic!("{content}") };
    assert!(left == 0 && said.contains(r#"svg:y="-2.5cm""#) && said.contains(r#"draw:escape-direction="up""#), "{left}, {said}");
}

/// A copy says no less than its original.
#[test]
fn a_copy_has_the_points_too() {
    for shape in [group(&three()), line(&three())] {
        let o = opened(&shape);
        let mut doc = o.doc.clone();
        let mut copy = Shape { id: 90, name: Some("copy".into()), name_u: Some("copy".into()), ..first(&doc).clone() };
        for (at, member) in copy.children.clone().iter().enumerate() {
            let id = 91 + u32::try_from(at).unwrap();
            copy.children.set(at, Arc::new(Shape { id, ..Shape::clone(member) })).unwrap();
        }
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(copy));
        let (two, left) = saved(&doc, &o);
        let content = part(&two.bytes, "content.xml");
        assert_eq!((left, points(&content)), (0, [points(&shape), points(&shape)].concat()), "{content}");
    }
}
