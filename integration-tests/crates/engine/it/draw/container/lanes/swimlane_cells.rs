//! **Swimlanes held in the cells another program writes are laid out as DiaCraft's own** (`docs/commands/containers.md`). Every vector is a model built by hand
//! here with the cells the specifications give for lists and containers and none of DiaCraft's rows: a shape typed `List` by `User.msvStructureType` that holds containers under code 2 of its
//! `Relationships`, each naming it back under 5, in the formula's order, a frame that holds the lists under code 1
//! (B1), and, in the second family, the masters the cross-functional samples are made of (C2: `CFF Container`, `Swimlane List`, `Phase List`, `Swimlane`,
//! `Separator`). Each model is written by DiaCraft's VSDX writer and opened as a file; no sample file is read. An insert and a resize lay the lanes out, and **the file's own shapes are
//! given no row of DiaCraft's**.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Links, Master, Row, RowKey, Section, Shape, ShapeType, SharedVec, Sheet, Value};
use diacraft_engine::Session;
use diacraft_testkit::fixtures::blank_document;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{assert_box, boxed, members};
use crate::draw::container::lanes::swimlane::{structure, user_text};
use crate::draw::shapes::edit::{doc, num};
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// A pool's size on drop, in inches, and the strip of the pool's name and of each lane's.
const POOL_SIZE: (f64, f64) = (7.2677, 1.25);
const POOL_STRIP: f64 = 0.5;

/// The band of the phases' titles of a flowchart on a US page.
const PHASE_BAND: f64 = 0.25;

type Box4 = (f64, f64, f64, f64);

fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN")
}

fn of_size(formula: &str, n: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&format!("{n}")))).with_unit("IN")
}

/// A shape whose box is `(x0, y0, x1, y1)` in inches, drawn as a rectangle from its own size.
pub(crate) fn shape_at(id: u32, (x0, y0, x1, y1): Box4) -> Shape {
    let (w, h) = (x1 - x0, y1 - y0);
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, cell) in [
        ("PinX", length(x0 + w / 2.0)),
        ("PinY", length(y0 + h / 2.0)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", of_size("Width*0.5", w / 2.0)),
        ("LocPinY", of_size("Height*0.5", h / 2.0)),
        ("Angle", Cell::constant(Value::from_text("0"))),
    ] {
        sheet.cells.insert(CellName::new(name), cell);
    }
    let mut section = Section::new("Geometry", Some(0));
    for (i, (fx, fy)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)].into_iter().enumerate() {
        let mut row =
            Row { ix: Some(u32::try_from(i + 1).unwrap()), row_type: Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" })), ..Row::default() };
        row.cells.insert(CellName::new("X"), of_size(&format!("Width*{fx}"), w * fx));
        row.cells.insert(CellName::new("Y"), of_size(&format!("Height*{fy}"), h * fy));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    shape.sheet = Arc::new(sheet);
    shape
}

/// Gives the shape a text `User` row, as a file writes one (the string as the formula).
fn user(mut shape: Shape, row: &str, text: &str) -> Shape {
    Arc::make_mut(&mut shape.sheet)
        .set_cell(
            &CellAddr::in_row("User", None, RowKey::name(row), "Value"),
            Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text))),
        )
        .unwrap();
    shape
}

pub(crate) fn typed(shape: Shape, kind: &str) -> Shape {
    user(shape, "msvStructureType", kind)
}

/// Gives the shape its `Relationships` cell, files write it: a `SUM` of `DEPENDSON` calls, each its code and `Sheet.<id>!SheetRef()` for each shape, `V` 0.
pub(crate) fn tied(mut shape: Shape, calls: &[(u32, &[u32])]) -> Shape {
    let parts: Vec<String> = calls
        .iter()
        .map(|(code, ids)| {
            let mut call = format!("DEPENDSON({code}");
            for id in *ids {
                call.push_str(&format!(",Sheet.{id}!SheetRef()"));
            }
            call.push(')');
            call
        })
        .collect();
    Arc::make_mut(&mut shape.sheet)
        .cells
        .insert(CellName::new("Relationships"), Cell::with_formula(&format!("SUM({})", parts.join(",")), Some(Value::from_text("0"))));
    shape
}

