//! A connector of a file that a command carries with the shapes it joins keeps its route: a drawing moved as a whole, a few shapes moved with their lines, a
//! duplicate and a paste. One shape moved routes its lines as before. The drawing is a flowchart whose routes DiaCraft's router would not make, built here as a file of another program holds it.

use std::fmt::Write;

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, route};
use crate::draw::shapes::edit_foreign::{Dir, box_master, end_of};
use crate::io::formats::drawiofile::drawio_edge_glue::{edge, ids_in_order, opened as drawio, vtx, way};
use crate::{check_session, run};

/// The number of the box's master.
const BOX: u32 = 7;

/// The six boxes, 2 in by 1 in with a connection point at the middle of each side (0 right, 1 left, 2 top, 3 bottom), by `ID` and centre.
const BOXES: [(u32, P); 6] = [(10, (2.0, 8.0)), (11, (6.0, 8.0)), (12, (6.0, 5.0)), (13, (2.0, 5.0)), (14, (2.0, 2.0)), (15, (6.0, 2.0))];

/// The flowchart's lines: a detour, a middle leg off the middle, two glued to whole shapes, one at each `ConFixedCode` that files hold, and one with a free end.
const LINES: [Line; 7] = [
    Line {
        id: 20,
        code: 0,
        glue: [Glue::Point(10, 0), Glue::Point(11, 1)],
        route: &[(3.0, 8.0), (3.5, 8.0), (3.5, 9.0), (4.5, 9.0), (4.5, 8.0), (5.0, 8.0)],
    },
    Line {
        id: 21,
        code: 0,
        glue: [Glue::Point(11, 3), Glue::Point(12, 2)],
        route: &[(6.0, 7.5), (6.0, 7.0), (7.5, 7.0), (7.5, 6.0), (6.0, 6.0), (6.0, 5.5)],
    },
    Line { id: 22, code: 0, glue: [Glue::Whole(12), Glue::Whole(13)], route: &[(5.0, 5.3), (4.5, 5.3), (4.5, 4.8), (3.0, 4.8)] },
    Line { id: 23, code: 1, glue: [Glue::Whole(13), Glue::Whole(14)], route: &[(1.5, 4.5), (1.5, 3.5), (2.5, 3.5), (2.5, 2.5)] },
    Line {
        id: 24,
        code: 6,
        glue: [Glue::Point(14, 0), Glue::Point(15, 1)],
        route: &[(3.0, 2.0), (3.5, 2.0), (3.5, 1.0), (4.5, 1.0), (4.5, 2.0), (5.0, 2.0)],
    },
    Line {
        id: 25,
        code: 2,
        glue: [Glue::Point(15, 2), Glue::Point(12, 3)],
        route: &[(6.0, 2.5), (6.0, 3.0), (7.5, 3.0), (7.5, 4.0), (6.0, 4.0), (6.0, 4.5)],
    },
    Line { id: 26, code: 3, glue: [Glue::Point(10, 3), Glue::Free], route: &[(2.0, 7.5), (2.0, 7.0), (0.5, 7.0), (0.5, 6.5)] },
];

/// How an end is glued.
#[derive(Clone, Copy)]
enum Glue {
    Point(u32, u32),
    Whole(u32),
    Free,
}

/// A connector of the flowchart: its `ConFixedCode`, its glue and the corners of its route on the page.
struct Line {
    id: u32,
    code: u8,
    glue: [Glue; 2],
    route: &'static [P],
}

type P = (f64, f64);

