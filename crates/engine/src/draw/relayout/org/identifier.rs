//! The identifier a position keeps: the user row [`IDENTIFIER_ROW`] of the position, which an import writes and an export reads.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Resolver, RowKey, ShapeRef, SheetRef, Value};

use super::user_value;
use crate::draw::shapedata::held;
use crate::draw::{Problem, row_names, write_cells};

/// The user row a position keeps its identifier in.
pub(crate) const IDENTIFIER_ROW: &str = "DiaCraftOrgIdentifier";

/// What a position's identifier is written from.
pub(crate) enum Identifier<'a> {
    /// The Shape Data row of that name holds it, so an edit of the field is an edit of the identifier.
    Field(&'a str),
    /// The text of the imported cell, when its column is none of the fields.
    Text(&'a str),
}

/// Writes the identifier of the position at `at`.
pub(crate) fn write_identifier(doc: &mut Document, at: &ShapeRef, from: &Identifier<'_>) -> Result<(), Problem> {
    row_names::revive(doc, at, "User", |name| name.eq_ignore_ascii_case(IDENTIFIER_ROW))?;
    let cell = match from {
        Identifier::Field(row) => Cell::with_formula(&format!("Prop.{row}"), None),
        Identifier::Text(text) => Cell::constant(Value::from_text(&held(text))).with_unit("STR"),
    };
    let addr = CellAddr::in_row("User", None, RowKey::name(IDENTIFIER_ROW), "Value");
    write_cells(doc, vec![(SheetRef::Shape(at.clone()), addr, CellEdit::Cell(cell))])
}

/// The identifier the position at `at` keeps, as text; `None` when it keeps none or an empty one.
pub(crate) fn identifier_of(resolver: &Resolver<'_>, at: &ShapeRef) -> Option<String> {
    let text = user_value(resolver, &SheetRef::Shape(at.clone()), IDENTIFIER_ROW)?.text().to_owned();
    (!text.is_empty()).then_some(text)
}
