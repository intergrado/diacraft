//! What a box shows of a value of Shape Data, and what it takes (`docs/commands/window.md`, "The decimal mark"). It holds for the Shape Data window, Define
//! Shape Data of a shape and of a set, and the question that a drop asks.
//!
//! The engine writes and reads such a value as the United States do, `$1,234.50`. Where the person's mark is the comma, a box shows `$1.234,50`, and what it shows it takes back
//! as the same value. An amount of money alone has marks of thousands: they are taken **only where one can stand**, and any other text is refused, never read as another amount.
//! A number and a duration are typed as in every box ([`universal`]).

use std::borrow::Cow;

use diacraft_engine::EngineError;
use diacraft_engine::draw::shapedata::{amount_refusal, without_thousands};
use diacraft_i18n::Format;

use super::{DecimalMark, now, person, universal};
use crate::commands::refusal::refusal_words;

/// The blanks that part thousands where a region writes one: the common one, the no-break one, the narrow no-break one and the thin one.
const BLANKS: [char; 4] = [' ', '\u{a0}', '\u{202f}', '\u{2009}'];

/// The marks that the engine writes and reads.
const ENGINES: Marks = Marks { decimal: '.', thousands: Some(',') };

/// The marks of a region's amounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Marks {
    pub(super) decimal: char,
    /// The mark of thousands, where the region writes one.
    pub(super) thousands: Option<char>,
}

/// A number taken apart.
struct Parts<'a> {
    /// The whole part as it is written, and its digits alone.
    whole: &'a str,
    digits: String,
    /// The digits behind the decimal mark, where there is one.
    decimals: Option<&'a str>,
}

impl Marks {
    /// The marks `format` writes: [`Format::separators`] names no blank, so that the mark of thousands is read off a number.
    pub(super) fn of(format: &Format) -> Marks {
        let decimal = format.separators().0;
        let first = format.integer(1_234_567).chars().find(|c| !c.is_ascii_digit());
        Marks { decimal, thousands: first.filter(|mark| *mark != decimal) }
    }

    /// Whether `c` is taken for the mark of thousands: for a blank every blank is.
    fn is_thousands(self, c: char) -> bool {
        self.thousands.is_some_and(|mark| mark == c || (BLANKS.contains(&mark) && BLANKS.contains(&c)))
    }

    /// The digits of `whole` without its marks of thousands. `None` where one stands where none can, and where something else than digits is there.
    fn whole(self, whole: &str) -> Option<String> {
        let commas: String = whole.chars().map(|c| if self.is_thousands(c) { ',' } else { c }).collect();
        without_thousands(&commas).filter(|digits| is_digits(digits)).map(Cow::into_owned)
    }

    /// The parts of `number`, which is digits and marks alone. `None` for what is no number written with these marks.
    fn parts(self, number: &str) -> Option<Parts<'_>> {
        if let Some((whole, decimals)) = number.split_once(self.decimal) {
            let digits = self.whole(whole).filter(|_| is_digits(decimals) && !(whole.is_empty() && decimals.is_empty()))?;
            return Some(Parts { whole, digits, decimals: Some(decimals) });
        }
        // A mark of thousands goes before the point that may stand beside the comma: `1.234` is 1234 where the point parts thousands.
        if let Some(digits) = self.whole(number) {
            return Some(Parts { whole: number, digits, decimals: None });
        }
        let (whole, decimals) = number.split_once('.').filter(|(_, decimals)| is_digits(decimals))?;
        Some(Parts { whole, digits: self.whole(whole)?, decimals: Some(decimals) })
    }

    /// `text` with each of its numbers, written with these marks, written with the marks `other`. What is no such number stays.
    pub(super) fn rewritten(self, text: &str, other: Marks) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some((before, on)) = rest.find(|c: char| c.is_ascii_digit()).and_then(|at| rest.split_at_checked(at)) {
            out.push_str(before);
            let number = self.number_at(on);
            if let Some(Parts { whole, decimals, .. }) = self.parts(number) {
                out.extend(whole.chars().filter_map(|c| if self.is_thousands(c) { other.thousands } else { Some(c) }));
                if let Some(decimals) = decimals {
                    out.push(other.decimal);
                    out.push_str(decimals);
                }
            } else {
                out.push_str(number);
            }
            rest = on.get(number.len()..).unwrap_or_default();
        }
        out.push_str(rest);
        out
    }

    /// The digits at the start of `text` with the marks between them: a mark that no digit follows ends the number.
    fn number_at(self, text: &str) -> &str {
        let is_mark = |c: char| c == self.decimal || self.is_thousands(c);
        let mut end = 0;
        let mut chars = text.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let goes_on = c.is_ascii_digit() || (is_mark(c) && chars.peek().is_some_and(|(_, next)| next.is_ascii_digit()));
            if !goes_on {
                break;
            }
            end = at + c.len_utf8();
        }
        text.get(..end).unwrap_or_default()
    }
}

