//! A point of a plain outline edited and the shape flipped, saved into its file: the file reads back the outline the session shows.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, ShapeList, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::Pose;
use diacraft_geom::build_path;
use diacraft_geom::kurbo::{PathEl, Point, Size};
use diacraft_render::geom_rows;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::assert_saves_again_as_no_edit;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, open_drawing, rect, without_ours};

const CURVED_PATH: &str = r#"<draw:path draw:style-name="gr1" draw:layer="layout" draw:name="P" svg:x="2cm" svg:y="3cm" svg:width="6cm" svg:height="4cm" svg:viewBox="0 0 6000 4000" svg:d="M 0 4000 L 2000 1000 C 3000 0 4000 0 5000 1000 L 6000 4000 Z"/>"#;

const WHOLE_POLYGON: &str = r#"<draw:polygon draw:style-name="gr1" draw:layer="layout" draw:name="Q" svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 4000 3000" draw:points="0,0 4000,0 1000,3000"/>"#;

#[derive(Clone, Copy)]
enum PointEdit {
    Move,
    Add,
    Delete,
}

fn path_drawing() -> Drawing {
    Drawing::new().page(CURVED_PATH)
}

fn group_drawing() -> Drawing {
    Drawing::new().page(&format!(r#"<draw:g draw:name="G">{CURVED_PATH}{}</draw:g>"#, rect("B", (10.0, 3.0, 3.0, 2.0), "b")))
}

fn shape_id(doc: &Document, name: &str) -> u32 {
    fn walk(shapes: &ShapeList, name: &str) -> Option<u32> {
        for shape in shapes.iter() {
            if shape.name_u.as_deref() == Some(name) || shape.name.as_deref() == Some(name) {
                return Some(shape.id);
            }
            if let Some(id) = walk(&shape.children, name) {
                return Some(id);
            }
        }
        None
    }
    walk(&doc.pages.get(0).unwrap().shapes, name).unwrap_or_else(|| panic!("no shape {name}"))
}

fn cell_of(doc: &Document, at: &ShapeRef, name: &str) -> f64 {
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
}

fn pose_of(doc: &Document, at: &ShapeRef) -> Pose {
    let n = |name| cell_of(doc, at, name);
    Pose { pin: (n("PinX"), n("PinY")), loc: (n("LocPinX"), n("LocPinY")), angle: n("Angle"), flip_x: n("FlipX") != 0.0, flip_y: n("FlipY") != 0.0 }
}

fn page_path(doc: &Document, name: &str) -> Vec<PathEl> {
    let page = doc.pages.get(0).unwrap();
    let id = shape_id(doc, name);
    let at = doc.find_shape(Owner::Page(page.id), id).unwrap_or_else(|| panic!("no shape reference for {name}"));
    let rows = Resolver::new(doc).effective_rows(&SheetRef::Shape(at.clone()), &SectionKey::new("Geometry", Some(0))).expect("a Geometry section");
    let (geom, _) = geom_rows(&rows);
    let size = Size::new(cell_of(doc, &at, "Width"), cell_of(doc, &at, "Height"));
    let path = build_path(&geom, size).expect("a path");
    let poses: Vec<Pose> = (1..=at.path.len()).rev().map(|len| pose_of(doc, &ShapeRef { owner: at.owner, path: at.path[..len].to_vec() })).collect();
    let placed = |p: Point| {
        let (x, y) = poses.iter().fold((p.x, p.y), |p, pose| pose.up(p));
        Point::new(x, y)
    };
    path.elements()
        .iter()
        .map(|element| match *element {
            PathEl::MoveTo(p) => PathEl::MoveTo(placed(p)),
            PathEl::LineTo(p) => PathEl::LineTo(placed(p)),
            PathEl::QuadTo(a, b) => PathEl::QuadTo(placed(a), placed(b)),
            PathEl::CurveTo(a, b, c) => PathEl::CurveTo(placed(a), placed(b), placed(c)),
            PathEl::ClosePath => PathEl::ClosePath,
        })
        .collect()
}

fn assert_same_path(session: &[PathEl], read: &[PathEl], what: &str) {
    assert_eq!(session.len(), read.len(), "{what}: {} elements against {}: {session:?} and {read:?}", session.len(), read.len());
    let near = |a: Point, b: Point| (a.x - b.x).abs() < 2e-3 && (a.y - b.y).abs() < 2e-3;
    for (i, (a, b)) in session.iter().zip(read).enumerate() {
        let same = match (a, b) {
            (PathEl::MoveTo(a), PathEl::MoveTo(b)) | (PathEl::LineTo(a), PathEl::LineTo(b)) => near(*a, *b),
            (PathEl::QuadTo(a1, a2), PathEl::QuadTo(b1, b2)) => near(*a1, *b1) && near(*a2, *b2),
            (PathEl::CurveTo(a1, a2, a3), PathEl::CurveTo(b1, b2, b3)) => near(*a1, *b1) && near(*a2, *b2) && near(*a3, *b3),
            (PathEl::ClosePath, PathEl::ClosePath) => true,
            _ => false,
        };
        assert!(same, "{what}: element {i} is {a:?} in the session and {b:?} in the file");
    }
}

fn vertex(s: &mut Session, id: u32, row: u64) -> (f64, f64) {
    let listed = run(s, "shape.vertices", json!({ "id": id }));
    let rows = listed["sections"][0]["rows"].as_array().expect("rows");
    let found = rows.iter().find(|r| r["row"].as_u64() == Some(row)).unwrap_or_else(|| panic!("no row {row}: {listed}"));
    (found["x"].as_f64().expect("x"), found["y"].as_f64().expect("y"))
}

fn flip(s: &mut Session, id: u32, axis: &str) {
    run(s, "shape.flip", json!({ "ids": [id], "axis": axis }));
}

fn point_edit(s: &mut Session, id: u32, edit: PointEdit) {
    let done = match edit {
        PointEdit::Move => {
            let (x, y) = vertex(s, id, 2);
            run(s, "shape.vertex_move", json!({ "id": id, "section": 0, "row": 2, "x": x + 0.15, "y": y + 0.1 }))
        }
        PointEdit::Add => {
            let (ax, ay) = vertex(s, id, 1);
            let (bx, by) = vertex(s, id, 2);
            run(s, "shape.vertex_add", json!({ "id": id, "section": 0, "x": (ax + bx) / 2.0, "y": (ay + by) / 2.0 }))
        }
        PointEdit::Delete => run(s, "shape.vertex_delete", json!({ "id": id, "section": 0, "row": 2 })),
    };
    assert_eq!(done["changed"], json!(true), "the point edit changed the shape: {done}");
}

#[track_caller]
fn save_clean(s: &mut Session, what: &str) -> Value {
    let result = s.execute("file.save", &json!({}));
    assert!(result.is_ok(), "{what}: the save was refused: {}", result.as_ref().err().map_or_else(String::new, ToString::to_string));
    let saved = result.unwrap_or(Value::Null);
    assert_eq!(saved["warning_count"], json!(0), "{what}: {saved}");
    assert_eq!((saved["checked"]["done"].clone(), saved["checked"]["classes"].clone()), (json!(true), json!([])), "{what}: {saved}");
    saved
}

#[test]
fn a_curved_path_with_an_edited_point_and_a_flip_saves_and_reads_back_the_session_outline() {
    for axis in ["horizontal", "vertical"] {
        for (edit, flip_first) in [(PointEdit::Move, false), (PointEdit::Move, true), (PointEdit::Add, false), (PointEdit::Delete, false)] {
            let what = format!("a curved path, point edit {}, flipped {axis}, flip first {flip_first}", edit_name(edit));
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &path_drawing());
            let id = id_of(s.document().unwrap(), 0, "P");
            if flip_first {
                flip(&mut s, id, axis);
            }
            point_edit(&mut s, id, edit);
            if !flip_first {
                flip(&mut s, id, axis);
            }
            let session = page_path(s.document().unwrap(), "P");
            save_clean(&mut s, &what);
            let bytes = dir.read("a.odg");
            let back = open_bytes_in(&dir, "back.odg", &bytes);
            let read = page_path(back.document().unwrap(), "P");
            assert_same_path(&session, &read, &what);
        }
    }
}

fn edit_name(edit: PointEdit) -> &'static str {
    match edit {
        PointEdit::Move => "move",
        PointEdit::Add => "add",
        PointEdit::Delete => "delete",
    }
}

