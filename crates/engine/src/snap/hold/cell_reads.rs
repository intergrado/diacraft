//! What a cell's own formula reads.

use diacraft_doc::{Cell, FormulaSlot};
use diacraft_formula::{Expr, push_qualifier_args};

/// Whether the formula reads the cell `name` of its own sheet: a reference with no sheet before it and one part, anywhere in the formula.
pub(crate) fn reads(cell: Option<&Cell>, name: &str) -> bool {
    any_ref(cell, |r| r.qualifiers.is_empty() && matches!(r.path.as_slice(), [only] if only.index.is_none() && only.name.eq_ignore_ascii_case(name)))
}

/// Whether a reference of the cell's own formula is one `hit` says yes to: anywhere in the formula, in the arguments of its calls and qualifiers too.
pub(crate) fn any_ref(cell: Option<&Cell>, mut hit: impl FnMut(&diacraft_formula::CellRef) -> bool) -> bool {
    let Some(FormulaSlot::Local(f)) = cell.map(|c| &c.formula) else { return false };
    let Ok(ast) = &f.ast else { return false };
    let mut stack: Vec<&Expr> = vec![ast];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => {
                if hit(r) {
                    return true;
                }
                push_qualifier_args(&r.qualifiers, &mut stack);
            }
            Expr::Call(c) => {
                stack.extend(c.args.iter().flatten());
                push_qualifier_args(&c.qualifiers, &mut stack);
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    false
}