fn is_digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

/// What a box shows for `shown`, which the engine wrote for a value of the kind `kind`.
pub(crate) fn data_shown(kind: &str, shown: &str) -> String {
    match kind {
        "currency" if now() == DecimalMark::Comma => ENGINES.rewritten(shown, Marks::of(&person())),
        // No mark of thousands, which the box of a number would not take back.
        "number" | "duration" if now() == DecimalMark::Comma => ENGINES.rewritten(shown, Marks { decimal: ',', thousands: None }),
        _ => shown.to_owned(),
    }
}

/// What the engine is given for `typed`, a value of the kind `kind`. `None` for an amount that is none of the region ([`refused_amount`]).
pub(crate) fn data_typed(kind: &str, typed: &str) -> Option<String> {
    match kind {
        "currency" if now() == DecimalMark::Comma => amount_typed(Marks::of(&person()), typed),
        "number" | "duration" => Some(universal(typed).into_owned()),
        _ => Some(typed.to_owned()),
    }
}

/// What a program reads of a box that holds `held`: the marks of the engine in every region.
pub(crate) fn data_told(kind: &str, held: &str) -> String {
    match kind {
        "currency" if now() == DecimalMark::Comma => Marks::of(&person()).rewritten(held, ENGINES),
        "number" | "duration" => universal(held).into_owned(),
        _ => held.to_owned(),
    }
}

/// `typed`, a sign or a code beside a number that is written with `marks`, with the number as the engine reads it.
pub(super) fn amount_typed(marks: Marks, typed: &str) -> Option<String> {
    let is_of_a_number = |c: char| c.is_ascii_digit() || matches!(c, ',' | '.');
    let Some(first) = typed.find(is_of_a_number) else { return Some(typed.to_owned()) };
    let end = typed.rfind(is_of_a_number).map_or(typed.len(), |last| last + 1);
    let (before, number, after) = (typed.get(..first)?, typed.get(first..end)?, typed.get(end..)?);
    let Parts { digits, decimals, .. } = marks.parts(number)?;
    let decimals = decimals.map(|decimals| format!(".{decimals}")).unwrap_or_default();
    Some(format!("{before}{digits}{decimals}{after}"))
}

/// The words for the amount `typed` of the field `row`, which [`data_typed`] refused: the engine's, with its examples as the region writes them.
pub(crate) fn refused_amount(row: &str, typed: &str) -> String {
    refused_value(&EngineError::BadParams { cmd: "shapedata.set".to_owned(), msg: amount_refusal(row, typed) }, "currency", typed)
}

/// The words of the engine's refusal `error` of the value `typed` of the kind `kind`: they name what was typed and not what the engine was given, and their examples are as the
/// region writes them.
pub(crate) fn refused_value(error: &EngineError, kind: &str, typed: &str) -> String {
    let words = refusal_words(error);
    if now() == DecimalMark::Point || !matches!(kind, "currency" | "number" | "duration") {
        return words;
    }
    let given = data_typed(kind, typed).unwrap_or_default();
    let words = if given.is_empty() || given == typed { words } else { words.replacen(&format!("\"{given}\""), &format!("\"{typed}\""), 1) };
    // What stands between quotation marks is a name or what was typed.
    let marks = Marks::of(&person());
    let parts = words.split('"').enumerate().map(|(n, part)| if n % 2 == 0 { ENGINES.rewritten(part, marks) } else { part.to_owned() });
    parts.collect::<Vec<_>>().join("\"")
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/i18n/numbers/data_value/tests.rs"]
mod tests;
