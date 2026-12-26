//! The Shape Data rows that an expression of a validation evaluation names of the sheet it is worked out on.
//!
//! A cell's formula reads a row where it reaches it, and nowhere else. A rule's expression does not: where the sheet lacks one of the rows it names, the whole expression has no value but the
//! error of a missing row, so it is not true, whatever stands before the row (`IF`, `AND`, `OR`). That holds for each expression worked out on one sheet: a rule's filter, its test, and the text
//! inside a `FILTERSET`, for each shape of its set. A row of another sheet (`Sheet.5!Prop.Cost`) and a row of any other section are read where they are reached.

use std::collections::HashSet;

use diacraft_doc::RowKey;
use diacraft_formula::{CellRef, Expr, Qualifier};

use crate::eval::references::refs::address_of;
use crate::eval::references::row_names::fold;
use crate::eval::values::value::Value;
use crate::eval::{Env, Evaluator};
use crate::rules::{LOOP_ERROR, MISSING_ROW_ERROR};

/// The section of the Shape Data rows, as the model names it.
const SHAPE_DATA: &str = "Property";

impl Evaluator<'_, '_> {
    /// [`Evaluator::eval`] of a whole expression: in a validation evaluation, one that names a Shape Data row its sheet lacks is the error of a missing row.
    pub(crate) fn eval_whole(&mut self, expr: &Expr, env: &Env) -> Value {
        if self.options().validation { self.eval_with_rows(expr, &data_rows(expr), env) } else { self.eval(expr, env) }
    }

    /// [`Evaluator::eval_whole`] in a validation evaluation, for an expression whose rows are known: `rows` are its [`data_rows`]. Each is a step.
    pub(crate) fn eval_with_rows(&mut self, expr: &Expr, rows: &[CellRef], env: &Env) -> Value {
        for row in rows {
            if !self.steps(1) {
                return Value::Error(LOOP_ERROR);
            }
            if !self.has_row(row, env) {
                return Value::Error(MISSING_ROW_ERROR);
            }
        }
        self.eval(expr, env)
    }

    /// Whether the sheet has the row that `named` names, of its own or from its master or styles, in any letter case.
    fn has_row(&mut self, named: &CellRef, env: &Env) -> bool {
        let Ok((sheet, addr)) = self.locate(named, env) else { return false };
        let (Some(section), Some(row)) = (&addr.section, &addr.row) else { return true };
        self.res.row_cell_names(&sheet, section, row).is_some_and(|cells| !cells.is_empty())
    }
}

/// The references of `root` that name a Shape Data row of the sheet it is worked out on, one for each row, wherever they stand. A text in quotes is no part of the expression.
pub(crate) fn data_rows(root: &Expr) -> Vec<CellRef> {
    let (mut rows, mut met) = (Vec::new(), HashSet::new());
    let mut stack: Vec<&Expr> = vec![root];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Ref(cell) => {
                stack.extend(arguments(&cell.qualifiers));
                if let Some(name) = data_row(cell)
                    && met.insert(name)
                {
                    rows.push(CellRef::clone(cell));
                }
            }
            Expr::Call(call) => {
                stack.extend(arguments(&call.qualifiers));
                stack.extend(call.args.iter().flatten());
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => stack.extend([&**a, &**b]),
            _ => {}
        }
    }
    rows
}

/// The arguments of the calls among the qualifiers: they are worked out on the sheet of the expression.
fn arguments(qualifiers: &[Qualifier]) -> impl Iterator<Item = &Expr> {
    qualifiers.iter().filter_map(|qualifier| if let Qualifier::Call { args, .. } = qualifier { Some(args) } else { None }).flatten().flatten()
}

/// The name of the Shape Data row that a reference with no sheet before it names, folded to one letter case.
fn data_row(cell: &CellRef) -> Option<String> {
    let addr = cell.qualifiers.is_empty().then(|| address_of(&cell.path)).flatten()?;
    match (addr.section, addr.row) {
        (Some(section), Some(RowKey::Name(name))) if section.name.as_str() == SHAPE_DATA => Some(fold(&name)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/eval/references/data_rows/tests.rs"]
mod tests;
