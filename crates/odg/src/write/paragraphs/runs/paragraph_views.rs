//! The paragraphs of a text as views of the model: their rows, characters and runs.

use std::sync::Arc;

use super::TextPart;
use diacraft_doc::{Shape, Sheet, Text, empty_text_as_read};

use super::super::text::MOST_EDITED_TEXT;
use crate::ext::hidden_runs::{self, HIDDEN_ROW};
use crate::ext::last_break;
use crate::lang::Letters;

use super::{MOST_PARAGRAPHS, Rows, Run, View, WORDS_PARAGRAPHS, key_of, kinds_of};
use crate::write::paragraphs::tab_paragraphs::Paragraphs;
use crate::write::paragraphs::tab_stops::Tabs;
use crate::write::splice;

/// The paragraph being built, the marker in force, and the rows in force.
struct State<'a, 'c, 'p> {
    rows_c: &'a mut Rows<'c>,
    rows_p: &'a mut Rows<'p>,
    steps: &'a mut u64,
    out: Vec<View>,
    pp: u32,
    tp: u32,
    current: View,
    at: usize,
    run_start: usize,
    run_row: u32,
    letters: Letters,
    closed: Vec<(usize, usize, u32, Letters)>,
}

impl<'a, 'c, 'p> State<'a, 'c, 'p> {
    /// The row in force before the first marker is row 0.
    fn new(characters: &'a mut Rows<'c>, paragraphs: &'a mut Rows<'p>, steps: &'a mut u64) -> State<'a, 'c, 'p> {
        // The paragraph being built: its characters, its runs so far and where the run in force began.
        // The letters of the run in force, by script type: a run's language is written into the triplet of the type most of them belong to. A field's shown text is no part of
        // them, as the reader counts the text a run holds itself.
        State {
            rows_c: characters,
            rows_p: paragraphs,
            steps,
            out: Vec::new(),
            pp: 0,
            tp: 0,
            current: View::default(),
            at: 0,
            run_start: 0,
            run_row: 0,
            letters: Letters::default(),
            closed: Vec::new(),
        }
    }

    /// `close` ends the run in force at `at` and the paragraph with it when `last`.
    fn close(&mut self, last: bool) -> Result<(), &'static str> {
        if self.at > self.run_start {
            self.closed.push((self.run_start, self.at, self.run_row, self.letters));
        }
        if !last {
            return Ok(());
        }
        if self.out.len() >= MOST_PARAGRAPHS {
            return Err(WORDS_PARAGRAPHS);
        }
        *self.steps = self.steps.saturating_add(self.closed.len() as u64 + 1);
        let mut view = std::mem::take(&mut self.current);
        self.current.tp = self.tp;
        let first = self.closed.first().map_or(self.run_row, |(_, _, row, _)| *row);
        view.pp = self.rows_p.props_over(self.pp, self.rows_c.row(first))?;
        view.pp_row = self.pp;
        if view.chars.is_empty() {
            view.empty = self.rows_c.props(self.run_row)?;
        }
        view.row = first;
        let mut runs: Vec<Run> = Vec::new();
        for (start, end, row, letters) in self.closed.drain(..) {
            let slot = letters.slot_for(crate::lang::lang_id(self.rows_c.row(row)));
            let props = self.rows_c.props_in(row, slot)?;
            match runs.last_mut() {
                Some(last) if key_of(&last.props) == key_of(&props) && last.end == start => last.end = end,
                _ => runs.push(Run { start, end, row, props }),
            }
        }
        if runs.iter().any(|r| r.props.is_some()) {
            view.runs = runs;
        }
        self.out.try_reserve(1).map_err(|_| "there is not the memory for the paragraphs of a retext")?;
        self.out.push(view);
        self.at = 0;
        self.run_start = 0;
        self.letters = Letters::default();
        Ok(())
    }

