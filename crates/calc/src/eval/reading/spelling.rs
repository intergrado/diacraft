//! How a number that becomes a text is written, and how such a text reads as a number again, in a drawing whose language writes a decimal comma.
//!
//! **Two spellings.** A text that is shown has the decimal mark of the drawing's language: `"Width "&1.5` is `Width 1,5` in a German drawing. A text that a formula reads as a number, as a
//! formula or as a list has the point, since the comma sets arguments and items apart there: `SETF("Width","MAX(Height,"&1.5&")")` is to write `MAX(Height,1.5)`. So the evaluator holds
//! the spelling of the numbers that become texts while something is worked out ([`Spelling`]): the operands of the operators but `&`, the arguments of the functions that take numbers, the
//! text of a `SETF` and the formula of a cell that holds a number or a colour are worked out in the universal one, and a cell of its own in the shown one.
//!
//! **A text that is one number** reads as that number with the drawing's own mark too ([`one_number`]), so the shown text of a cell with no formula left reads back.
//!
//! In a drawing whose language writes the point the two spellings are one, and none of this does anything.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, SheetRef, ValueKind, cell_info};
use diacraft_formula::Expr;
use diacraft_units::Quantity;

use crate::eval::calls::registry::Spelling;
use crate::eval::calls::setf;
use crate::eval::reading::cells::{CellEval, CellKey, CellKind, is_free_cell};
use crate::eval::values::strnum::{parse_decimal, read_quantity};
use crate::eval::values::value::Value;
use crate::eval::{Env, Evaluator};
use crate::functions::picture::Locale;
use crate::rules::{CELL_HOP_DEPTH, KEY_BYTES, MAX_NATIVE_DEPTH, MAX_NESTED_EVALUATIONS};

impl Evaluator<'_, '_> {
    /// The decimal mark of the drawing's language, where it is not the point.
    pub(crate) fn decimal_comma(&self) -> Option<char> {
        decimal_comma(self.doc)
    }

    /// Works `e` out in the universal spelling.
    pub(crate) fn eval_universal(&mut self, e: &Expr, env: &Env) -> Value {
        let outer = std::mem::replace(&mut self.spelling, Spelling::Universal);
        let value = self.eval(e, env);
        self.spelling = outer;
        value
    }

    /// Works `e`, which was worked out before, out once more in the universal spelling, and lets go of the calls it reaches: they were asked for the first time. `None` where the first
    /// time was in that spelling.
    pub(crate) fn eval_again_universal(&mut self, e: &Expr, env: &Env) -> Option<Value> {
        if self.spelling == Spelling::Universal {
            return None;
        }
        let outer = setf::open_calls(&mut self.ctx);
        let value = self.eval_universal(e, env);
        let _ = setf::close_calls(&mut self.ctx, outer);
        Some(value)
    }

    /// The text a cell holds, in the universal spelling, for a formula that reads it there: the cell's formula worked out again. `None` where the text of `read` is to stand: it holds no
    /// decimal comma, no formula made it, or the two differ in more than the mark.
    pub(crate) fn universal_text(&mut self, sheet: &SheetRef, addr: &CellAddr, read: &CellEval, env: &Env) -> Option<Value> {
        let (Spelling::Universal, Value::Text(shown), CellKind::Formula, None) = (self.spelling, &read.view, read.kind, read.error) else {
            return None;
        };
        let mark = self.decimal_comma()?;
        if !self.work(shown.len()) || !shown.contains(mark) {
            return None;
        }
        let key: CellKey = (sheet.clone(), addr.clone());
        let universal = match self.universal_texts.get(&key) {
            Some(known) => known.clone(),
            None => {
                // A cell that comes back to itself finds this entry, and reads as it is shown.
                self.universal_texts.insert(key.clone(), None);
                let text = self.worked_universal(sheet, addr, env.nested.saturating_add(1));
                let bytes = text.as_ref().map_or(0, |t| t.len() as u64).saturating_add(KEY_BYTES);
                if self.ctx.hold_bytes(bytes) {
                    self.universal_texts.insert(key, text.clone());
                }
                text
            }
        }?;
        (self.work(shown.len()) && differ_by_the_mark(&universal, shown, mark)).then_some(Value::Text(universal))
    }

