//! What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that makes the one the other.

use diacraft_doc::{Shape, Text, TextPart};

use super::super::runs::{self, SaidSheets, Step, View};
use super::followed_links::FollowedLinks;

/// What a text edit changes: the paragraphs the file holds as the baseline model has them (`old`), the paragraphs of the model (`new`), and the plan that
/// makes the one the other. The characters of a paragraph that is kept are let go.
#[derive(Clone, Debug)]
pub(crate) struct TextEdit {
    pub old: Vec<View>,
    pub new: Vec<View>,
    pub steps: Vec<Step>,
    /// Where the links of the text stood and stand, when it has any and the drawing says so.
    pub links: Option<FollowedLinks>,
    /// The shape of the model the text is of: where its rows leave a cell unsaid, what it shows is asked of it. `None` until the shape is known (`changes::compare`).
    pub at: Option<diacraft_doc::ShapeRef>,
    /// The new text ends in a line break that has no paragraph among `new`: DiaCraft's data says it ([`crate::ext::last_break`]).
    pub in_data: bool,
}

/// What a change of a shape's text asks of the save.
#[derive(Clone, Debug)]
pub(crate) struct TextChange {
    /// The paragraphs to write: `None` when every one is kept.
    pub edit: Option<TextEdit>,
    /// A row of the text changed that no character is on (a format set on a shape with no words, or on an empty line): no paragraph written says it, so the rows ride in DiaCraft's data.
    pub rows_alone: bool,
}

impl TextEdit {
    /// The paragraphs the save writes, as the model has them: the place each has in the text after the save and what it reads as.
    pub(crate) fn written(&self) -> Vec<(usize, String)> {
        self.steps
            .iter()
            .filter_map(|s| match *s {
                Step::Edit { new, .. } | Step::Insert { new } => self.new.get(new).map(|v| (new, v.chars.clone())),
                _ => None,
            })
            .collect()
    }

    /// Whether a link stands in the text that the file has no more: its tags are made for the element that holds the pages.
    pub(crate) fn has_links_back(&self) -> bool {
        self.links.as_ref().is_some_and(|links| links.back.any())
    }

    /// Whether any paragraph the save writes holds a character: a custom shape that holds text has its frame held (`draw:auto-grow-height`).
    pub(crate) fn holds_text(&self) -> bool {
        self.steps.iter().any(|s| match *s {
            Step::Edit { new, .. } | Step::Insert { new } => self.new.get(new).is_some_and(|v| !v.chars.is_empty()),
            _ => false,
        })
    }
}

impl TextEdit {
    /// Takes the row off each run, of either text, that stands for the look of the words the file holds with no element round them: they are written so again, and no span says what needs none.
    pub(crate) fn keep_plain(&mut self) {
        let plain: Vec<String> =
            self.old.iter().flat_map(|view| &view.runs).filter_map(|run| run.props.as_ref().map(|props| props.key.clone())).collect();
        for run in self.old.iter_mut().chain(&mut self.new).flat_map(|view| &mut view.runs) {
            if run.props.as_ref().is_some_and(|props| plain.contains(&props.key)) {
                run.props = None;
            }
        }
    }
}

/// [`super::text_edit()`] **of the paragraphs that the markup has**: it has none for the line break that ends a text when DiaCraft's data says it, which it did of the text of `old` when `was_in_data`.
/// The data says it of the new text too, but for a file that has an empty paragraph there (it stays: it is a line that another program draws), a line after the last line break that has a look of its
/// own, and a text of no character. An edit of that line break alone keeps every paragraph.
pub(crate) fn text_edit_in_markup(
    old: &Shape,
    new: &Shape,
    palette: &dyn Fn(i64) -> Option<String>,
    (steps, room): (&mut u64, &mut u64),
    was_in_data: bool,
) -> Result<Option<TextEdit>, &'static str> {
    let (mut a, mut b, ..) = super::views_and_plan(old, new, palette, (&mut *steps, &mut *room))?;
    let ends =
        |views: &[View]| views.len() > 1 && views.last().is_some_and(|last| last.chars.is_empty()) && views.iter().any(|v| !v.chars.is_empty());
    let own_look = |shape: &Shape| shape.text.as_deref().is_some_and(last_line_has_own_look);
    let in_data = ends(&b) && (was_in_data || !ends(&a)) && (!own_look(new) || (was_in_data && own_look(old)));
    if was_in_data {
        a.pop();
    }
    if in_data {
        b.pop();
    }
    let mut plan = runs::plan(&a, &b, steps);
    let links = FollowedLinks::of((old, new), &mut plan, steps);
    if all_kept(&plan) && in_data == was_in_data {
        return Ok(None);
    }
    clear_kept_chars(&mut a, &mut b, &plan);
    Ok(Some(TextEdit { old: a, new: b, steps: plan, links, at: None, in_data }))
}

