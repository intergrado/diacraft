use std::sync::Arc;

use super::saved_value_stated;
use crate::{Cell, CellAddr, Document, Owner, Page, Resolver, Row, RowKey, Section, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Style, Value};

/// A character section that holds `rows`.
fn character(rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Character", None);
    section.rows.extend(rows);
    Arc::new(section)
}

/// A constant text cell.
fn text(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

/// A document whose root style states `en-US`, and one shape of page 1 with a single `LangID` on `Character` row `row` that says `language`; the
/// shape holds the data of an `.odg` shape when `from_odg` is true.
fn drawing(from_odg: bool, row: u32, language: &str) -> Document {
    let mut doc = Document::empty();
    let mut root = Style { id: 0, ..Style::default() };
    root.sheet = Arc::new(Sheet { sections: vec![character(vec![Row::indexed(0, None, vec![("LangID", text("en-US"))])])], ..Sheet::default() });
    doc.styles.push(Arc::new(root));
    let mut shape = Shape::new(1);
    let rows = vec![Row::indexed(row, None, vec![("LangID", text(language))])];
    Arc::make_mut(&mut shape.sheet).sections = vec![character(rows)];
    if from_odg {
        shape.ext.make_mut().odf.style_name = Some(Arc::from("gr1"));
    }
    let page = Page { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Page::new(1, "P") };
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn saved_value_stated_leaves_a_later_row_stated_unless_its_odg_shape_copies_the_style_language() {
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    for from_odg in [true, false] {
        for row in [0_u32, 1] {
            for language in ["en-US", "en-us", "1033", "de-DE"] {
                let doc = drawing(from_odg, row, language);
                let addr = CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID");
                let (value, stated) = saved_value_stated(&Resolver::new(&doc), &at, &addr);
                let copies = matches!(language, "en-US" | "en-us" | "1033");
                assert_eq!(value, Some(language), "odg {from_odg}, row {row}, {language}");
                assert_eq!(stated, !(from_odg && row == 1 && copies), "odg {from_odg}, row {row}, {language}");
            }
        }
    }
}
