//! Connection points of a master's own shape stay numbered without a gap, and the instances, their lines and every page that names their points follow.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SectionKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::json;

use crate::draw::connect::conn_points::conn_points::undo_steps;
use crate::draw::connect::conn_points::conn_points_edges::{point, rectangle, session_with};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::support::sheet_files_world::parts_of;
use crate::{check_session, run, snapshot};

const MASTER: u32 = 1;
const MASTER_SHAPE: u32 = 5;
const FIRST: (u32, u32) = (1, 10);
const SECOND: (u32, u32) = (2, 20);

fn master_shape() -> ShapeBuilder {
    let mut shape = rectangle(MASTER_SHAPE, 2.0, 1.0);
    for (ix, (x, y)) in [(0.0, 0.5), (1.0, 0.5), (2.0, 0.5)].into_iter().enumerate() {
        shape = point(shape, u32::try_from(ix).unwrap(), x, y);
    }
    shape.row_formula("User", None, RowKey::name("Note"), "Value", "Connections.X3", "2").row_formula(
        "User",
        None,
        RowKey::name("DiaCraftAddedPoints"),
        "Value",
        "0*(1*Connections.X3)",
        "0",
    )
}

fn plain_instance(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id).master(MASTER).cell("PinX", "0").cell("PinY", "0")
}

fn own_point_instance(id: u32) -> ShapeBuilder {
    point(plain_instance(id), 2, 2.0, 0.75)
}

fn shape_on(s: &Session, page: u32, id: u32) -> ShapeRef {
    doc(s).find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

fn master_at(s: &Session) -> ShapeRef {
    let at = doc(s).master(MASTER).and_then(|m| m.shapes.iter().position(|shape| shape.id == MASTER_SHAPE)).expect("the master shape");
    ShapeRef { owner: Owner::Master(MASTER), path: vec![u32::try_from(at).unwrap()] }
}

fn points_on(s: &Session, page: u32, id: u32) -> Vec<(u32, (f64, f64))> {
    let sheet = SheetRef::Shape(shape_on(s, page, id));
    let rows = Resolver::new(doc(s)).effective_rows(&sheet, &SectionKey::new("Connection", None)).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let number = |name: &str| {
                row.cells
                    .iter()
                    .find(|(n, _)| n.as_str() == name)
                    .and_then(|(_, found)| found.value.cell)
                    .and_then(|cell| cell.value.as_ref())
                    .and_then(|value| value.number())
                    .unwrap_or(0.0)
            };
            let ix = match row.key {
                RowKey::Ix(ix) => ix,
                RowKey::Name(_) => panic!("a named point"),
            };
            (ix, (number("X"), number("Y")))
        })
        .collect()
}

fn own_rows_on(s: &Session, page: u32, id: u32) -> Vec<(Option<u32>, bool)> {
    doc(s)
        .shape(&shape_on(s, page, id))
        .unwrap()
        .sheet
        .sections
        .iter()
        .find(|section| section.name.as_str() == "Connection")
        .map(|section| section.rows.iter().map(|row| (row.ix, row.del)).collect())
        .unwrap_or_default()
}

fn master_connection_rows(s: &Session) -> Vec<(Option<u32>, bool)> {
    doc(s)
        .master(MASTER)
        .and_then(|master| master.shapes.iter().find(|shape| shape.id == MASTER_SHAPE))
        .and_then(|shape| shape.sheet.sections.iter().find(|section| section.name.as_str() == "Connection"))
        .map(|section| section.rows.iter().map(|row| (row.ix, row.del)).collect())
        .unwrap_or_default()
}

fn formula_at(s: &Session, at: &ShapeRef, addr: &CellAddr) -> Option<String> {
    Resolver::new(doc(s)).resolve(&SheetRef::Shape(at.clone()), addr)?.formula.cell?.formula.text().map(str::to_owned)
}

fn value_at(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    Resolver::new(doc(s))
        .resolve(&SheetRef::Shape(shape_on(s, page, id)), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell)
        .and_then(|cell| cell.value.as_ref())
        .and_then(|value| value.number())
        .unwrap_or_else(|| panic!("shape {id} on page {page} has no number {cell}"))
}