#[test]
fn a_group_member_path_with_an_edited_point_and_a_flip_saves_and_reads_back_the_session_outline() {
    for axis in ["horizontal", "vertical"] {
        for with_group in [false, true] {
            for (edit, flip_first) in [(PointEdit::Move, false), (PointEdit::Move, true), (PointEdit::Add, false), (PointEdit::Delete, false)] {
                let what =
                    format!("a group member path, point edit {}, flipped {axis}, with group {with_group}, flip first {flip_first}", edit_name(edit));
                let dir = Dir::new();
                let mut s = open_drawing(&dir, &group_drawing());
                let member = shape_id(s.document().unwrap(), "P");
                let group = shape_id(s.document().unwrap(), "G");
                let flipper = if with_group { group } else { member };
                if flip_first {
                    flip(&mut s, flipper, axis);
                }
                point_edit(&mut s, member, edit);
                if !flip_first {
                    flip(&mut s, flipper, axis);
                }
                let session = page_path(s.document().unwrap(), "P");
                save_clean(&mut s, &what);
                let bytes = dir.read("a.odg");
                let back = open_bytes_in(&dir, "back.odg", &bytes);
                let read = page_path(back.document().unwrap(), "P");
                assert_same_path(&session, &read, &what);
            }
        }
    }
}

