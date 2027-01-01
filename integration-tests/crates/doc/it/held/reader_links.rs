//! The links that the reader of an `.odg` gives a shape of a master are taken off, and those that a file names stay.

use std::sync::Arc;

use diacraft_doc::{
    CellAddr, Document, LeftLinks, Links, MAX_MASTER_CELLS, Owner, ReaderLinks, Resolver, RowKey, Shape, ShapeRef, SheetRef, TooManyCells,
    is_from_odg,
};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

const THEME: u32 = 7;

fn same(id: u32) -> Links {
    Links { line: Some(id), fill: Some(id), text: Some(id) }
}

fn at(path: &[u32]) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: path.to_vec() }
}

fn links_of(doc: &Document, path: &[u32]) -> Links {
    doc.shape(&at(path)).unwrap().sheet.links
}

fn value(doc: &Document, path: &[u32], addr: &CellAddr) -> Option<String> {
    let resolver = Resolver::new(doc);
    let found = resolver.resolve(&SheetRef::Shape(at(path)), addr)?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
}

/// A master's shape with a weight, an end and letters of its own, its links `theirs`, a style of the theme that says each of them, one that a person made, and the shapes of `page`.
fn drawing(theirs: Links, page: PageBuilder) -> Document {
    let size = |sheet: StyleBuilder, value: &str| sheet.row_cell("Character", None, RowKey::Ix(0), "Size", value);
    let master = ShapeBuilder::new(5).links(theirs.line, theirs.fill, theirs.text).cell("LineWeight", "0.02").cell("FillPattern", "0");
    let master = master.row_cell("Character", None, RowKey::Ix(0), "Size", "10");
    let theme = size(StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)).cell("LineWeight", "0.05").cell("LineColor", "4"), "12");
    DocBuilder::new()
        .root(|root| root.cell("LineWeight", "0.01").cell("FillPattern", "1").cell("LineColor", "0"))
        .style(3, StyleBuilder::new().name("Mine").links(Some(0), Some(0), Some(0)).cell("LineWeight", "0.09"))
        .style(THEME, theme)
        .master(1, MasterBuilder::new().shape(master))
        .page(1, page)
        .build()
}

fn linked(id: u32, links: Links) -> ShapeBuilder {
    ShapeBuilder::new(id).master(1).links(links.line, links.fill, links.text)
}

/// Takes the links off → how many shapes changed, and how many cells they were given.
fn leave(doc: &mut Document, whose: ReaderLinks) -> Result<(usize, usize), TooManyCells> {
    leave_within(doc, whose, MAX_MASTER_CELLS)
}

fn leave_within(doc: &mut Document, whose: ReaderLinks, most: u64) -> Result<(usize, usize), TooManyCells> {
    let left = LeftLinks::of(doc, whose, || most)?;
    let changed = (left.shapes(), left.cells());
    left.take_off(doc);
    Ok(changed)
}

fn left(theirs: Links, page: PageBuilder) -> (usize, Document) {
    let mut doc = drawing(theirs, page);
    let (changed, _) = leave(&mut doc, ReaderLinks::OfAll).unwrap();
    (changed, doc)
}

#[test]
fn a_link_to_the_root_is_taken_off_a_shape_of_a_master_and_no_other() {
    let page = PageBuilder::new().shape(linked(10, same(0))).shape(ShapeBuilder::new(11).links(Some(0), Some(0), Some(0))).shape(linked(12, same(3)));
    let (changed, doc) = left(same(3), page);
    assert_eq!(changed, 1);
    assert_eq!((links_of(&doc, &[0]), links_of(&doc, &[1]), links_of(&doc, &[2])), (Links::default(), same(0), same(3)));
    assert_eq!(value(&doc, &[0], &CellAddr::direct("LineWeight")).as_deref(), Some("0.02"), "the master's again");
}

#[test]
fn a_member_that_stands_for_a_part_of_the_master_has_none_either() {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).group().child(ShapeBuilder::new(6).cell("LineWeight", "0.02")));
    let group = linked(10, same(0)).group().child(ShapeBuilder::new(11).master_shape(6).links(Some(0), Some(0), Some(0)));
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(group)).build();
    assert_eq!(leave(&mut doc, ReaderLinks::OfAll), Ok((2, 0)));
    assert_eq!((links_of(&doc, &[0]), links_of(&doc, &[0, 0])), (Links::default(), Links::default()));
}

#[test]
fn three_links_to_the_theme_go_where_the_masters_shape_has_the_theme() {
    let (changed, doc) = left(same(THEME), PageBuilder::new().shape(linked(10, same(THEME))));
    assert_eq!((changed, links_of(&doc, &[0])), (1, Links::default()));
    let read = |cell: &str| value(&doc, &[0], &CellAddr::direct(cell));
    assert_eq!((read("LineWeight").as_deref(), read("LineColor").as_deref()), (Some("0.02"), Some("4")), "the master's weight and the theme's color");
}

