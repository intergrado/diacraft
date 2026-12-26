//! **A connector glued to a point of a drawn arc, a curve or a line of a stencil is glued to it in the saved `.odg`**, as one glued
//! to a drawn line is (`odg_connector_glue.rs`): the shape's element has the point, the connector's end names it, and another program moves the one with the other.
//!
//! A person's steps are taken through the commands: draw, glue, turn or flip, save, open again. The place of a point in the file is worked out here **from the numbers of the markup**: the box of the
//! element on the page, the two ends of a `draw:line` or the frame of a polyline or a path, and the share of it that the `draw:glue-point` says from its middle. The file is read a second time without
//! DiaCraft's data, as another program has it.

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use diacraft_testkit_base::parts::Part;
use serde_json::json;

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::draw::shapes::edit::{drop_shape, id_of as made_id};
use crate::io::formats::odgfile::odg_connector_glue::{P, attr, connector_tag, end_at, glue_points_in, number_of, page_height, points_of, shifted};
use crate::io::formats::odgfile::odg_file::{assert_new_file_clean, assert_saves_again_as_no_edit, save, save_loose};
use crate::io::formats::odgfile::odg_from_vsdx::{cells, page, root_style};
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of, id_of, open_bytes_in, without_ours};
use crate::{blank_session, run};

/// What a connector is glued to: a stroke of the Arc tool and of the Freeform tool, and instances of one-dimensional masters whose elements are a path, a polyline and a line.
const KINDS: [&str; 5] = ["an arc", "a curve", "a bent arrow", "several lines", "a straight arrow"];

/// What a person does to it once the connector is glued.
const EDITS: [&str; 7] = ["nothing", "turn 35", "turn 90", "flip across", "flip down", "flip and turn", "move"];

/// How the drawing reaches the `.odg` that is looked at.
const ROUTES: [&str; 4] = ["a new file", "into the file", "into the file in one session", "by way of .diacraft"];

/// A drawing with a line, an arc or a figure along a line, and a connector whose end is glued to a point of it.
pub(crate) struct Drawn {
    pub(crate) s: Session,
    pub(crate) line: u32,
    pub(crate) connector: u32,
    /// The row of the point.
    pub(crate) row: u32,
}

fn draw(s: &mut Session, tool: &str, points: &[P]) -> u32 {
    made_id(&run(s, "shape.draw", json!({ "page": 1, "tool": tool, "points": points })))
}

fn wave() -> Vec<P> {
    (0..60).map(|i| f64::from(i) * 0.05).map(|x| (1.0 + x, 6.0 + (2.0 * x).sin())).collect()
}

/// The instance of a master of the arrows' stencil on the page.
fn arrow(s: &mut Session, master: &str) -> u32 {
    made_id(&run(s, "shape.drop", json!({ "master": master, "stencil": "arrows", "page": 1, "x": 5.0, "y": 5.0 })))
}

/// The line of `kind` alone, and where the connector is glued to it: a place on it, or a point it has.
pub(crate) fn line_of(s: &mut Session, kind: &str) -> (u32, serde_json::Value) {
    match kind {
        "an arc" => (draw(s, "arc", &[(2.0, 4.0), (6.0, 6.0)]), json!({ "x": 3.6, "y": 5.6 })),
        "a curve" => (draw(s, "freeform", &wave()), json!({ "x": 1.8, "y": 7.0 })),
        "a bent arrow" => (arrow(s, "arrows.arced-line"), json!({ "point": 0 })),
        "several lines" => (arrow(s, "arrows.multi-line"), json!({ "point": 2 })),
        "a straight arrow" => (arrow(s, "arrows.straight-line"), json!({ "point": 1 })),
        other => panic!("a kind: {other}"),
    }
}

