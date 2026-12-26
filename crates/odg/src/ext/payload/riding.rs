//! How a text goes with its rows when DiaCraft's data carries them.

use diacraft_doc::{Shape, Text, TextPart};

use crate::ext::fingerprint::plain_of;
use crate::ext::last_break;
use crate::ext::names::Gone;
use crate::ext::native::Native;
use crate::ext::payload::{MOST_ITEM_BYTES, Tier2, text_fragment};
use crate::lang::{Letters, may_be_read_as_several_rows};

/// The bytes one byte of a text is written as at the most (a quotation mark or a control character as its reference).
const MOST_ESCAPE_BYTES: usize = 6;

/// The bytes a marker is written as at the least (`<cp IX="0"/>`), and a part beside its characters at the most (`<fld IX="4294967295"></fld>`).
const LEAST_MARKER_BYTES: usize = 12;
const MOST_MARKER_BYTES: usize = 40;

/// How a text goes with its rows when they ride in DiaCraft's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Riding {
    /// The text is carried beside them.
    Beside,
    /// The rows ride alone: the text is long for an attribute, and the reader reads it as one run of row 0 ([`is_one_latin_run`]).
    Unneeded,
    /// The text is past what an attribute holds. **Its rows do not ride alone**: the reader numbers rows in the order the text uses them, so the rows of the model would come to other characters.
    /// Where the markup says the paragraphs, it says the look of each run too, and a formula is its value.
    TooLong,
}

impl Riding {
    /// How the text of `shape` goes with the rows `tier2` carries: `None` where it does not ride. Rows that ride have the numbers its markers name, so it rides with them. A text that `written`
    /// has as its characters alone rides too when the reader makes several rows of them.
    pub(crate) fn with_rows(tier2: &Tier2, shape: &Shape, written: &Native<'_>) -> Option<Riding> {
        let rides = tier2.carries_text_rows() || (!written.text_native && may_be_read_as_several_rows(written.text));
        shape.text.as_deref().filter(|_| rides).map(Riding::of)
    }

    /// How `text` goes with its rows.
    pub(crate) fn of(text: &Text) -> Riding {
        let one_run = Tier2::text_bytes(text) > MOST_ITEM_BYTES / 8 && is_one_latin_run(text);
        // (A field is no character that the markup gives back as one: its text rides while it fits.)
        if one_run && !holds_a_field(text) {
            return Riding::Unneeded;
        }
        match (fits_an_attribute(text), one_run) {
            (true, _) => Riding::Beside,
            (false, true) => Riding::Unneeded,
            (false, false) => Riding::TooLong,
        }
    }
}

fn holds_a_field(text: &Text) -> bool {
    text.parts.iter().any(|part| matches!(part, TextPart::Fld { .. }))
}

/// Whether `text` with its markers is written within what an attribute holds.
fn fits_an_attribute(text: &Text) -> bool {
    let bytes = Tier2::text_bytes(text);
    // What the parts come to at the least and at the most: most texts are far from the most an attribute holds, and only one that is near it is written to be measured.
    let raw = text.parts.iter().any(|part| matches!(part, TextPart::Raw(_)));
    let markers = text.parts.iter().filter(|part| matches!(part, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) | TextPart::Fld { .. })).count();
    let least = bytes.saturating_add(markers.saturating_mul(LEAST_MARKER_BYTES));
    let most = bytes.saturating_mul(MOST_ESCAPE_BYTES).saturating_add(text.parts.len().saturating_add(1).saturating_mul(MOST_MARKER_BYTES));
    (!raw && most <= MOST_ITEM_BYTES) || (least <= MOST_ITEM_BYTES && text_fragment(text).is_none_or(|fragment| fragment.len() <= MOST_ITEM_BYTES))
}

/// Whether the markup that holds the characters `written` says those of `text`: each line break ends a paragraph, and the one that ends the text has none.
fn says_the_characters(written: &str, text: &Text) -> bool {
    last_break::written(last_break::with_line_feeds(plain_of(text))) == written
}

/// Whether `text` is past what an attribute holds and the markup says it: its characters are `written`, and `looks_said`, the look of each run. A text the markup holds no character of, such as a
/// hidden one, is in its data alone, so past what an attribute holds the save is refused.
fn past_the_data(written: &str, text: &Text, looks_said: bool) -> bool {
    looks_said && !fits_an_attribute(text) && says_the_characters(written, text)
}

/// **The text of a new shape, and the rows its markers name, in its data** (`t`, whose sections are those the markup does not give back). `looks_said`: the markup written says the look of
/// each run. There a text that is past what an attribute holds rides neither whole nor, where its
/// markers name more than one run, by its rows: the markup says it. **Gives whether that leaves something of it out** of the file, a formula of its rows or a field written as its text, which
/// the save says (`SaveNote::LongText`).
pub(crate) fn of_new_shape(t: &mut Tier2, shape: &Shape, written: &Native<'_>, looks_said: bool, gone: &mut Vec<Gone>) -> bool {
    t.text_end = last_break::left_out(shape.text.as_deref(), written.text);
    let (wanted, riding) = (last_break::rebuilt(written.text, t.text_end), Riding::with_rows(t, shape, written));
    match (&shape.text, &wanted) {
        // The file says the whole text: the reader gives back the paragraphs the model has.
        (Some(_), Some(_)) if written.text_native && riding != Some(Riding::Beside) => t.leave_text_rows(riding, gone),
        (Some(text), _) if past_the_data(written.text, text, looks_said) => {
            let too_long = Riding::of(text) == Riding::TooLong;
            t.leave_text_rows(too_long.then_some(Riding::TooLong), gone);
            return !written.text_native && (too_long || holds_a_field(text));
        }
        (Some(have), Some(want)) if **have == *want && riding != Some(Riding::Beside) => {}
        (None, None) => {}
        (Some(have), _) => t.put_text_with_rows(have, &shape.sheet),
        (None, Some(_)) => gone.push(Gone::Text),
    }
    false
}

/// Whether DiaCraft's data in an `.odg` carries the text itself beside the rows its markers name, a field among them. It does not where the text is past what an attribute holds.
pub fn text_rides(text: &Text) -> bool {
    Riding::of(text) == Riding::Beside
}

/// Whether every marker of `text` names row 0 and its letters are all of the Latin type: a text the reader reads as one run.
fn is_one_latin_run(text: &Text) -> bool {
    let mut letters = Letters::default();
    for part in &text.parts {
        match part {
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => letters.add(chars),
            TextPart::Cp(ix) | TextPart::Pp(ix) | TextPart::Tp(ix) if *ix != 0 => return false,
            // Hidden words are a run of their own.
            TextPart::Hidden(_) => return false,
            _ => {}
        }
    }
    letters.all_latin()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/payload/riding/tests.rs"]
mod tests;