fn connect_of_on(s: &Session, page: u32, line: u32) -> Option<(u32, u32, String)> {
    doc(s)
        .page(page)
        .unwrap()
        .connects
        .iter()
        .find(|c| c.from_sheet == line && c.from_cell.as_deref() == Some("BeginX"))
        .map(|c| (c.to_sheet, c.to_part.unwrap(), c.to_cell.as_deref().unwrap_or("").to_owned()))
}

fn named_points(formula: &str) -> Vec<u32> {
    ["Connections.X", "Connections.Y"]
        .iter()
        .flat_map(|head| formula.match_indices(head).map(|(at, _)| at + head.len()))
        .filter_map(|at| formula[at..].chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u32>().ok())
        .map(|n| n - 1)
        .collect()
}

fn glued_to_on(s: &Session, page: u32, line: u32) -> Option<u32> {
    let at = shape_on(s, page, line);
    let formulas: Vec<u32> = ["BeginX", "BeginY"]
        .iter()
        .filter_map(|cell| formula_at(s, &at, &CellAddr::direct(cell)))
        .flat_map(|formula| named_points(&formula))
        .collect();
    let Some((_, part, cell)) = connect_of_on(s, page, line) else {
        assert_eq!(formulas, Vec::<u32>::new(), "line {line} on page {page} is free and its formulas name a point");
        return None;
    };
    let ix = part - 100;
    assert_eq!(cell, format!("Connections.X{}", ix + 1), "line {line} on page {page}: the cell and the part");
    assert!(!formulas.is_empty() && formulas.iter().all(|n| *n == ix), "line {line} on page {page}: part {part}, formulas {formulas:?}");
    Some(ix)
}

fn begin_on(s: &Session, page: u32, line: u32) -> (f64, f64) {
    (value_at(s, page, line, "BeginX"), value_at(s, page, line, "BeginY"))
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3
}

fn scene() -> (Session, BTreeMap<(u32, u32), u32>) {
    let built = DocBuilder::new()
        .master(MASTER, MasterBuilder::new().shape(master_shape()))
        .page(FIRST.0, PageBuilder::new().shape(plain_instance(FIRST.1)))
        .page(SECOND.0, PageBuilder::new().shape(own_point_instance(SECOND.1)))
        .build();
    let mut s = session_with(built);
    let mut lines = BTreeMap::new();
    for (page, id) in [FIRST, SECOND] {
        for k in [0_u32, 2] {
            let (to_x, to_y) = (4.0 + f64::from(page), 4.0 + f64::from(k));
            let line = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": id, "point": k}, "to": {"x": to_x, "y": to_y}})));
            lines.insert((page, k), line);
        }
    }
    (s, lines)
}

fn page_shape_for(page: u32) -> (u32, u32) {
    if page == FIRST.0 { FIRST } else { SECOND }
}

fn assert_after_middle_deleted(s: &Session, lines: &BTreeMap<(u32, u32), u32>) {
    assert_eq!(master_connection_rows(s), [(Some(0), false), (Some(1), false)]);
    assert_eq!(formula_at(s, &master_at(s), &CellAddr::in_row("User", None, RowKey::name("Note"), "Value")).as_deref(), Some("Connections.X2"));
    assert_eq!(
        formula_at(s, &master_at(s), &CellAddr::in_row("User", None, RowKey::name("DiaCraftAddedPoints"), "Value")).as_deref(),
        Some("0*(1*Connections.X2)")
    );
    for page in [FIRST.0, SECOND.0] {
        let (_, id) = page_shape_for(page);
        let third = if page == FIRST.0 { (2.0, 0.5) } else { (2.0, 0.75) };
        assert_eq!(points_on(s, page, id), [(0, (0.0, 0.5)), (1, third)], "points of shape {id} on page {page}");
        for (k, new_ix, place) in [(0_u32, 0_u32, (0.0, 0.5)), (2, 1, third)] {
            let line = lines[&(page, k)];
            assert_eq!(glued_to_on(s, page, line), Some(new_ix), "line {line} from point {k} on page {page}");
            assert!(near(begin_on(s, page, line), place), "line {line} on page {page} begins at {:?}", begin_on(s, page, line));
            let (to_sheet, part, cell) = connect_of_on(s, page, line).unwrap();
            assert_eq!((to_sheet, part), (id, 100 + new_ix));
            assert_eq!(cell, format!("Connections.X{}", new_ix + 1));
        }
    }
    assert!(own_rows_on(s, FIRST.0, FIRST.1).is_empty(), "the first instance keeps holding none of its own");
    assert_eq!(own_rows_on(s, SECOND.0, SECOND.1), [(Some(1), false)], "the moved point of the second instance is its own at row 1");
}