/// A connector from `from` whose end is glued to `line` at `place`: its `ID` and the row it is glued to.
pub(crate) fn glue(s: &mut Session, from: u32, line: u32, place: &serde_json::Value) -> (u32, u32) {
    let mut to = place.clone();
    to["id"] = json!(line);
    let made = run(s, "connector.add", json!({ "from": { "id": from }, "to": to }));
    let row = made["end"]["point"].as_u64().unwrap_or_else(|| panic!("glued to a point: {made}"));
    (made_id(&made), u32::try_from(row).unwrap())
}

pub(crate) fn drawn(kind: &str) -> Drawn {
    let mut s = blank_session();
    let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 1.0);
    let (line, place) = line_of(&mut s, kind);
    let (connector, row) = glue(&mut s, from, line, &place);
    Drawn { s, line, connector, row }
}

fn edit(s: &mut Session, line: u32, what: &str) {
    let mut flip = |axis: &str| drop(run(s, "shape.flip", json!({ "ids": [line], "axis": axis })));
    match what {
        "nothing" => {}
        "flip across" => flip("horizontal"),
        "flip down" => flip("vertical"),
        "flip and turn" => {
            flip("horizontal");
            run(s, "shape.rotate", json!({ "ids": [line], "by": 40 }));
        }
        "move" => drop(run(s, "shape.move", json!({ "ids": [line], "dx": 0.75, "dy": -0.5 }))),
        turn => {
            let by: f64 = turn.strip_prefix("turn ").and_then(|d| d.parse().ok()).expect("a turn");
            run(s, "shape.rotate", json!({ "ids": [line], "by": by }));
        }
    }
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    if name.ends_with(".odg") {
        assert_new_file_clean(&saved, name);
    }
}

/// What the check after a save found to differ, as a miss. **The outline of a line that was level when its file was saved is passed over**: the line was a `draw:line`, and a slanted one of a new file is the
/// polyline it draws, whose element holds no two ends. It says nothing of a point or of glue.
fn found_by_the_check(saved: &serde_json::Value) -> Result<(), String> {
    let classes: Vec<&str> = saved["checked"]["classes"].as_array().unwrap().iter().map(|c| c["class"].as_str().unwrap()).collect();
    if classes.iter().all(|class| *class == "geometry") { Ok(()) } else { Err(format!("the check after the save names {classes:?}")) }
}

/// `what` done to the line and the drawing saved by its route: the session as it then is, and the file; the words of a refusal, or of what the check after the last save found.
fn saved(mut d: Drawn, what: &str, route: &str, dir: &Dir) -> Result<(Session, Vec<u8>), String> {
    if route == "a new file" {
        edit(&mut d.s, d.line, what);
        save_as(&mut d.s, dir, "a.odg");
        return Ok((d.s, dir.read("a.odg")));
    }
    save_as(&mut d.s, dir, "a.odg");
    if route != "into the file in one session" {
        d.s = opened(&dir.path("a.odg"));
    }
    if route == "by way of .diacraft" {
        save_as(&mut d.s, dir, "between.diacraft");
        d.s = opened(&dir.path("between.diacraft"));
        edit(&mut d.s, d.line, what);
        let made = d.s.execute("file.save_as", &json!({ "path": dir.path("b.odg") })).map_err(|e| e.to_string())?;
        return found_by_the_check(&made).map(|()| (d.s, dir.read("b.odg")));
    }
    edit(&mut d.s, d.line, what);
    let made = d.s.execute("file.save", &json!({})).map_err(|e| e.to_string())?;
    let clean = made["checked"]["classes"].as_array().is_some_and(Vec::is_empty);
    if clean { Ok((d.s, dir.read("a.odg"))) } else { Err(format!("the check after the save into the file: {}", made["checked"])) }
}

