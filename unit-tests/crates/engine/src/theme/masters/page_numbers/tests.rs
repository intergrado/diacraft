//! Which groups are given the numbers of their page: those that draw nothing, are linked to the style for a part of their look, and say nothing themselves.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Links, ShapeList, ShapeType};

use super::*;

const PAGE: u32 = 1;
const THEME: u32 = 9;

fn group(id: u32, links: [u32; 3], members: Vec<Shape>) -> Shape {
    let mut shape = Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members.into_iter().map(Arc::new).collect()), ..Shape::new(id) };
    let [line, fill, text] = links.map(Some);
    Arc::make_mut(&mut shape.sheet).links = Links { line, fill, text };
    shape
}

fn of_page(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    let mut page = diacraft_doc::Page::new(PAGE, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

/// The numbers that the group at `path` of `doc` holds after it was asked for.
fn given(mut doc: Document, path: &[u32]) -> Vec<Option<f64>> {
    let at = ShapeRef { owner: Owner::Page(PAGE), path: path.to_vec() };
    read_the_page(&mut doc, vec![at.clone()], THEME).unwrap();
    let sheet = &doc.shape(&at).unwrap().sheet;
    page_cells().map(|name| sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number())).collect()
}

#[test]
fn a_group_that_is_linked_for_a_part_gets_the_eight_numbers_and_any_other_none() {
    for (links, gets) in [
        ([THEME, 0, 0], true),
        ([0, THEME, 0], true),
        ([0, 0, THEME], true),
        ([THEME, THEME, 0], true),
        ([THEME; 3], false),
        ([0; 3], false),
        ([3, 0, 0], false),
    ] {
        let number = gets.then_some(65_534.0);
        assert_eq!(given(of_page(vec![group(5, links, Vec::new())]), &[0]), [number; 8], "{links:?}");
    }
}

#[test]
fn a_group_that_says_itself_what_it_reads_keeps_what_it_says() {
    let mut held = group(5, [THEME, 0, 0], Vec::new());
    Arc::make_mut(&mut held.sheet).set_cell(&CellAddr::direct("ColorSchemeIndex"), Cell::constant(Value::from_text("0"))).unwrap();
    let numbers = given(of_page(vec![held]), &[0]);
    assert_eq!(numbers.iter().flatten().copied().collect::<Vec<f64>>(), [0.0], "its own 0 and no other");
}

/// A group in another one reads its page by its line, and what the outer one says where that is locked: with numbers of its own it would pass that over.
#[test]
fn a_group_in_a_group_of_the_page_gets_them_only_where_its_line_is_not_linked() {
    for (links, gets) in [([THEME, 0, 0], false), ([0, THEME, 0], true)] {
        let doc = of_page(vec![group(4, [0; 3], vec![group(5, links, Vec::new())])]);
        assert_eq!(given(doc, &[0, 0]), [gets.then_some(65_534.0); 8], "{links:?}");
    }
}
