//! What a `Paragraph` row and its `Tabs` row say that a draw.io file has a place for, and whether they say something else.

use diacraft_doc::SheetRef;
use diacraft_mxfile::write_html::LineHeight;

use super::{number_at, row_addr};
use crate::draw::read::Reader;

/// The line spacing a paragraph has when no cell says otherwise (`SpLine`, 120 percent of the size).
const LINE_SPACING: f64 = -1.2;

/// What one line of a font takes of the size of its letters, taken to be draw.io's own line.
const FONT_LINE: f64 = -LINE_SPACING;

/// What a `Paragraph` row and its `Tabs` row say. The lengths are in inches.
#[derive(Clone, Debug, Default)]
pub(super) struct ParaLook {
    /// `HorzAlign`: 0 left, 1 centre, 2 right, 3 justified, 4 distributed, 6 to 8 as 3.
    pub(super) halign: u8,
    /// `Flags`: 1 is right to left.
    pub(super) flags: u8,
    pub(super) bullet: bool,
    /// `SpBefore` and `SpAfter`.
    pub(super) before: f64,
    pub(super) after: f64,
    /// The drawing is measured by the font: of the spaces between two paragraphs the larger counts, not their sum.
    pub(super) by_font: bool,
    /// `IndLeft`, `IndRight` and `IndFirst`.
    pub(super) left: f64,
    pub(super) right: f64,
    pub(super) first: f64,
    /// `SpLine` by the size: negative, a share of it; positive, a length; 0, the size itself. `None` is 1.2.
    pub(super) line: Option<f64>,
    /// A format the file has no place for: a tab stop or distributed lines.
    pub(super) lost: bool,
}

impl ParaLook {
    /// Whether the paragraph has an indent of its own.
    pub(super) fn indented(&self) -> bool {
        self.left != 0.0 || self.right != 0.0 || self.first != 0.0
    }

    /// The line height a `div` says, when the paragraph's is not 1.2, a length in inches.
    pub(super) fn line_height(&self) -> Option<LineHeight> {
        let line = self.line.filter(|line| (line - LINE_SPACING).abs() > 1e-9)?;
        Some(if line < 0.0 {
            LineHeight::Share(-line)
        } else if line > 0.0 {
            LineHeight::Px(line)
        } else {
            LineHeight::Share(1.0)
        })
    }
}

/// The `SpLine` of a drawing measured by the font as a draw.io file counts it, by the size: a share is one of the font's line, and 0 is one such line. A length stays.
fn by_size(line: f64) -> f64 {
    if line < 0.0 {
        line * FONT_LINE
    } else if line > 0.0 {
        line
    } else {
        -FONT_LINE
    }
}

/// What the `Paragraph` row `pp` says, and whether the paragraph's `Tabs` row has a stop (`stop`).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "each paragraph byte is clamped to 0 to 255 before the cast")]
pub(super) fn para_look(reader: &Reader<'_>, sheet: &SheetRef, pp: u32, stop: bool) -> ParaLook {
    let n = |name: &str| number_at(reader, sheet, &row_addr("Paragraph", pp, name));
    let byte = |value: Option<f64>, default: u8| value.map_or(default, |v| v.clamp(0.0, 255.0) as u8);
    let halign = byte(n("HorzAlign"), 1);
    let flags = u8::from(byte(n("Flags"), 0) == 1);
    let bullet_row = byte(n("Bullet"), 0);
    let marked = || {
        let addr = row_addr("Paragraph", pp, "BulletStr");
        let found = reader.resolver().resolve(sheet, &addr);
        found.and_then(|f| reader.worked().text_of(sheet, &addr, &f)).is_some_and(|text| !text.is_empty() && text != "0")
    };
    let bullet = bullet_row != 0 && (bullet_row <= 7 || marked());
    let distance = |name: &str| n(name).unwrap_or(0.0);
    let by_font = reader.doc().line_measure.is_font();
    ParaLook {
        halign,
        flags,
        bullet,
        before: distance("SpBefore"),
        after: distance("SpAfter"),
        by_font,
        left: distance("IndLeft"),
        right: distance("IndRight"),
        first: distance("IndFirst"),
        line: n("SpLine").map(|line| if by_font { by_size(line) } else { line }),
        lost: stop || halign == 4,
    }
}