/// The element of `content` whose `draw:id` is `id`, from its start tag to its end tag: a line, a polyline or a path.
pub(crate) fn element<'a>(content: &'a str, id: &str) -> Result<(&'static str, &'a str), String> {
    for tag in ["draw:line", "draw:polyline", "draw:path"] {
        for (at, _) in content.match_indices(&format!("<{tag} ")) {
            let whole = &content[at..at + content[at..].find(&format!("</{tag}>")).expect("its end")];
            if attr(&whole[..whole.find('>').expect("a tag's end")], "draw:id").as_deref() == Some(id) {
                return Ok((tag, whole));
            }
        }
    }
    Err(format!("the connector names {id}, and no line, polyline or path has that id"))
}

/// A length of the file in inches.
pub(crate) fn inches(text: &str) -> f64 {
    let per_inch = if text.ends_with("cm") {
        2.54
    } else if text.ends_with("mm") {
        25.4
    } else {
        assert!(text.ends_with("in"), "a unit the writer writes: {text}");
        1.0
    };
    number_of(text) / per_inch
}

/// Where the glue point `number` of the element is on the page, inches from its top left: its share of the element's box from the middle of it, 10 cm of `svg:x` being the whole width.
fn place_in_markup((tag, whole): (&str, &str), number: u32) -> Result<P, String> {
    let start = &whole[..whole.find('>').expect("a tag's end")];
    let at = |name: &str| inches(&attr(start, name).unwrap_or_else(|| panic!("no {name}: {start}")));
    let (left, top, width, height) = if tag == "draw:line" {
        let ((x1, y1), (x2, y2)) = ((at("svg:x1"), at("svg:y1")), (at("svg:x2"), at("svg:y2")));
        (x1.min(x2), y1.min(y2), (x2 - x1).abs(), (y2 - y1).abs())
    } else {
        (at("svg:x"), at("svg:y"), at("svg:width"), at("svg:height"))
    };
    let points = glue_points_in(whole);
    let (_, (x, y)) = points.iter().find(|p| p.0 == number.to_string()).ok_or_else(|| format!("no glue point {number} in {tag}: {points:?}"))?;
    Ok((left + width * (0.5 + x / 10.0), top + height * (0.5 + y / 10.0)))
}

/// What the end of the connector is glued to in `d`: the shape and the part of it.
pub(crate) fn end_glue(d: &Document, connector: u32) -> Option<(u32, u32)> {
    let ends =
        d.pages.get(0).unwrap().connects.iter().filter(|c| c.from_sheet == connector && c.from_cell.as_deref().is_some_and(|f| f.starts_with("End")));
    ends.map(|c| (c.to_sheet, c.to_part.unwrap_or(0))).next()
}

fn point_of(d: &Document, id: u32, row: u32) -> Result<P, String> {
    let points = points_of(d, id);
    points.iter().find(|p| p.0 == row).map(|p| p.1).ok_or_else(|| format!("shape {id} has no point {row}: {points:?}"))
}

fn near(what: &str, a: P, b: P, within: f64) -> Result<(), String> {
    if (a.0 - b.0).hypot(a.1 - b.1) <= within { Ok(()) } else { Err(format!("{what}: {a:?} for {b:?}")) }
}

/// **The file has the connector on the point of the line**: its end names the line's element and the point four past the row, the point is where the session has it by the numbers of the markup, and
/// so it is for a program that knows nothing of DiaCraft, which has the connector glued to it.
pub(crate) fn holds(s: &Session, bytes: &[u8], (line, connector, row): (u32, u32, u32)) -> Result<(), String> {
    let (d, content) = (s.document().unwrap(), content_of(bytes));
    let name = format!("Connector.{connector}");
    let tag = connector_tag(&content, &name);
    let Some(id) = attr(&tag, "draw:end-shape") else { return Err(format!("the end is free: {tag}")) };
    let number = attr(&tag, "draw:end-glue-point");
    if number != Some((row + 4).to_string()) {
        return Err(format!("the end names the glue point {number:?} for the row {row}"));
    }
    let want = point_of(d, line, row)?;
    let height = page_height(d);
    let markup = place_in_markup(element(&content, &id)?, row + 4)?;
    near("the point in the markup, y up", (markup.0, height - markup.1), want, 1.5e-3)?;
    near("the end in the markup", (inches(&attr(&tag, "svg:x2").unwrap()), height - inches(&attr(&tag, "svg:y2").unwrap())), want, 1.5e-3)?;
    let dir = Dir::new();
    let other = open_bytes_in(&dir, "plain.odg", &without_ours(bytes));
    let d = other.document().unwrap();
    let Some((shape, part)) = end_glue(d, id_of(d, 0, &name)) else { return Err("the end is free without DiaCraft's data".to_owned()) };
    if part != 104 + row {
        return Err(format!("without DiaCraft's data the end is glued to the part {part}"));
    }
    near("the point without DiaCraft's data", point_of(d, shape, 4 + row)?, want, 1.5e-3)
}

