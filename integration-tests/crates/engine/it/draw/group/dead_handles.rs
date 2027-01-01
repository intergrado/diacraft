//! The yellow handles after Ungroup: a row of `Controls` of the shape that stays goes when nothing that a person sees or uses of the drawing depends
//! on it, and what read it takes the row's formula. The walk over the built-in masters says which of them lose a handle.

use diacraft_doc::{Cell, Document, Row, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::stencil::all_masters;
use serde_json::{Value as Json, json};

use super::group::{at, end_on_page};
use super::group_geometry::local_dump;
use super::group_size::resize_group;
use crate::draw::shapes::edit::{doc, id_of, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run};

macro_rules! parts {
    ($($name:ident => $part:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                walk($part);
            }
        )*
    };
}

parts! {
    the_first_part_of_the_masters_keeps_only_handles_that_change_something => 0,
    the_second_part_of_the_masters_keeps_only_handles_that_change_something => 1,
    the_third_part_of_the_masters_keeps_only_handles_that_change_something => 2,
    the_fourth_part_of_the_masters_keeps_only_handles_that_change_something => 3,
    the_fifth_part_of_the_masters_keeps_only_handles_that_change_something => 4,
    the_sixth_part_of_the_masters_keeps_only_handles_that_change_something => 5,
    the_seventh_part_of_the_masters_keeps_only_handles_that_change_something => 6,
    the_eighth_part_of_the_masters_keeps_only_handles_that_change_something => 7,
    the_ninth_part_of_the_masters_keeps_only_handles_that_change_something => 8,
    the_tenth_part_of_the_masters_keeps_only_handles_that_change_something => 9,
    the_eleventh_part_of_the_masters_keeps_only_handles_that_change_something => 10,
    the_twelfth_part_of_the_masters_keeps_only_handles_that_change_something => 11,
    the_thirteenth_part_of_the_masters_keeps_only_handles_that_change_something => 12,
    the_fourteenth_part_of_the_masters_keeps_only_handles_that_change_something => 13,
    the_fifteenth_part_of_the_masters_keeps_only_handles_that_change_something => 14,
    the_sixteenth_part_of_the_masters_keeps_only_handles_that_change_something => 15,
}

/// How many parts the walk is cut into.
const PARTS: usize = 16;

/// The fewest groups that a part of the walk looks at, and the fewest of them that have a handle and are taken apart: a walk that meets fewer has lost sight of some. There were about 2,355
/// groups and 280 with handles in all when it was made.
const LEAST: (usize, usize) = (100, 3);

/// The built-in masters whose figure loses a handle at Ungroup.
const LOSE: [&str; 28] = [
    "inverted_cone",
    "bpmn.text-annotation",
    "com-ole.com-object",
    "decorative.curved-down-ribbon",
    "decorative.curved-up-ribbon",
    "decorative.down-ribbon",
    "decorative.horizontal-scroll",
    "decorative.ribbon",
    "decorative.vertical-scroll",
    "irrigation.controller",
    "language-level.function-with-invocation",
    "memory-objects.double-linked-list-node",
    "memory-objects.pointer",
    "parking-roads.corner-curb-1",
    "parking-roads.corner-curb-3",
    "parking-roads.curb-with-ramp",
    "parking-roads.curved-road",
    "parking-roads.intersection",
    "points-of-interest-classic.car-rental",
    "points-of-interest-classic.fire-alarm-control",
    "points-of-interest.car-rental",
    "points-of-interest.fire-alarm-control",
    "points-of-interest.foosball",
    "points-of-interest.infant-care",
    "points-of-interest.prayer",
    "points-of-interest.yoga",
    "valves-1.relief-angle",
    "wireframe-web-navigation.horizontal-navigation-bar",
];

/// The words of the two refusals of a shape that is not taken apart.
const KEPT: [&str; 2] =
    ["is locked against changes to its members, so it was not ungrouped", "keeps the shapes in it in order, so it was not ungrouped"];

