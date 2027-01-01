//! The words some figures need beyond the text block that [`super::draw`] writes.
//!
//! An interface's name, the keyword of a Manifest or Deploy line, a name kept inside a boxed figure made small.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Lookup, RowKey, Shape, Text, TextPart, Value};

use crate::stencil::dress::TEXT_FORMAT;
use crate::stencil::family_general::figure::mm;
use crate::stencil::number_text;

/// The height of the line an interface's name stands in, in millimetres of the master's paper (M6: 0.311 in).
const NAME_MM: f64 = 7.9;

/// Writes what the master `id` needs for its words. It runs after [`super::draw::finish`], over the text block that wrote.
pub(super) fn finish(id: &str, shape: &mut Shape) {
    match id {
        "uml-component.provided-interface" | "uml-deployment.provided-interface" => interface_name(shape, "PI1"),
        "uml-component.required-interface" | "uml-deployment.required-interface" => interface_name(shape, "RI1"),
        "uml-deployment.manifest" => hidden_keyword(shape, "\u{ab}manifest\u{bb}"),
        "uml-deployment.deploy" => hidden_keyword(shape, "\u{ab}deploy\u{bb}"),
        "uml-deployment.node"
        | "uml-deployment.node-instance"
        | "uml-deployment.artifact"
        | "uml-deployment.artifact-instance"
        | "uml-deployment.deployment-spec"
        | "uml-deployment.deployment-spec-instance"
        | "uml-deployment.component"
        | "uml-deployment.component-instance"
        | "uml-component.component" => keep_inside(shape),
        _ => {}
    }
}

/// An interface's name is the words of its `User.Label` row, turned to run up beside the stem, in a box as long as they are, at its Reposition Text
/// handle (M6). `label` is what the row holds on drop.
fn interface_name(shape: &mut Shape, label: &str) {
    let field = |cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(0), cell);
    put(shape, &field("Value"), Cell::with_formula("User.Label", Some(Value::from_text(label))).with_unit("STR"));
    put(shape, &field("Format"), Cell::constant(Value::from_text(TEXT_FORMAT)).with_unit("STR"));
    put(shape, &field("Type"), Cell::constant(Value::from_text("0")));
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from(label) }], ..Text::default() }));
    let quarter_turn = Cell::constant(Value::from_text(&number_text(std::f64::consts::FRAC_PI_2))).with_unit("DEG");
    put(shape, &CellAddr::direct("TxtAngle"), quarter_turn);
    let line = mm(NAME_MM);
    // `TEXTWIDTH` answers in drawing units, so the box already follows the page's scale and takes no factor of the drop.
    for (name, formula) in [
        ("TxtPinX", "Controls.Row_2"),
        ("TxtPinY", "Controls.Row_2.Y"),
        ("TxtWidth", "TEXTWIDTH(TheText)"),
        ("TxtHeight", line.as_str()),
        ("TxtLocPinX", "TxtWidth*0.5"),
        ("TxtLocPinY", "TxtHeight*0.5"),
    ] {
        put(shape, &CellAddr::direct(name), Cell::with_formula(formula, None).with_unit("IN"));
    }
}

/// Show Stereotype hides `keyword` on a Manifest or Deploy line. Words a person typed over it stay.
fn hidden_keyword(shape: &mut Shape, keyword: &str) {
    let formula = format!("AND(NOT(User.Stereotype),STRSAME(SHAPETEXT(TheText),\"{keyword}\"))");
    put(shape, &CellAddr::direct("HideText"), Cell::with_formula(&formula, None).with_unit("BOOL"));
}

/// A name under a keyword line stays inside a figure made smaller than its two lines: its line is no taller than the figure, and stands no
/// lower than the figure's bottom edge.
fn keep_inside(shape: &mut Shape) {
    wrap(shape, "TxtHeight", |line| format!("MIN({line},Height)"));
    wrap(shape, "TxtPinY", |pin| format!("MAX(TxtHeight*0.5,{pin})"));
}

/// Replaces the formula of the cell `name`, if the master holds one, with what `around` makes of it.
fn wrap(shape: &mut Shape, name: &str, around: impl Fn(&str) -> String) {
    let addr = CellAddr::direct(name);
    let Lookup::Found(cell) = shape.sheet.lookup(&addr) else { return };
    let Some(formula) = cell.formula.text().map(around) else { return };
    put(shape, &addr, Cell::with_formula(&formula, None).with_unit("IN"));
}

/// Writes a cell of the master's shape: the names are the family's own, so the model refuses none.
fn put(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    let written = Arc::make_mut(&mut shape.sheet).set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}
