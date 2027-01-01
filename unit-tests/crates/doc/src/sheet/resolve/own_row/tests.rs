//! A row that a shape reads, as cells of its own.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::super::Resolver;
use crate::parts::document::Document;
use crate::parts::part::{Master, Page, Style};
use crate::parts::shape::{Shape, ShapeList, ShapeType};
use crate::sheet::cell::{Cell, FormulaSlot};
use crate::sheet::name::CellName;
use crate::sheet::sheet_ref::{Owner, ShapeRef, SheetRef};
use crate::sheet::value::Value;
use crate::sheet::{CellAddr, Row, RowKey, Section, SectionKey, Sheet};

fn letters(rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Character", None);
    section.rows.extend(rows);
    Arc::new(section)
}

fn text(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

/// Shape 1 of page 1 stands for the shape of master 1. The row 0 of the shape says `Style`, that of the master `Size` and `Color`, and that of the root style `Case` and `Style`.
fn drawing(of_master: Vec<(&str, Cell)>, of_shape: Vec<(&str, Cell)>) -> Document {
    let mut doc = Document::empty();
    let mut root = Style { id: 0, ..Style::default() };
    root.sheet =
        Arc::new(Sheet { sections: vec![letters(vec![Row::indexed(0, None, vec![("Case", text("2")), ("Style", text("4"))])])], ..Sheet::default() });
    doc.styles.push(Arc::new(root));
    let mut master_shape = Shape::new(5);
    Arc::make_mut(&mut master_shape.sheet).sections = vec![letters(vec![Row::indexed(0, None, of_master)])];
    let master = Master { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(master_shape)]), ..Master::default() };
    doc.masters.push(Arc::new(master));
    let mut shape = Shape { master: Some(1), ..Shape::new(1) };
    Arc::make_mut(&mut shape.sheet).sections = vec![letters(vec![Row::indexed(0, None, of_shape)])];
    let page = Page { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Page::new(1, "P") };
    doc.pages.push(Arc::new(page));
    doc
}

fn at() -> SheetRef {
    SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0] })
}

fn own(doc: &Document) -> BTreeMap<CellName, Cell> {
    let mut cells = BTreeMap::new();
    Resolver::new(doc).row_as_own_cells(&at(), &SectionKey::new("Character", None), 0, &mut cells);
    cells
}

#[test]
fn a_row_takes_what_the_master_and_the_root_style_give_it_with_its_formulas() {
    let size = Cell::with_formula("Height*0.1", Some(Value::from_text("0.1")));
    let doc = drawing(vec![("Size", size.clone()), ("Style", text("2"))], vec![("Style", text("1"))]);
    let cells = own(&doc);
    assert_eq!(cells.get("Style"), Some(&text("1")), "the shape's own");
    assert_eq!(cells.get("Size"), Some(&size), "the master's");
    assert_eq!(cells.get("Case"), Some(&text("2")), "the root style's, which the renderer reads for a shape with no style");
    assert_eq!(cells.len(), 3);
}

#[test]
fn a_cell_that_is_there_already_is_not_looked_up() {
    let doc = drawing(vec![("Size", text("0.1"))], Vec::new());
    let mut cells = BTreeMap::from([(CellName::new("Size"), text("0.5"))]);
    Resolver::new(&doc).row_as_own_cells(&at(), &SectionKey::new("Character", None), 0, &mut cells);
    assert_eq!(cells.get("Size"), Some(&text("0.5")));
}

/// `Sheet.5!` is a shape of the master where the master says it, and any shape of the page where the shape would.
#[test]
fn a_formula_of_the_master_that_names_one_of_its_sheets_is_taken_as_its_value() {
    let named = Cell::with_formula("Sheet.5!Height*0.1", Some(Value::from_text("0.1")));
    let doc = drawing(vec![("Size", named.clone())], Vec::new());
    let cells = own(&doc);
    let size = cells.get("Size").expect("the value stays");
    assert_eq!((size.formula.text(), size.value.as_ref().map(Value::text)), (None, Some("0.1")));

    let of_its_own = drawing(Vec::new(), vec![("Size", named.clone())]);
    assert_eq!(own(&of_its_own).get("Size"), Some(&named), "the shape's own formula names a shape of its page");
}

/// What the shape holds of `Size` once it says the cell itself.
fn size_of_its_own(doc: &Document) -> Option<Cell> {
    let resolver = Resolver::new(doc);
    let found = resolver.resolve(&at(), &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"))?;
    resolver.own_cell_of(&found)
}

/// `Sheet.5!` of the master is the shape 1 of the page, which stands for it.
#[test]
fn a_formula_of_the_master_that_a_shape_says_itself_names_the_shapes_of_the_page() {
    let tenth = Some(Value::from_text("0.1"));
    let doc = drawing(vec![("Size", Cell::with_formula("Sheet.5!Height*0.1+LEN(\"Sheet.5!\")", tenth.clone()))], Vec::new());
    let cell = size_of_its_own(&doc).expect("the formula and its value");
    assert_eq!((cell.formula.text(), cell.value), (Some("Sheet.1!Height*0.1+LEN(\"Sheet.5!\")"), tenth.clone()));

    let gone = drawing(vec![("Size", Cell::with_formula("Sheet.6!Height*0.1", tenth.clone()))], Vec::new());
    assert_eq!(size_of_its_own(&gone), Some(Cell { value: tenth, ..Cell::default() }), "a name that nothing stands for");
    let named_only = drawing(vec![("Size", Cell::with_formula("Sheet.6!Height*0.1", None))], Vec::new());
    assert_eq!(size_of_its_own(&named_only), None);
}

/// The value that the master saved is its own theme's, and the shape works the call out for itself.
#[test]
fn a_call_that_answers_for_each_shape_is_said_without_the_masters_value() {
    let doc = drawing(vec![("Size", Cell::with_formula("THEMEVAL(\"Size\",0.1)", Some(Value::from_text("0.2"))))], Vec::new());
    let cell = size_of_its_own(&doc).expect("the formula");
    assert_eq!((cell.formula.text(), cell.value), (Some("THEMEVAL(\"Size\",0.1)"), None));
}

#[test]
fn an_automatic_colour_stays_one() {
    let doc = drawing(vec![("Color", Cell::automatic_colour())], Vec::new());
    assert!(own(&doc).get("Color").is_some_and(Cell::is_automatic_colour));
}

#[test]
fn a_cell_that_says_nothing_is_none() {
    let doc = drawing(vec![("Size", Cell { formula: FormulaSlot::Inherit, ..Cell::default() })], Vec::new());
    assert_eq!(own(&doc).get("Size"), None);
}

#[test]
fn a_groups_colour_is_unchosen_until_the_group_or_its_master_says_one() {
    let as_group = |mut doc: Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("one page"));
        Arc::make_mut(page.shapes.get_mut(0).expect("one shape")).kind = ShapeType::Group;
        doc
    };
    let unchosen = |doc: &Document| Resolver::new(doc).group_colour_is_unchosen(&at(), 0);
    assert!(unchosen(&as_group(drawing(Vec::new(), Vec::new()))));
    assert!(!unchosen(&drawing(Vec::new(), Vec::new())), "a shape that is no group");
    assert!(!unchosen(&as_group(drawing(vec![("Color", text("#ff0000"))], Vec::new()))), "the master's");
    assert!(!unchosen(&as_group(drawing(Vec::new(), vec![("Color", text("#ff0000"))]))), "its own");
}