/// The cells beside the geometry that a move of a handle may change and a person sees.
const SEEN: [&str; 10] = ["Width", "Height", "Angle", "TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtAngle", "TxtLocPinX", "TxtLocPinY"];

/// What the walk saw of one master.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// No group.
    Other,
    /// A group with no handle, or one that is not taken apart.
    Group,
    /// A group with handles that was taken apart.
    Handled,
}

/// Millimeters in inches.
fn mm(v: f64) -> f64 {
    v / 25.4
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-4, "{what}: got {got}, want {want}");
}

/// The shape `master` of Basic Shapes, `w` by `h` with its pin at (`x`, `y`), in a session of its own.
fn dropped(master: &str, (w, h): (f64, f64), (x, y): (f64, f64)) -> (Session, u32) {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})));
    run(&mut s, "shape.resize", json!({"page": 1, "id": id, "x": x - w / 2.0, "y": y - h / 2.0, "width": w, "height": h}));
    (s, id)
}

fn inverted_cone() -> (Session, u32) {
    dropped("inverted_cone", (1.0, 1.402755906), (4.0, 5.0))
}

fn ids_of(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

/// Takes shape `id` apart, its link to its master too. → the shapes it leaves.
fn apart(s: &mut Session, id: u32) -> Vec<u32> {
    ids_of(&run(s, "shape.ungroup", json!({"ids": [id], "break_master": true})))
}

/// The rows that `shape.controls` lists, by name.
fn handles(s: &mut Session, id: u32) -> Vec<String> {
    let listed = run(s, "shape.controls", json!({"id": id}));
    listed["handles"].as_array().unwrap().iter().map(|h| h["row"].as_str().unwrap().to_owned()).collect()
}

/// Those of them that are hidden, by name.
fn hidden_handles(s: &mut Session, id: u32) -> Vec<String> {
    let listed = run(s, "shape.controls", json!({"id": id}));
    listed["handles"].as_array().unwrap().iter().filter(|h| h["visible"] == json!(false)).map(|h| h["row"].as_str().unwrap().to_owned()).collect()
}

/// Where the handle `row` of shape `id` is on the page.
fn place(s: &mut Session, id: u32, row: &str) -> (f64, f64) {
    let listed = run(s, "shape.controls", json!({"id": id}));
    let found = listed["handles"].as_array().unwrap().iter().find(|h| h["row"] == row).unwrap_or_else(|| panic!("{listed}"));
    (found["x"].as_f64().unwrap(), found["y"].as_f64().unwrap())
}

fn shape_of(d: &Document, id: u32) -> &Shape {
    d.shape(&at(d, id)).unwrap()
}

/// The rows that shape `id` holds itself in the sections named `name`, in their order.
fn rows<'a>(d: &'a Document, id: u32, name: &str) -> Vec<&'a Row> {
    let sections = shape_of(d, id).sheet.sections.iter().filter(|s| s.name.as_str() == name);
    sections.flat_map(|s| s.rows.iter().map(AsRef::as_ref)).filter(|row: &&Row| !row.del).collect()
}

fn value(row: &Row, cell: &str) -> f64 {
    row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("no {cell}"))
}

fn formula(row: &Row, cell: &str) -> String {
    row.cells.get(cell).and_then(|c| c.formula.text()).unwrap_or_default().to_owned()
}

/// Every cell of a shape.
fn cells_of(shape: &Shape) -> Vec<&Cell> {
    let mut found: Vec<&Cell> = (&shape.sheet.cells).into_iter().map(|(_, cell)| cell).collect();
    for section in &shape.sheet.sections {
        found.extend((&section.cells).into_iter().map(|(_, cell)| cell));
        for row in &section.rows {
            found.extend((&row.cells).into_iter().map(|(_, cell)| cell));
        }
    }
    found
}

/// No formula of the shapes `ids` names `Controls`.
fn assert_no_cell_names_a_row(d: &Document, ids: &[u32]) {
    for id in ids {
        for cell in cells_of(shape_of(d, *id)) {
            assert!(!cell.formula.text().is_some_and(|text| text.contains("Controls")), "a cell of {id} names a row: {cell:?}");
        }
    }
}

