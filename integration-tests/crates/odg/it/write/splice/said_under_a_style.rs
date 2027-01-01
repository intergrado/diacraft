//! **A cell that DiaCraft's data holds stays what it is whatever the common style above the shape says**: it is judged by what the attribute of the shape's own style says, and a read makes no cell of a
//! value that the style above gives as well.

mod unstated_margins;
mod words_at_the_top;

use diacraft_doc::{Cell, CellName, FormulaSlot, Shape, Value};

use crate::support::drawing::Drawing;
use crate::write::model::plan::model_safe::rect;
use crate::write::plan::write_core::{Open, open, open_bytes, real, shape_mut};
use std::sync::Arc;

const PARENT: &str = r#" style:parent-style-name="above""#;

/// Puts `cell` in the place of the cell `name` of the first shape, saves the drawing and reads the file again.
fn saved_with(mut file: Open, name: &str, cell: Cell) -> Open {
    let id = first(&file).id;
    Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet).cells.insert(CellName::new(name), cell);
    open_bytes(real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("{name}: {e}")).bytes)
}

fn first(file: &Open) -> &Shape {
    file.doc.pages.get(0).unwrap().shapes.get(0).unwrap()
}

fn formula(file: &Open, name: &str) -> Option<String> {
    match &first(file).sheet.cell(name)?.formula {
        FormulaSlot::Local(formula) => Some(formula.source.to_string()),
        _ => None,
    }
}

/// Saves the drawing with the shape under the style sheet `id` and reads the file again.
fn under(mut file: Open, id: u32) -> Open {
    let shape = first(&file).id;
    let links = &mut Arc::make_mut(&mut shape_mut(&mut file.doc, 0, shape).sheet).links;
    (links.line, links.fill, links.text) = (Some(id), Some(id), Some(id));
    open_bytes(real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("under {id}: {e}")).bytes)
}

/// The formula of the cell `held` (its text and its value) after it is saved, and after a save that changes the cell `other` beside it.
fn formula_after(file: Open, (held, text, value): (&str, &str, &str), (other, now): (&str, &str)) -> [Option<String>; 2] {
    let first = saved_with(file, held, Cell::with_formula(text, Some(Value::from_text(value))));
    let before = formula(&first, held);
    let second = saved_with(first, other, Cell::constant(Value::from_text(now)));
    [before, formula(&second, held)]
}

fn style(name: &str, parent: &str, props: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {props}/></style:style>"#)
}