#[test]
fn a_polygon_whose_moved_point_lands_on_whole_numbers_of_its_view_box_saves_and_reads_back_the_session_outline() {
    for axis in ["horizontal", "vertical"] {
        let what = format!("a polygon with a whole-number point, flipped {axis}");
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(WHOLE_POLYGON));
        let id = shape_id(s.document().unwrap(), "Q");
        let p1 = vertex(&mut s, id, 1);
        let p2 = vertex(&mut s, id, 2);
        let p3 = vertex(&mut s, id, 3);
        let at = (p1.0 + 5.0 / 12.0 * (p2.0 - p1.0) + (p3.0 - p1.0) / 3.0, p1.1 + 5.0 / 12.0 * (p2.1 - p1.1) + (p3.1 - p1.1) / 3.0);
        let moved = run(&mut s, "shape.vertex_move", json!({ "id": id, "section": 0, "row": 2, "x": at.0, "y": at.1 }));
        assert_eq!(moved["changed"], json!(true), "{what}: the point moved: {moved}");
        flip(&mut s, id, axis);
        let session = page_path(s.document().unwrap(), "Q");
        save_clean(&mut s, &what);
        let bytes = dir.read("a.odg");
        let back = open_bytes_in(&dir, "back.odg", &bytes);
        let read = page_path(back.document().unwrap(), "Q");
        assert_same_path(&session, &read, &what);
    }
}

#[test]
fn a_curved_path_with_an_edited_point_and_a_flip_of_a_flat_drawing_saves_into_its_file() {
    for axis in ["horizontal", "vertical"] {
        let what = format!("a flat curved path, point edit move, flipped {axis}");
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", &path_drawing().flat_bytes());
        let id = shape_id(s.document().unwrap(), "P");
        point_edit(&mut s, id, PointEdit::Move);
        flip(&mut s, id, axis);
        let session = page_path(s.document().unwrap(), "P");
        save_clean(&mut s, &what);
        let bytes = dir.read("a.fodg");
        let back = open_bytes_in(&dir, "back.fodg", &bytes);
        let read = page_path(back.document().unwrap(), "P");
        assert_same_path(&session, &read, &what);
    }
}

#[test]
fn a_saved_curved_path_with_an_edited_point_and_a_flip_reads_without_our_data_as_the_same_outline() {
    for axis in ["horizontal", "vertical"] {
        let what = format!("a curved path without DiaCraft's data, flipped {axis}");
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &path_drawing());
        let id = shape_id(s.document().unwrap(), "P");
        point_edit(&mut s, id, PointEdit::Move);
        flip(&mut s, id, axis);
        let session = page_path(s.document().unwrap(), "P");
        save_clean(&mut s, &what);
        let bytes = without_ours(&dir.read("a.odg"));
        let plain = open_bytes_in(&dir, "plain.odg", &bytes);
        let read = page_path(plain.document().unwrap(), "P");
        assert_same_path(&session, &read, &what);
    }
}

#[track_caller]
fn save_ok(s: &mut Session, what: &str) -> Value {
    let result = s.execute("file.save", &json!({}));
    assert!(result.is_ok(), "{what}: the save was refused: {}", result.as_ref().err().map_or_else(String::new, ToString::to_string));
    let saved = result.unwrap_or(Value::Null);
    assert_eq!(saved["edited"], json!(true), "{what}: {saved}");
    assert_eq!(saved["warning_count"], json!(0), "{what}: {saved}");
    saved
}

#[test]
fn each_edit_alone_and_two_flips_the_same_way_with_a_moved_point_save_and_read_back_the_session_outline() {
    for (what, apply) in [
        ("a moved point alone", 0u8),
        ("an added point alone", 1),
        ("a deleted point alone", 2),
        ("a horizontal flip alone", 3),
        ("a vertical flip alone", 4),
        ("two horizontal flips with a moved point", 5),
        ("two vertical flips with a moved point", 6),
    ] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &path_drawing());
        let id = shape_id(s.document().unwrap(), "P");
        match apply {
            0 => point_edit(&mut s, id, PointEdit::Move),
            1 => point_edit(&mut s, id, PointEdit::Add),
            2 => point_edit(&mut s, id, PointEdit::Delete),
            3 => flip(&mut s, id, "horizontal"),
            4 => flip(&mut s, id, "vertical"),
            5 => {
                point_edit(&mut s, id, PointEdit::Move);
                flip(&mut s, id, "horizontal");
                flip(&mut s, id, "horizontal");
            }
            _ => {
                point_edit(&mut s, id, PointEdit::Move);
                flip(&mut s, id, "vertical");
                flip(&mut s, id, "vertical");
            }
        }
        let session = page_path(s.document().unwrap(), "P");
        save_ok(&mut s, what);
        let bytes = dir.read("a.odg");
        let back = open_bytes_in(&dir, "back.odg", &bytes);
        let read = page_path(back.document().unwrap(), "P");
        assert_same_path(&session, &read, what);
    }
}

#[test]
fn a_second_save_after_a_moved_point_and_a_flip_is_no_edit() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &path_drawing());
    let id = shape_id(s.document().unwrap(), "P");
    point_edit(&mut s, id, PointEdit::Move);
    flip(&mut s, id, "horizontal");
    save_clean(&mut s, "a curved path with a moved point and a flip");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}