#[test]
fn deleting_the_middle_point_of_a_master_numbers_it_and_its_instances_and_their_lines_without_a_gap() {
    let (mut s, lines) = scene();
    let before = snapshot(&s);
    let steps = undo_steps(&s);
    run(&mut s, "sheet.delete_row", json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "row": 2}));
    assert_eq!(undo_steps(&s), steps + 1, "the whole change is one step");
    assert_after_middle_deleted(&s, &lines);
    let after = snapshot(&s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes the deletion back whole");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, after.document, "one redo brings it back whole");
    assert_after_middle_deleted(&s, &lines);
    let dir = Dir::new();
    let path = dir.path("points.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let again = opened(&path);
    assert_after_middle_deleted(&again, &lines);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn deleting_the_middle_point_in_the_master_window_changes_the_pages_only_with_update() {
    let (mut s, _) = scene();
    let before = snapshot(&s);
    let steps = undo_steps(&s);
    let window = run(&mut s, "master.edit", json!({"master": MASTER}))["document"].as_str().unwrap().to_owned();
    run(&mut s, "sheet.delete_row", json!({"page": 1, "id": MASTER_SHAPE, "section": "Connections", "row": 2}));
    run(&mut s, "master.close", json!({"update": false, "document": window}));
    assert_eq!(snapshot(&s).document, before.document, "No changes nothing of the pages and master");
    assert_eq!(undo_steps(&s), steps, "No adds no step");

    let (mut s, lines) = scene();
    let before = snapshot(&s);
    let steps = undo_steps(&s);
    let window = run(&mut s, "master.edit", json!({"master": MASTER}))["document"].as_str().unwrap().to_owned();
    run(&mut s, "sheet.delete_row", json!({"page": 1, "id": MASTER_SHAPE, "section": "Connections", "row": 2}));
    run(&mut s, "master.close", json!({"update": true, "document": window}));
    assert_eq!(undo_steps(&s), steps + 1, "the update is one step");
    assert_after_middle_deleted(&s, &lines);
    let after = snapshot(&s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes the update back whole");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, after.document, "one redo brings it back whole");
    assert_after_middle_deleted(&s, &lines);
}

#[test]
fn a_point_added_to_the_master_in_the_middle_and_at_the_end_moves_the_instances_and_their_lines() {
    let (mut s, lines) = scene();
    run(&mut s, "sheet.add_row", json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "before": 2}));
    assert_eq!(master_connection_rows(&s), [(Some(0), false), (Some(1), false), (Some(2), false), (Some(3), false)]);
    assert_eq!(formula_at(&s, &master_at(&s), &CellAddr::in_row("User", None, RowKey::name("Note"), "Value")).as_deref(), Some("Connections.X4"));
    assert_eq!(
        formula_at(&s, &master_at(&s), &CellAddr::in_row("User", None, RowKey::name("DiaCraftAddedPoints"), "Value")).as_deref(),
        Some("0*(1*Connections.X4)")
    );
    for page in [FIRST.0, SECOND.0] {
        let (_, id) = page_shape_for(page);
        let third = if page == FIRST.0 { (2.0, 0.5) } else { (2.0, 0.75) };
        let got = points_on(&s, page, id);
        assert_eq!(got.iter().map(|(ix, _)| *ix).collect::<Vec<_>>(), vec![0, 1, 2, 3], "points of shape {id} on page {page}");
        assert!(near(got[0].1, (0.0, 0.5)) && near(got[3].1, third), "the old points stay in place: {got:?}");
        assert_eq!(glued_to_on(&s, page, lines[&(page, 0)]), Some(0));
        assert_eq!(glued_to_on(&s, page, lines[&(page, 2)]), Some(3));
        assert!(near(begin_on(&s, page, lines[&(page, 2)]), third));
    }
    assert_eq!(own_rows_on(&s, SECOND.0, SECOND.1), [(Some(3), false)]);

    let (mut s, lines) = scene();
    run(&mut s, "sheet.add_row", json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections"}));
    assert_eq!(master_connection_rows(&s), [(Some(0), false), (Some(1), false), (Some(2), false), (Some(3), false)]);
    assert_eq!(formula_at(&s, &master_at(&s), &CellAddr::in_row("User", None, RowKey::name("Note"), "Value")).as_deref(), Some("Connections.X3"));
    for page in [FIRST.0, SECOND.0] {
        let (_, id) = page_shape_for(page);
        let third = if page == FIRST.0 { (2.0, 0.5) } else { (2.0, 0.75) };
        let got = points_on(&s, page, id);
        assert_eq!(got.iter().map(|(ix, _)| *ix).collect::<Vec<_>>(), vec![0, 1, 2, 3], "points of shape {id} on page {page}");
        assert!(near(got[2].1, third), "the old third point stays in place: {got:?}");
        assert_eq!(glued_to_on(&s, page, lines[&(page, 0)]), Some(0));
        assert_eq!(glued_to_on(&s, page, lines[&(page, 2)]), Some(2));
        assert!(near(begin_on(&s, page, lines[&(page, 2)]), third));
    }
    assert_eq!(own_rows_on(&s, SECOND.0, SECOND.1), [(Some(2), false)]);
}

fn gap_master_drawing() -> Vec<u8> {
    let shape = r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="0"/><Cell N="PinY" V="0"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/>
<Section N="Connection">
<Row IX="0"><Cell N="X" V="0"/><Cell N="Y" V="0.5"/><Cell N="DirX" V="0"/><Cell N="DirY" V="1"/><Cell N="Type" V="0"/></Row>
<Row IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0.5"/><Cell N="DirX" V="0"/><Cell N="DirY" V="1"/><Cell N="Type" V="0"/></Row>
</Section></Shape>"#;
    VsdxBuilder::new().master(MasterSpec::new(1, "Gap").shapes(shape)).page(PageSpec::new(1, "Page-1")).build()
}

#[test]
fn a_master_with_a_gap_keeps_it_on_disk_and_loses_it_in_a_dropped_shape() {
    let dir = Dir::new();
    let original = gap_master_drawing();
    let path = dir.write("gap.vsdx", &original);
    let mut s = opened(&path);
    run(&mut s, "file.save", json!({}));
    let first = dir.read("gap.vsdx");
    let drawn = |bytes: &[u8]| {
        let mut parts = parts_of(bytes);
        parts.retain(|name, _| !name.starts_with("/docProps/"));
        parts
    };
    assert_eq!(drawn(&first), drawn(&original), "a save with no edit keeps the drawing's parts");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("gap.vsdx"), first, "a save with no edit writes the same bytes");
    let before = master_connection_rows(&s);
    assert_eq!(before, [(Some(0), false), (Some(2), false)]);
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Gap", "page": 1, "x": 1.0, "y": 1.0})));
    let got = points_on(&s, 1, dropped);
    assert_eq!(got.iter().map(|(ix, _)| *ix).collect::<Vec<_>>(), vec![0, 1], "the dropped shape has no gap");
    assert!(near(got[0].1, (0.0, 0.5)) && near(got[1].1, (2.0, 0.5)), "the dropped shape keeps its places: {got:?}");
    assert_eq!(master_connection_rows(&s), before, "the master of the file stays as it is");
}

/// The plain instance on page 1 and lines from the points `from` of it, by point.
fn one_instance(instance: ShapeBuilder, from: &[u32]) -> (Session, BTreeMap<u32, u32>) {
    let built = DocBuilder::new().master(MASTER, MasterBuilder::new().shape(master_shape())).page(1, PageBuilder::new().shape(instance)).build();
    let mut s = session_with(built);
    let mut lines = BTreeMap::new();
    for &k in from {
        let line =
            id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 10, "point": k}, "to": {"x": 5.0, "y": 4.0 + f64::from(k)}})));
        lines.insert(k, line);
    }
    (s, lines)
}

