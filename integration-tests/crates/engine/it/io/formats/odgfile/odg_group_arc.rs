//! **An arc, a curve or a bent arrow in a group is written as what it draws**, as one of the page is: a `draw:path` in the page's coordinates, at every depth of groups, turned and
//! flipped as the groups round it are. Another program draws the figure and not the line between its ends, and has a connector's end on the point it is glued to.
//!
//! The place of the path is worked out here from the numbers of the markup alone, and the place of the figure from the cells of the shape and of the groups round it. The file is read again with DiaCraft's data
//! and without it, and saved again.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, EffectiveRow, Owner, Resolver, SectionKey, Shape, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::draw::shapes::edit::{drop_shape, id_of as made_id};
use crate::io::formats::odgfile::odg_connector_glue::{P, attr, connector_tag, page_height, shifted};
use crate::io::formats::odgfile::odg_file::{assert_new_file_clean, assert_saves_again_as_no_edit, save, save_loose};
use crate::io::formats::odgfile::odg_line_glue::{Drawn, drawn, element, end_glue, glue, holds, inches, line_of};
use crate::io::formats::odgfile::odg_poly1d_arcs::assert_markup_draws_as_the_session;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of};
use crate::{blank_session, run};

/// Where the figure is: in a group with a rectangle, in such a group in another, and in one that is turned in another.
const PLACES: [&str; 3] = ["a group", "a group in a group", "a turned group in a group"];

/// What a person does to the outermost group.
const EDITS: [&str; 8] = ["nothing", "move", "size", "turn 90", "turn 30", "flip across", "flip down", "flip and turn"];

/// How the drawing reaches the file that is looked at.
const ROUTES: [&str; 4] = ["a new file", "into the file", "into the file in one session", "by way of .diacraft"];

/// The cells that say where a shape stands, how large it is and how it is turned.
const POSE: [&str; 13] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// Puts `line` in a group with a rectangle, as `place` says: the outermost group.
fn grouped(s: &mut Session, line: u32, place: &str) -> u32 {
    let mut with_a_rectangle = |member: u32, (x, y): P| {
        let beside = drop_shape(s, "legacy.rectangle", x, y);
        made_id(&run(s, "shape.group", json!({ "ids": [member, beside] })))
    };
    let inner = with_a_rectangle(line, (7.0, 3.0));
    if place == "a group" {
        return inner;
    }
    if place == "a turned group in a group" {
        run(s, "shape.rotate", json!({ "ids": [inner], "by": 30 }));
    }
    let beside = drop_shape(s, "legacy.rectangle", 2.0, 9.0);
    made_id(&run(s, "shape.group", json!({ "ids": [inner, beside] })))
}

fn edit(s: &mut Session, group: u32, what: &str) {
    match what {
        "nothing" => {}
        "move" => drop(run(s, "shape.move", json!({ "ids": [group], "dx": 0.37, "dy": -0.21 }))),
        "size" => {
            let n = |name: &str| number(s.document().unwrap(), group, name);
            let (left, bottom) = (n("PinX") - n("LocPinX"), n("PinY") - n("LocPinY"));
            let size = json!({ "id": group, "x": left, "y": bottom, "width": n("Width") * 0.75, "height": n("Height") * 1.1 });
            run(s, "shape.resize", size);
        }
        "flip across" => drop(run(s, "shape.flip", json!({ "ids": [group], "axis": "horizontal" }))),
        "flip down" => drop(run(s, "shape.flip", json!({ "ids": [group], "axis": "vertical" }))),
        "flip and turn" => {
            run(s, "shape.flip", json!({ "ids": [group], "axis": "horizontal" }));
            run(s, "shape.rotate", json!({ "ids": [group], "by": 40 }));
        }
        turn => {
            let by: f64 = turn.strip_prefix("turn ").and_then(|d| d.parse().ok()).expect("a turn");
            run(s, "shape.rotate", json!({ "ids": [group], "by": by }));
        }
    }
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    if name.ends_with(".odg") {
        assert_new_file_clean(&saved, name);
    }
}

