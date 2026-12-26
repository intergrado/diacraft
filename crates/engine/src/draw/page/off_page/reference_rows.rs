//! The rows by which a file of the compared application makes two references a pair: each shape names its own unique id, the other shape's and that of the other's page.

use diacraft_doc::Shape;
use diacraft_formula::{Expr, push_qualifier_args};

use super::twin::user_row;

/// The row that names the other shape.
pub(super) const OTHER_SHAPE_ROW: &str = "OPCDShapeID";

/// The row that names the shape itself.
const OWN_ROW: &str = "OPCShapeID";

/// The row that names the page of the other shape.
const OTHER_PAGE_ROW: &str = "OPCDPageID";

/// The function that runs an add-on, and the two arguments that ask the one for off-page references to bring the texts into step.
const CALL: (&str, &str, &str) = ("RUNADDONWARGS", "OPC", "/CMD=3");

/// The unique ids that the three rows of a shape hold, in the letter case the file gives them.
#[derive(Clone, Copy, Debug)]
pub(super) struct ReferenceRows<'a> {
    pub(super) own: &'a str,
    pub(super) page: &'a str,
    pub(super) other: &'a str,
}

impl<'a> ReferenceRows<'a> {
    /// The rows of `shape`. `None` when one of the three is not there, or is empty.
    pub(super) fn of(shape: &'a Shape) -> Option<ReferenceRows<'a>> {
        let read = |name: &str| {
            let text = user_row(shape, name)?.cells.get("Value")?.value.as_ref()?.text();
            (!text.is_empty()).then_some(text)
        };
        Some(ReferenceRows { own: read(OWN_ROW)?, page: read(OTHER_PAGE_ROW)?, other: read(OTHER_SHAPE_ROW)? })
    }
}

/// Whether the formula of a `TheText` cell asks for the texts of a pair to be brought into step: whether the call is anywhere in it. The call is only looked for, and never run.
pub(super) fn asks_to_follow(formula: &Expr) -> bool {
    let (function, add_on, command) = CALL;
    let mut stack = vec![formula];
    while let Some(expr) = stack.pop() {
        match expr {
            Expr::Unary(_, inner) | Expr::Percent(inner) => stack.push(inner),
            Expr::Binary(_, left, right) => stack.extend([left.as_ref(), right.as_ref()]),
            Expr::Ref(cell) => push_qualifier_args(&cell.qualifiers, &mut stack),
            Expr::Call(call) => {
                if call.is(function) && says(call.args.first(), add_on) && says(call.args.get(1), command) {
                    return true;
                }
                push_qualifier_args(&call.qualifiers, &mut stack);
                stack.extend(call.args.iter().flatten());
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    false
}

/// Whether the argument is the text `text`, in any letter case and with any blanks round it.
fn says(argument: Option<&Option<Expr>>, text: &str) -> bool {
    matches!(argument, Some(Some(Expr::Str(held))) if held.trim().eq_ignore_ascii_case(text))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/off_page/reference_rows/tests.rs"]
mod tests;
