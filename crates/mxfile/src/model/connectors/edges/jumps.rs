//! **The line jumps of one page** (draw.io's rule is S-R70). draw.io draws a jump only on a connector that asks for one by `jumpStyle`, and that connector jumps over every connector
//! drawn before it. The model says that with the page's rule "the connector drawn later jumps" (`LineJumpCode` 4) and `ConLineJumpCode` 1 on each connector that asks for none, so that it never
//! jumps. A page where no connector asks has no jumps (`LineJumpCode` 0), where a new page of DiaCraft's would draw them at every crossing.
//!
//! The model has one size of jump for a page and draw.io one for each connector: the page takes the size that most of its connectors have. A connector drawn by an outline never
//! jumps and keeps its own cell.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell as DocCell, Shape, Sheet, round9};

use crate::error::DrawioError;
use crate::model::passes::cost::{self, Tally};
use crate::model::warn;
use crate::read::cells::{CellId, Graph};
use crate::read::geom::PX_PER_IN;
use crate::report::{Reading, page_case};
use crate::style::{Key, Style};

/// `LineJumpCode` of a page on which no connector asks for a jump.
const NO_JUMPS: f64 = 0.0;
/// `LineJumpCode`: the connector drawn later jumps.
const LATER_JUMPS: f64 = 4.0;
/// `PageLineJumpDirY`: a jump on an upright line stands to the right of it.
const RIGHT: f64 = 2.0;

/// `ConLineJumpCode`: this connector never jumps.
const NEVER_JUMPS: f64 = 1.0;
/// `ConLineJumpCode`: no jump on this connector and none over it.
const NEITHER: f64 = 4.0;

/// `ConLineJumpStyle` of the words of `jumpStyle`: the arc and the square; any other word draws a gap.
const ARC: f64 = 1.0;
const GAP: f64 = 2.0;
const SQUARE: f64 = 3.0;

/// The width of one line to the next, in inches, which a jump's factor counts in where nothing sets it, as nothing here does.
const LINE_TO_LINE: f64 = 0.125;
/// The chord of a page's jumps, px, where no connector gives one.
const USUAL_CHORD: f64 = 6.0;
/// The least chord, inches, and the most factor.
const LEAST_CHORD: f64 = 0.01;
const MOST_FACTOR: f64 = 10.0;
/// A chord this many px from the page's is drawn another size, and counted.
const OTHER_SIZE: f64 = 1.0;
/// Chords are compared in thousandths of a px.
const CHORD_STEPS: f64 = 1000.0;

/// What a connector with a `jumpStyle` asks of the page's size of jump.
struct Asked {
    cell: CellId,
    /// The chord of its jumps, px.
    chord: f64,
    /// `jumpStyle=line`, whose bars across the ends of the gap are not drawn.
    bars: bool,
}

/// What the connectors of one page ask of line jumps.
#[derive(Default)]
pub(in crate::model) struct Jumps {
    /// A connector has a `jumpStyle`.
    asked: bool,
    /// The connectors whose chord the page takes one of: those that ask and are not curved.
    chords: Vec<Asked>,
    /// The connectors that get a `ConLineJumpCode`, and the code, when the page has a jump. It is put on then and not before: a page with none, as most are, is charged no cell that
    /// it does not keep.
    coded: Vec<(CellId, f64)>,
}

impl Jumps {
    /// Notes what the connector of `cell` asks, and puts the style of its jumps on its sheet. A connector drawn by an outline is not for this.
    pub(in crate::model) fn connector(&mut self, sheet: &mut Sheet, cell: CellId, style: &Style) {
        let word = style.text(Key::JumpStyle).filter(|word| *word != "none");
        let curved = style.flag(Key::Curved) && style.own_value("curveGeometry") != Some("1");
        if let Some(word) = word {
            self.asked = true;
            sheet.cells.put("ConLineJumpStyle", DocCell::number(style_code(word)));
            if !curved {
                self.chords.push(Asked { cell, chord: chord_of(style), bars: word == "line" });
            }
        }
        let code = match (word, curved) {
            (_, true) => Some(NEITHER),
            (None, false) if style.flag(Key::NoJump) => Some(NEITHER),
            (None, false) => Some(NEVER_JUMPS),
            (Some(_), false) => None,
        };
        if let Some(code) = code {
            self.coded.push((cell, code));
        }
    }