fn places_on(s: &Session, id: u32) -> Vec<(f64, f64)> {
    points_on(s, 1, id).into_iter().map(|(_, place)| place).collect()
}

fn numbers_on(s: &Session, id: u32) -> Vec<u32> {
    points_on(s, 1, id).into_iter().map(|(ix, _)| ix).collect()
}

fn delete_master_point(s: &mut Session, row: u32) {
    run(s, "sheet.delete_row", json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "row": row}));
}

#[test]
fn a_point_an_instance_added_stays_behind_the_points_of_its_master() {
    let (mut s, lines) = one_instance(point(plain_instance(10), 3, 1.0, 1.0), &[2, 3]);
    run(&mut s, "sheet.add_row", json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "before": 2}));
    assert_eq!(numbers_on(&s, 10), [0, 1, 2, 3, 4], "the added point of the instance takes no number of the master's");
    assert!(near(places_on(&s, 10)[3], (2.0, 0.5)) && near(places_on(&s, 10)[4], (1.0, 1.0)), "{:?}", places_on(&s, 10));
    assert_eq!((glued_to_on(&s, 1, lines[&2]), glued_to_on(&s, 1, lines[&3])), (Some(3), Some(4)));
    assert!(near(begin_on(&s, 1, lines[&2]), (2.0, 0.5)) && near(begin_on(&s, 1, lines[&3]), (1.0, 1.0)));
    delete_master_point(&mut s, 2);
    delete_master_point(&mut s, 1);
    assert_eq!(numbers_on(&s, 10), [0, 1, 2]);
    assert_eq!((glued_to_on(&s, 1, lines[&2]), glued_to_on(&s, 1, lines[&3])), (Some(1), Some(2)));
    assert!(near(begin_on(&s, 1, lines[&2]), (2.0, 0.5)) && near(begin_on(&s, 1, lines[&3]), (1.0, 1.0)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_instance_that_numbered_its_points_again_keeps_them_and_its_lines() {
    // The instance loses its first point, then its middle one: the line that stays, and the point of the master that is then deleted.
    for (own_row, kept_line, master_row, held) in [(1, 1, 2, [(1.0, 0.5), (2.0, 0.5)]), (2, 0, 1, [(0.0, 0.5), (2.0, 0.5)])] {
        let (mut s, lines) = one_instance(plain_instance(10), &[0, 1]);
        run(&mut s, "sheet.delete_row", json!({"page": 1, "id": 10, "section": "Connections", "row": own_row}));
        let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 10, "point": 1}, "to": {"x": 5.0, "y": 0.0}})));
        let same = |s: &Session, when: &str| {
            assert_eq!(numbers_on(s, 10), [0, 1], "row {own_row} {when}");
            assert!(near(places_on(s, 10)[0], held[0]) && near(places_on(s, 10)[1], held[1]), "row {own_row} {when}: {:?}", places_on(s, 10));
            assert_eq!((glued_to_on(s, 1, lines[&kept_line]), glued_to_on(s, 1, line)), (Some(0), Some(1)), "row {own_row} {when}");
            assert!(near(begin_on(s, 1, lines[&kept_line]), held[0]) && near(begin_on(s, 1, line), held[1]), "row {own_row} {when}");
        };
        same(&s, "before the master changes");
        delete_master_point(&mut s, master_row);
        same(&s, "after the master lost a point");
        run(&mut s, "sheet.add_row", json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "before": 1}));
        same(&s, "after the master got a first point");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_line_on_the_point_the_master_loses_goes_onto_the_whole_instance() {
    let (mut s, lines) = one_instance(plain_instance(10), &[1, 2]);
    delete_master_point(&mut s, 2);
    let (to, part, _) = connect_of_on(&s, 1, lines[&1]).expect("the line stays glued to the shape");
    assert!(to == 10 && part < 100, "shape {to}, part {part}");
    let (x, y) = begin_on(&s, 1, lines[&1]);
    assert!((-1.0e-3..=2.001).contains(&x) && (-1.0e-3..=1.001).contains(&y), "the end stays on the shape: {x}, {y}");
    assert_eq!(glued_to_on(&s, 1, lines[&2]), Some(1));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_formula_that_names_the_point_the_master_loses_holds_the_deletion_back_in_words() {
    let anchor = plain_instance(10).row_formula("User", None, RowKey::name("Anchor"), "Value", "Connections.X2", "1");
    let (mut s, _) = one_instance(anchor, &[]);
    let before = snapshot(&s);
    let refused = s
        .execute("sheet.delete_row", &json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "row": 2}))
        .expect_err("a formula names the point");
    let words = refused.to_string();
    assert!(words.contains("Sheet.10!User.Anchor names the connection point of shape 10"), "{words}");
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn a_point_put_last_in_the_master_window_stands_before_the_points_the_instances_added() {
    let (mut s, lines) = one_instance(point(plain_instance(10), 3, 1.0, 1.0), &[3]);
    let window = run(&mut s, "master.edit", json!({"master": MASTER}))["document"].as_str().unwrap().to_owned();
    run(&mut s, "sheet.add_row", json!({"page": 1, "id": MASTER_SHAPE, "section": "Connections"}));
    run(&mut s, "master.close", json!({"update": true, "document": window}));
    assert_eq!(numbers_on(&s, 10), [0, 1, 2, 3, 4], "the new point of the master shows");
    assert!(near(places_on(&s, 10)[4], (1.0, 1.0)), "{:?}", places_on(&s, 10));
    assert_eq!(glued_to_on(&s, 1, lines[&3]), Some(4));
    assert!(near(begin_on(&s, 1, lines[&3]), (1.0, 1.0)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn more_copied_points_than_a_change_may_write_are_refused_in_words() {
    let mut shape = rectangle(MASTER_SHAPE, 2.0, 1.0);
    for ix in 0..500_u32 {
        shape = point(shape, ix, f64::from(ix) / 250.0, 0.5);
    }
    let mut page = PageBuilder::new();
    // A whole row at a number of the master, and a point behind the master's last: the shape takes a copy of all 500.
    for k in 0..900_u32 {
        page = page.shape(point(point(plain_instance(100 + k), 1, 1.0, 1.0), 500, 1.0, 0.0));
    }
    let built = DocBuilder::new().master(MASTER, MasterBuilder::new().shape(shape)).page(1, page).build();
    let mut s = session_with(built);
    let before = snapshot(&s);
    let refused = s
        .execute("sheet.delete_row", &json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "row": 1}))
        .expect_err("too much to copy");
    let words = refused.to_string();
    assert!(words.contains("would write more than 2000000 cells") && words.contains("nothing was changed"), "{words}");
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn two_thousand_instances_follow_a_deleted_point_of_their_master() {
    let mut page = PageBuilder::new();
    for k in 0..2_000_u32 {
        page = page.shape(plain_instance(100 + k));
    }
    let built = DocBuilder::new().master(MASTER, MasterBuilder::new().shape(master_shape())).page(1, page).build();
    let mut s = session_with(built);
    let started = std::time::Instant::now();
    s.execute("sheet.delete_row", &json!({"master": MASTER, "id": MASTER_SHAPE, "section": "Connections", "row": 2}))
        .expect("the deletion of the master's middle point");
    let took = started.elapsed();
    eprintln!("dropping the middle point of a master with 2,000 instances took {took:?}");
    assert_eq!(master_connection_rows(&s), [(Some(0), false), (Some(1), false)]);
    for k in 0..2_000_u32 {
        let got = points_on(&s, 1, 100 + k);
        assert_eq!(got.iter().map(|(ix, _)| *ix).collect::<Vec<_>>(), vec![0, 1], "instance {}", 100 + k);
    }
}
