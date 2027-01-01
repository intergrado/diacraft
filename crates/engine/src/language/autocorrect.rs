//! AutoCorrect in a session: the person's settings, the changes of them, and the correction of the character just typed.
//!
//! [`Session::autocorrect`] answers one key typed in a text editor: it reads the run's language, the person's lists and the caret's paragraph, and gives at most one
//! correction. It changes nothing: the editor puts the correction in its text, and `text.autocorrect` writes it as a step.

mod changes;
mod links;
mod list_edit;
mod setup;
mod store;

pub use diacraft_proof::autocorrect::{Fix, MAX_REPLACEMENT_CHARS, MAX_ROWS, MAX_TYPED_CHARS, Replacements};
pub use setup::AutoCorrectSetup;

use diacraft_doc::lang::{Effective, Tag};
use diacraft_doc::{Document, Owner, Text};
use diacraft_proof::autocorrect::{Quotes, Typed, correct};

pub(crate) use list_edit::ListEdit;
pub(crate) use store::AutoCorrectStore;

use crate::Session;
use crate::draw::TextEdit;
use crate::draw::text_edit::shown_text_view;
use crate::formatting::{Unchecked, read_language};
use crate::language::proof::Proofing;

/// The text round the caret of an open text editor, when a character has just been typed.
#[derive(Clone, Copy, Debug)]
pub struct TypedText<'a> {
    /// The page of the text.
    pub page: u32,
    /// The shape the text is of; none for a box that is not a shape yet.
    pub id: Option<u32>,
    /// The whole text of the editor, fields left out.
    pub text: &'a str,
    /// The characters before the caret, the one just typed among them.
    pub caret: usize,
    /// The changes from the shape's characters to those of the editor, when the editor has changed them: a place of the editor is looked up at the shape's character it stands for.
    pub changes: &'a [TextEdit],
}

/// The paragraph of the character just typed.
struct Paragraph<'a> {
    /// The characters of the text before the paragraph.
    base: usize,
    /// The paragraph up to the caret, the character just typed at its end.
    before: &'a str,
    /// What follows the caret in the paragraph.
    after: &'a str,
}

impl Session {
    /// The correction of the character just typed, or `None` when nothing is to be put right: no rule is on, the shape is not checked (`NoProofing`), the run is in no
    /// language, the caret is in a hyperlink, or the rules find nothing. `from`, `to` and `superscript` of the answer count the characters of [`TypedText::text`].
    ///
    /// Of the text only the caret's paragraph is read. The caller puts the correction in its text: nothing of the drawing changes here.
    pub fn autocorrect(&mut self, ask: &TypedText<'_>) -> Option<Fix> {
        if !self.proofing_mut().autocorrect_rules_on() {
            return None;
        }
        let paragraph = paragraph_at(ask.text, ask.caret)?;
        self.with_proofing(|doc, document, proofing| correction(doc, document, proofing, ask, &paragraph))?
    }
}

impl Proofing {
    /// Whether any rule of AutoCorrect is on.
    fn autocorrect_rules_on(&self) -> bool {
        self.autocorrect.rules().any()
    }

    /// What the rules make of `paragraph` in the language `language`.
    fn autocorrect_fix(&mut self, paragraph: &Paragraph<'_>, language: &Tag) -> Option<Fix> {
        let rules = self.autocorrect.rules();
        let listed = self.autocorrect.list(language.primary());
        let exceptions = self.autocorrect.exceptions();
        let typed = Typed {
            before: paragraph.before,
            after: paragraph.after,
            paragraph_start: true,
            language: language.as_str(),
            quotes: Quotes::of(language),
        };
        correct(&typed, &rules, &listed.list, &exceptions)
    }
}