impl Line {
    fn xml(&self) -> String {
        let (begin, end) = (self.route[0], self.route[self.route.len() - 1]);
        let (w, h) = (end.0 - begin.0, end.1 - begin.1);
        let mut out = String::new();
        for (name, value, glue) in
            [("BeginX", begin.0, self.glue[0]), ("BeginY", begin.1, self.glue[0]), ("EndX", end.0, self.glue[1]), ("EndY", end.1, self.glue[1])]
        {
            match glue {
                Glue::Point(t, ix) => {
                    let n = ix + 1;
                    write!(out, r#"<Cell N="{name}" V="{value}" F="PAR(PNT(Sheet.{t}!Connections.X{n},Sheet.{t}!Connections.Y{n}))"/>"#).unwrap();
                }
                Glue::Whole(_) => write!(out, r#"<Cell N="{name}" V="{value}" F="_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"/>"#).unwrap(),
                Glue::Free => write!(out, r#"<Cell N="{name}" V="{value}"/>"#).unwrap(),
            }
        }
        for (name, glue) in [("BegTrigger", self.glue[0]), ("EndTrigger", self.glue[1])] {
            if let Glue::Whole(t) = glue {
                write!(out, r#"<Cell N="{name}" V="2" F="_XFTRIGGER(Sheet.{t}!EventXFMod)"/>"#).unwrap();
            }
        }
        write!(
            out,
            r#"<Cell N="PinX" V="{}" F="GUARD((BeginX+EndX)/2)"/><Cell N="PinY" V="{}" F="GUARD((BeginY+EndY)/2)"/>
<Cell N="Width" V="{w}" F="GUARD(EndX-BeginX)"/><Cell N="Height" V="{h}" F="GUARD(EndY-BeginY)"/>
<Cell N="LocPinX" V="{}" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="{}" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0"/>
<Cell N="ObjType" V="2"/><Cell N="ConFixedCode" V="{}"/><Cell N="LinePattern" V="1"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>"#,
            (begin.0 + end.0) / 2.0,
            (begin.1 + end.1) / 2.0,
            w / 2.0,
            h / 2.0,
            self.code
        )
        .unwrap();
        for (ix, p) in (1..).zip(self.route) {
            let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
            write!(out, r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{}"/><Cell N="Y" V="{}"/></Row>"#, p.0 - begin.0, p.1 - begin.1).unwrap();
        }
        out += "</Section>";
        shape(self.id, &out)
    }

    fn connects(&self) -> Vec<String> {
        let ends = [("BeginX", 9, self.glue[0]), ("EndX", 12, self.glue[1])];
        let row = |cell: &str, part: u32, to: u32, to_cell: &str, to_part: u32| {
            let from = self.id;
            format!(r#"<Connect FromSheet="{from}" FromCell="{cell}" FromPart="{part}" ToSheet="{to}" ToCell="{to_cell}" ToPart="{to_part}"/>"#)
        };
        ends.iter()
            .filter_map(|&(cell, part, glue)| match glue {
                Glue::Point(t, ix) => Some(row(cell, part, t, &format!("Connections.X{}", ix + 1), 100 + ix)),
                Glue::Whole(t) => Some(row(cell, part, t, "PinX", 3)),
                Glue::Free => None,
            })
            .collect()
    }
}

/// A session that has opened the flowchart.
fn opened(dir: &Dir) -> Session {
    let box_shape = |(id, at): &(u32, P)| {
        let cells = format!(r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/><Cell N="LinePattern" V="1"/>"#, at.0, at.1);
        shape_with(*id, &format!(r#" Master="{BOX}""#), &cells)
    };
    let shapes: String = BOXES.iter().map(box_shape).chain(LINES.iter().map(Line::xml)).collect();
    let connects: Vec<String> = LINES.iter().flat_map(Line::connects).collect();
    let bytes = VsdxBuilder::new()
        .master(MasterSpec::new(BOX, "Box").shapes(&box_master()))
        .page(PageSpec::new(1, "Page-1").shapes(&shapes).connects(&connects.join("\n")))
        .build();
    let path = dir.path("flow.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The rows of the first `Geometry` section of shape `id`: the type, and the text of `X` and `Y`.
fn rows_of(d: &Document, id: u32) -> Vec<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0))).unwrap();
    rows.iter()
        .map(|row| {
            let said = |name: &str| {
                row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()).map(|v| v.text().to_string())
            };
            format!("{} {:?} {:?}", row.row_type.as_deref().unwrap_or(""), said("X"), said("Y"))
        })
        .collect()
}

fn move_by(s: &mut Session, ids: &[u32], (dx, dy): P) {
    run(s, "shape.move", json!({"ids": ids, "dx": dx, "dy": dy}));
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn all_ids() -> Vec<u32> {
    BOXES.iter().map(|b| b.0).chain(LINES.iter().map(|l| l.id)).collect()
}

/// The connectors `ids` have the rows `before` holds and their ends moved by `by`.
fn assert_carried(before: &Document, after: &Document, ids: &[u32], (dx, dy): P, what: &str) {
    for &id in ids {
        assert_eq!(rows_of(after, id), rows_of(before, id), "{what}: the rows of {id}");
        let ((b0, e0), (b1, e1)) = (end_of(before, id), end_of(after, id));
        assert!(near(b1, (b0.0 + dx, b0.1 + dy)) && near(e1, (e0.0 + dx, e0.1 + dy)), "{what}: the ends of {id}, {b1:?} {e1:?} from {b0:?} {e0:?}");
    }
}

/// The connector `id` was routed again: its rows are others and they reach its ends.
fn assert_routed(before: &Document, after: &Document, id: u32) {
    assert_ne!(rows_of(after, id), rows_of(before, id), "{id} is routed again");
    let (points, (begin, end)) = (route(after, id), end_of(after, id));
    assert!(near(points[0], begin) && near(points[points.len() - 1], end), "{id}: {points:?} from {begin:?} to {end:?}");
}

#[test]
fn a_drawing_moved_as_a_whole_keeps_every_route_there_and_back() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let read = doc(&s).clone();
    let lines: Vec<u32> = LINES.iter().map(|l| l.id).collect();
    move_by(&mut s, &all_ids(), (0.5, 0.25));
    assert_carried(&read, doc(&s), &lines, (0.5, 0.25), "all moved");
    move_by(&mut s, &all_ids(), (-0.5, -0.25));
    assert_carried(&read, doc(&s), &lines, (0.0, 0.0), "and back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_shapes_moved_alone_carry_the_lines_between_them() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let read = doc(&s).clone();
    let boxes: Vec<u32> = BOXES.iter().map(|b| b.0).collect();
    move_by(&mut s, &boxes, (-0.75, 1.0));
    assert_carried(&read, doc(&s), &[20, 21, 22, 23, 24, 25], (-0.75, 1.0), "the shapes alone");
    // The line with a free end has one end that stays: it is routed again.
    assert_routed(&read, doc(&s), 26);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_few_shapes_moved_with_their_lines_keep_those_routes() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let read = doc(&s).clone();
    move_by(&mut s, &[10, 11, 20, 26], (0.0, 0.5));
    assert_carried(&read, doc(&s), &[20, 26], (0.0, 0.5), "two shapes and their lines");
    assert_carried(&read, doc(&s), &[22, 23, 24, 25], (0.0, 0.0), "the lines of other shapes");
    assert_routed(&read, doc(&s), 21);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn one_shape_moved_routes_its_lines_again() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let read = doc(&s).clone();
    move_by(&mut s, &[11], (1.0, 0.0));
    assert_routed(&read, doc(&s), 20);
    assert_routed(&read, doc(&s), 21);
    assert_carried(&read, doc(&s), &[22, 23, 24, 25, 26], (0.0, 0.0), "the others");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drawio_line_glued_to_whole_shapes_goes_with_them() {
    // Two boxes and a line glued to the whole of each, whose way goes right and then down: the file puts the ends on the right of the one and the top of the other, where the rule for
    // placing a whole end would not.
    let style = "edgeStyle=orthogonalEdgeStyle;rounded=0;";
    let line = edge("e", style, "a", "b", &way(&[(450.0, 45.0)]));
    let (mut s, _dir) = drawio(&format!("{}{}{line}", vtx("a", 20.0, 20.0), vtx("b", 400.0, 200.0)));
    let ids = ids_in_order(doc(&s));
    assert_eq!(doc(&s).first_foreground_page().unwrap().id, 1);
    let read = doc(&s).clone();
    move_by(&mut s, &ids, (0.5, -0.25));
    assert_carried(&read, doc(&s), &ids[2..], (0.5, -0.25), "a .drawio drawing moved");
    move_by(&mut s, &ids, (-0.5, 0.25));
    assert_carried(&read, doc(&s), &ids[2..], (0.0, 0.0), "and back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_resized_or_turned_routes_its_lines_again() {
    let changes =
        [("shape.resize", json!({"id": 11, "x": 5.5, "y": 8.0, "width": 2.0, "height": 1.5})), ("shape.rotate", json!({"ids": [11], "angle": 90}))];
    for (command, params) in changes {
        let dir = Dir::new();
        let mut s = opened(&dir);
        let read = doc(&s).clone();
        run(&mut s, command, params);
        assert_routed(&read, doc(&s), 20);
        assert_routed(&read, doc(&s), 21);
        assert_carried(&read, doc(&s), &[22, 23, 24, 25, 26], (0.0, 0.0), command);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_duplicate_and_a_paste_that_take_both_shapes_carry_their_line() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let read = doc(&s).clone();
    for (a, b, line) in [(10, 11, 20), (12, 13, 22), (13, 14, 23)] {
        let made = run(&mut s, "shape.duplicate", json!({"ids": [a, b, line], "dx": 10.0, "dy": 0.0}));
        let copy = u32::try_from(made["ids"][2].as_u64().unwrap()).unwrap();
        assert_eq!(rows_of(doc(&s), copy), rows_of(&read, line), "the duplicate of {line}");
        let ((b0, e0), (b1, e1)) = (end_of(&read, line), end_of(doc(&s), copy));
        assert!(near(b1, (b0.0 + 10.0, b0.1)) && near(e1, (e0.0 + 10.0, e0.1)), "the ends of the duplicate of {line}: {b1:?} {e1:?}");
    }
    run(&mut s, "edit.copy", json!({"ids": [12, 13, 22]}));
    let made = run(&mut s, "edit.paste", json!({}));
    let copy = u32::try_from(made["ids"][2].as_u64().unwrap()).unwrap();
    assert_eq!(rows_of(doc(&s), copy), rows_of(&read, 22), "the paste of 22");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_glued_to_a_line_that_goes_along_is_routed_unless_it_goes_along_too() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    // A line from a place on line 20 to a box that stays when the two boxes of line 20 move.
    let tap = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 20}, "to": {"id": 14}})));
    let read = doc(&s).clone();
    move_by(&mut s, &[10, 11], (0.0, 0.5));
    assert_carried(&read, doc(&s), &[20], (0.0, 0.5), "the line tapped");
    assert_routed(&read, doc(&s), tap);
    run(&mut s, "edit.undo", json!({}));
    let mut ids = all_ids();
    ids.push(tap);
    move_by(&mut s, &ids, (0.5, 0.25));
    assert_carried(&read, doc(&s), &[20, tap], (0.5, 0.25), "everything moved");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn undo_redo_and_saving_keep_the_carried_routes() {
    let dir = Dir::new();
    let mut s = opened(&dir);
    let read = doc(&s).clone();
    let lines: Vec<u32> = LINES.iter().map(|l| l.id).collect();
    move_by(&mut s, &all_ids(), (0.5, 0.25));
    let moved = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &read, "one undo takes the whole move");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &moved);
    run(&mut s, "file.save", json!({}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("flow.vsdx")}));
    assert_carried(&read, doc(&back), &lines, (0.5, 0.25), "opened again");
    move_by(&mut back, &all_ids(), (-0.5, -0.25));
    assert_carried(&read, doc(&back), &lines, (0.0, 0.0), "moved back after opening again");
    assert_eq!(check_session(&back), Ok(()));
}