    /// The chord of the page's jumps, `None` for a page with none, after all its connectors are made (`built`, by their cells): a page with jumps gives its connectors their codes,
    /// charged to `tally`, and counts the connectors whose jumps are drawn in another form or size than the file has them.
    ///
    /// # Errors
    /// The model's memory is past its budget.
    pub(in crate::model) fn settle(
        &self,
        reading: &mut Reading<'_>,
        (graph, label): (&Graph, &str),
        built: &mut [Option<Arc<Shape>>],
        tally: &mut Tally,
    ) -> Result<Option<f64>, DrawioError> {
        if !self.asked {
            return Ok(None);
        }
        // By the count of the codes and not by what each sheet holds: a read that only counts has let the sheets go, and charges the same.
        tally.charge(self.coded.len().saturating_mul(cost::LATE_CELL_BYTES))?;
        self.code(built);
        let chord = self.page_chord();
        for asked in &self.chords {
            if (asked.bars || (asked.chord - chord).abs() > OTHER_SIZE)
                && let Some(cell) = graph.cell(asked.cell)
            {
                reading.note_lazy(warn::JUMP_APPROXIMATED, || page_case(label, &cell.id));
            }
        }
        Ok(Some(chord))
    }

    fn code(&self, built: &mut [Option<Arc<Shape>>]) {
        for &(cell, code) in &self.coded {
            if let Some(Some(shape)) = built.get_mut(cell.index()) {
                Arc::make_mut(&mut Arc::make_mut(shape).sheet).cells.put("ConLineJumpCode", DocCell::number(code));
            }
        }
    }

    /// The chord that most of the connectors that ask have, and of two that are as frequent the one that comes first.
    fn page_chord(&self) -> f64 {
        // For each chord, how many have it and where the first stands.
        let mut counted: HashMap<i64, (usize, usize)> = HashMap::new();
        for (at, asked) in self.chords.iter().enumerate() {
            counted.entry(chord_key(asked.chord)).or_insert((0, at)).0 += 1;
        }
        let most = counted.values().max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
        most.and_then(|(_, at)| self.chords.get(*at)).map_or(USUAL_CHORD, |asked| asked.chord)
    }
}

/// Puts the page's cells for its line jumps on its sheet: `chord` is that of its jumps, px, and `None` for a page with none.
pub(in crate::model) fn write_page(sheet: &mut Sheet, chord: Option<f64>) {
    let Some(chord) = chord else {
        sheet.cells.put("LineJumpCode", DocCell::number(NO_JUMPS));
        return;
    };
    sheet.cells.put("LineJumpCode", DocCell::number(LATER_JUMPS));
    sheet.cells.put("PageLineJumpDirY", DocCell::number(RIGHT));
    let inches = chord / PX_PER_IN;
    let inches = if inches > 0.0 { inches } else { LEAST_CHORD };
    let factor = round9((inches / LINE_TO_LINE).min(MOST_FACTOR));
    sheet.cells.put("LineJumpFactorX", DocCell::number(factor));
    sheet.cells.put("LineJumpFactorY", DocCell::number(factor));
}

/// `ConLineJumpStyle` of the word of `jumpStyle`.
fn style_code(word: &str) -> f64 {
    match word {
        "arc" => ARC,
        "sharp" => SQUARE,
        _ => GAP,
    }
}

/// The chord of the jumps of a connector, px: `jumpSize` less 2, and the width of its line twice (S-R70).
fn chord_of(style: &Style) -> f64 {
    let chord = style.num(Key::JumpSize).unwrap_or(USUAL_CHORD) - 2.0 + 2.0 * style.stroke_width();
    if chord.is_finite() { chord } else { USUAL_CHORD }
}

#[expect(clippy::cast_possible_truncation, reason = "a chord past the range of the type is as large as it gets")]
fn chord_key(chord: f64) -> i64 {
    (chord * CHORD_STEPS).round() as i64
}