/// The correction of the character just typed in `paragraph`, counted in the characters of the whole text.
fn correction(doc: &Document, document: &Tag, proofing: &mut Proofing, ask: &TypedText<'_>, paragraph: &Paragraph<'_>) -> Option<Fix> {
    let linked = linked_text(doc, ask.page, ask.id);
    let in_link = |from: usize, to: usize| {
        let Some(text) = linked else { return false };
        source_range(ask.changes, from, to).is_some_and(|(from, to)| links::covers(text, from, to))
    };
    let typed_at = ask.caret.checked_sub(1)?;
    if in_link(typed_at, ask.caret) {
        return None;
    }
    let point = shape_point(ask.changes, ask.caret)?;
    let language = language_at(doc, ask.page, ask.id, point, document)?;
    let mut fix = proofing.autocorrect_fix(paragraph, &language)?;
    let base = paragraph.base;
    fix.from = fix.from.checked_add(base)?;
    fix.to = fix.to.checked_add(base)?;
    fix.superscript = fix.superscript.and_then(|(start, end)| Some((start.checked_add(base)?, end.checked_add(base)?)));
    // A rule that reaches back into a link leaves it alone.
    let reached = fix.to.max(fix.from.saturating_add(1));
    if in_link(fix.from, reached) {
        return None;
    }
    Some(fix)
}

/// Where the character `at` of the editor stands among the shape's own: `changes` turn the shape's characters into the editor's.
fn shape_char(changes: &[TextEdit], at: usize) -> Option<usize> {
    let at = isize::try_from(at).ok()?;
    let mut shift = 0_isize;
    for edit in changes {
        let start = isize::try_from(edit.start).ok()?;
        let gone = isize::try_from(edit.end.checked_sub(edit.start)?).ok()?;
        let put = isize::try_from(edit.text.chars().count()).ok()?;
        let new_start = start.checked_add(shift)?;
        let new_end = new_start.checked_add(put)?;
        if at < new_start {
            return usize::try_from(at.checked_sub(shift)?).ok();
        }
        if at < new_end {
            return Some(if gone > 0 { edit.start } else { edit.start.saturating_sub(1) });
        }
        shift = shift.checked_add(put)?.checked_sub(gone)?;
    }
    usize::try_from(at.checked_sub(shift)?).ok()
}

/// The place among the shape's characters where the editor's `caret` stands, just after the character before it.
fn shape_point(changes: &[TextEdit], caret: usize) -> Option<usize> {
    let before = caret.checked_sub(1)?;
    shape_char(changes, before)?.checked_add(1)
}

/// The characters of the shape that the editor's characters `from..to` stand for.
fn source_range(changes: &[TextEdit], from: usize, to: usize) -> Option<(usize, usize)> {
    if from >= to {
        return None;
    }
    let first = shape_char(changes, from)?;
    let last = shape_char(changes, to.checked_sub(1)?)?;
    Some((first, last.max(first).checked_add(1)?))
}

/// The paragraph of the character before `caret` in `text`; `None` for a caret before the first character or past the last.
fn paragraph_at(text: &str, caret: usize) -> Option<Paragraph<'_>> {
    let (at, typed) = text.char_indices().nth(caret.checked_sub(1)?)?;
    let end = at.saturating_add(typed.len_utf8());
    let start = text.get(..at)?.rfind('\n').map_or(0, |n| n.saturating_add(1));
    // A line end typed ends its paragraph, so nothing of the paragraph follows it.
    let after = if typed == '\n' { "" } else { text.get(end..)?.split('\n').next().unwrap_or_default() };
    Some(Paragraph { base: text.get(..start)?.chars().count(), before: text.get(start..end)?, after })
}

/// The text of the shape that holds links, if it has a text of its own.
fn linked_text(doc: &Document, page: u32, id: Option<u32>) -> Option<&Text> {
    let at = doc.find_shape(Owner::Page(page), id?)?;
    doc.shape(&at)?.text.as_deref()
}

/// The language of the run the character just typed is in; `None` where the text is not corrected: the shape is not checked, or the run is in no language.
fn language_at(doc: &Document, page: u32, id: Option<u32>, caret: usize, document: &Tag) -> Option<Tag> {
    let Some(id) = id else { return Some(document.clone()) };
    let total = shown_text_view(doc, page, id)?.chars.chars().count();
    let point = caret.min(total);
    let read = read_language(doc, page, &[id], Some((point, point)), document).ok()?;
    if read.unchecked == Unchecked::Every {
        return None;
    }
    match read.first {
        Effective::Language(language) => Some(language),
        Effective::None => None,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/language/autocorrect/tests.rs"]
mod tests;