/// How many cells of the shapes `ids` hold an error, and how many name a row of `Controls` by a formula.
fn faults(d: &Document, ids: &[u32]) -> (usize, usize) {
    let cells: Vec<&Cell> = ids.iter().flat_map(|id| cells_of(shape_of(d, *id))).collect();
    let errors = cells.iter().filter(|cell| cell.error.is_some()).count();
    let named = cells.iter().filter(|cell| cell.formula.text().is_some_and(|text| text.contains("REF()"))).count();
    (errors, named)
}

fn words(d: &Document, id: u32) -> String {
    let text = shape_of(d, id).text.as_ref();
    let parts = text.map(|text| text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }));
    parts.map(Iterator::collect).unwrap_or_default()
}

/// What shapes `ids` draw and hold their words by.
fn drawn(d: &Document, ids: &[u32]) -> Vec<String> {
    let mut out = Vec::new();
    for id in ids {
        out.extend(local_dump(d, *id));
        let cells = &shape_of(d, *id).sheet.cells;
        out.extend(
            SEEN.iter().map(|name| format!("{name} {:?}", cells.get(*name).and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_owned()))),
        );
    }
    out
}

#[test]
fn the_can_keeps_the_handle_that_its_sides_follow() {
    let (mut s, can) = dropped("can", (mm(30.0), mm(30.0)), (mm(100.0), mm(100.0)));
    let ids = apart(&mut s, can);
    assert_eq!(handles(&mut s, can), ["Row_1"]);
    let at_handle = place(&mut s, can, "Row_1");
    near(at_handle.0, mm(100.0), "the handle across");
    near(at_handle.1, mm(109.0), "the handle up");
    let sides = |d: &Document| {
        let found = rows(d, can, "Geometry");
        (value(found[0], "Y"), value(found[1], "Y"))
    };
    let (top, foot) = sides(doc(&s));
    near(top, mm(27.0), "the top of a side");
    near(foot, mm(3.0), "the foot of a side");
    let lid: Vec<u32> = ids.iter().copied().filter(|id| *id != can).collect();
    let before = drawn(doc(&s), &lid);
    run(&mut s, "shape.move_control", json!({"id": can, "row": "Row_1", "x": mm(100.0), "y": mm(105.0)}));
    let (top, foot) = sides(doc(&s));
    near(top, mm(25.0), "the top of a side, after");
    near(foot, mm(5.0), "the foot of a side, after");
    assert_eq!(drawn(doc(&s), &lid), before, "the lid stays as it was");
}

#[test]
fn the_cube_keeps_its_words_and_the_handle_of_its_front() {
    let (mut s, cube) = dropped("cube", (mm(40.0), mm(30.0)), (mm(100.0), mm(100.0)));
    run(&mut s, "shape.set_text", json!({"id": cube, "text": "abc"}));
    let ids = apart(&mut s, cube);
    assert_eq!(words(doc(&s), cube), "abc");
    for id in ids.iter().filter(|id| **id != cube) {
        assert_eq!(words(doc(&s), *id), "", "face {id}");
    }
    for (name, want) in [("Width", 34.0), ("Height", 24.0), ("PinX", 97.0), ("PinY", 97.0)] {
        near(num(doc(&s), cube, name), mm(want), name);
    }
    assert_eq!(handles(&mut s, cube), ["Row_1"]);
    let at_handle = place(&mut s, cube, "Row_1");
    near(at_handle.0, mm(80.0), "the handle across");
    near(at_handle.1, mm(109.0), "the handle up");
    run(&mut s, "shape.move_control", json!({"id": cube, "row": "Row_1", "x": mm(80.0), "y": mm(105.0)}));
    let front = rows(doc(&s), cube, "Geometry");
    near(value(front[1], "X"), mm(30.0), "the front across");
    near(value(front[2], "Y"), mm(20.0), "the front up");
    near(num(doc(&s), cube, "TxtWidth"), mm(30.0), "the words across");
    near(num(doc(&s), cube, "TxtHeight"), mm(20.0), "the words up");
}

