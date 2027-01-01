//! **A margin of words that run down that DiaCraft's data holds as a formula**: the margin is judged by
//! the attribute it is read from once the words are turned, the one of the shape's own style or of the style above.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, FormulaSlot, Shape, Value};

use crate::ext::docfile::rebuild;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, real, shape_mut};

/// A custom shape of words, its own style `gr1` under the common style `above`, and beside that a common style that says no padding.
const SHAPE: &str =
    r#"<draw:rect draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm"><text:p>Alpha beta</text:p></draw:rect>"#;

const DOWN: &str = r#"<style:paragraph-properties style:writing-mode="tb-rl"/>"#;

fn style(name: &str, parent: &str, graphic: &str, rest: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {graphic}/>{rest}</style:style>"#)
}

/// The words run down, `own` is what the shape's own style says of its paddings and `above` what the style above it says.
fn drawing(own: &str, above: &str) -> Open {
    let common = [style("above", "", above, ""), style("other", "", "", "")].concat();
    let automatic = style("gr1", r#" style:parent-style-name="above""#, own, DOWN);
    open(&Drawing::a4().common(&common).auto(&automatic).page(SHAPE))
}

fn first(file: &Open) -> &Shape {
    file.doc.pages.get(0).unwrap().shapes.get(0).unwrap()
}

/// The formula and the value of the margin at the top.
fn top_margin(file: &Open) -> (Option<String>, Option<f64>) {
    let cell = first(file).sheet.cell("TopMargin");
    let formula = cell.and_then(|cell| match &cell.formula {
        FormulaSlot::Local(formula) => Some(formula.source.to_string()),
        _ => None,
    });
    (formula, cell.and_then(|cell| cell.value.as_ref()?.number()))
}

/// The drawing saved after `name` is set to `cell`, and read again.
fn saved_with(mut file: Open, name: &str, cell: Cell) -> Open {
    let id = first(&file).id;
    Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet).cells.insert(CellName::new(name), cell);
    open_bytes(real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("{name}: {e}")).bytes)
}

fn formula_of_a_fifth() -> Cell {
    Cell::with_formula("0.1*2", Some(Value::from_text("0.2")))
}

fn comment(note: &str) -> Cell {
    Cell::constant(Value::from_text(note))
}

#[test]
fn a_margin_of_words_that_run_down_that_another_program_changed_lets_its_formula_go() {
    let typed = saved_with(drawing(r#"fo:padding-left="0.2in""#, ""), "TopMargin", formula_of_a_fifth());
    let kept = saved_with(typed, "Comment", comment("before"));
    assert_eq!(top_margin(&kept), (Some("0.1*2".to_owned()), Some(0.2)), "as it was saved");
    let content = |name: &str, part: &[u8]| {
        if name != "content.xml" {
            return Some(part.to_vec());
        }
        Some(String::from_utf8(part.to_vec()).unwrap().replace(r#"fo:padding-left="0.2in""#, r#"fo:padding-left="0.5in""#).into_bytes())
    };
    let changed = open_bytes(rebuild(&kept.bytes, content, str::to_owned));
    assert_eq!(top_margin(&changed), (None, Some(0.5)), "another program's margin");
    let again = saved_with(changed, "Comment", comment("after"));
    assert_eq!(top_margin(&again), (None, Some(0.5)), "after a save");
}

/// The shape's own style says the padding that is at the top for level words, and the style above the one that is there once they are turned.
#[test]
fn a_margin_of_a_formula_from_the_style_above_stays_when_words_that_run_down_get_another_style() {
    let file = drawing(r#"fo:padding-top="0.3in""#, r#"fo:padding-left="0.2in""#);
    let typed = saved_with(file, "TopMargin", formula_of_a_fifth());
    let kept = Some("0.1*2".to_owned());
    assert_eq!(top_margin(&typed), (kept.clone(), Some(0.2)), "as it was saved");
    let mut moved = saved_with(typed, "Comment", comment("before"));
    let id = first(&moved).id;
    let links = &mut Arc::make_mut(&mut shape_mut(&mut moved.doc, 0, id).sheet).links;
    (links.line, links.fill, links.text) = (Some(2), Some(2), Some(2));
    let moved = open_bytes(real(&moved.doc, &moved.bytes, &moved.index).unwrap().bytes);
    assert_eq!(first(&moved).sheet.links.line, Some(2), "under the other style");
    assert_eq!(top_margin(&moved), (kept, Some(0.2)), "the margin that the style above gave");
}
