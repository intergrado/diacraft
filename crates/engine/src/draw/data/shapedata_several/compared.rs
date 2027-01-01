//! The rows of several shapes as the Shape Data window lists them: those of the first shape named that has some, each told apart where another shape holds another value.

use std::collections::HashSet;

use diacraft_calc::{Value as Calc, decode};
use diacraft_doc::{CellAddr, Document, Resolver, RowKey, ShapeRef, SheetRef};

use super::{row_called, rows_of, takes_part};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::shapedata::{Field, Kind, MAX_VALUE_CHARS, is_unset_date, read_at, shape_title, truth};
use crate::draw::sheet::worked::Worked;
use crate::draw::{Named, scan};

/// The rows of several shapes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Compared {
    /// The shape whose rows these are, `None` when no shape named has a row to list.
    pub id: Option<u32>,
    /// The name that shape is shown by, empty without one.
    pub name: String,
    /// Its fields, the hidden ones left out unless asked for.
    pub fields: Vec<Field>,
    /// How many of its fields are hidden and left out.
    pub hidden: usize,
    /// The names of the rows that another of the shapes holds with another value.
    pub differs: HashSet<String>,
}

/// The cells one sheet is compared through: the reader of the drawing's cells and the one that works out a formula with no saved value, both kept for the whole call.
struct Cells<'a> {
    res: Resolver<'a>,
    worked: Worked<'a>,
}

/// The rows of the shapes `ids` of page `page`, `all` to list the hidden fields too. Every `ID` must be on the page. A shape is read no further than it has to be: once every row
/// is known to differ, the others are not looked at.
pub fn compared(doc: &Document, page: u32, ids: &[u32], all: bool) -> Result<Compared, Problem> {
    let named = Named::of(doc, page, ids.iter().copied())?;
    let ids = scan::distinct(ids);
    for &id in &ids {
        named.require(id)?;
    }
    let reader = Reader::new(doc);
    let cells = Cells { res: Resolver::new(doc), worked: Worked::new(doc) };
    let Some(mut made) = first_with_rows(doc, page, &named, &ids, &reader, &cells, all)? else { return Ok(Compared::default()) };
    let mut pending: Vec<&Field> = made.fields.iter().collect();
    for &id in &ids {
        if pending.is_empty() {
            break;
        }
        if Some(id) == made.id {
            continue;
        }
        let at = named.require(id)?;
        if !takes_part(doc, &reader, &at) {
            continue;
        }
        let sheet = SheetRef::Shape(at);
        // A shape whose rows cannot be read is left out of the comparison: the call that writes to it says why.
        let Ok(rows) = rows_of(&cells.res, &sheet) else { continue };
        crate::tally::draw::shape_compared();
        pending.retain(|field| {
            let Some(row) = row_called(&rows, &field.row) else { return true };
            let same = same_value(&cells, &sheet, row, field);
            if !same {
                made.differs.insert(field.row.clone());
            }
            same
        });
    }
    Ok(made)
}

/// The first shape of `ids` that takes part and has a field to list, with its fields.
fn first_with_rows(
    doc: &Document,
    page: u32,
    named: &Named,
    ids: &[u32],
    reader: &Reader<'_>,
    cells: &Cells<'_>,
    all: bool,
) -> Result<Option<Compared>, Problem> {
    for &id in ids {
        let at = named.require(id)?;
        if !takes_part(doc, reader, &at) || !has_rows(cells, &at) {
            continue;
        }
        let listed = read_at(doc, &at)?;
        let hidden = if all { 0 } else { listed.hidden() };
        let fields: Vec<Field> = listed.fields.into_iter().filter(|field| all || !field.invisible).collect();
        if !fields.is_empty() {
            let name = shape_title(doc, page, id)?;
            return Ok(Some(Compared { id: Some(id), name, fields, hidden, differs: HashSet::new() }));
        }
    }
    Ok(None)
}

/// Whether the shape at `at` has rows of Shape Data at all. A shape with more than a call reads is left for [`read_at`] to refuse.
fn has_rows(cells: &Cells<'_>, at: &ShapeRef) -> bool {
    rows_of(&cells.res, &SheetRef::Shape(at.clone())).map_or(true, |rows| !rows.is_empty())
}

/// Whether the row `row` of `sheet` holds the value of `field`.
fn same_value(cells: &Cells<'_>, sheet: &SheetRef, row: &str, field: &Field) -> bool {
    let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
    let Some(found) = cells.res.resolve(sheet, &addr) else { return field.value.is_empty() };
    let text = cells.worked.text_of(sheet, &addr, &found).unwrap_or_default();
    let text: String = text.chars().take(MAX_VALUE_CHARS).collect();
    let unit = found.value.cell.and_then(|cell| cell.unit.as_deref());
    alike(field.kind, (&field.value, field.unit.as_deref()), (&text, unit))
}

/// Whether two values of a field of `kind`, each a `V` and a `U`, are one value: the same text, or the same number of the same measure, amount of the same currency or truth value,
/// and a date never set is no value.
fn alike(kind: Kind, a: (&str, Option<&str>), b: (&str, Option<&str>)) -> bool {
    if a == b {
        return true;
    }
    let none = |(text, unit): (&str, Option<&str>)| text.is_empty() || is_unset_date(kind, text, unit);
    if none(a) || none(b) {
        return none(a) && none(b);
    }
    let read = |(text, unit): (&str, Option<&str>), usual: Option<&str>| decode(text, unit.or(usual), None);
    match kind {
        Kind::String | Kind::FixedList | Kind::VariableList => a.0 == b.0,
        Kind::Boolean => truth(a.0).is_some() && truth(a.0) == truth(b.0),
        Kind::Number | Kind::Duration => same_quantity(&read(a, None), &read(b, None)),
        Kind::Date => same_quantity(&read(a, Some("DATE")), &read(b, Some("DATE"))),
        Kind::Currency => same_quantity(&read(a, Some("CY")), &read(b, Some("CY"))),
    }
}

/// [`alike`] for two values that are read: two numbers that are stored alike and measure the same thing, else the same value.
fn same_quantity(a: &Calc, b: &Calc) -> bool {
    match (a, b) {
        (Calc::Number(a), Calc::Number(b)) => a.stored == b.stored && a.unit.measure() == b.unit.measure(),
        _ => a == b,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata_several/compared/tests.rs"]
mod tests;