/// The group of the page's top level.
fn outermost(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).expect("a group").id
}

/// Saves into the file: the words of a refusal, or of what the check after the save found.
fn saved_into(s: &mut Session) -> Result<(), String> {
    let made = s.execute("file.save", &json!({})).map_err(|e| e.to_string())?;
    let clean = made["checked"]["classes"].as_array().is_some_and(Vec::is_empty);
    if clean { Ok(()) } else { Err(format!("the check after the save: {}", made["checked"])) }
}

/// `what` done to the outermost group and the drawing saved by its route: the session as it then is, and the name of the file.
fn saved(mut s: Session, group: u32, (what, route): (&str, &str), dir: &Dir) -> Result<(Session, &'static str), String> {
    if route == "a new file" {
        edit(&mut s, group, what);
        save_as(&mut s, dir, "a.odg");
        return Ok((s, "a.odg"));
    }
    save_as(&mut s, dir, "a.odg");
    if route == "into the file" {
        s = opened(&dir.path("a.odg"));
    }
    if route == "by way of .diacraft" {
        save_as(&mut opened(&dir.path("a.odg")), dir, "between.diacraft");
        s = opened(&dir.path("between.diacraft"));
        let group = outermost(&s);
        edit(&mut s, group, what);
        save_as(&mut s, dir, "b.odg");
        return Ok((s, "b.odg"));
    }
    let group = outermost(&s);
    edit(&mut s, group, what);
    saved_into(&mut s).map(|()| (s, "a.odg"))
}

