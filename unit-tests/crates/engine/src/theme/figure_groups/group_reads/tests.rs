//! What members read of their groups: which cells count, for which family, and what one look at a page costs.

use std::sync::Arc;

use diacraft_doc::{CellAddr, ShapeType, Value};

use super::*;
use crate::theme::{follow_work, reset_follow_work};

const PAGE: u32 = 1;

fn shape(id: u32, cells: &[(CellAddr, &str)]) -> Shape {
    let mut sheet = Sheet::default();
    for (addr, formula) in cells {
        sheet.set_cell(addr, Cell::with_formula(formula, Some(Value::from_text("0")))).unwrap();
    }
    Shape { sheet: Arc::new(sheet), ..Shape::new(id) }
}

fn group(id: u32, members: Vec<Shape>) -> Shape {
    Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members.into_iter().map(Arc::new).collect()), ..Shape::new(id) }
}

fn of_page(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    let mut page = diacraft_doc::Page::new(PAGE, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

fn at(path: &[u32]) -> ShapeRef {
    ShapeRef { owner: Owner::Page(PAGE), path: path.to_vec() }
}

fn direct(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

fn words(name: &str) -> CellAddr {
    CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), name)
}

/// What the group 5 is read for by one member that holds `formula` in `addr`.
fn read_by(addr: CellAddr, formula: &str) -> Reached {
    let doc = of_page(vec![group(5, vec![shape(6, &[(addr, formula)])])]);
    GroupReads::default().of(&doc, &at(&[0]), None)
}

#[test]
fn each_family_is_told_by_the_cell_that_is_read_and_not_by_the_one_that_reads_it() {
    let [line, fill, text] = [[true, false, false], [false, true, false], [false, false, true]];
    for (addr, formula, read) in [
        (direct("LineColor"), "Sheet.5!LineColor", line),
        (direct("LineWeight"), "Sheet.5!LineWeight*13/9", line),
        (direct("Rounding"), "Sheet.5!Rounding", line),
        (direct("FillForegnd"), "Sheet.5!LineColor", line),
        (direct("FillForegnd"), "GUARD(TINT(Sheet.5!FillForegnd,45))", fill),
        (direct("LineColor"), "sheet.5!FILLFOREGND", fill),
        (direct("ShdwPattern"), "Sheet.5!ShdwPattern", fill),
        (direct("GlowSize"), "Sheet.5!GlowSize", fill),
        (words("Color"), "Sheet.5!Char.Color", text),
        (words("Font"), "Sheet.5!Character.Font", text),
        (words("Color"), "Sheet.5!LineColor", line),
        (direct("FillForegnd"), "IF(Sheet.5!FillPattern=0,Sheet.5!LineColor,Sheet.5!Char.Color)", [true; 3]),
    ] {
        assert_eq!(read_by(addr.clone(), formula), read, "{addr:?} {formula}");
    }
}

#[test]
fn what_no_theme_gives_and_what_is_no_part_of_a_look_are_not_counted() {
    for (addr, formula) in [
        (direct("LineColor"), "Sheet.7!LineColor"),
        (direct("LineColor"), "Sheet.5!Width"),
        (direct("LineColor"), "Sheet.5!User.Ink"),
        (direct("LineColor"), "ThePage!LineColor"),
        (direct("LineColor"), "LineWeight"),
        (direct("LineColor"), "RGB(0,0,0)"),
        (words("Size"), "Sheet.5!Char.Size"),
        (direct("Width"), "Sheet.5!LineWeight*4"),
        (CellAddr::in_row("User", None, diacraft_doc::RowKey::name("Ink"), "Value"), "Sheet.5!LineColor"),
    ] {
        assert_eq!(read_by(addr.clone(), formula), [false; 3], "{addr:?} {formula}");
    }
}

/// A member at any depth reads the nearest group of the number, and each group of a page is told by one look at the outermost.
#[test]
fn a_member_reads_a_group_round_it_at_any_depth_and_the_groups_in_one_another_are_looked_at_once() {
    let inner = group(8, vec![shape(9, &[(direct("LineColor"), "Sheet.5!LineColor")]), shape(10, &[(direct("FillForegnd"), "Sheet.8!FillForegnd")])]);
    let doc = of_page(vec![group(5, vec![shape(6, &[]), inner]), group(12, vec![shape(13, &[(direct("LineColor"), "Sheet.5!LineColor")])])]);
    let mut reads = GroupReads::default();
    reset_follow_work();
    assert_eq!(reads.of(&doc, &at(&[0]), None), [true, false, false], "the outer group");
    assert_eq!(reads.of(&doc, &at(&[0, 1]), None), [false, true, false], "the group in it");
    assert_eq!(follow_work().members_read, 4, "the four shapes in the outer group, once");
    assert_eq!(reads.of(&doc, &at(&[1]), None), [false; 3], "a member names a group that it is not in");
    assert_eq!(follow_work().members_read, 5);
}

/// The members of an instance read what those of its master do, and a master is looked at once for all of them.
#[test]
fn a_master_is_looked_at_once_for_all_its_instances() {
    let mut doc = of_page((0..100).map(|k| group(100 + k, vec![shape(1_000 + k, &[])])).collect());
    let symbol = group(5, vec![shape(6, &[(direct("LineColor"), "Sheet.5!LineColor")]), shape(7, &[(words("Color"), "Sheet.5!Char.Color")])]);
    let shapes = ShapeList::from_vec(vec![Arc::new(symbol)]);
    doc.masters.push(Arc::new(diacraft_doc::Master { id: 3, shapes, ..diacraft_doc::Master::default() }));
    let stands = MasterShape { master: 3, path: vec![0] };
    let mut reads = GroupReads::default();
    reset_follow_work();
    for k in 0..100 {
        assert_eq!(reads.of(&doc, &at(&[k]), Some(&stands)), [true, false, true], "instance {k}");
    }
    assert_eq!(follow_work().members_read, 100 + 2);
    assert_eq!(reads.of(&doc, &ShapeRef { owner: Owner::Master(3), path: vec![0] }, None), [true, false, true], "the master's own shape");
}