/// A master of one shape that is typed `kind`, under the name `name` (none for `None`): what an instance of it inherits its `User.msvStructureType` from.
pub(crate) fn master(id: u32, name: Option<&str>, kind: &str) -> Master {
    let shape = typed(shape_at(1, (0.0, 0.0, 1.0, 1.0)), kind);
    Master {
        id,
        name: name.map(Arc::from),
        name_u: name.map(Arc::from),
        sheet: Arc::new(Sheet::default()),
        shapes: SharedVec::from_vec(vec![Arc::new(shape)]),
        ..Master::default()
    }
}

/// An instance of the master `id`.
pub(crate) fn of_master(mut shape: Shape, id: u32) -> Shape {
    shape.master = Some(id);
    shape
}

/// A blank drawing whose first page holds `shapes`, back to front, and whose masters are `masters`.
pub(crate) fn model(shapes: Vec<Shape>, masters: Vec<Master>) -> Document {
    let mut d = blank_document();
    for m in masters {
        d.masters.push(Arc::new(m));
    }
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for shape in shapes {
        page.shapes.push(Arc::new(shape));
    }
    d
}

/// The model written by DiaCraft's VSDX writer and opened as a file. → the session, the folder (kept while the session works on the file) and the file's path.
pub(crate) fn opened(d: &Document) -> (Session, Dir, String) {
    let bytes = diacraft_vsdx::write(d, None).unwrap();
    let dir = Dir::new();
    let path = dir.write("lanes.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir, path)
}

fn ids_of(list: &Json) -> Vec<u32> {
    list.as_array().unwrap().iter().map(|l| u32::try_from(l["id"].as_u64().unwrap()).unwrap()).collect()
}

/// No row of DiaCraft's is on the shapes `ids`: what they are, and which way a list runs, are read from the file's own cells.
fn assert_no_rows_of_ours(s: &Session, ids: &[u32]) {
    for id in ids {
        for row in ["DiaCraftSwimlane", "DiaCraftListDirection", "DiaCraftContainerHeading", "DiaCraftContainerStyle"] {
            assert_eq!(user_text(doc(s), *id, row), "", "shape {id} of the file was given DiaCraft's row {row}");
        }
    }
}

/// A list of three horizontal lanes 6 inches long and 1 inch thick, one under the next from y = 8, with no frame: list 1 holds lanes 2, 3 and 4, and lane 3 holds the process shape 5.
fn three_lanes() -> Document {
    model(
        vec![
            tied(typed(shape_at(1, (1.0, 5.0, 7.0, 8.0)), "List"), &[(2, &[2, 3, 4])]),
            tied(typed(shape_at(2, (1.0, 7.0, 7.0, 8.0)), "Container"), &[(5, &[1])]),
            tied(typed(shape_at(3, (1.0, 6.0, 7.0, 7.0)), "Container"), &[(5, &[1]), (1, &[5])]),
            tied(typed(shape_at(4, (1.0, 5.0, 7.0, 6.0)), "Container"), &[(5, &[1])]),
            tied(shape_at(5, (3.0, 6.25, 4.0, 6.75)), &[(4, &[3])]),
        ],
        Vec::new(),
    )
}

#[test]
fn a_list_of_three_lanes_in_a_files_own_cells_is_a_structure_and_an_insert_and_a_resize_lay_it_out() {
    let (mut s, _dir, path) = opened(&three_lanes());
    let st = structure(&mut s);
    assert_eq!(st["lane_list"], json!(1), "the file's list is a list of lanes: {st}");
    assert_eq!(ids_of(&st["lanes"]), [2, 3, 4], "in the formula's order");
    assert_eq!(st["orientation"], "horizontal", "the lanes lie one under the next");
    // A lane inserted after the second: the one after it makes room, taking nothing it does not hold.
    let new = u32::try_from(run(&mut s, "swimlane.insert", json!({"lane": 3}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!(ids_of(&structure(&mut s)["lanes"]), [2, 3, new, 4]);
    assert_box("the new lane, as thick as the one before it", boxed(doc(&s), new), (1.0, 5.0, 7.0, 6.0));
    assert_box("the last lane made room", boxed(doc(&s), 4), (1.0, 4.0, 7.0, 5.0));
    assert_box("the list is the box of its lanes", boxed(doc(&s), 1), (1.0, 4.0, 7.0, 8.0));
    assert_box("the lane before stays", boxed(doc(&s), 3), (1.0, 6.0, 7.0, 7.0));
    // The first lane made 2 inches thick: every lane after it moves down an inch, with what it holds.
    run(&mut s, "swimlane.resize", json!({"id": 2, "size": 2.0}));
    assert_box("the lane resized keeps its top", boxed(doc(&s), 2), (1.0, 6.0, 7.0, 8.0));
    assert_box("the second lane", boxed(doc(&s), 3), (1.0, 5.0, 7.0, 6.0));
    assert_box("the new lane", boxed(doc(&s), new), (1.0, 4.0, 7.0, 5.0));
    assert_box("the last lane", boxed(doc(&s), 4), (1.0, 3.0, 7.0, 4.0));
    assert_box("the shape went with its lane", boxed(doc(&s), 5), (3.0, 5.25, 4.0, 5.75));
    assert_eq!(members(&mut s, 3), [5], "and it is still the lane's");
    // A lane made thicker by hand, as its handle does: the lanes after it make room.
    run(&mut s, "shape.resize", json!({"id": 3, "x": 1.0, "y": 4.5, "width": 6.0, "height": 1.5}));
    assert_box("the lane resized by hand", boxed(doc(&s), 3), (1.0, 4.5, 7.0, 6.0));
    assert_box("the new lane made room", boxed(doc(&s), new), (1.0, 3.5, 7.0, 4.5));
    assert_box("the last lane made room", boxed(doc(&s), 4), (1.0, 2.5, 7.0, 3.5));
    assert_no_rows_of_ours(&s, &[1, 2, 3, 4]);
    // Saved into the file and opened again: the same structure, read from the same cells.
    let want: Vec<Box4> = [1, 2, 3, new, 4, 5].iter().map(|id| boxed(doc(&s), *id)).collect();
    run(&mut s, "file.save", json!({}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(ids_of(&structure(&mut back)["lanes"]), [2, 3, new, 4]);
    for (id, b) in [1, 2, 3, new, 4, 5].iter().zip(want) {
        assert_box(&format!("shape {id} after the save"), boxed(doc(&back), *id), b);
    }
    assert_no_rows_of_ours(&back, &[1, 2, 3, 4]);
}

#[test]
fn a_files_lanes_that_lie_side_by_side_are_vertical_and_a_lane_added_at_the_end_goes_on_their_right() {
    let d = model(
        vec![
            tied(typed(shape_at(1, (1.0, 2.0, 4.0, 8.0)), "List"), &[(2, &[2, 3, 4])]),
            tied(typed(shape_at(2, (1.0, 2.0, 2.0, 8.0)), "Container"), &[(5, &[1])]),
            tied(typed(shape_at(3, (2.0, 2.0, 3.0, 8.0)), "Container"), &[(5, &[1])]),
            tied(typed(shape_at(4, (3.0, 2.0, 4.0, 8.0)), "Container"), &[(5, &[1])]),
        ],
        Vec::new(),
    );
    let (mut s, _dir, _path) = opened(&d);
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "vertical", "{st}");
    let new = u32::try_from(run(&mut s, "swimlane.insert", json!({}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!(ids_of(&structure(&mut s)["lanes"]), [2, 3, 4, new]);
    assert_box("the new lane, beside the last", boxed(doc(&s), new), (4.0, 2.0, 5.0, 8.0));
    run(&mut s, "swimlane.resize", json!({"id": 3, "size": 2.0}));
    assert_box("the lane made wider", boxed(doc(&s), 3), (2.0, 2.0, 4.0, 8.0));
    assert_box("the next made room", boxed(doc(&s), 4), (4.0, 2.0, 5.0, 8.0));
    assert_box("and the new one", boxed(doc(&s), new), (5.0, 2.0, 6.0, 8.0));
    assert_no_rows_of_ours(&s, &[1, 2, 3, 4]);
}

/// The structure of the cross-functional samples (B1, C2): frame 1 (`CFF Container`) holds the lane list 2 (`Swimlane List`) and the phase list 3 (`Phase List`);
/// lanes 4, 5 and 6 (`Swimlane`) are 6 inches long and 1 inch thick from y = 8 down; phases 7 and 8 (`Separator`) stand half an inch above the lanes and reach down across them; the frame
/// has half an inch more above and to the left. Each part is typed by its master alone. With `named` false, no master is named.
pub(crate) fn sample(named: bool) -> Document {
    sample_with_margin(named, None)
}

/// The same structure with the frame holding its own margin, `User.visMargins` of `margin` inches, as a file written by the reference application does.
fn sample_with_margin(named: bool, margin: Option<f64>) -> Document {
    let name = |n: &'static str| named.then_some(n);
    let masters = vec![
        master(1, name("CFF Container"), "Container"),
        master(2, name("Swimlane List"), "List"),
        master(3, name("Phase List"), "List"),
        master(4, name("Swimlane"), "Container"),
        master(5, name("Separator"), "Container"),
    ];
    let mut frame = tied(of_master(shape_at(1, (0.5, 5.0, 7.0, 9.0)), 1), &[(1, &[2, 3])]);
    if let Some(m) = margin {
        Arc::make_mut(&mut frame.sheet).set_cell(&CellAddr::in_row("User", None, RowKey::name("visMargins"), "Value"), length(m)).unwrap();
    }
    model(
        vec![
            frame,
            tied(of_master(shape_at(3, (1.0, 5.0, 7.0, 8.5)), 3), &[(4, &[1]), (2, &[7, 8])]),
            tied(of_master(shape_at(7, (1.0, 5.0, 4.0, 8.5)), 5), &[(5, &[3])]),
            tied(of_master(shape_at(8, (4.0, 5.0, 7.0, 8.5)), 5), &[(5, &[3])]),
            tied(of_master(shape_at(2, (1.0, 5.0, 7.0, 8.0)), 2), &[(4, &[1]), (2, &[4, 5, 6])]),
            tied(of_master(shape_at(4, (1.0, 7.0, 7.0, 8.0)), 4), &[(5, &[2])]),
            tied(of_master(shape_at(5, (1.0, 6.0, 7.0, 7.0)), 4), &[(5, &[2])]),
            tied(of_master(shape_at(6, (1.0, 5.0, 7.0, 6.0)), 4), &[(5, &[2])]),
        ],
        masters,
    )
}

#[test]
fn the_samples_frame_with_its_two_lists_is_told_apart_by_the_masters_names_and_keeps_its_own_margins_and_band() {
    let (mut s, _dir, _path) = opened(&sample(true));
    let st = structure(&mut s);
    assert_eq!((st["frame"].clone(), st["lane_list"].clone(), st["phase_list"].clone()), (json!(1), json!(2), json!(3)), "{st}");
    assert_eq!(ids_of(&st["lanes"]), [4, 5, 6]);
    assert_eq!(ids_of(&st["phases"]), [7, 8]);
    // A lane at the end: the phases reach down across it, each keeping how far it stands above the lanes, and the frame keeps the room it had round the lists.
    let new = u32::try_from(run(&mut s, "swimlane.insert", json!({}))["id"].as_u64().unwrap()).unwrap();
    assert_box("the new lane", boxed(doc(&s), new), (1.0, 4.0, 7.0, 5.0));
    assert_box("the lane list", boxed(doc(&s), 2), (1.0, 4.0, 7.0, 8.0));
    assert_box("the first phase keeps its band", boxed(doc(&s), 7), (1.0, 4.0, 4.0, 8.5));
    assert_box("the second phase", boxed(doc(&s), 8), (4.0, 4.0, 7.0, 8.5));
    assert_box("the phase list", boxed(doc(&s), 3), (1.0, 4.0, 7.0, 8.5));
    assert_box("the frame keeps its margins", boxed(doc(&s), 1), (0.5, 4.0, 7.0, 9.0));
    // The first phase made 2 inches wide: the next one moves along with its width, and the lanes and the frame get shorter.
    run(&mut s, "swimlane.resize", json!({"id": 7, "size": 2.0}));
    assert_box("the phase resized", boxed(doc(&s), 7), (1.0, 4.0, 3.0, 8.5));
    assert_box("the next phase", boxed(doc(&s), 8), (3.0, 4.0, 6.0, 8.5));
    assert_box("a lane ends with it", boxed(doc(&s), 4), (1.0, 7.0, 6.0, 8.0));
    assert_box("and so does the frame", boxed(doc(&s), 1), (0.5, 4.0, 6.0, 9.0));
    assert_no_rows_of_ours(&s, &[1, 2, 3, 4, 5, 6, 7, 8]);
}

/// A file's phase list that says it runs from right to left (`User.msvSDListDirection` 1) is laid out from the right: the first phase stays on the right, and
/// the file's own shapes are given no row of DiaCraft's. The Direction command refuses such a structure, whose labels are drawn by its own cells.
#[test]
fn a_files_phase_list_that_runs_from_right_to_left_is_laid_out_from_the_right_and_its_flowchart_is_not_mirrored() {
    let mut d = sample(true);
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for index in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(index).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        match shape.id {
            3 => {
                sheet
                    .set_cell(&CellAddr::in_row("User", None, RowKey::name("msvSDListDirection"), "Value"), Cell::constant(Value::from_text("1")))
                    .unwrap();
            }
            // The first phase stands on the right, the second on the left.
            7 => {
                sheet.cells.insert(CellName::new("PinX"), length(5.5));
            }
            8 => {
                sheet.cells.insert(CellName::new("PinX"), length(2.5));
            }
            _ => {}
        }
    }
    let (mut s, _dir, _path) = opened(&d);
    assert_eq!(structure(&mut s)["direction"], "right_to_left");
    run(&mut s, "swimlane.resize", json!({"id": 7, "size": 2.0}));
    assert_box("the first phase keeps its right edge", boxed(doc(&s), 7), (5.0, 5.0, 7.0, 8.5));
    assert_box("the second moves along beside it", boxed(doc(&s), 8), (2.0, 5.0, 5.0, 8.5));
    assert_no_rows_of_ours(&s, &[1, 2, 3, 4, 5, 6, 7, 8]);
    let e = s.execute("swimlane.direction", &json!({"direction": "left_to_right"})).unwrap_err().to_string();
    assert!(e.contains("drawn by another program") && e.contains("Direction mirrors the swimlanes DiaCraft made"), "{e}");
}

/// **A frame of a file keeps the room it had round its lists** when a lane of the structure is deleted or cut. The samples' frame stands half an inch
/// to the left of the lists and half an inch above them and has none at the right and below, so after any one of its lanes goes the lanes close the gap and the frame is the lists'
/// box with that room: it does not take the 0.25 in margin that a container with no margin of its own has by default, which a new frame of DiaCraft's takes alone.
#[test]
fn a_lane_deleted_or_cut_from_a_files_flowchart_leaves_its_frame_the_room_it_had_round_its_lists() {
    for lane in [4, 5, 6] {
        for command in ["shape.delete", "edit.cut"] {
            let (mut s, _dir, _path) = opened(&sample(true));
            run(&mut s, command, json!({"ids": [lane], "page": 1}));
            let at = format!("{command} of lane {lane}");
            assert_eq!(ids_of(&structure(&mut s)["lanes"]).len(), 2, "{at}: the fixture");
            assert_box(&format!("{at}: the lane list is the box of the lanes left"), boxed(doc(&s), 2), (1.0, 6.0, 7.0, 8.0));
            assert_box(&format!("{at}: the phase list reaches down to them"), boxed(doc(&s), 3), (1.0, 6.0, 7.0, 8.5));
            assert_box(&format!("{at}: the frame keeps its room at each side"), boxed(doc(&s), 1), (0.5, 6.0, 7.0, 9.0));
        }
    }
}

/// A frame of a file that holds its own margin, `User.visMargins`, keeps it: the refit that expands as needed holds the lists with that margin, so the frame stands
/// 0.25 in from them at the right and below once a lane has gone.
#[test]
fn a_files_frame_that_holds_its_own_margin_keeps_it_when_a_lane_goes() {
    let (mut s, _dir, _path) = opened(&sample_with_margin(true, Some(0.25)));
    run(&mut s, "shape.delete", json!({"ids": [6], "page": 1}));
    assert_box("the lane list", boxed(doc(&s), 2), (1.0, 6.0, 7.0, 8.0));
    assert_box("the frame keeps its margin round the lists", boxed(doc(&s), 1), (0.5, 5.75, 7.25, 9.0));
}

#[test]
fn a_frame_whose_two_lists_no_name_tells_apart_is_left_as_it_is_and_a_list_of_plain_shapes_is_no_list_of_lanes() {
    // Which list is the lanes would be a guess: nothing is laid out, and a command that needs a structure says the page has none.
    let (mut s, _dir, _path) = opened(&sample(false));
    assert_eq!(run(&mut s, "swimlane.info", json!({}))["structures"], json!([]));
    let e = s.execute("swimlane.insert", &json!({})).unwrap_err().to_string();
    assert!(e.contains("the page has no swimlanes"), "{e}");
    // A list whose members are not containers (a legend's, say) is not one of lanes.
    let d = model(
        vec![
            tied(typed(shape_at(1, (1.0, 5.0, 3.0, 8.0)), "List"), &[(2, &[2, 3])]),
            tied(shape_at(2, (1.0, 7.0, 3.0, 8.0)), &[(5, &[1])]),
            tied(shape_at(3, (1.0, 6.0, 3.0, 7.0)), &[(5, &[1])]),
        ],
        Vec::new(),
    );
    let (mut s, _dir, _path) = opened(&d);
    assert_eq!(run(&mut s, "swimlane.info", json!({}))["structures"], json!([]));
}

#[test]
fn a_files_lane_dragged_moved_or_deleted_is_put_in_its_place_and_the_others_close_up_and_its_structure_is_not_turned() {
    let (mut s, _dir, _path) = opened(&three_lanes());
    // Dragged by its header below the last lane: it goes last, with what it holds, and the others close up.
    run(&mut s, "shape.move", json!({"ids": [3], "dx": 0.0, "dy": -2.0}));
    assert_eq!(ids_of(&structure(&mut s)["lanes"]), [2, 4, 3]);
    assert_box("the last lane came up", boxed(doc(&s), 4), (1.0, 6.0, 7.0, 7.0));
    assert_box("the lane dragged is last", boxed(doc(&s), 3), (1.0, 5.0, 7.0, 6.0));
    assert_box("and its shape went with it", boxed(doc(&s), 5), (3.0, 5.25, 4.0, 5.75));
    // Moved to the front by the command.
    run(&mut s, "swimlane.move", json!({"lane": 3, "to": 0}));
    assert_eq!(ids_of(&structure(&mut s)["lanes"]), [3, 2, 4]);
    assert_box("the first lane", boxed(doc(&s), 3), (1.0, 7.0, 7.0, 8.0));
    // Deleted: the lanes after it close the gap.
    run(&mut s, "shape.delete", json!({"ids": [2]}));
    assert_eq!(ids_of(&structure(&mut s)["lanes"]), [3, 4]);
    assert_box("the lane after the one deleted", boxed(doc(&s), 4), (1.0, 6.0, 7.0, 7.0));
    assert_no_rows_of_ours(&s, &[1, 3, 4]);
    // A turn would leave the lanes' own drawing across them: it is refused in words, and nothing changes.
    let before = boxed(doc(&s), 4);
    let e = s.execute("swimlane.orientation", &json!({"orientation": "vertical"})).unwrap_err().to_string();
    assert!(e.contains("drawn by another program") && e.contains("Orientation turns the swimlanes DiaCraft made"), "{e}");
    assert_box("nothing turned", boxed(doc(&s), 4), before);
}

#[test]
fn a_file_of_a_hundred_thousand_containers_each_naming_the_next_as_its_list_opens_is_asked_about_and_moves() {
    // From a file: the role of a container followed the chain of lists it names one link at a time and overflowed the stack.
    let n = 100_000_u32;
    let shapes: Vec<Shape> = (1..=n)
        .map(|id| {
            let next: Vec<u32> = if id < n { vec![id + 1] } else { Vec::new() };
            let mut shape = Shape::new(id);
            shape.kind = ShapeType::Shape;
            let sheet = Arc::make_mut(&mut shape.sheet);
            for (name, v) in [("PinX", 1.0), ("PinY", 1.0), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5)] {
                sheet.cells.insert(CellName::new(name), length(v));
            }
            tied(typed(shape, "Container"), &[(5, &next)])
        })
        .collect();
    let (mut s, _dir, _path) = opened(&model(shapes, Vec::new()));
    assert_eq!(run(&mut s, "swimlane.info", json!({}))["structures"], json!([]), "no container of the chain is a lane");
    run(&mut s, "shape.move", json!({"ids": [n / 2], "dx": 1.0, "dy": 0.0}));
    assert_box("the container moved, and nothing was laid out", boxed(doc(&s), n / 2), (1.5, 0.5, 2.5, 1.5));
}

// ---- the name strip of a BPMN pool ---------------------------------------------------------------------------------------------------------

/// A blank drawing in US units with BPMN's Pool dropped at (5.5, 4.25). → the session, the pool's frame and its lane.
fn dropped_pool() -> (Session, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.5, "y": 4.25}));
    let st = structure(&mut s);
    let frame = u32::try_from(st["frame"].as_u64().unwrap()).unwrap();
    let lane = u32::try_from(st["lanes"][0]["id"].as_u64().unwrap()).unwrap();
    (s, frame, lane)
}

/// The thickness of the strip the shape `id` draws: its heading's text block.
fn drawn_strip(s: &Session, id: u32) -> f64 {
    num(doc(s), id, "TxtHeight")
}

fn assert_strip(s: &Session, id: u32, want: f64, at: &str) {
    let got = drawn_strip(s, id);
    assert!((got - want).abs() < 1e-6, "{at}: shape {id} draws a strip of {got} in, want {want} in");
}

#[test]
fn a_pool_dropped_has_a_name_strip_of_half_an_inch_and_its_lane_one_of_its_own_either_way() {
    let (mut s, frame, lane) = dropped_pool();
    let (w, h) = POOL_SIZE;
    let (left, bottom, right, top) = (5.5 - w / 2.0, 4.25 - h / 2.0, 5.5 + w / 2.0, 4.25 + h / 2.0);
    assert_box("the pool keeps its size", boxed(doc(&s), frame), (left, bottom, right, top));
    assert_box("the lane is what the strip leaves, 6.7677 in long", boxed(doc(&s), lane), (left + POOL_STRIP, bottom, right, top));
    assert_strip(&s, frame, POOL_STRIP, "the pool's name");
    assert_strip(&s, lane, POOL_STRIP, "the lane's label");
    for id in [frame, lane] {
        assert_eq!(user_text(doc(&s), id, "DiaCraftContainerBand"), "0.5", "shape {id} holds its strip");
    }
    run(&mut s, "swimlane.orientation", json!({"orientation": "vertical"}));
    // The page may grow to hold the turned pool, which moves everything on it: the lane's box is read against the frame's.
    let (x0, y0, x1, y1) = boxed(doc(&s), frame);
    assert!((x1 - x0 - h).abs() < 1e-6 && (y1 - y0 - w).abs() < 1e-6, "turned upright: {:?}", (x0, y0, x1, y1));
    assert_box("the strip is on top", boxed(doc(&s), lane), (x0, y0, x1, y1 - POOL_STRIP));
    assert_strip(&s, frame, POOL_STRIP, "the turned pool's name");
    assert_strip(&s, lane, POOL_STRIP, "the turned lane's label");
    check_session(&s).unwrap();
}

#[test]
fn a_lane_inserted_in_a_pool_has_a_strip_of_half_an_inch_above_and_below() {
    let (mut s, frame, lane) = dropped_pool();
    let left = 5.5 - POOL_SIZE.0 / 2.0;
    for place in ["before", "after"] {
        let new = u32::try_from(run(&mut s, "swimlane.insert", json!({"lane": lane, "where": place}))["id"].as_u64().unwrap()).unwrap();
        assert_strip(&s, new, POOL_STRIP, place);
        assert!((boxed(doc(&s), new).0 - (left + POOL_STRIP)).abs() < 1e-6, "{place}: {:?}", boxed(doc(&s), new));
    }
    assert!((boxed(doc(&s), frame).0 - left).abs() < 1e-6, "the pool's left edge stays");
    assert_strip(&s, frame, POOL_STRIP, "the pool's name");
    check_session(&s).unwrap();
}

#[test]
fn a_flowchart_and_a_container_beside_a_pool_keep_a_strip_of_three_tenths_of_an_inch() {
    let (mut s, _frame, _lane) = dropped_pool();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 9.0, "length": 6.0, "lanes": 2, "phases": 2}));
    for phase in made["phases"].as_array().unwrap() {
        assert_strip(&s, u32::try_from(phase.as_u64().unwrap()).unwrap(), PHASE_BAND, "a phase of a flowchart");
    }
    let plain = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 2.0, "length": 6.0, "lanes": 1, "phases": 0}));
    run(&mut s, "swimlane.insert_phase", json!({"phase": plain["lanes"][0]}));
    let phases = run(&mut s, "swimlane.info", json!({}))["structures"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|st| st["phases"].as_array().unwrap().clone())
        .collect::<Vec<_>>();
    for phase in &phases {
        assert_strip(&s, u32::try_from(phase["id"].as_u64().unwrap()).unwrap(), PHASE_BAND, "a flowchart's first separator");
    }
    let container = u32::try_from(run(&mut s, "container.add", json!({"x": 12.0, "y": 4.0}))["id"].as_u64().unwrap()).unwrap();
    assert_strip(&s, container, 0.3, "a container");
    check_session(&s).unwrap();
}