/// The shape followed the theme by links of its own, and showed its master's cells first.
#[test]
fn three_links_to_the_theme_stay_where_the_master_has_none_and_the_shape_holds_what_it_showed() {
    let (changed, doc) = left(same(0), PageBuilder::new().shape(linked(10, same(THEME))));
    assert_eq!((changed, links_of(&doc, &[0])), (1, same(THEME)));
    let read = |cell: &str| value(&doc, &[0], &CellAddr::direct(cell));
    assert_eq!((read("LineWeight").as_deref(), read("FillPattern").as_deref(), read("LineColor").as_deref()), (Some("0.02"), Some("0"), Some("4")));
    let size = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
    assert_eq!(value(&doc, &[0], &size).as_deref(), Some("10"));
    let held = &doc.shape(&at(&[0])).unwrap().sheet;
    assert!(held.cell("LineColor").is_none(), "what the master does not say is the theme's");
    // Read again, nothing is left to do.
    let mut again = doc.clone();
    assert_eq!(leave(&mut again, ReaderLinks::OfAll), Ok((0, 0)));
    assert!(again.pages.iter().zip(doc.pages.iter()).all(|(now, was)| Arc::ptr_eq(now, was)), "the page is the very one it was");
}

/// A link to the theme for a part of the look alone is a person's.
#[test]
fn a_link_to_the_theme_for_one_family_stays_as_it_is() {
    let own = Links { line: Some(THEME), fill: None, text: None };
    let (changed, doc) = left(same(0), PageBuilder::new().shape(linked(10, own)));
    assert_eq!((changed, links_of(&doc, &[0])), (0, own));
}

#[test]
fn a_drawing_of_diacrafts_own_loses_the_links_of_the_shapes_that_came_from_an_odg() {
    let mut doc = drawing(same(3), PageBuilder::new().shape(linked(10, same(0))).shape(linked(11, same(0))));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape: &mut Shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    shape.ext.make_mut().odf.style_name = Some(Arc::from("gr1"));
    assert!(is_from_odg(shape));
    assert_eq!(leave(&mut doc, ReaderLinks::OfThoseThatCameFromOne), Ok((1, 0)));
    assert_eq!((links_of(&doc, &[0]), links_of(&doc, &[1])), (Links::default(), same(0)));
}

#[test]
fn a_shape_whose_master_is_not_there_keeps_its_links() {
    let lost = ShapeBuilder::new(10).master(9).links(Some(0), Some(0), Some(0));
    let (changed, doc) = left(same(0), PageBuilder::new().shape(lost));
    assert_eq!((changed, links_of(&doc, &[0])), (0, same(0)));
}

/// A page of `shapes` shapes that follow the theme themselves, each of the master whose shape is `master`; the theme says a size for the first ten rows of letters.
fn followers(master: ShapeBuilder, shapes: u32) -> Document {
    let theme = StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0));
    let theme = (0..10).fold(theme, |theme, ix| theme.row_cell("Character", None, RowKey::Ix(ix), "Size", "12"));
    let page = (0..shapes).fold(PageBuilder::new(), |page, at| page.shape(linked(10 + at, same(THEME))));
    DocBuilder::new().style(THEME, theme).master(1, MasterBuilder::new().shape(master)).page(1, page).build()
}

/// The shape of a master with `rows` rows of letters.
fn lettered(rows: u32) -> ShapeBuilder {
    let shape = ShapeBuilder::new(5).links(Some(0), Some(0), Some(0));
    (0..rows).fold(shape, |shape, ix| shape.row_cell("Character", None, RowKey::Ix(ix), "Size", "10"))
}

/// A great master and many shapes of it: its cells are gone through once for a family, and each shape costs a look at the ten that the theme hides, and one for itself and the family.
#[test]
fn a_great_master_is_gone_through_once_for_all_its_shapes() {
    let mut doc = followers(lettered(1_000), 400);
    let (once, each) = (3 * 2_002, 10 + 3);
    let before = doc.clone();
    assert_eq!(leave_within(&mut doc, ReaderLinks::OfAll, once + 400 * each - 1), Err(TooManyCells));
    assert!(doc == before, "past the most nothing is done");
    assert_eq!(leave_within(&mut doc, ReaderLinks::OfAll, once + 400 * each), Ok((400, 4_000)));
}

/// A section that holds nothing is looked at too.
#[test]
fn sections_that_hold_nothing_count_too() {
    let master = (0..1_000).fold(ShapeBuilder::new(5).links(Some(0), Some(0), Some(0)), |shape, ix| shape.del_section("Geometry", Some(ix)));
    let mut doc = followers(master, 1);
    assert_eq!(leave_within(&mut doc, ReaderLinks::OfAll, 3_000), Err(TooManyCells));
    assert_eq!(leave_within(&mut doc, ReaderLinks::OfAll, 3_010), Ok((0, 0)));
}

/// A formula that names a shape of the master is written anew for each shape of the page, and its length counts.
#[test]
fn a_long_formula_that_names_a_shape_of_the_master_counts_by_its_length() {
    let master = |formula: &str| ShapeBuilder::new(5).links(Some(0), Some(0), Some(0)).formula("LineWeight", formula, "0.02");
    let of = |formula: &str| {
        let theme = StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)).cell("LineWeight", "0.05");
        let shapes = MasterBuilder::new().shape(master(formula));
        let page = PageBuilder::new().shape(linked(10, same(THEME)));
        DocBuilder::new().style(THEME, theme).master(1, shapes).page(1, page).build()
    };
    let long = |name: &str| format!("{name}!Width*0+{}", "1+".repeat(3_200) + "0");
    assert_eq!(leave_within(&mut of(&long("Sheet.5")), ReaderLinks::OfAll, 200), Err(TooManyCells));
    assert_eq!(leave_within(&mut of(&long("Sheet.5")), ReaderLinks::OfAll, 300), Ok((1, 1)));
    assert_eq!(leave_within(&mut of(&long("ThePage")), ReaderLinks::OfAll, 200), Ok((1, 1)), "the shapes share one that names none");
}
