//! A paragraph with no letters: the run that words typed in an empty text are on, and the run that the end of an empty line stands in.

use std::rc::Rc;

use diacraft_fonts::script::FontSlot;

use super::cells::stated_size;
use super::{Numbering, Piece, Run, RunCells, State, TextRules, full_cells, own_size, paragraph_layers, shape_base, span_layers};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::Cx;
use crate::read::styling::props::{Out, Serves};
use crate::read::styling::styles::{Kind, P, Resolved};
use crate::read::styling::typed::{Size, Typed};

/// How far two sizes of letters may be apart, in inches, that a file says as one: a twentieth of a point.
const SAME_SIZE: f64 = 0.05 / 72.0;

/// What the spans of a paragraph say of the end of a line with no letter.
#[derive(Default)]
pub(super) struct LineSpans {
    /// The text styles of the spans that hold what is being read, outermost first.
    around: Vec<Option<usize>>,
    /// Of the spans with no character whose style states a size, the last in the order of the file: where it was opened among the elements of the paragraph, and the styles round and of it.
    last: Option<(usize, Vec<usize>)>,
    /// Of the spans with no character whose style states no size, the last: where it was opened. Where no span states a size, a save writes this one again.
    plain: Option<usize>,
}

impl LineSpans {
    /// A span of the text style `style` is opened.
    pub(super) fn open(&mut self, style: Option<usize>) {
        self.around.push(style);
    }

    /// The span that was opened `opened`th is closed, `bare` when it holds no character.
    pub(super) fn close(&mut self, r: &mut Reader, cx: &mut Cx<'_>, (opened, bare): (usize, bool)) -> Result<(), OdgError> {
        if let Some(own) = self.around.last().copied().flatten().filter(|_| bare) {
            match stated_kind(r, cx, own)? {
                Some(Size::Length(_)) if self.last.as_ref().is_none_or(|(noted, _)| *noted < opened) => {
                    let styles: Vec<usize> = self.around.iter().flatten().copied().collect();
                    for _ in &styles {
                        r.style_step();
                    }
                    self.last = Some((opened, styles));
                }
                None => self.plain = self.plain.max(Some(opened)),
                Some(_) => {}
            }
        }
        self.around.pop();
        Ok(())
    }
}

impl Run {
    /// The `Character` row on which the end of a paragraph with no letter stands, `None` for one with letters: that of the last span that states a size, else that of words with no span in the
    /// paragraph, which is of the style `style` and whose chain is `layers`, and never that of the line beside it. The span that gives the size, or else the last span that states none, or else the paragraph (`own_row`), is told the
    /// row, which its stamp is made of.
    pub(super) fn empty_end(
        &mut self,
        r: &mut Reader,
        cx: &mut Cx<'_>,
        st: &mut State<'_>,
        (style, layers, own_row): (Option<usize>, RunCells<'_>, &mut Option<u32>),
    ) -> Result<Option<u32>, OdgError> {
        if self.pieces.iter().any(|piece| !matches!(piece, Piece::Raw(_))) {
            return Ok(None);
        }
        let mut layers = layers.to_vec();
        let mut size = st.run_size;
        let (span, plain) = (self.line.last.take(), self.line.plain.take());
        let held_by_a_size = span.is_some();
        let held_by = span.as_ref().map(|(opened, _)| *opened).or(plain);
        for &text in span.iter().flat_map(|(_, styles)| styles) {
            layers = span_layers(r, cx, Some(text), &layers)?;
            size = own_size(r, cx, Some(text), (size, size))?;
        }
        if st.rules.empty_line_is_with_the_letters() {
            let says_a_size = held_by_a_size || stated_size(r, cx, style)?.is_some();
            if !says_a_size || (size - st.letters_size()).abs() < SAME_SIZE {
                return Ok(None);
            }
        }
        let full = full_cells(r, cx, &layers, size, FontSlot::Latin, st.rules)?.character;
        let base = shape_base(r, cx, st)?;
        let ix = st.characters.run_row(r, &base.character, full, st.rules)?;
        let made = crate::ext::hidden_runs::marked(ix, r, cx.set, &layers);
        match held_by.and_then(|opened| self.spans.iter_mut().find(|held| held.span && held.opened == opened)) {
            Some(held) => held.row = Some(made),
            None => *own_row = Some(made),
        }
        Ok(Some(made))
    }
}

impl State<'_> {
    /// Notes the row of the last letters of a paragraph, which holds `pieces`.
    pub(super) fn note_letters(&mut self, pieces: &[Piece]) {
        let row = pieces.iter().rev().find_map(|piece| match piece {
            Piece::Chars { row, .. } | Piece::Field { row, .. } => Some(*row),
            Piece::Raw(_) => None,
        });
        self.last_letters = row.map(crate::ext::hidden_runs::row_of).or(self.last_letters);
    }

    /// The size of the letters read last, and with none that of the shape's.
    fn letters_size(&self) -> f64 {
        let row = self.last_letters.and_then(|row| self.characters.rows.get(usize::try_from(row).ok()?));
        let size = row.and_then(|cells| cells.iter().find(|(name, _)| *name == "Size"));
        size.and_then(|(_, cell)| cell.value.as_ref()?.number()).unwrap_or(self.size)
    }

    /// Makes row 0 of `Character` what a run with no letters reads in the one paragraph of a text with no characters. A paragraph that names no style gives none: the shape's own chain says it all.
    pub(in crate::read::elements::text) fn run_of_no_letters(&mut self, r: &mut Reader, cx: &mut Cx<'_>) -> Result<(), OdgError> {
        // A span that holds no character is no run, and what it was read on is no row of the text.
        self.characters = Numbering::default();
        let Some(style) = self.paras.first().and_then(|para| para.odf.style) else { return Ok(()) };
        let layers = paragraph_layers(r, cx, Some(style), self.shape_layers)?;
        let size = own_size(r, cx, Some(style), (self.size, self.size))?;
        let full = full_cells(r, cx, &layers, size, FontSlot::Latin, self.rules)?.character;
        let base = shape_base(r, cx, self)?;
        self.characters.row(r, &base.character, full)?;
        Ok(())
    }
}

/// Every paragraph and character cell of words that no shape element holds, a table cell's: what the chain `layers` resolves, with the size always.
pub(crate) fn base_cells(r: &mut Reader, cx: &mut Cx<'_>, layers: &[(Rc<Resolved>, Serves)], size: f64) -> Result<Out, OdgError> {
    full_cells(r, cx, layers, size, FontSlot::Latin, TextRules::Current)
}

/// The size that the chain of the text style at `at` states. Only a length is taken on a line with no letter, not a share of the size around.
fn stated_kind(r: &mut Reader, cx: &mut Cx<'_>, at: usize) -> Result<Option<Size>, OdgError> {
    let found = cx.res.resolved(r, cx.set, at)?.get(Kind::Text, P::FontSize);
    let stated = found.and_then(|found| cx.set.get(found.style)?.own_prop(Kind::Text, P::FontSize)).map(|prop| prop.typed);
    Ok(match stated {
        Some(Typed::Size(size)) => Some(size),
        _ => None,
    })
}
