//! Which sheet the names of a renamed page are followed on, in a drawing whose lists hold one number twice (a damaged file, or one made by hand).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Master, Page, Shape, Sheet, Style, Value};

use super::{Followed, follow_renames};

const OLD: &str = "Pages[page1]!Sheet.1!Width";
const NEW: &str = "Pages[Page-1]!Sheet.1!Width";
const OTHER: &str = "2+2";

/// A sheet whose `Width` says `formula`, with the value 4.
fn sheet(formula: &str) -> Arc<Sheet> {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("Width"), Cell::with_formula(formula, Some(Value::from_text("4"))));
    Arc::new(sheet)
}

/// A shape whose `Width` says `formula`.
fn shape(id: u32, formula: &str) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.sheet = sheet(formula);
    Arc::new(shape)
}

/// The formula of the `Width` of a sheet.
fn formula(sheet: &Sheet) -> &str {
    match &sheet.cells.get("Width").expect("a Width").formula {
        FormulaSlot::Local(formula) => &formula.source,
        other => panic!("no formula of its own: {other:?}"),
    }
}

/// A drawing whose first page is called `page1`.
fn drawing() -> Document {
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(Page::new(1, "page1"))).collect();
    doc
}

/// `doc` with its first page called `Page-1`, and what follows the page.
fn renamed(doc: &Document) -> (Document, Followed) {
    let mut now = doc.clone();
    let page = Arc::make_mut(now.pages.get_mut(0).unwrap());
    let name: Arc<str> = Arc::from("Page-1");
    page.name = Arc::clone(&name);
    page.name_u = Some(Arc::clone(&name));
    let followed = follow_renames(&mut now, doc, &HashMap::from([(0, name)]));
    (now, followed)
}

#[test]
fn a_formula_on_the_second_of_two_pages_of_one_number_is_followed_there() {
    let mut doc = drawing();
    let first = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    first.sheet = sheet(OTHER);
    first.shapes = std::iter::once(shape(1, OTHER)).collect();
    let mut second = Page::new(1, "Plan");
    second.sheet = sheet(OLD);
    second.shapes = std::iter::once(shape(1, OLD)).collect();
    doc.pages.push(Arc::new(second));
    let (now, followed) = renamed(&doc);
    assert_eq!(followed, Followed { formulas: 2, links: 0 });
    let said: Vec<(&str, &str)> = now.pages.iter().map(|page| (formula(&page.sheet), formula(&page.shapes.get(0).unwrap().sheet))).collect();
    assert_eq!(said, [(OTHER, OTHER), (NEW, NEW)], "the sheet and the shape of each page");
}

#[test]
fn a_formula_of_the_second_of_two_styles_or_masters_of_one_number_is_followed_there() {
    let mut doc = drawing();
    doc.styles = [OTHER, OLD].into_iter().map(|says| Arc::new(Style { id: 3, sheet: sheet(says), ..Style::default() })).collect();
    let master = |says: &str| Arc::new(Master { id: 2, sheet: sheet(says), shapes: std::iter::once(shape(5, says)).collect(), ..Master::default() });
    doc.masters = [OTHER, OLD].into_iter().map(master).collect();
    let (now, followed) = renamed(&doc);
    assert_eq!(followed, Followed { formulas: 3, links: 0 });
    let styles: Vec<&str> = now.styles.iter().map(|style| formula(&style.sheet)).collect();
    assert_eq!(styles, [OTHER, NEW]);
    let masters: Vec<(&str, &str)> =
        now.masters.iter().map(|master| (formula(&master.sheet), formula(&master.shapes.get(0).unwrap().sheet))).collect();
    assert_eq!(masters, [(OTHER, OTHER), (NEW, NEW)], "the sheet and the shape of each master");
}

#[test]
fn a_formula_in_a_deleted_row_is_left_and_the_others_are_followed() {
    use diacraft_doc::{Row, Section};
    let mut doc = drawing();
    let mut section = Section::new("Scratch", None);
    for (ix, del) in [(0, true), (1, false)] {
        let mut row = Row { ix: Some(ix), del, ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::with_formula(OLD, Some(Value::from_text("4"))));
        section.rows.push(Arc::new(row));
    }
    let mut one = Shape::new(1);
    Arc::make_mut(&mut one.sheet).sections.push(Arc::new(section));
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = std::iter::once(Arc::new(one)).collect();
    let (now, followed) = renamed(&doc);
    assert_eq!(followed, Followed { formulas: 1, links: 0 });
    let shapes = &now.pages.get(0).unwrap().shapes;
    let said: Vec<&str> = shapes.get(0).unwrap().sheet.sections[0]
        .rows
        .iter()
        .map(|row| match &row.cells.get("X").unwrap().formula {
            FormulaSlot::Local(formula) => &*formula.source,
            other => panic!("no formula of its own: {other:?}"),
        })
        .collect();
    assert_eq!(said, [OLD, NEW]);
}

#[test]
fn a_formula_follows_its_page_whatever_the_parser_lets_stand_before_the_reference() {
    for before in ["1+\u{a0}", "1+\u{2003}", "5_GT_", "10°15'+", "Masters[Don't]!ThePage!Width+"] {
        let mut doc = drawing();
        let says = format!("{before}{OLD}");
        assert!(diacraft_formula::parse(&says).is_parsed(), "{says}");
        Arc::make_mut(doc.pages.get_mut(0).unwrap()).sheet = sheet(&says);
        let (now, followed) = renamed(&doc);
        assert_eq!(formula(&now.pages.get(0).unwrap().sheet), format!("{before}{NEW}"));
        assert_eq!(followed, Followed { formulas: 1, links: 0 }, "{says}");
    }
}
