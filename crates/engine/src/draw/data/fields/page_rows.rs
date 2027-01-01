//! The page's own Shape Data rows as text fields: Page Info lists them after the page's own fields, and a field reads one as `ThePage!Prop.<row>`.

use diacraft_doc::{Document, Owner, ShapeRef};

use super::{Kind, Listed, Placing, Planned, TEXT_FORMAT, given, prop_kind, row_picture};
use crate::draw::Problem;
use crate::draw::data_graphic::is_own_row;
use crate::draw::shapedata::{self, Field, writable};
use crate::solutions::process::{bpmn_page, properties};

/// The category of these fields: the Page Info of the dialog.
const CATEGORY: &str = "page";

/// What the id of such a field starts with, before the row's name.
const PREFIX: &str = "prop.";

/// The fields of the category `category` for page `page`: `own`, and after them, for Page Info, the page's rows by their labels, and on a BPMN page the three of its process always.
pub(super) fn listed(doc: &Document, page: u32, category: &str, mut own: Vec<Listed>) -> Result<Vec<Listed>, Problem> {
    if category != CATEGORY {
        return Ok(own);
    }
    let fields = shapedata::page::read(doc, page)?.fields;
    own.extend(fields.iter().filter(|field| writable(&field.row) && !is_own_row(&field.row)).map(|field| {
        let (kind, format) = kind_of(field);
        entry(&field.row, &field.label, kind, format)
    }));
    if bpmn_page::is_bpmn_page(doc, page) {
        let lacking = properties::rows().into_iter().filter(|(name, _)| !fields.iter().any(|field| field.row.eq_ignore_ascii_case(name)));
        own.extend(lacking.map(|(name, label)| entry(name, label, Kind::Text, TEXT_FORMAT.to_owned())));
    }
    Ok(own)
}

/// What the field `field` of the category `category` is to be made of, when it reads a row of the page (`prop.<row>`); `None` for any other field. Refused for a name that no formula can write and for a
/// row that the page lacks and is not one of the three of its process.
pub(super) fn plan(doc: &Document, at: &ShapeRef, category: &str, field: &str, format: Option<&str>) -> Option<Result<Planned, Problem>> {
    let row = field.strip_prefix(PREFIX).filter(|_| category == CATEGORY)?;
    Some(planned(doc, at, row, format))
}

/// Makes the three rows of the page's process, empty, where a field of `placings` reads one of them and the page lacks it.
pub(super) fn make_missing(doc: &mut Document, page: u32, placings: &[Placing]) -> Result<(), Problem> {
    let reads_one = |placing: &Placing| {
        let row = placing.plan.field.strip_prefix(PREFIX).filter(|_| placing.plan.category == CATEGORY);
        row.is_some_and(|row| properties::rows().iter().any(|(name, _)| name.eq_ignore_ascii_case(row)))
    };
    if placings.iter().any(reads_one) {
        properties::make_rows(doc, page)?;
    }
    Ok(())
}

fn planned(doc: &Document, at: &ShapeRef, row: &str, format: Option<&str>) -> Result<Planned, Problem> {
    let Owner::Page(page) = at.owner else {
        return Err(Problem::bad("a field that reads a row of the page is put into a shape of a page, not of a master"));
    };
    if !writable(row) {
        return Err(Problem::bad(format!("the row {} has a name no formula can write", crate::error::shown(row))));
    }
    let fields = shapedata::page::read(doc, page)?.fields;
    let held = fields.iter().find(|field| field.row.eq_ignore_ascii_case(row));
    let (name, kind, row_format) = match held {
        Some(field) => {
            let (kind, row_format) = kind_of(field);
            (field.row.as_str(), kind, row_format)
        }
        None => match properties::rows().into_iter().find(|(name, _)| name.eq_ignore_ascii_case(row)) {
            Some((name, _)) => (name, Kind::Text, TEXT_FORMAT.to_owned()),
            None => return Err(no_row(&fields, row)),
        },
    };
    Ok(Planned {
        category: CATEGORY,
        field: format!("{PREFIX}{name}"),
        formula: format!("ThePage!Prop.{name}"),
        kind: Some(kind),
        format: given(format).map_or(row_format, str::to_owned),
    })
}

/// The kind of a field that shows the row and the format it is made with.
fn kind_of(field: &Field) -> (Kind, String) {
    let type_cell = Some(f64::from(field.kind.code()));
    (prop_kind(type_cell), row_picture(type_cell, &field.format))
}

/// A field as the dialog lists it, by the row's label.
fn entry(row: &str, label: &str, kind: Kind, format: String) -> Listed {
    let label = if label.trim().is_empty() { row } else { label };
    (format!("{PREFIX}{row}"), label.to_owned(), format!("ThePage!Prop.{row}"), kind, format)
}

fn no_row(fields: &[Field], row: &str) -> Problem {
    let have: Vec<&str> = fields.iter().take(20).map(|field| field.row.as_str()).collect();
    let have = if have.is_empty() { "none".to_owned() } else { have.join(", ") };
    Problem::bad(format!("the page has no shape data row named {} (it has {have})", crate::error::shown(row)))
}