/// The master of this stencil differs from the reference: the tip of the figure that stays reads the handle.
#[test]
fn the_pyramid_keeps_the_handle_that_its_tip_follows() {
    let (mut s, pyramid) = dropped("pyramid", (1.359_842_52, 1.259_842_52), (4.0, 5.0));
    apart(&mut s, pyramid);
    assert_eq!(handles(&mut s, pyramid), ["Row_1"]);
    let at_handle = place(&mut s, pyramid, "Row_1");
    near(at_handle.0, 3.695_40, "the handle across");
    near(at_handle.1, 5.629_92, "the handle up");
    run(&mut s, "shape.move_control", json!({"id": pyramid, "row": "Row_1", "dx": 0.1, "dy": 0.0}));
    near(value(rows(doc(&s), pyramid, "Geometry")[2], "X"), 0.475_32, "the tip");
    near(value(rows(doc(&s), pyramid, "Connection")[3], "X"), 0.475_32, "the connection point at the tip");
}

#[test]
fn the_inverted_cone_loses_both_handles_and_its_points_go_on_following_the_figure() {
    let (mut s, cone) = inverted_cone();
    let ids = apart(&mut s, cone);
    assert_eq!(handles(&mut s, cone), Vec::<String>::new());
    let d = doc(&s);
    assert!(rows(d, cone, "Control").is_empty());
    let points = rows(d, cone, "Connection");
    near(value(points[0], "X"), 0.499, "the first point across");
    near(value(points[0], "Y"), 0.0, "the first point up");
    near(value(points[1], "X"), 0.5, "the second point across");
    near(value(points[1], "Y"), 1.402_755_906, "the second point up");
    assert_eq!(faults(d, &ids), (0, 0));
    assert_no_cell_names_a_row(d, &ids);
    let apex = rows(d, cone, "User").into_iter().find(|row| row.name.as_deref() == Some("Apex")).unwrap();
    assert_eq!(formula(apex, "Value"), "MIN(MAX(Width*0.499,0),Width)", "the row's formula took the place of the reference");
    // Twice as wide: the point at the tip goes where the tip goes.
    let height = num(d, cone, "Height");
    resize_group(&mut s, cone, 2.0, height);
    near(value(rows(doc(&s), cone, "Connection")[0], "X"), 0.998, "the first point, wider");
    near(value(rows(doc(&s), cone, "Geometry")[0], "X"), 0.998, "the tip, wider");
}

#[test]
fn a_line_glued_to_a_handle_keeps_that_handle() {
    let (mut s, cone) = inverted_cone();
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[6.0, 6.0], [7.0, 7.0]]})));
    let glue = format!("PAR(PNT(Sheet.{cone}!Controls.Row_1,Sheet.{cone}!Controls.Row_1.Y))");
    run(&mut s, "sheet.set_cells", json!({"writes": [{"id": line, "cell": "EndX", "formula": glue}, {"id": line, "cell": "EndY", "formula": glue}]}));
    let end = end_on_page(doc(&s), line, "End");
    apart(&mut s, cone);
    assert_eq!(handles(&mut s, cone), ["Row_1"], "the glued handle stays, the other goes");
    let now = end_on_page(doc(&s), line, "End");
    near(now.0, end.0, "the glued end across");
    near(now.1, end.1, "the glued end up");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn undo_gives_the_handles_back_redo_takes_them_and_a_file_holds_none() {
    let (mut s, cone) = inverted_cone();
    let before = doc(&s).clone();
    apart(&mut s, cone);
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    assert_eq!(handles(&mut s, cone), ["Row_1", "Row_2"]);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    for name in ["cone.vsdx", "cone.odg", "cone.diacraft"] {
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let shapes = &doc(&t).pages.get(0).unwrap().shapes;
        let rows = shapes.iter().flat_map(|shape| shape.sheet.sections.iter()).filter(|section| section.name.as_str() == "Control");
        assert_eq!(rows.map(|section| section.rows.len()).sum::<usize>(), 0, "{name}");
    }
}