/// Takes the strip rows off the parts of a pool and sets the strip each draws to `strip`, as a drawing made with a strip of that thickness holds it: the lane's text block is that deep, the
/// frame's heading and divider are that share of its width, and the lane starts that far in from the frame.
fn drawn_with_a_strip(s: &mut Session, frame: u32, lane: u32, strip: f64) {
    let list = u32::try_from(structure(s)["lane_list"].as_u64().unwrap()).unwrap();
    let (left, _, right, _) = boxed(doc(s), frame);
    let wide = right - left;
    s.edit("Test edit", |doc| {
        let page = doc.pages.iter().position(|p| p.id == 1).unwrap();
        let page = Arc::make_mut(doc.pages.get_mut(page).unwrap());
        for at in 0..page.shapes.len() {
            let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
            if shape.id != frame && shape.id != lane {
                continue;
            }
            let sheet = Arc::make_mut(&mut shape.sheet);
            for section in sheet.sections.iter_mut().filter(|sec| sec.name.as_str() == "User") {
                Arc::make_mut(section).retain_rows(|row| row.name.as_deref() != Some("DiaCraftContainerBand"));
            }
        }
        Ok(())
    })
    .unwrap();
    let set = |s: &mut Session, id: u32, cell: &str, formula: String| {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
    };
    for cell in ["Geometry1.X2", "Geometry1.X3", "Geometry3.X1", "Geometry3.X2"] {
        set(s, frame, cell, format!("Width*{}", strip / wide));
    }
    set(s, lane, "TxtHeight", format!("{strip} in"));
    set(s, lane, "TxtPinX", format!("{} in", strip / 2.0));
    for id in [list, lane] {
        set(s, id, "Width", format!("{} in", wide - strip));
        set(s, id, "PinX", format!("{} in", left + strip + (wide - strip) / 2.0));
    }
}