#[test]
fn a_pattern_of_a_formula_stays_under_a_style_with_the_same_pattern() {
    let above = style("above", "", r##"draw:fill="solid" draw:fill-color="#ff0000""##);
    let own = style("gr1", PARENT, r##"svg:stroke-color="#000000""##);
    let file = open(&Drawing::a4().common(&above).auto(&own).page(&rect("gr1", "2cm")));
    let kept = Some("1+0".to_owned());
    assert_eq!(formula_after(file, ("FillPattern", "1+0", "1"), ("FillForegnd", "#00ff00")), [kept.clone(), kept]);
}

#[test]
fn a_size_of_a_formula_stays_under_a_style_with_the_same_size() {
    let marker = r#"<draw:marker draw:name="DiaCraft_20_end_20_4" svg:viewBox="0 0 20 30" svg:d="M10 0L0 30h20z"/>"#;
    let above =
        style("above", "", r#"draw:stroke="solid" svg:stroke-width="0.75pt" draw:marker-end="DiaCraft_20_end_20_4" draw:marker-end-width="6.54pt""#);
    let own = style("gr1", PARENT, r##"svg:stroke-color="#000000""##);
    let line = r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#;
    let file = open(&Drawing::a4().common(&format!("{marker}{above}")).auto(&own).page(line));
    let kept = Some("1+1".to_owned());
    assert_eq!(formula_after(file, ("EndArrowSize", "1+1", "2"), ("EndArrow", "13")), [kept.clone(), kept]);
}

/// A look that the master of the shape gives is held as an inherited cell with the value it shows.
#[test]
fn an_inherited_pattern_stays_under_a_style_with_the_same_pattern() {
    let above = style("above", "", r##"draw:fill="solid" draw:fill-color="#ff0000""##);
    let own = style("gr1", PARENT, r##"svg:stroke-color="#000000""##);
    let file = open(&Drawing::a4().common(&above).auto(&own).page(&rect("gr1", "2cm")));
    let inherited = Cell { formula: FormulaSlot::Inherit, ..Cell::constant(Value::from_text("1")) };
    let saved = saved_with(file, "FillPattern", inherited);
    let is_inherited = |file: &Open| first(file).sheet.cell("FillPattern").is_some_and(|cell| cell.formula == FormulaSlot::Inherit);
    assert!(is_inherited(&saved), "after the first save");
    assert!(is_inherited(&saved_with(saved, "FillForegnd", Cell::constant(Value::from_text("#00ff00")))), "after the color changed");
}

/// The attribute of the shape says a solid line before and after, and only the first of the two styles above it says one too.
#[test]
fn a_line_of_a_formula_stays_when_the_shape_gets_another_style() {
    let common = [style("says", "", r#"draw:stroke="solid""#), style("silent", "", r##"svg:stroke-color="#0000ff""##)].concat();
    let own = |parent: &str| style("gr1", &format!(r#" style:parent-style-name="{parent}""#), r#"draw:stroke="solid" draw:fill="solid""#);
    for (parent, other) in [("silent", 1), ("says", 2)] {
        let file = open(&Drawing::a4().common(&common).auto(&own(parent)).page(&rect("gr1", "2cm")));
        let saved = saved_with(file, "LinePattern", Cell::with_formula("1+0", Some(Value::from_text("1"))));
        assert_eq!(formula(&saved, "LinePattern").as_deref(), Some("1+0"), "under {parent}");
        let moved = under(saved, other);
        assert_eq!(first(&moved).sheet.links.line, Some(other), "from {parent}");
        assert_eq!(formula(&moved, "LinePattern").as_deref(), Some("1+0"), "from {parent} to {other}");
    }
}

/// A line whose common style names another program's marker, 0.2 cm wide, on a line of no width.
fn a_line_with_a_marker_above() -> Open {
    let marker = r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#;
    let above = style("above", "", r#"draw:stroke="solid" svg:stroke-width="0cm" draw:marker-end="Arrow" draw:marker-end-width="0.2cm""#);
    let own = style("gr1", PARENT, r##"svg:stroke-color="#000000""##);
    let line = r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#;
    open(&Drawing::a4().common(&format!("{marker}{above}")).auto(&own).page(line))
}

fn number(file: &Open, name: &str) -> Option<f64> {
    first(file).sheet.cell(name)?.value.as_ref()?.number()
}

/// A wider line leaves another program's marker as it is, and DiaCraft's data holds the size that it had on the thin one. An edit of the end writes a marker of DiaCraft's own, or none.
#[test]
fn a_size_that_the_data_holds_stays_when_the_end_is_written_anew() {
    let weight = || Cell::constant(Value::from_text("0.0416666666666667"));
    for arrow in ["13", "0"] {
        let wide = saved_with(a_line_with_a_marker_above(), "LineWeight", weight());
        let size = number(&wide, "EndArrowSize");
        assert!(size.is_some(), "the data holds the size");
        let written = saved_with(wide, "EndArrow", Cell::constant(Value::from_text(arrow)));
        assert_eq!(number(&written, "EndArrowSize"), size, "the end {arrow}");
    }
}

/// No marker is there to say the size of an end that is not there.
#[test]
fn a_size_stays_when_the_end_is_taken_away_and_when_it_is_changed_without_one() {
    let mut file = a_line_with_a_marker_above();
    for (cell, value, size) in [("EndArrowSize", "4", 4.0), ("EndArrow", "0", 4.0), ("EndArrowSize", "5", 5.0), ("EndArrow", "13", 5.0)] {
        file = saved_with(file, cell, Cell::constant(Value::from_text(value)));
        assert_eq!(number(&file, "EndArrowSize"), Some(size), "{cell} {value}");
    }
}

/// The marker has another size class beside the wider line, and the formula says the size that it had.
#[test]
fn a_size_of_a_formula_stays_when_the_line_gets_wider_beside_another_programs_marker() {
    let file = a_line_with_a_marker_above();
    let size = Value::from_text(&number_above(&file).to_string());
    let kept = Some("1+1".to_owned());
    let mut file = saved_with(file, "EndArrowSize", Cell::with_formula("1+1", Some(size)));
    assert_eq!(formula(&file, "EndArrowSize"), kept);
    for weight in ["0.0416666666666667", "0.1"] {
        file = saved_with(file, "LineWeight", Cell::constant(Value::from_text(weight)));
        assert_eq!(formula(&file, "EndArrowSize"), kept, "{weight}");
    }
}

/// The size that the style above gives the line.
fn number_above(file: &Open) -> f64 {
    file.doc.styles.iter().find_map(|style| style.sheet.cell("EndArrowSize")?.value.as_ref()?.number()).unwrap()
}
