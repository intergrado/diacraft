//! Shape Data of several shapes at once (`shapedata.list` and `shapedata.set` with `ids`): which of the shapes named take part, and their rows by name
//! (`docs/commands/data.md`, "Shape Data").

mod compared;
mod given;

pub use compared::{Compared, compared};
pub use given::{Given, Kept, give};

use std::sync::Arc;

use diacraft_doc::{Document, Resolver, RowKey, SectionKey, ShapeRef, ShapeType, SheetRef};

use crate::draw::Problem;
use crate::draw::connect::connector_split::is_connector;
use crate::draw::read::Reader;
use crate::draw::shapedata::MAX_ROWS;

/// Whether the shape at `at` takes part: a guide and a connector are passed over.
fn takes_part(doc: &Document, reader: &Reader<'_>, at: &ShapeRef) -> bool {
    if doc.shape(at).is_none_or(|shape| shape.kind == ShapeType::Guide) {
        return false;
    }
    let sheet = SheetRef::Shape(at.clone());
    !(reader.is_one_d(&sheet) && is_connector(reader, &sheet))
}

/// The names of the rows of the Shape Data of `sheet`, as it spells them, its own and those it takes from its master. A section of more rows than a call reads is refused in words.
fn rows_of(res: &Resolver<'_>, sheet: &SheetRef) -> Result<Vec<Arc<str>>, Problem> {
    let section = SectionKey::new("Property", None);
    if let Some(rows) = res.rows_held(sheet, &section).filter(|&rows| rows > MAX_ROWS) {
        return Err(Problem::failed(format!("the shape's Property section has {rows} rows, and at most {MAX_ROWS} are read")));
    }
    let shapes = res.effective_row_keys(sheet, &section).unwrap_or_default();
    Ok(shapes.into_iter().filter_map(|row| if let RowKey::Name(name) = row.key { Some(name) } else { None }).collect())
}

/// The row of `rows` that is called `name`: that very name, else one that differs only in case (formulas do not tell `Prop.Owner` from `Prop.owner`).
fn row_called<'a>(rows: &'a [Arc<str>], name: &str) -> Option<&'a Arc<str>> {
    rows.iter().find(|row| row.as_ref() == name).or_else(|| rows.iter().find(|row| row.eq_ignore_ascii_case(name)))
}