/// The handle of a group a person made goes by what reads it: its words, a cell that the words read, and nothing else.
#[test]
fn a_group_a_person_made_keeps_the_rows_that_something_reads() {
    let mut s = blank_session();
    let one = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]})));
    let two = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 1.0], [5.0, 2.0]]})));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [one, two]})));
    run(&mut s, "shape.set_text", json!({"id": group, "text": "words"}));
    run(&mut s, "sheet.add_section", json!({"id": group, "section": "Controls"}));
    for _ in 0..3 {
        run(&mut s, "sheet.add_row", json!({"id": group, "section": "Controls"}));
    }
    run(&mut s, "sheet.add_section", json!({"id": group, "section": "User"}));
    run(&mut s, "sheet.add_section", json!({"id": group, "section": "Connections"}));
    let writes = [
        ("Controls.Row_1.X", "Width*0.25"),
        ("Controls.Row_2.X", "Width*0.5"),
        ("Controls.Row_3.X", "Width*0.75"),
        ("Controls.Row_4.X", "0.5 in"),
        ("TxtPinX", "Controls.Row_1"),
        ("User.Row_1", "Controls.Row_4"),
        ("TxtPinY", "User.Row_1"),
        ("Connections.X1", "Controls.Row_3"),
        ("Connections.Y1", "Controls.Row_3*0.5"),
    ];
    let writes: Vec<Json> = writes.iter().map(|(cell, formula)| json!({"cell": cell, "formula": formula})).collect();
    run(&mut s, "sheet.set_cells", json!({"id": group, "writes": writes}));
    let ids = apart(&mut s, group);
    assert_eq!(handles(&mut s, group), ["Row_1", "Row_4"]);
    let point = rows(doc(&s), group, "Connection")[0];
    assert_eq!(formula(point, "X"), "Width*0.75", "a connection point alone keeps no row");
    assert_eq!(formula(point, "Y"), "(Width*0.75)*0.5");
    assert!(ids.contains(&group));
    assert_eq!(faults(doc(&s), &[group]), (0, 0));
    assert_eq!(check_session(&s), Ok(()));
}

/// Cells that read one another round, and the rows of handles that do: the call ends and takes what nothing shows.
#[test]
fn a_circle_of_cells_that_read_a_row_ends() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]})));
    run(&mut s, "shape.convert_to_group", json!({"ids": [id]}));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "words"}));
    let small = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[4.0, 1.0], [4.5, 1.5]]})));
    run(&mut s, "shape.add_to_group", json!({"group": id, "ids": [small]}));
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "Controls"}));
    run(&mut s, "sheet.add_row", json!({"id": id, "section": "Controls"}));
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "User"}));
    let writes = [("Controls.Row_1.X", "Controls.Row_2"), ("Controls.Row_2.X", "Controls.Row_1"), ("User.Row_1", "Controls.Row_1+1 in")];
    let writes: Vec<Json> = writes.iter().map(|(cell, formula)| json!({"cell": cell, "formula": formula})).collect();
    run(&mut s, "sheet.set_cells", json!({"id": id, "writes": writes}));
    apart(&mut s, id);
    assert_eq!(handles(&mut s, id), Vec::<String>::new());
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_semi_circle_with_a_field_and_a_glued_end_loses_both_with_its_figure() {
    let (mut s, semi) = dropped("semi_circle", (1.5, 0.75), (4.0, 5.0));
    run(&mut s, "sheet.add_section", json!({"id": semi, "section": "Prop"}));
    let rect = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 4.75], [2.0, 5.25]]})));
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": rect}, "to": {"id": semi}})));
    let end = end_on_page(doc(&s), line, "End");
    let before = doc(&s).clone();
    let ids = apart(&mut s, semi);
    assert_eq!(ids.len(), 1, "{ids:?}");
    let d = doc(&s);
    assert!(rows(d, ids[0], "Property").is_empty(), "the field goes with the group");
    let now = end_on_page(d, line, "End");
    near(now.0, end.0, "the free end across");
    near(now.1, end.1, "the free end up");
    let connects: Vec<_> = d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == line).collect();
    assert_eq!(connects.len(), 1, "only the begin stays glued: {connects:?}");
    assert_eq!(connects[0].to_sheet, rect);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