/// Every kind of line, every edit and every way of saving: an end glued to a point of a line is glued to that point for another program.
fn a_connector_on_a_point_of_an_arc_or_of_a_stencils_line_is_glued_to_the_point_in_the_file(part: Part) {
    let mut misses = Vec::new();
    let cases = KINDS.into_iter().flat_map(|kind| EDITS.into_iter().flat_map(move |what| ROUTES.map(|route| (kind, what, route))));
    for (kind, what, route) in part.of(cases) {
        let dir = Dir::new();
        let d = drawn(kind);
        let at = (d.line, d.connector, d.row);
        if let Err(why) = saved(d, what, route, &dir).and_then(|(s, bytes)| holds(&s, &bytes, at)) {
            misses.push(format!("{kind}, {what}, {route}: {why}"));
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}
diacraft_testkit_base::in_parts!(a_connector_on_a_point_of_an_arc_or_of_a_stencils_line_is_glued_to_the_point_in_the_file: part_1, part_2, part_3);

/// The rows of connection points a shape has, by number, with their places in its own frame.
fn rows(d: &Document, id: u32) -> Vec<(u32, f64, f64)> {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap());
    let rows = Resolver::new(d).effective_rows(&at, &SectionKey::new("Connection", None)).unwrap_or_default();
    let number = |row: &diacraft_doc::EffectiveRow<'_>, name: &str| {
        let found = row.cells.iter().find(|(cell, _)| cell.as_str() == name);
        found.and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
    };
    rows.iter()
        .map(|row| if let diacraft_doc::RowKey::Ix(ix) = &row.key { (*ix, number(row, "X"), number(row, "Y")) } else { panic!("a numbered row") })
        .collect()
}

/// Read again, the line has the points it had and no others, the end is glued to its row, a move of the line takes the end with it, and a second save is no edit.
#[test]
fn an_arc_with_a_point_reads_back_with_that_point_alone_and_holds_its_connector() {
    for kind in KINDS {
        let dir = Dir::new();
        let Drawn { mut s, line, connector, row } = drawn(kind);
        save_as(&mut s, &dir, "a.odg");
        assert!(
            content_of(&dir.read("a.odg")).contains(&format!("draw:end-glue-point=\"{}\"", row + 4)),
            "{kind}: the end names the point of the line"
        );
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        let mut back = opened(&dir.path("a.odg"));
        let (was, now) = (rows(s.document().unwrap(), line), rows(back.document().unwrap(), line));
        assert_eq!(
            now.iter().map(|r| r.0).collect::<Vec<_>>(),
            was.iter().map(|r| r.0).collect::<Vec<_>>(),
            "{kind}: no standard point beside its own"
        );
        for (a, b) in was.iter().zip(&now) {
            assert!((a.1 - b.1).abs() < 1e-8 && (a.2 - b.2).abs() < 1e-8, "{kind}: {a:?} came back as {b:?}");
        }
        assert_eq!(end_glue(back.document().unwrap(), connector), Some((line, 100 + row)), "{kind}");
        assert_saves_again_as_no_edit(&dir, &mut back, "a.odg");
        let before = end_at(back.document().unwrap(), connector, "End");
        run(&mut back, "shape.move", json!({ "ids": [line], "dx": 0.5, "dy": 0.25 }));
        near("the end after a move", end_at(back.document().unwrap(), connector, "End"), (before.0 + 0.5, before.1 + 0.25), 1e-6)
            .unwrap_or_else(|why| panic!("{kind}: {why}"));
    }
}

