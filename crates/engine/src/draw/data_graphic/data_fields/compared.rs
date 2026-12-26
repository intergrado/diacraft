//! The data fields Edit Item and Edit Data Graphic offer, with the values their rows compare: the fields the Data Graphic Fields pane lists, each once, and
//! for a column that no shape holds the values of its data set's rows.

use std::collections::HashMap;

use diacraft_doc::Document;
use diacraft_doc::data_sets::{Column, DataSet};

use super::super::definition::{MAX_ASSIGNMENTS, MAX_VALUE_CHARS};
use super::{PageRead, key_of, listed, listed_columns, listed_sets, numbers, read_page};
use crate::draw::Problem;
use crate::draw::data_graphic::compared_values::compared;
use crate::draw::shapedata::{Kind, LinkedValue};

/// A data field with what a rule of it compares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparedField {
    pub label: String,
    /// Whether every shape that holds it holds it as a number or an amount of money, or, where none holds it, whether its columns do.
    pub numeric: bool,
    /// Whether it is shown as a percentage, so that its values are the share times 100.
    pub percent: bool,
    /// The distinct values, in the order they are met: the shapes' in drawing order, else the rows' of the data sets.
    pub values: Vec<String>,
}

/// The first `most_fields` fields of `page` with their values, read from the first `most_shapes` shapes.
pub fn compared_fields(doc: &Document, page: u32, most_fields: usize, most_shapes: usize) -> Result<Vec<ComparedField>, Problem> {
    let read = read_page(doc, page)?;
    let mut by_key: HashMap<String, usize> = HashMap::new();
    // Each field with how many shapes hold it.
    let mut fields: Vec<(ComparedField, usize)> = Vec::new();
    for found in listed(doc, &read, None).nodes.into_iter().flat_map(|node| node.fields) {
        if fields.len() >= most_fields {
            break;
        }
        by_key.entry(key_of(&found.label)).or_insert_with(|| {
            let field = ComparedField { label: found.label, numeric: found.number, percent: false, values: Vec::new() };
            fields.push((field, found.shapes));
            fields.len() - 1
        });
    }
    from_shapes(&read, most_shapes, &by_key, &mut fields);
    from_rows(doc, &by_key, &mut fields);
    Ok(fields.into_iter().map(|(field, _)| field).collect())
}

/// Adds `value` to the distinct `values` where it is not blank, not held yet and there is room.
fn add(values: &mut Vec<String>, value: &str) {
    if value.trim().is_empty() || values.len() >= MAX_ASSIGNMENTS {
        return;
    }
    let value: String = value.chars().take(MAX_VALUE_CHARS).collect();
    if !values.contains(&value) {
        values.push(value);
    }
}

/// Takes the values the first `most_shapes` shapes hold. A field is a percentage when every shape that holds it holds it so.
fn from_shapes(read: &PageRead, most_shapes: usize, by_key: &HashMap<String, usize>, fields: &mut [(ComparedField, usize)]) {
    let mut percents: Vec<Option<bool>> = vec![None; fields.len()];
    for shape in read.shapes.iter().take(most_shapes) {
        for held in &shape.fields {
            let Some((at, (field, _))) = by_key.get(&held.key).and_then(|at| fields.get_mut(*at).map(|f| (*at, f))) else { continue };
            add(&mut field.values, &held.value);
            if let Some(percent) = percents.get_mut(at) {
                *percent = Some(percent.unwrap_or(true) && held.percent);
            }
        }
    }
    for ((field, _), percent) in fields.iter_mut().zip(percents) {
        field.percent = percent.unwrap_or(false);
    }
}

/// Takes, for the fields no shape holds, the values of the rows of the data sets' columns of their name.
fn from_rows(doc: &Document, by_key: &HashMap<String, usize>, fields: &mut [(ComparedField, usize)]) {
    for set in listed_sets(doc) {
        for column in listed_columns(set) {
            let Some((field, holders)) = by_key.get(&key_of(&column.display_name)).and_then(|at| fields.get_mut(*at)) else { continue };
            if *holders > 0 {
                continue;
            }
            field.percent |= add_column(&mut field.values, set, column);
        }
    }
}

/// Adds to `values` what the rows of `set` compare in `column`. → whether the column is a percentage.
fn add_column(values: &mut Vec<String>, set: &DataSet, column: &Column) -> bool {
    let Some(at) = set.columns().iter().position(|c| c.identity == column.identity) else { return false };
    let kind = Kind::from_code(i64::from(column.kind.code())).unwrap_or(Kind::String);
    let is_percent = |unit: Option<&str>| unit.and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent);
    let mut percent = numbers(column.kind) && is_percent(column.unit.as_deref());
    for row in set.rows().iter() {
        if values.len() >= MAX_ASSIGNMENTS {
            break;
        }
        let text = row.values.get(at).and_then(|v| v.as_deref());
        let linked = LinkedValue::new(kind, text, column.unit.as_deref(), column.currency.as_deref());
        let (value, unit) = linked.held();
        let shares = numbers(column.kind) && is_percent(unit);
        percent |= shares;
        add(values, &compared(kind, value, &linked.shown(kind), shares));
    }
    percent
}

/// The values the rows of the data sets compare in the columns called `key`.
pub(super) fn column_values(doc: &Document, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    for set in listed_sets(doc) {
        for column in listed_columns(set).filter(|c| key_of(&c.display_name) == key) {
            add_column(&mut values, set, column);
        }
    }
    values
}