/// Whether a move of the handle `row` of shape `id` changes what shapes `ids` show.
fn moves(s: &mut Session, id: u32, ids: &[u32], row: &str) -> bool {
    let (width, height) = (num(doc(s), id, "Width"), num(doc(s), id, "Height"));
    let before = drawn(doc(s), ids);
    let tenth = |dx: f64, dy: f64| (dx * width, dy * height);
    let ways = [tenth(0.1, 0.0), tenth(-0.1, 0.0), tenth(0.0, 0.1), tenth(0.0, -0.1), tenth(0.3, 0.3), tenth(-0.3, -0.3)];
    ways.iter().any(|(dx, dy)| {
        let Ok(moved) = s.execute("shape.move_control", &json!({"id": id, "row": row, "dx": dx, "dy": dy})) else { return false };
        if moved["changed"] != json!(true) {
            return false;
        }
        let now = drawn(doc(s), ids);
        run(s, "edit.undo", json!({}));
        now != before
    })
}

/// Takes the group that the built-in master `master` drops apart when it has a handle, and tells `wrong` what is wrong with what is left.
fn look_at(master: &str, wrong: &mut Vec<String>) -> Seen {
    let mut s = blank_session();
    let answer = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 5.5, "y": 4.25}));
    let Some(id) = answer["id"].as_u64().and_then(|id| u32::try_from(id).ok()) else { return Seen::Other };
    if !shape_of(doc(&s), id).has_members() {
        return Seen::Other;
    }
    let listed = s.execute("shape.controls", &json!({"id": id}));
    let rows_before = listed.map_or(0, |listed| listed["handles"].as_array().map_or(0, Vec::len));
    if rows_before == 0 {
        return Seen::Group;
    }
    let faults_before = faults(doc(&s), &[id]);
    let ids = match s.execute("shape.ungroup", &json!({"ids": [id], "break_master": true})) {
        Ok(answer) => ids_of(&answer),
        Err(refused) => {
            if !KEPT.iter().any(|words| refused.to_string().contains(words)) {
                wrong.push(format!("{master}: refused: {refused}"));
            }
            return Seen::Group;
        }
    };
    if !ids.contains(&id) {
        return Seen::Handled;
    }
    let left = handles(&mut s, id);
    if (left.len() < rows_before) != LOSE.contains(&master) {
        wrong.push(format!("{master}: {rows_before} handles before and {left:?} after"));
    }
    if faults_before == (0, 0) && faults(doc(&s), &ids) != (0, 0) {
        wrong.push(format!("{master}: a cell shows an error"));
    }
    // A handle that its own X behavior hides is not dragged, and moves nothing.
    let hidden = hidden_handles(&mut s, id);
    let inert = left.iter().filter(|row| !hidden.contains(row) && !moves(&mut s, id, &ids, row));
    let inert: Vec<String> = inert.map(|row| format!("{master}: a move of {row} changes nothing")).collect();
    wrong.extend(inert);
    Seen::Handled
}

/// Looks at the built-in masters of one part of the walk.
fn walk(part: usize) {
    let can_stand_alone = |id: &str| !id.starts_with("xfunc.separator") && !diacraft_engine::schedule::seams::follows_another(id);
    let masters = all_masters().filter(|spec| !spec.is_pattern_only() && can_stand_alone(spec.id));
    let mut wrong = Vec::new();
    let seen: Vec<Seen> = masters.enumerate().filter(|(place, _)| place % PARTS == part).map(|(_, spec)| look_at(spec.id, &mut wrong)).collect();
    let groups = seen.iter().filter(|seen| **seen != Seen::Other).count();
    let handled = seen.iter().filter(|seen| **seen == Seen::Handled).count();
    assert!(groups >= LEAST.0 && handled >= LEAST.1, "the walk looks at {groups} groups and takes {handled} with handles apart");
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}
