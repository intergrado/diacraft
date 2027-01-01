//! A row of a path with its type and its number: the rows of every path count from 1.
use super::price::ROW;
use crate::{ImportError, work::Budget};
use diacraft_doc::Row;
use std::sync::Arc;
/// The row at the place `at` of its path, counted from 0, with no cell yet.
pub(super) fn path_row(at: usize, kind: &str, budget: &mut Budget<'_>) -> Result<Row, ImportError> {
    budget.model(ROW)?;
    let ix = u32::try_from(at).ok().and_then(|at| at.checked_add(1)).ok_or_else(ImportError::limit)?;
    Ok(Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Default::default() })
}