    /// Ends the run in force and begins one on the row `row`.
    fn switch_to(&mut self, row: u32) -> Result<(), &'static str> {
        self.close(false)?;
        self.run_start = self.at;
        self.run_row = row;
        self.letters = Letters::default();
        Ok(())
    }

    /// Characters on the run in force, each line break ending a paragraph.
    fn characters(&mut self, chars: &str, own_letters: bool) -> Result<(), &'static str> {
        for (i, piece) in chars.split('\n').enumerate() {
            if i > 0 {
                self.close(true)?;
            }
            self.current.chars.push_str(piece);
            self.at += piece.chars().count();
            if own_letters {
                self.letters.add(piece);
            }
        }
        Ok(())
    }

    /// One part of the text: its field, characters, break markers and paragraph markers.
    fn part(&mut self, part: &TextPart) -> Result<(), &'static str> {
        // A field that lies wholly in one paragraph is listed with it: where its characters are.
        if let TextPart::Fld { ix, text: shown } = part
            && !shown.is_empty()
            && !shown.contains('\n')
        {
            self.current.fields.try_reserve(1).map_err(|_| "there is not the memory for the paragraphs of a retext")?;
            let len = shown.chars().count();
            let from = self.current.chars.len();
            let bytes = (from, from.saturating_add(shown.len()));
            self.current.fields.push(super::super::zero::FieldAt { at: self.at, len, bytes, ix: *ix, kind: None });
        }
        match part {
            TextPart::Chars(chars) => self.characters(chars, true)?,
            TextPart::Fld { text, .. } => self.characters(text, false)?,
            TextPart::Hidden(words) => {
                // The words another program hid are a run of their own, on the row in force, which says that they are hidden.
                let row = hidden_runs::row_of(self.run_row);
                self.switch_to(row | HIDDEN_ROW)?;
                self.characters(words, true)?;
                self.switch_to(row)?;
            }
            TextPart::Cp(ix) => self.switch_to(hidden_runs::row_of(*ix))?,
            TextPart::Pp(ix) => self.pp = *ix,
            TextPart::Tp(ix) => {
                self.tp = *ix;
                if self.current.chars.is_empty() {
                    self.current.tp = *ix;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The size is told before any of it is copied.
fn text_size(text: &Text) -> Result<(), &'static str> {
    let bytes: usize = text
        .parts
        .iter()
        .map(|p| if let TextPart::Chars(c) | TextPart::Hidden(c) | TextPart::Fld { text: c, .. } = p { c.len() } else { 0 })
        .fold(0usize, usize::saturating_add);
    if bytes > MOST_EDITED_TEXT {
        return Err("a text of more than 16 MiB (a retext of it is not written)");
    }
    Ok(())
}

/// Whether the text holds a part that no markup says: a tab stop marker, or an element of another format that the model keeps. The text rides in DiaCraft's data, and the part with it.
pub(super) fn has_unsaid_parts(text: Option<&Arc<Text>>) -> bool {
    text.is_some_and(|text| text.parts.iter().any(|part| matches!(part, TextPart::Tp(_) | TextPart::Raw(_) | TextPart::NativeRaw(_))))
}

/// The parts of a text the writer writes: their characters are writable.
fn writable_parts(text: &Text, steps: &mut u64) -> Result<(), &'static str> {
    for part in &text.parts {
        *steps = steps.saturating_add(1);
        match part {
            // A field's shown text is among the paragraph's characters, and its element stays where the file has it, as any field's.
            TextPart::Chars(c) | TextPart::Hidden(c) | TextPart::Fld { text: c, .. } if splice::has_bad_char(c) => {
                return Err(splice::WORDS_XML_CHAR);
            }
            // A node the reader kept whole (a bookmark) is zero-width and no part of the paragraph's characters. So is a part that no markup says ([`has_unsaid_parts`]).
            _ => {}
        }
    }
    Ok(())
}

/// [`super::views`] of the text of `shape` with the rows of `sheet`, its own with the cells that a style says ([`super::said_by_styles`]): a cell that holds a formula is taken as its value, and the formula rides
/// in DiaCraft's data (`own::sheet_change`). **The empty paragraph that a shape with no text keeps is on the rows it says**, while the shape has them as they were read.
pub(crate) fn views_of(shape: &Shape, sheet: &Sheet, palette: &dyn Fn(i64) -> Option<String>, steps: &mut u64) -> Result<Vec<View>, &'static str> {
    let mut characters = Rows::of_values(sheet, false, palette, steps);
    let mut paragraphs = Rows::of_values(sheet, true, palette, steps);
    if empty_text_as_read(shape) == Some(true) {
        return Ok(vec![View { pp: paragraphs.props(0)?, typed_on: characters.props(0)?, ..View::default() }]);
    }
    let kinds = kinds_of(sheet, steps);
    let mut views = super::views(shape.text.as_ref(), &mut characters, &mut paragraphs, steps)?;
    for field in views.iter_mut().flat_map(|view| &mut view.fields) {
        field.kind = kinds.get(&field.ix).copied().flatten();
    }
    // The stops and the default distance of each paragraph, from the sheet alone: what a style of the file gives stands in its own styles.
    let used = |view: &View| (view.pp_row, view.tp, view.chars.contains('\t'));
    let mut tabs = Paragraphs::of(Tabs::of(sheet, None, false), views.iter().map(used), steps);
    for view in &mut views {
        let rows = used(view);
        view.pp = tabs.over(view.pp.take(), rows);
    }
    Ok(views)
}

/// The paragraphs of `text` as views, `steps` counting what is walked. A carriage return is the line break it shows, as in a text written from the model.
pub(super) fn views(text: &Text, characters: &mut Rows<'_>, paragraphs: &mut Rows<'_>, steps: &mut u64) -> Result<Vec<View>, &'static str> {
    text_size(text)?;
    writable_parts(text, steps)?;
    let with_line_feeds = last_break::parts_with_line_feeds(text);
    let mut state = State::new(characters, paragraphs, steps);
    for part in with_line_feeds.as_deref().unwrap_or(&text.parts) {
        state.part(part)?;
    }
    state.close(true)?;
    Ok(state.out)
}