/// Whether the rows in force after the last character of the text (its last line break) are others than those the character is on: the line after it has a look, which no character shows.
fn last_line_has_own_look(text: &Text) -> bool {
    let (mut now, mut last) = ((0, 0), (0, 0));
    for part in &text.parts {
        match part {
            TextPart::Cp(ix) => now.0 = *ix,
            TextPart::Pp(ix) => now.1 = *ix,
            TextPart::Chars(chars) | TextPart::Hidden(chars) | TextPart::Fld { text: chars, .. } if !chars.is_empty() => last = now,
            _ => {}
        }
    }
    now != last
}

/// Whether the plan keeps every paragraph of the file.
pub(super) fn all_kept(plan: &[Step]) -> bool {
    plan.iter().all(|s| matches!(s, Step::Keep { .. }))
}

/// Whether a row of the text `new` changed that no character of it is on, `views` being its paragraphs, and `was` and `is` its sheet in the file and in the drawing with the cells that a style says.
///
/// The rows of a text that no character uses are in no style that is written. With nothing else changed, a row the new sheet has and the old had no like of is a format with no character to carry it
/// (a renumbering of the rows is no such row), and so is any change of the rows of a shape with no words. **Beside another edit** it is one when a person sees it: the `Character` row in force at a
/// paragraph with no character (a format on an empty line, which sets its height). A row that no marker of the text holds in force anywhere, or that only a stretch of no character inside a paragraph
/// that has some does, is no format a person sees: the engine leaves one after the characters of a formatted run are deleted.
pub(super) fn rows_alone((was, is): &SaidSheets<'_>, new: Option<&Text>, views: &[View], plan: &[Step], steps: &mut u64) -> bool {
    let was = runs::row_keys(was, steps);
    let mut now = runs::row_keys(is, steps);
    let words = new.iter().flat_map(|text| text.parts.iter()).filter_map(runs::shown_by).any(|shown| !shown.is_empty());
    if !words {
        // (An empty paragraph written from the model says no row, so rows that went with the words are no loss.)
        return was != now && (all_kept(plan) || !now.is_empty());
    }
    now.retain(|k| !was.contains(k));
    if all_kept(plan) {
        return !now.is_empty();
    }
    // A row a character of the new text has is used; what is left holds no character.
    for v in views {
        // One for the paragraph, and one for each of its runs.
        *steps = steps.saturating_add(1).saturating_add(v.runs.len() as u64);
        if let Some(p) = &v.pp {
            now.remove(&(true, p.key.clone()));
        }
        for r in &v.runs {
            if let Some(p) = &r.props {
                now.remove(&(false, p.key.clone()));
            }
        }
    }
    views.iter().any(|v| v.empty.as_ref().is_some_and(|p| now.contains(&(false, p.key.clone()))))
}

/// What is kept is not written, and its characters are not needed again.
pub(super) fn clear_kept_chars(old: &mut [View], new: &mut [View], plan: &[Step]) {
    // What is kept is not written, and its characters are not needed again.
    for s in plan {
        if let Step::Keep { old: old_ix, new: new_ix } = *s {
            if let Some(v) = old.get_mut(old_ix) {
                v.chars = String::new();
            }
            if let Some(v) = new.get_mut(new_ix) {
                v.chars = String::new();
            }
        }
    }
}
