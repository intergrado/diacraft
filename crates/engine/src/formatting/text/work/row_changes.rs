//! The cells a format writes in a run or paragraph row.

use std::collections::BTreeMap;

use diacraft_doc::{Cell, CellName, FormulaSlot, ShapeType, SheetRef, Source};

use super::super::super::New;
use super::super::super::look::{Align, Case, Direction, SMALL_CAPS_BIT, row_addr};
use super::super::super::runs::Kind;
use super::super::{TextFormat, TextPaint};
use super::{FACE_CELLS, Work, indent_to, plain};

/// Bold: bit 1 for Latin and East Asian letters, bit 16 for complex script.
const BOLD_BITS: u32 = 1 | 16;
/// Italic: bit 2 for Latin and East Asian letters, bit 32 for complex script.
const ITALIC_BITS: u32 = 2 | 32;

/// The cells of a row, by name.
type RowOfCells = BTreeMap<CellName, Cell>;

impl Work<'_, '_, '_> {
    /// The cells a run row takes for the format: the faces, size, style bits, case, lines, colour and the Text dialog's boxes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the style bits are clamped to 0 to 255")]
    pub(super) fn run_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let (reader, f) = (self.reader, self.f);
        for (name, face) in FACE_CELLS.into_iter().zip(self.faces) {
            if let Some(face) = face {
                out.push((name, New::Value(face.to_owned())));
            }
        }
        if let Some(points) = f.size {
            out.push(("Size", New::number(points / 72.0)));
        }
        // A run has one kind of line under it and one through it, so the single and the double cell are told together.
        let (underline, double_underline) = self.line_asked(sheet, base, "DblUnderline", f.underline, f.double_underline);
        let (strike, double_strike) = self.line_asked(sheet, base, "DoubleStrikethrough", f.strike, f.double_strike);
        if f.bold.is_some() || f.italic.is_some() || underline.is_some() || f.case.is_some() {
            let addr = row_addr("Character", base, "Style");
            let was = reader.num(sheet, &addr, 0.0).clamp(0.0, 255.0).round() as u32;
            let mut bits = was;
            for (flag, mask) in [(f.bold, BOLD_BITS), (f.italic, ITALIC_BITS), (underline, 4_u32)] {
                match flag {
                    Some(true) => bits |= mask,
                    Some(false) => bits &= !mask,
                    None => {}
                }
            }
            // Small capitals are a bit of `Style`, and one case is chosen at a time.
            match f.case {
                Some(Case::SmallCaps) => bits |= SMALL_CAPS_BIT,
                Some(_) => bits &= !SMALL_CAPS_BIT,
                None => {}
            }
            if bits != was || !plain(reader, sheet, &addr) {
                out.push(("Style", New::whole(bits)));
            }
        }
        if let Some(case) = f.case {
            let addr = row_addr("Character", base, "Case");
            let now = reader.num(sheet, &addr, 0.0);
            if now != f64::from(case.cell()) || !plain(reader, sheet, &addr) {
                out.push(("Case", New::whole(case.cell())));
            }
        }
        for (name, want) in [("DblUnderline", double_underline), ("Strikethru", strike), ("DoubleStrikethrough", double_strike)] {
            if let Some(on) = want {
                self.flag_change(sheet, base, name, on, out);
            }
        }
        if let Some(color) = f.color {
            out.push((
                "Color",
                match color {
                    TextPaint::Colour(rgb) => New::Colour(rgb),
                    TextPaint::Theme(pick) => New::Theme { formula: pick.formula(), value: self.picked.unwrap_or("#000000").to_owned() },
                    TextPaint::Default => New::Themed,
                },
            ));
        }
        self.dialog_run_changes(sheet, base, out);
    }

    /// The cells of a run row that is written, **with the colour of a group's words that nobody chose held as inherited**, its value beside it: on a theme of DiaCraft's such words are drawn in the
    /// colour that reads on the group's members, and a constant in its place would be a colour that somebody chose. `changing` says that the row takes the format.
    pub(super) fn with_the_groups_colour(&self, sheet: &SheetRef, kind: Kind, source: u32, changing: bool, mut cells: RowOfCells) -> RowOfCells {
        let is_group = || matches!(sheet, SheetRef::Shape(at) if self.reader.res.shape(at).is_some_and(|shape| shape.kind == ShapeType::Group || !shape.children.is_empty()));
        let nobody_chose = || {
            let found = self.reader.res.resolve(sheet, &row_addr("Character", source, "Color"));
            found.is_some_and(|found| matches!(found.formula.source, Source::Style { id: 0, .. } | Source::Default) && !found.reads_theme())
        };
        let coloured = changing && self.f.color.is_some();
        if kind == Kind::Run
            && !coloured
            && is_group()
            && nobody_chose()
            && let Some(cell) = cells.get_mut("Color")
        {
            cell.formula = FormulaSlot::Inherit;
        }
        cells
    }

    /// What the two cells of a line are to hold for the keys asked, `double_cell` saying whether the run has the double line now ([`line_cells`]). Nothing is read for a
    /// line the call does not name.
    fn line_asked(&self, sheet: &SheetRef, base: u32, double_cell: &str, single: Option<bool>, double: Option<bool>) -> (Option<bool>, Option<bool>) {
        if single.is_none() && double.is_none() {
            return (None, None);
        }
        let doubled = self.reader.num(sheet, &row_addr("Character", base, double_cell), 0.0) != 0.0;
        line_cells(doubled, single, double)
    }

    /// Plans a cell of 0 or 1 of the `Character` row `base` when it holds another, a formula or the theme's marker.
    fn flag_change(&self, sheet: &SheetRef, base: u32, name: &'static str, on: bool, out: &mut Vec<(&'static str, New)>) {
        let addr = row_addr("Character", base, name);
        let was = self.reader.num(sheet, &addr, 0.0) != 0.0;
        if was != on || !plain(self.reader, sheet, &addr) {
            out.push((name, New::whole(u32::from(on))));
        }
    }

    /// The cells a paragraph row takes for the format: alignment, bullet, indent step, direction and the Text dialog's boxes.
    pub(super) fn paragraph_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let (reader, f) = (self.reader, self.f);
        if let Some(align) = f.align {
            let addr = row_addr("Paragraph", base, "HorzAlign");
            let now = reader.num(sheet, &addr, 1.0);
            if Align::from_cell(now) != align || now.fract() != 0.0 || !plain(reader, sheet, &addr) {
                out.push(("HorzAlign", New::whole(align.cell())));
            }
        }
        if let Some(bullet) = f.bullet {
            self.bullet_changes(sheet, base, bullet, out);
        }
        if is_a_mark(f) {
            self.mark_changes(sheet, base, out);
        }
        if let Some(step) = f.indent {
            // The step is taken from the indent the row has after a bullet put on it in the same call: a bullet and a step make 0.5.
            let hung = out.iter().rev().find_map(|(name, new)| match new {
                New::Value(text) if *name == "IndLeft" => text.parse::<f64>().ok(),
                _ => None,
            });
            let now = hung.unwrap_or_else(|| reader.num(sheet, &row_addr("Paragraph", base, "IndLeft"), 0.0));
            if let Some(to) = indent_to(now, step) {
                out.retain(|(name, _)| *name != "IndLeft");
                out.push(("IndLeft", New::number(to)));
            }
        }
        if let Some(direction) = f.direction {
            let addr = row_addr("Paragraph", base, "Flags");
            let now = reader.num(sheet, &addr, 0.0);
            if Direction::from_cell(now) != direction || now.fract() != 0.0 || now.abs() > 1.0 || !plain(reader, sheet, &addr) {
                out.push(("Flags", New::whole(direction.cell())));
            }
        }
        self.dialog_paragraph_changes(sheet, base, out);
    }

    /// The cells that a mark of the menu takes the place of: the characters of the bullet, which show instead of it, and the face they are in.
    fn mark_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let holds = |cell: &str| self.reader.text_of(sheet, &row_addr("Paragraph", base, cell));
        if !holds("BulletStr").is_empty() {
            out.push(("BulletStr", New::Value(String::new())));
        }
        if !matches!(holds("BulletFont").trim(), "" | "0") {
            out.push(("BulletFont", New::whole(0)));
        }
    }
}

/// Whether the format puts a mark of the menu on the paragraphs: a bullet with no characters given beside it.
pub(super) fn is_a_mark(f: &TextFormat) -> bool {
    f.bullet.is_some_and(|bullet| bullet != 0) && f.bullet_chars.is_none()
}

/// What the two cells of a line are to hold, as `(single, double)`, each `None` for a cell the call leaves alone. A run has one kind of line at a
/// time, and `doubled` says that its double cell is on, which is then its kind whatever the single cell holds. True sets a kind and takes the other away; false takes only
/// its own kind away.
fn line_cells(doubled: bool, single: Option<bool>, double: Option<bool>) -> (Option<bool>, Option<bool>) {
    match (single, double) {
        (_, Some(true)) => (Some(false), Some(true)),
        (Some(true), _) => (Some(true), Some(false)),
        (_, Some(false)) if doubled => (Some(false), Some(false)),
        _ => (single.filter(|_| !doubled), double),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/formatting/text/work/row_changes/tests.rs"]
mod tests;
