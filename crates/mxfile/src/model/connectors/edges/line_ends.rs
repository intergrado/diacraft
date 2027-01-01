//! The marks at the ends of a connector, and those of one that is drawn as a wide arrow or a pair of lines.

use diacraft_doc::{Cell as DocCell, Sheet};

use super::Made;
use crate::model::connectors::arrows::Mark;
use crate::model::connectors::block::Kind;
use crate::model::connectors::diamond_fit::filled_diamond_for;
use crate::model::{Builder, PageFacts, warn};
use crate::report::{FilledEnd, Reading, page_case};
use crate::style::{Key, Style};

/// `ConLineJumpCode` of a connector that never jumps: an outline along the route has no place for the hop.
const NEVER_JUMPS: f64 = 1.0;

impl Builder {
    /// The marks at the ends: the end's always (a style that says `none` must override what a style sheet might give), the begin's when it has one; the size classes; a mark
    /// that the model draws as something near is counted.
    pub(super) fn arrow_cells(&self, reading: &mut Reading<'_>, sheet: &mut Sheet, made: &Made<'_>, facts: &PageFacts<'_>) {
        let style = &made.style;
        for (begin, mark_key, fill_key, code_cell, size_cell) in [
            (true, Key::StartArrow, Key::StartFill, "BeginArrow", "BeginArrowSize"),
            (false, Key::EndArrow, Key::EndFill, "EndArrow", "EndArrowSize"),
        ] {
            let mark = Mark::of(style.text(mark_key));
            let filled = style.flag(fill_key);
            let code = mark.code(filled);
            if mark.approximate(filled) {
                let label = &self.label;
                let kept = reading.note_lazy(warn::ARROW_APPROXIMATED, || page_case(label, &made.cell.id));
                if mark == Mark::Diamond {
                    let case = kept.then(|| page_case(label, &made.cell.id));
                    let hollow = mark.size_class(style.marker_size(begin), style.stroke_width(), facts.paper);
                    let (diamond, class) = filled_diamond_for(hollow, facts.paper.inches(style.stroke_width().max(0.0)));
                    reading.report.filled_ends.push(FilledEnd { page: facts.position, id: made.place.id, begin, diamond, class, case });
                }
            }
            if code != 0 || !begin {
                sheet.cells.put(code_cell, DocCell::number(f64::from(code)));
            }
            if code != 0 {
                sheet.cells.put(size_cell, DocCell::number(f64::from(mark.size_class(style.marker_size(begin), style.stroke_width(), facts.paper))));
            }
        }
    }
}

/// The marks at the ends of a block: a head is a triangle whatever the mark is, so any name is one, and an unknown name is the usual one. A pair of lines has none, and an `arrow` has
/// one at its end whatever its style says.
pub(super) fn block_arrow_cells(sheet: &mut Sheet, style: &Style, kind: Kind) {
    let usual = |code: u8| if code == 0 { Mark::Classic.code(true) } else { code };
    let code = |mark: Key, fill: Key| match style.text(mark) {
        None | Some("none") => 0,
        name => usual(Mark::of(name).code(style.flag(fill))),
    };
    let (begin, end) = match kind {
        Kind::Arrow => (code(Key::StartArrow, Key::StartFill), code(Key::EndArrow, Key::EndFill)),
        Kind::Link => (0, 0),
        Kind::Straight => (0, usual(code(Key::EndArrow, Key::EndFill))),
    };
    if begin != 0 {
        sheet.cells.put("BeginArrow", DocCell::number(f64::from(begin)));
    }
    sheet.cells.put("EndArrow", DocCell::number(f64::from(end)));
    sheet.cells.put("ConLineJumpCode", DocCell::number(NEVER_JUMPS));
}