/// The number the cell `name` of the shape `id` holds, its own or its master's: 0 for none.
fn number(d: &Document, id: u32, name: &str) -> f64 {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap_or_else(|| panic!("no shape {id}")));
    Resolver::new(d).resolve(&at, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The first and the last place of the outline of the shape `id` on the page, by its cells and those of the groups round it, `to_page` taking a place of the list `shapes` to the page. (Those of an arc are its two
/// ends. A bent arrow of the stencil is drawn beside the line of its ends.)
fn ends_on_page(d: &Document, shapes: &[&Shape], id: u32, to_page: &dyn Fn(P) -> P) -> Option<[P; 2]> {
    shapes.iter().find_map(|shape| {
        let n = |name: &str| number(d, shape.id, name);
        let (sin, cos) = n("Angle").sin_cos();
        let side = |flip: &str| if n(flip) == 1.0 { -1.0 } else { 1.0 };
        let map = |(x, y): P| {
            let (u, v) = ((x - n("LocPinX")) * side("FlipX"), (y - n("LocPinY")) * side("FlipY"));
            to_page((n("PinX") + u * cos - v * sin, n("PinY") + u * sin + v * cos))
        };
        if shape.id == id {
            let rows = rows(d, id);
            let place = |row: Option<&Vec<f64>>| row.map(|cells| map((cells[0], cells[1])));
            return place(rows.first()).zip(place(rows.last())).map(|(first, last)| [first, last]);
        }
        let members: Vec<&Shape> = shape.children.iter().map(|m| &**m).collect();
        ends_on_page(d, &members, id, &map)
    })
}

fn ends_of(d: &Document, id: u32) -> [P; 2] {
    let shapes: Vec<&Shape> = d.pages.get(0).unwrap().shapes.iter().map(|x| &**x).collect();
    ends_on_page(d, &shapes, id, &|p| p).expect("the line")
}

/// The start tag of the element of the shape that a connector's end names in `content`, and the element's name.
fn element_of(content: &str, connector: u32) -> Result<(&'static str, String), String> {
    let end = connector_tag(content, &format!("Connector.{connector}"));
    let id = attr(&end, "draw:end-shape").ok_or_else(|| format!("the end is free: {end}"))?;
    let (tag, whole) = element(content, &id)?;
    Ok((tag, whole[..whole.find('>').expect("a tag's end")].to_owned()))
}

/// The first and the last point of a path or a polyline on the page, inches from its top left: a place in its view box taken to its box.
fn ends_in_markup(start: &str) -> [P; 2] {
    let at = |name: &str| attr(start, name).unwrap_or_else(|| panic!("no {name}: {start}"));
    let numbers = |text: &str| -> Vec<f64> { text.split([' ', ',']).filter_map(|word| word.parse().ok()).collect() };
    let data = numbers(&attr(start, "svg:d").unwrap_or_else(|| at("draw:points")));
    let view = numbers(&at("svg:viewBox"));
    let place = |x: f64, y: f64| {
        let side = |from: &str, size: &str, share: f64| inches(&at(from)) + inches(&at(size)) * share;
        (side("svg:x", "svg:width", x / view[2]), side("svg:y", "svg:height", y / view[3]))
    };
    [place(data[0], data[1]), place(data[data.len() - 2], data[data.len() - 1])]
}

/// **The element is the outline of the figure**, in a group, and runs from the one end of the figure to the other where the page has them.
fn is_drawn_as_it_is(s: &Session, content: &str, (line, connector): (u32, u32)) -> Result<(), String> {
    let (tag, start) = element_of(content, connector)?;
    if tag != "draw:path" {
        return Err(format!("the figure is a {tag}"));
    }
    let before = &content[..content.find(&start).expect("the element")];
    if before.matches("<draw:g>").count() + before.matches("<draw:g ").count() <= before.matches("</draw:g>").count() {
        return Err("the path is in no group".to_owned());
    }
    let d = s.document().unwrap();
    let height = page_height(d);
    for (which, (want, found)) in ["begin", "end"].iter().zip(ends_of(d, line).into_iter().zip(ends_in_markup(&start))) {
        if (want.0 - found.0).hypot(want.1 - (height - found.1)) > 1e-3 {
            return Err(format!("the {which} is at {found:?} from the top left, for {want:?}"));
        }
    }
    Ok(())
}

/// The numbers of each row of the first outline of the shape `id`, its own or its master's: the place it goes to first.
fn rows(d: &Document, id: u32) -> Vec<Vec<f64>> {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap());
    let rows = Resolver::new(d).effective_rows(&at, &SectionKey::new("Geometry", Some(0))).unwrap_or_default();
    let cell = |row: &EffectiveRow<'_>, name: &str| {
        let (_, found) = row.cells.iter().find(|(cell, _)| cell.as_str() == name)?;
        found.value.cell?.value.as_ref()?.number()
    };
    rows.iter().map(|row| ["X", "Y", "A", "B", "C", "D"].iter().filter_map(|name| cell(row, name)).collect()).collect()
}

/// The numbers of the pose of each shape of the page and of its outline, by the shape's `ID`.
fn numbers(d: &Document) -> BTreeMap<u32, Vec<f64>> {
    let mut left: Vec<&Shape> = d.pages.get(0).unwrap().shapes.iter().map(|x| &**x).collect();
    let mut found = BTreeMap::new();
    while let Some(shape) = left.pop() {
        found.insert(shape.id, POSE.iter().map(|name| number(d, shape.id, name)).chain(rows(d, shape.id).concat()).collect());
        left.extend(shape.children.iter().map(|m| &**m));
    }
    found
}

/// Whether two drawings have the same shapes at the same places, with the same outlines.
fn same(was: &Document, now: &Document) -> Result<(), String> {
    let (was, now) = (numbers(was), numbers(now));
    if was.keys().ne(now.keys()) {
        return Err(format!("other shapes: {:?} for {:?}", now.keys(), was.keys()));
    }
    for (id, all) in &was {
        let other = &now[id];
        if all.len() != other.len() || all.iter().zip(other).any(|(a, b)| (a - b).abs() > 1e-6) {
            return Err(format!("shape {id} is {other:?} for {all:?}"));
        }
    }
    Ok(())
}