#[test]
fn a_pool_of_a_vsdx_file_keeps_the_strip_its_cells_hold_when_it_is_moved_grown_and_given_a_lane() {
    for strip in [0.3, 0.4] {
        let (mut s, frame, lane) = dropped_pool();
        drawn_with_a_strip(&mut s, frame, lane, strip);
        assert_strip(&s, frame, strip, "the fixture's frame");
        assert_strip(&s, lane, strip, "the fixture's lane");
        let dir = Dir::new();
        let path = dir.path("pool.vsdx");
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let left = |s: &Session, id: u32| boxed(doc(s), id).0;
        run(&mut s, "shape.move", json!({"ids": [frame], "dx": 0.5, "dy": 0.0}));
        assert_strip(&s, frame, strip, "moved");
        assert!((left(&s, lane) - left(&s, frame) - strip).abs() < 1e-6, "{strip}: moved, the lane is one strip in");
        let new = u32::try_from(run(&mut s, "swimlane.insert", json!({"lane": lane}))["id"].as_u64().unwrap()).unwrap();
        for id in [frame, lane, new] {
            assert_strip(&s, id, strip, "a lane added");
        }
        let (x0, y0, _, y1) = boxed(doc(&s), frame);
        run(&mut s, "shape.resize", json!({"id": frame, "x": x0, "y": y0, "width": 9.0, "height": y1 - y0}));
        assert_strip(&s, frame, strip, "made longer");
        assert!((left(&s, lane) - left(&s, frame) - strip).abs() < 1e-6, "{strip}: longer, the lane is one strip in");
        check_session(&s).unwrap();
    }
}