/// An arc of a file has no point: a connector glued to it adds one, which the save into the file writes in the arc's element, and a second one stands beside it.
#[test]
fn a_point_added_to_an_arc_of_a_file_is_a_glue_point_of_its_element() {
    for kind in ["an arc", "a curve"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 1.0);
        let (line, place) = line_of(&mut s, kind);
        save_as(&mut s, &dir, "a.odg");
        assert!(!content_of(&dir.read("a.odg")).contains("<draw:glue-point "), "{kind}: no point yet");
        let mut s = opened(&dir.path("a.odg"));
        let (first, row) = glue(&mut s, from, line, &place);
        save(&mut s);
        holds(&s, &dir.read("a.odg"), (line, first, row)).unwrap_or_else(|why| panic!("{kind}, the first point: {why}"));
        let ends = [end_at(s.document().unwrap(), line, "Begin"), end_at(s.document().unwrap(), line, "End")];
        let (second, other) = glue(&mut s, from, line, &json!({ "x": ends[1].0, "y": ends[1].1 }));
        assert_ne!(row, other, "{kind}: another point");
        save(&mut s);
        let bytes = dir.read("a.odg");
        for at in [(line, first, row), (line, second, other)] {
            holds(&s, &bytes, at).unwrap_or_else(|why| panic!("{kind}, two points: {why}"));
        }
        assert_eq!(content_of(&bytes).matches("<draw:glue-point ").count(), 2, "{kind}: one element for each");
        let mut back = opened(&dir.path("a.odg"));
        assert_eq!(rows(back.document().unwrap(), line).len(), 2, "{kind}");
        assert_saves_again_as_no_edit(&dir, &mut back, "a.odg");
    }
}

/// The line put in a group with a rectangle, and the group turned by `degrees`.
fn grouped(s: &mut Session, line: u32, degrees: f64) {
    let beside = drop_shape(s, "legacy.rectangle", 8.0, 2.0);
    let group = made_id(&run(s, "shape.group", json!({ "ids": [line, beside] })));
    if degrees != 0.0 {
        run(s, "shape.rotate", json!({ "ids": [group], "angle": degrees }));
    }
}