/// A save of a drawing with no edit leaves the file `name` with the bytes it has: what the save said, where it does not.
fn saves_as_no_edit(s: &mut Session, dir: &Dir, (name, bytes): (&str, &[u8])) -> Result<(), String> {
    let said = save_loose(s);
    if said["edited"] == false && dir.read(name) == bytes { Ok(()) } else { Err(said.to_string()) }
}

/// The file `name` holds the drawing of `s`, whose figure is `at`: for another program, for DiaCraft, and for a second save by either session.
fn is_whole(s: &mut Session, dir: &Dir, name: &str, at: (u32, u32, u32)) -> Result<(), String> {
    let bytes = dir.read(name);
    is_drawn_as_it_is(s, &content_of(&bytes), (at.0, at.1))?;
    holds(s, &bytes, at)?;
    saves_as_no_edit(s, dir, (name, &bytes)).map_err(|said| format!("a second save of the session is an edit: {said}"))?;
    // (Another file with the same bytes: a session does not save over a file that another has written since, and `s` may go on.)
    let again = format!("again-{name}");
    std::fs::write(dir.path(&again), &bytes).unwrap();
    let mut back = opened(&dir.path(&again));
    same(s.document().unwrap(), back.document().unwrap()).map_err(|why| format!("read again: {why}"))?;
    if end_glue(back.document().unwrap(), at.1) != Some((at.0, 100 + at.2)) {
        return Err("read again, the end is not glued to the point".to_owned());
    }
    saves_as_no_edit(&mut back, dir, (&again, &bytes)).map_err(|said| format!("a save of the file read again is an edit: {said}"))
}

