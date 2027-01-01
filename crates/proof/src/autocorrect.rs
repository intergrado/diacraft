//! AutoCorrect: what is put right in a text as it is typed.
//!
//! [`correct`] takes the text before the caret, with the character just typed at its end, and gives one correction or none. It knows no document and no window: the
//! caller finds the run's language and its quotation marks, puts the correction in the text and makes it an undo step. The rules act in the order of [`Rules`], each once,
//! and what several of them change is one [`Fix`]: `teh` at the start of a text becomes `The`.
//!
//! A run of no language is never corrected. Where the letters of the text are all East Asian or right to left, only the replacement list acts,
//! and a quotation that began before its first letter still gets its closing mark.

mod capitals;
mod characters;
mod draft;
mod exceptions;
mod fix;
mod format_as_typed;
mod language;
mod letter_case;
mod quotes;
mod replace;
mod replacements;
mod rules;
mod smart_quotes;
mod typed;

pub use exceptions::Exceptions;
pub use fix::Fix;
pub use quotes::Quotes;
pub use replacements::{ListError, MAX_LIST_BYTES, MAX_REPLACEMENT_CHARS, MAX_ROWS, MAX_TYPED_CHARS, Replacements, RowError};
pub use rules::Rules;
pub use typed::{MAX_BEFORE_CHARS, Typed};

use draft::Draft;
use language::Language;

/// The correction of `typed`, or `None` when nothing is to be put right.
///
/// A text corrected once and given again with the correction in it gives no other change of a letter: only an ordinal gives its raised letters again, since the text does
/// not show them.
pub fn correct(typed: &Typed<'_>, rules: &Rules, list: &Replacements, exceptions: &Exceptions) -> Option<Fix> {
    let language = Language::of(typed.language)?;
    let mut draft = Draft::of(typed)?;
    let only_the_list = language.takes_only_the_list(draft.text(), typed.after);
    let replaced = if rules.replace_text { replace::replace(&mut draft, list, rules, &language) } else { None };
    if only_the_list {
        if rules.smart_quotes {
            smart_quotes::close(&mut draft, &typed.quotes);
        }
    } else {
        capitals::correct(&mut draft, replaced, rules, exceptions, &language);
        if rules.smart_quotes {
            smart_quotes::correct(&mut draft, typed.after, &typed.quotes, &language);
        }
        format_as_typed::correct(&mut draft, rules, &language);
    }
    draft.into_fix()
}