/// A straight arrow of a group is written as the line between its ends and an arc as the path it draws, each with its points in the box of its element: a connector on one is glued to it.
#[test]
fn a_connector_on_a_point_of_a_line_in_a_group_is_glued_to_it() {
    let mut misses = Vec::new();
    for kind in ["an arc", "a straight arrow"] {
        for degrees in [0.0, 20.0] {
            let dir = Dir::new();
            let Drawn { mut s, line, connector, row } = drawn(kind);
            grouped(&mut s, line, degrees);
            save_as(&mut s, &dir, "a.odg");
            let mut check = |s: &Session, what: &str| {
                if let Err(why) = holds(s, &dir.read("a.odg"), (line, connector, row)) {
                    misses.push(format!("{kind} in a group turned {degrees}, {what}: {why}"));
                }
            };
            check(&s, "a new file");
            let mut back = opened(&dir.path("a.odg"));
            assert_eq!(end_glue(back.document().unwrap(), connector), Some((line, 100 + row)), "{kind}");
            let group = back.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
            run(&mut back, "shape.move", json!({ "ids": [group], "dx": 0.5, "dy": 0.0 }));
            save(&mut back);
            check(&back, "moved in the file");
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// **A point that the element has no place for leaves the end free** where it is drawn, with its glue in DiaCraft's data: the point beside a level line of a master whose frame has a height. The other
/// point of that line is named.
#[test]
fn an_end_on_a_point_the_element_cannot_say_is_free_and_stays_glued_in_diacraft() {
    let dir = Dir::new();
    let (mut s, connectors) = rail_with_connectors(&dir, ((2.0, 5.0), (6.0, 5.0)));
    save_as(&mut s, &dir, "b.odg");
    let bytes = dir.read("b.odg");
    holds(&s, &bytes, (1, connectors[0].0, 0)).unwrap_or_else(|why| panic!("the point on the line: {why}"));
    let tag = connector_tag(&content_of(&bytes), &format!("Connector.{}", connectors[1].0));
    assert_eq!((attr(&tag, "draw:end-shape"), attr(&tag, "draw:end-glue-point")), (None, None), "the point beside it: {tag}");
    let back = opened(&dir.path("b.odg"));
    for (connector, row) in connectors {
        assert_eq!(end_glue(back.document().unwrap(), connector), Some((1, 100 + row)), "the point {row}");
    }
}

/// **An arc of a stencil that is flipped over the line between its ends** keeps both ends, and its outline is another all the same: the save into its file writes the outline again.
#[test]
fn an_arc_flipped_over_the_line_of_its_ends_is_saved_into_its_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    let line = arrow(&mut s, "arrows.arced-line");
    save_as(&mut s, &dir, "a.odg");
    let path = |bytes: &[u8]| {
        let content = content_of(bytes);
        let at = content.find("<draw:path ").expect("an arc is a path");
        attr(&content[at..at + content[at..].find('>').unwrap()], "svg:d").expect("its data")
    };
    let before = path(&dir.read("a.odg"));
    let mut s = opened(&dir.path("a.odg"));
    let ends = |s: &Session| [end_at(s.document().unwrap(), line, "Begin"), end_at(s.document().unwrap(), line, "End")];
    let was = ends(&s);
    run(&mut s, "shape.flip", json!({ "ids": [line], "axis": "vertical" }));
    assert_eq!(ends(&s), was, "the ends stay");
    save(&mut s);
    assert_ne!(path(&dir.read("a.odg")), before, "the arc bows the other way");
    assert_eq!(save_loose(&mut s)["edited"], false, "a second save is no edit");
    let back = opened(&dir.path("a.odg"));
    let flipped = back.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert_eq!(flipped.sheet.cell("FlipY").and_then(|c| c.value.as_ref()?.number()), Some(1.0), "read again, it is the flipped arc");
    assert!(flipped.master.is_some(), "of its master");
}

/// A drawing with `kind` saved, and its file as another program leaves it that moved the line an inch to the right, the connector's end with it: the file, the connector's name, the row it is glued to and
/// where the point was.
fn moved_elsewhere(kind: &str) -> (Vec<u8>, String, u32, P) {
    let dir = Dir::new();
    let Drawn { mut s, line, connector, row } = drawn(kind);
    save_as(&mut s, &dir, "a.odg");
    let was = point_of(s.document().unwrap(), line, row).unwrap();
    let (bytes, name) = (dir.read("a.odg"), format!("Connector.{connector}"));
    let content = content_of(&bytes);
    let end = connector_tag(&content, &name);
    let (_, whole) = element(&content, &attr(&end, "draw:end-shape").unwrap()).unwrap();
    let path = &whole[..whole.find('>').unwrap()];
    let moved = content.replacen(path, &shifted(path, &["svg:x"], 1.0), 1).replacen(&end, &shifted(&end, &["svg:x2"], 1.0), 1);
    (with_content(&bytes, &moved), name, row, was)
}

/// **Another program moved the arc**: the arc is then the path the file says, its point is the one its element has, and the connector stays glued to it.
#[test]
fn an_arc_that_another_program_moved_keeps_its_connector_on_its_point() {
    for kind in ["an arc", "a curve"] {
        let dir = Dir::new();
        let (moved, name, row, want) = moved_elsewhere(kind);
        for (what, bytes, part) in [("with DiaCraft's data", moved.clone(), 100 + row), ("without it", without_ours(&moved), 104 + row)] {
            let other = open_bytes_in(&dir, "moved.odg", &bytes);
            let d = other.document().unwrap();
            let (shape, found) = end_glue(d, id_of(d, 0, &name)).unwrap_or_else(|| panic!("{kind}, {what}: the end is free"));
            assert_eq!(found, part, "{kind}, {what}");
            near("the point moved with it", point_of(d, shape, part - 100).unwrap(), (want.0 + 1.0, want.1), 1.5e-3)
                .unwrap_or_else(|why| panic!("{kind}, {what}: {why}"));
        }
    }
}

/// Such a path is turned and saved into its file: its point is an element of its own and no standard point, which no element could place, so the save is made and the point is where the drawing has it.
#[test]
fn an_arc_that_another_program_moved_can_be_turned_and_saved() {
    let dir = Dir::new();
    let (moved, name, row, _) = moved_elsewhere("an arc");
    let mut s = open_bytes_in(&dir, "moved.odg", &moved);
    let shape = end_glue(s.document().unwrap(), id_of(s.document().unwrap(), 0, &name)).expect("glued").0;
    run(&mut s, "shape.rotate", json!({ "ids": [shape], "by": 30 }));
    save(&mut s);
    let want = point_of(s.document().unwrap(), shape, row).unwrap();
    for (what, bytes, part) in
        [("read again", dir.read("moved.odg"), 100 + row), ("without DiaCraft's data", without_ours(&dir.read("moved.odg")), 104 + row)]
    {
        let other = open_bytes_in(&dir, "other.odg", &bytes);
        let d = other.document().unwrap();
        let (shape, found) = end_glue(d, id_of(d, 0, &name)).unwrap_or_else(|| panic!("{what}: the end is free"));
        assert_eq!(found, part, "{what}");
        near("the point", point_of(d, shape, part - 100).unwrap(), want, 1.5e-3).unwrap_or_else(|why| panic!("{what}: {why}"));
    }
}

/// A line of a master from `a` to `b`, whose frame is a quarter of an inch high with the ends at the bottom of it (`LocPinY` is a formula of `Height`), with a point a quarter along it and one three quarters
/// along, a quarter of an inch beside it.
fn rail((a, b): (P, P)) -> Vec<u8> {
    let length = (b.0 - a.0).hypot(b.1 - a.1);
    let frame = [
        ("PinX", f64::midpoint(a.0, b.0), "(BeginX+EndX)/2"),
        ("PinY", f64::midpoint(a.1, b.1), "(BeginY+EndY)/2"),
        ("Width", length, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", 0.25, ""),
        ("LocPinX", length / 2.0, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0"),
        ("Angle", (b.1 - a.1).atan2(b.0 - a.0), "ATAN2(EndY-BeginY,EndX-BeginX)"),
        ("BeginX", a.0, ""),
        ("BeginY", a.1, ""),
        ("EndX", b.0, ""),
        ("EndY", b.1, ""),
    ];
    let outline = format!(
        concat!(
            r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
            r#"<Row T="LineTo" IX="2"><Cell N="X" V="{0}" F="Width*1"/><Cell N="Y" V="0"/></Row></Section>"#,
            r#"<Section N="Connection"><Row T="Connection" IX="0"><Cell N="X" V="{1}" F="Width*0.25"/><Cell N="Y" V="0" F="Height*0"/></Row>"#,
            r#"<Row T="Connection" IX="1"><Cell N="X" V="{2}" F="Width*0.75"/><Cell N="Y" V="0.25" F="Height*1"/></Row></Section>"#
        ),
        length,
        length * 0.25,
        length * 0.75
    );
    let master = format!(r#"<Shape ID="5" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{outline}</Shape>"#, cells(&frame));
    let inherited = frame.map(|(name, value, formula)| (name, value, if formula.is_empty() { "" } else { "Inh" }));
    let instance = format!(r#"<Shape ID="1" Type="Shape" Master="1">{}</Shape>"#, cells(&inherited));
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Rail").shapes(&master)).page(page("", &instance)).build()
}

/// The drawing of [`rail`] with a connector glued to each of its two points: the connectors with the rows they are glued to.
fn rail_with_connectors(dir: &Dir, ends: (P, P)) -> (Session, Vec<(u32, u32)>) {
    dir.write("rail.vsdx", &rail(ends));
    let mut s = opened(&dir.path("rail.vsdx"));
    let connectors = (0..2)
        .map(|row| {
            let made = run(&mut s, "connector.add", json!({ "from": { "x": 1.0, "y": 1.0 + f64::from(row) }, "to": { "id": 1, "point": row } }));
            (made_id(&made), row)
        })
        .collect();
    (s, connectors)
}

/// The two points stand where the drawing shows them, in DiaCraft and by the numbers of the markup, however high the frame of the line is and wherever its pin stands in it.
#[test]
fn the_points_of_a_line_whose_frame_has_a_height_are_where_the_drawing_shows_them() {
    let dir = Dir::new();
    let (mut s, connectors) = rail_with_connectors(&dir, ((2.0, 4.0), (6.0, 7.0)));
    let places = points_of(s.document().unwrap(), 1);
    assert_eq!(places.len(), 2, "{places:?}");
    for (place, want) in places.iter().zip([(3.0, 4.75), (4.85, 6.45)]) {
        near("the drawing's own place", place.1, want, 1e-6).unwrap();
    }
    save_as(&mut s, &dir, "a.odg");
    let bytes = dir.read("a.odg");
    for (connector, row) in connectors {
        holds(&s, &bytes, (1, connector, row)).unwrap_or_else(|why| panic!("the point {row}: {why}"));
    }
    let back = opened(&dir.path("a.odg"));
    for (now, was) in points_of(back.document().unwrap(), 1).iter().zip(&places) {
        near("read again", now.1, was.1, 1e-6).unwrap();
    }
}

/// Writes the files a person opens in LibreOffice into the folder `LINEGLUE_OUT` names, with a table of where the end of the connector of each is (centimetres from the page's top left): an arc turned
/// after the connector was glued, saved as a new file, and the lines of a stencil flipped and saved into the file.
#[test]
#[ignore = "writes files for a look in LibreOffice"]
fn write_the_glued_lines_for_libreoffice() {
    let out = std::path::PathBuf::from(std::env::var("LINEGLUE_OUT").expect("LINEGLUE_OUT names a folder"));
    let mut table = String::from("file\tend_x_cm\tend_y_cm\n");
    for (name, kind, what, route) in
        [("arc-turned.odg", "an arc", "turn 35", "a new file"), ("stencil-lines-flipped.odg", "several lines", "flip and turn", "into the file")]
    {
        let dir = Dir::new();
        let d = drawn(kind);
        let at = (d.line, d.connector, d.row);
        let (s, bytes) = saved(d, what, route, &dir).unwrap_or_else(|why| panic!("{name}: {why}"));
        holds(&s, &bytes, at).unwrap_or_else(|why| panic!("{name}: {why}"));
        std::fs::write(out.join(name), &bytes).expect("the file");
        let d = s.document().unwrap();
        let end = end_at(d, at.1, "End");
        table.push_str(&format!("{name}\t{:.4}\t{:.4}\n", end.0 * 2.54, (page_height(d) - end.1) * 2.54));
    }
    std::fs::write(out.join("expected-ends.tsv"), table).expect("the table");
}