/// Every place, every edit of the group and every way of saving, for the figure `kind`. (A group in a group is saved as a new file and into its file.)
fn assert_whole(kind: &str) {
    let mut misses = Vec::new();
    for place in PLACES {
        for what in EDITS {
            for route in ROUTES.into_iter().take(if place == "a group" { 4 } else { 2 }) {
                let dir = Dir::new();
                let Drawn { mut s, line, connector, row } = drawn(kind);
                let group = grouped(&mut s, line, place);
                let made = saved(s, group, (what, route), &dir).and_then(|(mut s, name)| is_whole(&mut s, &dir, name, (line, connector, row)));
                if let Err(why) = made {
                    misses.push(format!("{kind} in {place}, {what}, {route}: {why}"));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

#[test]
fn an_arc_in_a_group_is_the_arc_in_the_file() {
    assert_whole("an arc");
}

#[test]
fn a_freehand_curve_in_a_group_is_the_curve_in_the_file() {
    assert_whole("a curve");
}

#[test]
fn a_bent_arrow_of_a_stencil_in_a_group_is_the_arrow_in_the_file() {
    assert_whole("a bent arrow");
}

/// The standard markup alone draws what the session draws, pixel by pixel.
#[test]
fn the_markup_of_a_figure_in_a_group_draws_what_the_drawing_shows() {
    for (kind, what) in [("an arc", "turn 30"), ("a curve", "flip down"), ("a bent arrow", "flip and turn")] {
        let dir = Dir::new();
        let mut s = blank_session();
        let (line, _) = line_of(&mut s, kind);
        let group = grouped(&mut s, line, "a turned group in a group");
        edit(&mut s, group, what);
        save_as(&mut s, &dir, "a.odg");
        let bytes = dir.read("a.odg");
        assert!(content_of(&bytes).contains("<draw:path "), "{kind}: a path");
        assert_markup_draws_as_the_session(&s, &bytes, kind);
    }
}

/// **The top of an arc that bows over its level ends** is a point of the arc in a group too: the element between its ends had no place for it, and the outline has.
#[test]
fn a_connector_on_the_top_of_a_level_arc_in_a_group_is_glued_to_it_in_the_file() {
    let mut s = blank_session();
    let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 1.0);
    let line = made_id(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "arc", "points": [(2.0, 5.0), (6.0, 7.0)] })));
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": line, "cell": "EndY", "formula": "5 in" }));
    let mut number = |cell: &str| run(&mut s, "sheet.cell", json!({ "page": 1, "id": line, "cell": cell }))["value"].as_f64().unwrap();
    let top = (number("BeginX") + number("Geometry1.A2"), number("BeginY") + number("Geometry1.B2"));
    assert!(top.1 > 5.5, "the arc bows over its level ends: {top:?}");
    let (connector, row) = glue(&mut s, from, line, &json!({ "x": top.0, "y": top.1 }));
    grouped(&mut s, line, "a group");
    let dir = Dir::new();
    save_as(&mut s, &dir, "a.odg");
    is_whole(&mut s, &dir, "a.odg", (line, connector, row)).unwrap_or_else(|why| panic!("{why}"));
}

/// The element of the figure in the file `name`, from its start tag to its end tag.
fn whole_element(dir: &Dir, name: &str, connector: u32) -> String {
    let content = content_of(&dir.read(name));
    let (tag, start) = element_of(&content, connector).unwrap();
    let from = content.find(&start).unwrap();
    content[from..from + content[from..].find(&format!("</{tag}>")).unwrap()].to_owned()
}

/// The rectangle beside the figure in its group.
fn beside(s: &Session, line: u32) -> u32 {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let group = page.shapes.iter().find(|x| x.children.iter().any(|m| m.id == line)).expect("the group");
    group.children.iter().find(|m| m.id != line).expect("the rectangle").id
}

/// An edit of another member leaves the element of the figure as it is, byte for byte, though the group is another box then and the figure is measured from another corner of it.
#[test]
fn an_edit_of_another_member_leaves_the_path_of_the_figure() {
    for kind in ["an arc", "a curve", "a bent arrow"] {
        for what in ["a fill", "a move"] {
            let dir = Dir::new();
            let Drawn { mut s, line, connector, row } = drawn(kind);
            grouped(&mut s, line, "a group");
            save_as(&mut s, &dir, "a.odg");
            let was = whole_element(&dir, "a.odg", connector);
            let mut s = opened(&dir.path("a.odg"));
            let other = beside(&s, line);
            match what {
                "a fill" => run(&mut s, "shape.format", json!({ "ids": [other], "fill": "#00ff00" })),
                _ => run(&mut s, "shape.move", json!({ "ids": [other], "dx": -8.0, "dy": -2.5 })),
            };
            saved_into(&mut s).unwrap_or_else(|why| panic!("{kind}, {what}: {why}"));
            assert_eq!(whole_element(&dir, "a.odg", connector), was, "{kind}, {what}");
            is_whole(&mut s, &dir, "a.odg", (line, connector, row)).unwrap_or_else(|why| panic!("{kind}, {what}: {why}"));
        }
    }
}

/// `content` with the element of the figure as a file of DiaCraft 0.3.0 has it: the line between its two ends, `ends` on the page, whose data holds no cell that the two ends say.
fn with_the_old_line(content: &str, connector: u32, ends: [P; 2], height: f64) -> String {
    let (tag, start) = element_of(content, connector).unwrap();
    if tag == "draw:line" {
        return content.to_owned();
    }
    let at = |name: &str| attr(&start, name).unwrap();
    let [(x1, y1), (x2, y2)] = ends.map(|(x, y)| (x * 25.4, (height - y) * 25.4));
    let line = format!(
        r#"<draw:line draw:style-name="{}" draw:text-style-name="{}" draw:layer="layout" xml:id="{2}" draw:id="{2}" svg:x1="{x1}mm" svg:y1="{y1}mm" svg:x2="{x2}mm" svg:y2="{y2}mm""#,
        at("draw:style-name"),
        at("draw:text-style-name"),
        at("draw:id")
    );
    let from = content.find(&start).unwrap();
    let to = from + content[from..].find(&format!("</{tag}>")).unwrap();
    let inside = content[from + start.len()..to].to_owned();
    let mut old = format!("{}{line}{inside}</draw:line>{}", &content[..from], &content[to + tag.len() + 3..]);
    let style = old.find(&format!("style:name=\"{}\"", at("draw:style-name"))).unwrap();
    for name in ["PinX", "PinY", "Width", "LocPinX", "Angle", "BeginX", "BeginY", "EndX", "EndY"] {
        let cell = style + old[style..].find(&format!("&lt;Cell N=&quot;{name}&quot;")).unwrap();
        let end = cell + old[cell..].find("/>").unwrap() + 2;
        old.replace_range(cell..end, "");
    }
    let stamp = " diacraft:fp-s-Geometry-0=\"";
    let from = style + old[style..].find(stamp).unwrap();
    let end = from + stamp.len() + old[from + stamp.len()..].find('"').unwrap() + 1;
    old.replace_range(from..end, "");
    old
}

/// **A file whose group holds the line between the ends of an arc**, as DiaCraft wrote it before: the line stays while the arc is as it was, and an edit of the arc gives it the path.
#[test]
fn an_old_line_of_an_arc_in_a_group_becomes_the_path_when_the_arc_is_edited() {
    let mut misses = Vec::new();
    for what in ["another member", "its colour", "its end", "the group moved", "the group turned"] {
        let dir = Dir::new();
        let Drawn { mut s, line, connector, row } = drawn("an arc");
        grouped(&mut s, line, "a group");
        save_as(&mut s, &dir, "new.odg");
        let bytes = dir.read("new.odg");
        let ends = ends_of(s.document().unwrap(), line);
        let old = with_the_old_line(&content_of(&bytes), connector, ends, page_height(s.document().unwrap()));
        let mut s = opened(&dir.write("a.odg", &with_content(&bytes, &old)));
        same(opened(&dir.path("new.odg")).document().unwrap(), s.document().unwrap())
            .unwrap_or_else(|why| panic!("the old file is the same drawing: {why}"));
        let (other, group) = (beside(&s, line), outermost(&s));
        let expected = if what == "another member" { "draw:line" } else { "draw:path" };
        match what {
            "another member" => run(&mut s, "shape.format", json!({ "ids": [other], "fill": "#00ff00" })),
            "its colour" => run(&mut s, "shape.format", json!({ "ids": [line], "line": "#cc0000" })),
            "its end" => run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": line, "cell": "EndX", "formula": "4.5 in" })),
            "the group moved" => run(&mut s, "shape.move", json!({ "ids": [group], "dx": 0.5, "dy": 0.25 })),
            _ => run(&mut s, "shape.rotate", json!({ "ids": [group], "by": 30 })),
        };
        let made = saved_into(&mut s).and_then(|()| element_of(&content_of(&dir.read("a.odg")), connector)).and_then(|(tag, _)| {
            if tag != expected {
                return Err(format!("the arc is a {tag}"));
            }
            if tag == "draw:line" {
                holds(&s, &dir.read("a.odg"), (line, connector, row))
            } else {
                is_whole(&mut s, &dir, "a.odg", (line, connector, row))
            }
        });
        if let Err(why) = made {
            misses.push(format!("{what}: {why}"));
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// A figure of the file that goes into a group, one that is put into a group and turned with it, and one that comes out of its group again keep a path.
#[test]
fn a_figure_that_goes_into_a_group_of_the_file_or_out_of_it_stays_a_path() {
    let mut misses = Vec::new();
    for kind in ["an arc", "a curve", "a bent arrow"] {
        for turn in [0.0, 30.0, 90.0] {
            let dir = Dir::new();
            let Drawn { mut s, line, connector, row } = drawn(kind);
            let other = drop_shape(&mut s, "legacy.rectangle", 7.0, 3.0);
            // (A turn that takes the outline past the box of its two ends.)
            run(&mut s, "shape.rotate", json!({ "ids": [line], "by": 40 }));
            save_as(&mut s, &dir, "a.odg");
            let mut s = opened(&dir.path("a.odg"));
            let group = made_id(&run(&mut s, "shape.group", json!({ "ids": [line, other] })));
            if turn != 0.0 {
                run(&mut s, "shape.rotate", json!({ "ids": [group], "by": turn }));
            }
            let mut made = saved_into(&mut s).and_then(|()| is_whole(&mut s, &dir, "a.odg", (line, connector, row)));
            if made.is_ok() {
                run(&mut s, "shape.ungroup", json!({ "ids": [group] }));
                made = saved_into(&mut s).and_then(|()| holds(&s, &dir.read("a.odg"), (line, connector, row))).and_then(|()| {
                    let (tag, _) = element_of(&content_of(&dir.read("a.odg")), connector)?;
                    if tag == "draw:path" {
                        same(s.document().unwrap(), opened(&dir.path("a.odg")).document().unwrap())
                    } else {
                        Err(format!("out of the group it is a {tag}"))
                    }
                });
            }
            if let Err(why) = made {
                misses.push(format!("{kind}, turned {turn}: {why}"));
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// A flat drawing holds the same path, and its groups come back as they were.
#[test]
fn a_figure_in_a_group_of_a_flat_drawing_is_a_path() {
    for what in ["nothing", "turn 30", "flip across"] {
        let dir = Dir::new();
        let mut s = opened(&dir.write("a.fodg", Drawing::new().page("").flat_xml(DRAWING).as_bytes()));
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let line = made_id(&run(&mut s, "shape.draw", json!({ "page": page, "tool": "arc", "points": [(2.0, 4.0), (6.0, 6.0)] })));
        let other = made_id(&run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [(3.0, 1.0), (5.0, 2.0)] })));
        let group = made_id(&run(&mut s, "shape.group", json!({ "page": page, "ids": [line, other] })));
        edit(&mut s, group, what);
        save(&mut s);
        let content = String::from_utf8(dir.read("a.fodg")).unwrap();
        let at = content.find("<draw:path ").unwrap_or_else(|| panic!("{what}: no path"));
        let found = ends_in_markup(&content[at..at + content[at..].find('>').unwrap()]);
        let (ends, height) = (ends_of(s.document().unwrap(), line), page_height(s.document().unwrap()));
        for (want, found) in ends.into_iter().zip(found) {
            assert!((want.0 - found.0).hypot(want.1 - (height - found.1)) <= 1e-3, "{what}: {found:?} for {want:?}");
        }
        let mut back = opened(&dir.path("a.fodg"));
        same(s.document().unwrap(), back.document().unwrap()).unwrap_or_else(|why| panic!("{what}: {why}"));
        assert_saves_again_as_no_edit(&dir, &mut back, "a.fodg");
    }
}

/// The file of an arc in a group as another program leaves it that moved the group an inch to the right: the drawing before it, and the file.
fn moved_elsewhere(dir: &Dir) -> (Session, u32, Vec<u8>) {
    let mut s = blank_session();
    let line = made_id(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "arc", "points": [(2.0, 4.0), (6.0, 6.0)] })));
    let other = made_id(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [(3.0, 1.0), (5.0, 2.0)] })));
    // (The turned arc passes the box of its two ends.)
    run(&mut s, "shape.rotate", json!({ "ids": [line], "by": 40 }));
    run(&mut s, "shape.group", json!({ "ids": [line, other] }));
    save_as(&mut s, dir, "a.odg");
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let (from, to) = (content.find("<draw:g ").expect("the group"), content.find("</draw:g>").expect("its end"));
    let mut moved = content[from..to].to_owned();
    for tag in ["<draw:path ", "<draw:line ", "<draw:custom-shape "] {
        if let Some(at) = moved.find(tag) {
            let start = moved[at..at + moved[at..].find('>').unwrap()].to_owned();
            moved = moved.replacen(&start, &shifted(&start, if tag == "<draw:line " { &["svg:x1", "svg:x2"] } else { &["svg:x"] }, 1.0), 1);
        }
    }
    (s, line, with_content(&bytes, &format!("{}{moved}{}", &content[..from], &content[to..])))
}