    /// The text the cell's formula comes to in the universal spelling.
    fn worked_universal(&mut self, sheet: &SheetRef, addr: &CellAddr, nested: usize) -> Option<Arc<str>> {
        // A chain of cells deeper than this reads as it is shown, and is not counted as cut short.
        if nested > MAX_NESTED_EVALUATIONS || self.depth.saturating_add(CELL_HOP_DEPTH) > MAX_NATIVE_DEPTH {
            return None;
        }
        let res = self.res.resolve(sheet, addr)?;
        let FormulaSlot::Local(formula) = &res.formula.cell?.formula else { return None };
        let Ok(expr) = &formula.ast else { return None };
        let mut env = Env::new(res.on.clone(), res.rebind.clone());
        env.cell = Some(addr.clone());
        env.nested = nested;
        let outer = setf::open_calls(&mut self.ctx);
        let value = if self.enter_n(CELL_HOP_DEPTH) {
            let value = self.eval_universal(expr, &env);
            self.leave_n(CELL_HOP_DEPTH);
            Some(value)
        } else {
            None
        };
        let _ = setf::close_calls(&mut self.ctx, outer);
        match value {
            Some(Value::Text(text)) => Some(text),
            _ => None,
        }
    }
}

/// The decimal mark of the drawing's language, where it is not the point.
pub(crate) fn decimal_comma(doc: &Document) -> Option<char> {
    let mark = doc.props.language.as_deref().map_or(Locale::EN_US, Locale::of_tag).decimal;
    (mark != '.').then_some(mark)
}

/// The spelling a cell's own formula is worked out in: the universal one for a cell that holds a number or a colour, which reads a text as one, and the shown one for every other. A `Value`
/// of a `Field` row is a text that is shown.
pub(crate) fn spelling_of_cell(addr: &CellAddr) -> Spelling {
    let section = addr.section.as_ref().map(|s| s.name.as_str());
    let cell = addr.cell.as_str();
    if section == Some("Field") || is_free_cell(section, cell) {
        return Spelling::Shown;
    }
    let info = cell_info(section, cell);
    match info.kind {
        ValueKind::Scalar | ValueKind::Length | ValueKind::Angle | ValueKind::Days | ValueKind::Color if info.listed => Spelling::Universal,
        _ => Spelling::Shown,
    }
}

/// `text` with the point for each `mark` that stands between two digits.
pub(crate) fn with_points(text: &str, mark: char) -> Cow<'_, str> {
    if !text.contains(mark) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut before = None;
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        let between = c == mark && before.is_some_and(|b: char| b.is_ascii_digit()) && rest.peek().is_some_and(char::is_ascii_digit);
        out.push(if between { '.' } else { c });
        before = Some(c);
    }
    Cow::Owned(out)
}

/// The quantity a text is that says one number: with the point, or with `mark`, the decimal mark of the drawing's language. A text that holds both (`1.234,5`) is none, and so is a call
/// (`MAX(1,5)`).
pub(crate) fn one_number(text: &str, mark: Option<char>) -> Option<Quantity> {
    read_quantity(text).or_else(|| {
        let mark = mark.filter(|mark| text.contains(*mark) && !text.contains('.'))?;
        read_quantity(&with_points(text, mark))
    })
}

/// `text` with the point where it is one decimal number that is written with the decimal mark of the drawing's language, and as it is where it is anything else.
pub fn decimal_text<'t>(doc: &Document, text: &'t str) -> Cow<'t, str> {
    match decimal_comma(doc).filter(|mark| text.contains(*mark) && !text.contains('.')).map(|mark| with_points(text, mark)) {
        Some(pointed) if parse_decimal(&pointed).is_some() => pointed,
        _ => Cow::Borrowed(text),
    }
}

/// The decimal number a text of `doc` says ([`parse_decimal`]), written with the point or with the decimal mark of the drawing's language.
pub(crate) fn read_decimal(doc: &Document, text: &str) -> Option<f64> {
    parse_decimal(&decimal_text(doc, text))
}

/// Whether two spellings of a text are the same but for the mark, which `universal` has the point for.
pub(crate) fn differ_by_the_mark(universal: &str, shown: &str, mark: char) -> bool {
    universal.len() == shown.len() && universal.chars().zip(shown.chars()).all(|(u, s)| u == s || (u == '.' && s == mark))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/eval/reading/spelling/tests.rs"]
mod tests;
