//! Which connection points of a page its formulas name.

use std::collections::{HashMap, HashSet};

use diacraft_calc::row_refs::{self, CONNECTIONS, RowName};
use diacraft_doc::Document;

use super::{ScanWork, TOO_MANY};
use crate::draw::Problem;
use crate::draw::sheet_follow::{each_formula, each_shape};

/// The connection points of one shape that formulas name, each once however many formulas name it.
#[derive(Debug, Default)]
pub(in crate::draw::connect) struct NamedRows {
    /// The points named by their number, from 0 as a row's `IX` is; a bare `Connections.X` names the first.
    pub numbers: HashSet<u32>,
    /// The points named by the name of their row, in lower case.
    pub names: HashSet<String>,
}

impl NamedRows {
    fn add(&mut self, row: RowName) {
        match row {
            RowName::Number(number) => self.numbers.extend(number.checked_sub(1)),
            RowName::Default => {
                self.numbers.insert(0);
            }
            RowName::Name(name) => {
                self.names.insert(name.to_ascii_lowercase());
            }
        }
    }
}

/// The connection points that the formulas of page `page` name, by the `ID` of the shape that holds them: one walk of the page and its shapes, charged to `work`. The cells of a glued end are
/// formulas as any other. A walk past the caps of `work` is refused in words.
pub(in crate::draw::connect) fn rows_named(doc: &Document, page: u32, work: &mut ScanWork) -> Result<HashMap<u32, NamedRows>, Problem> {
    let mut named: HashMap<u32, NamedRows> = HashMap::new();
    let Some(on) = doc.page(page) else { return Ok(named) };
    let mut refused: Option<Problem> = None;
    let mut read = |owner: Option<u32>, text: &str| {
        if refused.is_some() {
            return;
        }
        if let Err(problem) = work.charge_cell(text.len()) {
            refused = Some(problem);
            return;
        }
        if !row_refs::mentions(text, CONNECTIONS) {
            return;
        }
        let mut left = work.bytes_left();
        match row_refs::find(text, CONNECTIONS, &mut left) {
            Ok(found) => {
                for reference in found {
                    if let Some(shape) = reference.sheet.or(owner) {
                        named.entry(shape).or_default().add(reference.row);
                    }
                }
            }
            Err(_) => refused = Some(Problem::failed(TOO_MANY)),
        }
    };
    each_shape(&on.shapes, |_, shape| each_formula(&shape.sheet, |_, _, _, cell| read(Some(shape.id), cell.formula.text().unwrap_or_default())));
    each_formula(&on.sheet, |_, _, _, cell| read(None, cell.formula.text().unwrap_or_default()));
    match refused {
        Some(problem) => Err(problem),
        None => Ok(named),
    }
}