/// **Another program moved the group**: the arc in it is the arc, an inch to the right, as every other member is where the group went.
#[test]
fn an_arc_in_a_group_that_another_program_moved_is_the_arc_where_the_group_is() {
    let dir = Dir::new();
    let (s, line, bytes) = moved_elsewhere(&dir);
    let other = opened(&dir.write("moved.odg", &bytes));
    let (was, now) = (ends_of(s.document().unwrap(), line), ends_of(other.document().unwrap(), line));
    for (was, now) in was.into_iter().zip(now) {
        assert!((was.0 + 1.0 - now.0).hypot(was.1 - now.1) < 1e-3, "{now:?} for {was:?} and an inch");
    }
    assert_eq!(rows(s.document().unwrap(), line), rows(other.document().unwrap(), line), "the rows of the arc");
}

/// One that another program made larger is the path that the file says, as an arc of the page is.
#[test]
fn an_arc_in_a_group_that_another_program_resized_is_the_path_of_the_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    let line = made_id(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "arc", "points": [(2.0, 4.0), (6.0, 6.0)] })));
    grouped(&mut s, line, "a group");
    save_as(&mut s, &dir, "a.odg");
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    let at = content.find("<draw:path ").expect("the arc is a path");
    let start = &content[at..at + content[at..].find('>').unwrap()];
    let larger = content.replacen(start, &shifted(start, &["svg:width"], 1.0), 1);
    let other = opened(&dir.write("larger.odg", &with_content(&bytes, &larger)));
    let d = other.document().unwrap();
    let arc = d.pages.get(0).unwrap().shapes.iter().flat_map(|x| x.children.iter()).find(|m| m.id == line).expect("the arc");
    assert!(arc.sheet.cell("BeginX").is_none(), "a shape of the box the file says");
    assert!((number(d, line, "Width") - 5.0).abs() < 1e-3, "an inch wider: {}", number(d, line, "Width"));
}

