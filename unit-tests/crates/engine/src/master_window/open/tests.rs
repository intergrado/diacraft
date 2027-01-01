use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;

fn drawing() -> Document {
    let master = MasterBuilder::new().name("Box").shape(ShapeBuilder::new(7).cell("Width", "2")).shape(ShapeBuilder::new(9));
    DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ShapeBuilder::new(3).master(1))).build()
}

#[test]
fn a_window_holds_the_masters_shapes_on_one_page_and_no_master_and_no_other_page() {
    let owner = drawing();
    let window = window_document(&owner, 0).unwrap();
    assert!(window.masters.is_empty(), "a master dropped in the window is the window's own");
    assert_eq!(window.pages.len(), 1);
    let page = window.page(WINDOW_PAGE).unwrap();
    let ids: Vec<u32> = page.shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, [7, 9], "the shapes keep the IDs they have in the master");
    let master = owner.masters.get(0).unwrap();
    // The window's page says that it does not grow by itself, which the master's sheet does not say.
    let mut sheet = Arc::clone(&page.sheet);
    Arc::make_mut(&mut sheet).remove_cell(&diacraft_doc::CellAddr::direct("DrawingResizeType"));
    assert!(*sheet == *master.sheet, "the page sheet is the master's but for that cell");
    assert!(page.connects == master.connects);
}

#[test]
fn the_window_shares_what_the_owner_holds_beside_masters_and_pages() {
    let owner = drawing();
    let window = window_document(&owner, 0).unwrap();
    assert!(window.styles == owner.styles && window.colors == owner.colors && window.fonts == owner.fonts);
}

#[test]
fn a_master_that_is_not_there_is_refused() {
    assert!(window_document(&drawing(), 5).is_err());
}

#[test]
fn a_title_is_the_name_then_the_universal_name_then_the_number() {
    let named = Master { id: 4, name: Some(Arc::from("Box")), name_u: Some(Arc::from("BoxU")), ..Master::default() };
    assert_eq!(title_of(&named), "Box");
    let universal = Master { id: 4, name_u: Some(Arc::from(" BoxU ")), ..Master::default() };
    assert_eq!(title_of(&universal), "BoxU");
    let blank = Master { id: 4, name: Some(Arc::from("  ")), ..Master::default() };
    assert_eq!(title_of(&blank), "Master 4");
}

#[test]
fn a_long_name_is_cut_in_the_title() {
    let long = Master { id: 4, name: Some(Arc::from("x".repeat(500).as_str())), ..Master::default() };
    assert!(title_of(&long).chars().count() < 100);
}
