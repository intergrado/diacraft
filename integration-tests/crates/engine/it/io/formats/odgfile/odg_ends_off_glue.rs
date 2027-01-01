//! **A connector whose end stands beside its glue keeps the place that its file says when shapes are grouped, ungrouped or pasted** (`docs/commands/clipboard.md`). A program may leave the ends of
//! a connector where they were when it moves a shape, or round them, so a file says one place for an end and glues it to a point elsewhere. None of these edits moves anything on the page, so the page
//! is drawn as it was, and the file opened again draws the same.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_page_drawn::drawn_again;
use crate::io::formats::odgfile::odg_untouched_routes::number_of;
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, open_bytes_in, package, rect};

/// How far the end is below its glue, in centimetres: on it, a rounding of a hundredth of a millimetre, and two ends that another program left behind.
const OFF: [f64; 4] = [0.0, 0.001, 2.0, 11.0];

/// The versions that a file says: one whose connectors have a path, one whose connectors have none, and none, which is as the second.
const VERSIONS: [&str; 3] = ["1.3", "1.1", ""];

/// The kinds of connector, each with the path it has in the file: none, or one to the place that the file says of its end, which is `DOWN` hundredths of a millimetre below its beginning.
const KINDS: [(&str, &str); 6] = [
    ("", ""),
    ("", r#"svg:d="M3000 10000h3500vDOWNh3500" svg:viewBox="0 0 7001 HIGH""#),
    (r#"draw:type="line""#, ""),
    (r#"draw:type="line""#, r#"svg:d="M3000 10000l7000 DOWN" svg:viewBox="0 0 7001 HIGH""#),
    (r#"draw:type="lines""#, ""),
    (r#"draw:type="curve""#, ""),
];

/// What an edit does to a drawing of [`file`].
type Edit = fn(&mut Session);

/// A shape, and the place on the page of the frame that its own place is told in.
type Placed = (Arc<Shape>, (f64, f64));

/// A rectangle A, a rectangle B whose left side is at (10, 13), and a connector `L` from (3, 10) glued to that side, whose end the file has `off` below it. With `in_a_group` the two rectangles are a
/// group. The file is of the version `version`.
fn file((kind, path): (&str, &str), off: f64, in_a_group: bool, version: &str) -> Vec<u8> {
    let b = rect("B", (10.0, 12.0, 4.0, 2.0), "").replacen("<draw:custom-shape ", r#"<draw:custom-shape draw:id="b" xml:id="b" "#, 1);
    let shapes = [rect("A", (2.0, 2.0, 3.0, 2.0), ""), b].concat();
    let down = (3000.0 + off * 1000.0).round();
    let path = path.replace("DOWN", &down.to_string()).replace("HIGH", &(down + 1.0).to_string());
    let shapes = if in_a_group { format!(r#"<draw:g draw:name="G">{shapes}</draw:g>"#) } else { shapes };
    let l = format!(
        r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="L" {kind} draw:end-shape="b" draw:end-glue-point="3" svg:x1="3cm" svg:y1="10cm" svg:x2="10cm" svg:y2="{}cm" {path}/>"#,
        13.0 + off
    );
    let drawing = Drawing::new().page(&[shapes, l].concat());
    let said = if version.is_empty() { String::new() } else { format!(" office:version=\"{version}\"") };
    let part = |text: String| text.replace(" office:version=\"1.3\"", &said).into_bytes();
    package(
        DRAWING,
        vec![
            ("content.xml".to_owned(), part(drawing.content_xml())),
            ("styles.xml".to_owned(), part(drawing.styles_xml())),
            ("meta.xml".to_owned(), part(drawing.meta_xml())),
        ],
    )
}

/// A place of the file, in centimetres from the top left corner, on the page of the drawing.
fn at(x: f64, y: f64) -> (f64, f64) {
    (x / 2.54, (29.7 - y) / 2.54)
}

fn near(a: (f64, f64), b: (f64, f64), by: f64) -> bool {
    (a.0 - b.0).abs() <= by && (a.1 - b.1).abs() <= by
}

fn same(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b, 1e-6))
}

/// The shape named `name` with the place of its parent's frame: of the page, or in a group. No group of these tests is turned.
fn placed(shapes: &ShapeList, name: &str, from: (f64, f64)) -> Option<Placed> {
    shapes.iter().find_map(|shape| {
        if shape.name_u.as_deref() == Some(name) {
            return Some((Arc::clone(shape), from));
        }
        placed(&shape.children, name, inside(&(Arc::clone(shape), from)))
    })
}

/// The place of the frame of the members of a group.
fn inside((group, from): &Placed) -> (f64, f64) {
    let corner = |pin: &str, local: &str| number_of(group, pin) - number_of(group, local);
    (from.0 + corner("PinX", "LocPinX"), from.1 + corner("PinY", "LocPinY"))
}

fn shapes(s: &Session) -> &ShapeList {
    &s.document().unwrap().pages.get(0).unwrap().shapes
}

fn named(s: &Session, name: &str) -> Placed {
    placed(shapes(s), name, (0.0, 0.0)).unwrap()
}

fn ids(s: &Session, names: &[&str]) -> Vec<u32> {
    names.iter().map(|name| named(s, name).0.id).collect()
}

/// Where a line is drawn on the page: the corners of its rows, which are in the frame between its two ends. The ends of a line jump lie on a leg and are no corners: a copy may cross what it was made of.
fn route((line, from): &Placed) -> Vec<(f64, f64)> {
    let cell = |name: &str| number_of(line, name);
    let (begin, end) = ((cell("BeginX"), cell("BeginY")), (cell("EndX"), cell("EndY")));
    let (sin, cos) = (end.1 - begin.1).atan2(end.0 - begin.0).sin_cos();
    let path = line.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    let points = path.rows.iter().filter_map(|row| {
        let at = |c: &str| row.cells.get(c)?.value.as_ref()?.number();
        let (u, v) = (at("X")?, at("Y")?);
        Some((from.0 + begin.0 + u * cos - v * sin, from.1 + begin.1 + u * sin + v * cos))
    });
    let mut corners: Vec<(f64, f64)> = Vec::new();
    for point in points {
        while let [.., before, last] = corners[..]
            && on_the_leg(before, last, point)
        {
            corners.pop();
        }
        corners.push(point);
    }
    corners
}

/// Whether `p` stands on the leg from `a` to `b`, between the two.
fn on_the_leg(a: (f64, f64), p: (f64, f64), b: (f64, f64)) -> bool {
    let (leg, to) = ((b.0 - a.0, b.1 - a.1), (p.0 - a.0, p.1 - a.1));
    let length = leg.0.hypot(leg.1);
    let (along, beside) = ((to.0 * leg.0 + to.1 * leg.1) / length, (to.0 * leg.1 - to.1 * leg.0).abs() / length);
    beside < 1e-6 && (0.0..=length).contains(&along)
}

fn pin((shape, from): &Placed) -> (f64, f64) {
    (from.0 + number_of(shape, "PinX"), from.1 + number_of(shape, "PinY"))
}

fn group(s: &mut Session, names: &[&str]) {
    let ids = ids(s, names);
    run(s, "shape.group", json!({ "ids": ids }));
}

/// Takes the outermost group of the page apart.
fn ungroup(s: &mut Session) {
    let group = shapes(s).iter().find(|shape| !shape.children.is_empty()).unwrap().id;
    run(s, "shape.ungroup", json!({ "ids": [group] }));
}

/// Each edit of `edits` on the drawing of each version, kind of connector and distance of the end from its glue, one after another on one drawing: the shapes and the line are drawn where they were, to
/// the last digits, and the file opened again draws the page of the session.
fn nothing_moves(in_a_group: bool, edits: &[(&str, Edit)]) {
    for version in VERSIONS {
        for kind in KINDS {
            for off in OFF {
                let what = |step: &str| format!("version {version:?}, {kind:?}, {off} cm off: {step}");
                let dir = Dir::new();
                let mut s = open_bytes_in(&dir, "a.odg", &file(kind, off, in_a_group, version));
                let first = route(&named(&s, "L"));
                let places = ["A", "B"].map(|name| pin(&named(&s, name)));
                assert!(
                    near(first[0], at(3.0, 10.0), 1e-4) && near(first[first.len() - 1], at(10.0, 13.0 + off), 1e-4),
                    "{}: {first:?}",
                    what("open")
                );
                for (step, edit) in edits {
                    edit(&mut s);
                    let now = route(&named(&s, "L"));
                    assert!(same(&first, &now), "{}: {first:?} is {now:?}", what(step));
                    assert!(same(&places, &["A", "B"].map(|name| pin(&named(&s, name)))), "{}: a shape moved", what(step));
                    drop(drawn_again(&mut s, &dir, &what(step)));
                }
            }
        }
    }
}

/// **The made-up file**: two shapes with no size and no place, a connector 11 cm long to the second, and a content part that says no version. A group of the two draws the line that the file has.
#[test]
fn a_group_of_two_shapes_with_no_size_draws_the_line_that_the_file_has() {
    let page = r#"<draw:rect draw:name="A"/><draw:custom-shape draw:name="B" draw:id="low" xml:id="low"/><draw:connector draw:name="L" draw:end-shape="low" draw:end-glue-point="3" svg:y2="11cm"/>"#;
    let content = Drawing::new().page(page).content_xml().replace(" office:version=\"1.3\"", "");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &package(DRAWING, vec![("content.xml".to_owned(), content.into_bytes())]));
    let first = route(&named(&s, "L"));
    group(&mut s, &["A", "B"]);
    let now = route(&named(&s, "L"));
    assert!(same(&first, &now), "{first:?} is {now:?}");
    let again = drawn_again(&mut s, &dir, "a group of two shapes with no size");
    let back = route(&named(&again, "L"));
    assert!(first.len() == back.len() && first.iter().zip(&back).all(|(a, b)| near(*a, *b, 1e-4)), "{first:?} is {back:?} in the file opened again");
}

/// The two shapes grouped and the group taken apart, with the connector left on the page.
#[test]
fn a_group_and_an_ungroup_leave_a_connector_to_a_member_where_it_was() {
    nothing_moves(false, &[("grouped", |s| group(s, &["A", "B"])), ("ungrouped", ungroup)]);
}

/// The connector goes into the group with the shapes, whose frame is another than the page's, and comes out of it.
#[test]
fn a_group_and_an_ungroup_leave_a_connector_that_is_a_member_where_it_was() {
    nothing_moves(false, &[("grouped", |s| group(s, &["A", "B", "L"])), ("ungrouped", ungroup)]);
}

/// The group of a file, or a group in a group, taken apart from the outside in.
#[test]
fn a_group_in_a_group_leaves_a_connector_where_it_was() {
    nothing_moves(true, &[("grouped", |s| group(s, &["G", "L"])), ("ungrouped", ungroup), ("the group of the file ungrouped", ungroup)]);
}

/// A member that goes out of the group and comes back, and the connector that joins it.
#[test]
fn a_member_that_comes_or_goes_leaves_a_connector_where_it_was() {
    fn add(s: &mut Session, name: &str) {
        let (group, member) = (ids(s, &["G"])[0], ids(s, &[name]));
        run(s, "shape.add_to_group", json!({ "group": group, "ids": member }));
    }
    nothing_moves(
        true,
        &[
            ("out of the group", |s| {
                let member = ids(s, &["B"]);
                run(s, "shape.remove_from_group", json!({ "ids": member }));
            }),
            ("into the group", |s| add(s, "B")),
            ("the connector into the group", |s| add(s, "L")),
        ],
    );
}

/// Another member moves, so the frame of the group is another: the member that the connector is glued to stays, and so does the connector.
#[test]
fn a_member_that_moves_leaves_a_connector_to_another_where_it_was() {
    for kind in KINDS {
        for off in OFF {
            let what = format!("{kind:?}, {off} cm off");
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &file(kind, off, true, "1.3"));
            let (first, was) = (route(&named(&s, "L")), (pin(&named(&s, "B")), pin(&named(&s, "G"))));
            let moved = ids(&s, &["A"]);
            run(&mut s, "shape.move", json!({ "ids": moved, "dx": 1.0, "dy": -0.5 }));
            assert!(near(pin(&named(&s, "B")), was.0, 1e-6) && !near(pin(&named(&s, "G")), was.1, 0.1), "{what}: the group fits its members");
            let now = route(&named(&s, "L"));
            assert!(same(&first, &now), "{what}: {first:?} is {now:?}");
            drop(drawn_again(&mut s, &dir, &what));
        }
    }
}

/// A copy of the connector and of what it is glued to is drawn as they are: from the page, with the whole group of the shape, and with the shape alone out of its group.
#[test]
fn a_copy_is_drawn_as_what_was_copied() {
    for (in_a_group, copied) in [(false, "B"), (true, "G"), (true, "B")] {
        for version in VERSIONS {
            for kind in KINDS {
                for off in OFF {
                    let what = format!("version {version:?}, {kind:?}, {off} cm off, {copied} copied, in a group {in_a_group}");
                    let dir = Dir::new();
                    let mut s = open_bytes_in(&dir, "a.odg", &file(kind, off, in_a_group, version));
                    let (first, was) = (route(&named(&s, "L")), pin(&named(&s, "B")));
                    let chosen = ids(&s, &[copied, "L"]);
                    run(&mut s, "edit.copy", json!({ "ids": chosen }));
                    run(&mut s, "edit.paste", json!({ "x": 4.0, "y": 5.0 }));
                    let copies: Vec<Placed> =
                        shapes(&s).iter().skip(if in_a_group { 2 } else { 3 }).map(|shape| (Arc::clone(shape), (0.0, 0.0))).collect();
                    let [target, line] = &copies[..] else { panic!("{what}: {} copies", copies.len()) };
                    let target = match target.0.children.iter().next_back() {
                        Some(member) => (Arc::clone(member), inside(target)),
                        None => target.clone(),
                    };
                    let by = (pin(&target).0 - was.0, pin(&target).1 - was.1);
                    let expected: Vec<(f64, f64)> = first.iter().map(|p| (p.0 + by.0, p.1 + by.1)).collect();
                    assert!(by != (0.0, 0.0) && same(&expected, &route(line)), "{what}: {expected:?} is {:?}", route(line));
                    assert!(same(&first, &route(&named(&s, "L"))), "{what}: the original moved");
                    drop(drawn_again(&mut s, &dir, &what));
                }
            }
        }
    }
}

/// A copy of a group that holds the connector and its shapes: no end of it is a place on the page.
#[test]
fn a_copy_of_the_group_of_a_connector_is_drawn_as_the_group() {
    for version in VERSIONS {
        for kind in KINDS {
            for off in OFF {
                let what = format!("version {version:?}, {kind:?}, {off} cm off");
                let dir = Dir::new();
                let mut s = open_bytes_in(&dir, "a.odg", &file(kind, off, false, version));
                let (first, was) = (route(&named(&s, "L")), pin(&named(&s, "B")));
                group(&mut s, &["A", "B", "L"]);
                let chosen = shapes(&s).iter().next().unwrap().id;
                run(&mut s, "edit.copy", json!({ "ids": [chosen] }));
                run(&mut s, "edit.paste", json!({ "x": 4.0, "y": 5.0 }));
                let copy = (Arc::clone(shapes(&s).iter().next_back().unwrap()), (0.0, 0.0));
                let member = |place: usize| (Arc::clone(copy.0.children.get(place).unwrap()), inside(&copy));
                let by = (pin(&member(1)).0 - was.0, pin(&member(1)).1 - was.1);
                let expected: Vec<(f64, f64)> = first.iter().map(|p| (p.0 + by.0, p.1 + by.1)).collect();
                assert!(by != (0.0, 0.0) && same(&expected, &route(&member(2))), "{what}: {expected:?} is {:?}", route(&member(2)));
                drop(drawn_again(&mut s, &dir, &what));
            }
        }
    }
}

/// The end is glued all the same: it goes to its glue with the next move of its shape.
#[test]
fn an_end_beside_its_glue_goes_to_it_when_its_shape_moves() {
    for in_a_group in [false, true] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &file(KINDS[1], 2.0, in_a_group, "1.3"));
        if in_a_group {
            ungroup(&mut s);
        } else {
            group(&mut s, &["A", "B"]);
        }
        let shape = ids(&s, &["B"]);
        run(&mut s, "shape.move", json!({ "ids": shape, "dx": 1.0, "dy": 0.0 }));
        let now = route(&named(&s, "L"));
        let side = at(12.54, 13.0);
        assert!(near(now[now.len() - 1], side, 1e-4), "{now:?} does not end at {side:?}");
        drop(drawn_again(&mut s, &dir, "moved"));
    }
}