/// Writes three drawings a person opens in LibreOffice into the folder `GROUPARC_OUT` names, each with DiaCraft's own picture beside it.
#[test]
#[ignore = "writes files for a look in LibreOffice"]
fn write_the_grouped_figures_for_libreoffice() {
    let out = std::path::PathBuf::from(std::env::var("GROUPARC_OUT").expect("GROUPARC_OUT names a folder"));
    for (name, kind, place, what) in [
        ("1-arc-in-a-group", "an arc", "a group", "nothing"),
        ("2-curve-in-a-flipped-and-turned-group", "a curve", "a group", "flip and turn"),
        ("3-arrow-in-a-turned-group-in-a-flipped-group", "a bent arrow", "a turned group in a group", "flip across"),
    ] {
        let dir = Dir::new();
        let Drawn { mut s, line, connector, row } = drawn(kind);
        let group = grouped(&mut s, line, place);
        edit(&mut s, group, what);
        save_as(&mut s, &dir, "a.odg");
        holds(&s, &dir.read("a.odg"), (line, connector, row)).unwrap_or_else(|why| panic!("{name}: {why}"));
        std::fs::write(out.join(format!("{name}.odg")), dir.read("a.odg")).expect("the file");
        run(&mut s, "file.export", json!({ "path": out.join(format!("{name}.png")).to_str().unwrap() }));
    }
}
