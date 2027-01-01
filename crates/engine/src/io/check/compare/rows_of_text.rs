//! The rows of text formatting and of fields that the text of a shape names, and what a save to a VSDX file or into the drawing's own `.odg` is asked of the others.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, Row, RowKey, Section, Shape, ShapeRef, SheetRef, Text, TextPart};

use super::super::cells::{Same, is_default, kind_of, own_formula, same_formula};
use super::place::Place;
use super::shape::shows_words;
use super::stretches::is_left_to_the_text;
use super::whole_rows::{Side, number_of_row};
use super::{Compare, RESOLVE_STEPS};

impl Compare<'_, '_> {
    /// The rows that the words of the shape `before`, at `at`, name, where the save need not write the others: a splice, and a save to a VSDX file, which leaves out each row past the first that no
    /// words use (`diacraft_vsdx`'s `pages/text_rows.rs`). `None` where every row is asked for: the model writer's `.odg`, and a shape that holds no row past the first.
    pub(super) fn rows_its_words_name(&self, before: &Shape, at: &ShapeRef) -> Option<HashSet<(u8, u32)>> {
        if self.splice.is_some() {
            return Some(text_rows(before.text.as_deref()));
        }
        let of_letters = |section: &&Arc<Section>| matches!(section.name.as_str(), "Character" | "Paragraph" | "Tabs");
        let more = before.sheet.sections.iter().filter(of_letters).any(|section| section.rows.iter().any(|row| row.ix.is_some_and(|ix| ix > 0)));
        if self.reads_odg() || !more || !self.meter.charge(RESOLVE_STEPS) {
            return None;
        }
        // A shape with no text of its own shows its master's, whose marks name the shape's rows too.
        let of_the_master = || {
            let resolver = self.resolver_before();
            let step = resolver.master_step(at).ok().flatten()?;
            resolver.shape(&step.shape)?.text.as_deref()
        };
        let shown = before.text.as_deref().or_else(of_the_master);
        // The words are walked for their marks, and a master's for each shape that shows them: they are charged before the walk.
        if !self.meter.charge(shown.map_or(0, |text| text.parts.len())) {
            return None;
        }
        Some(text_rows(shown))
    }

    /// Whether the row is one of text formatting, or of a field, that the text of the shape in hand names nothing by and that the save may leave out ([`Compare::rows_its_words_name`]). A VSDX file holds
    /// the first row of a section and every field.
    pub(super) fn unnamed_row(&self, section: &str, key: Option<&RowKey>) -> bool {
        let (Some(named), Some(RowKey::Ix(ix))) = (self.named_rows.as_ref(), key) else { return false };
        let written = self.splice.is_none() && (*ix == 0 || section == "Field");
        !written && code_of(section).is_some_and(|code| !named.contains(&(code, *ix)))
    }

    /// Whether every row of the section, which the file does not hold, is one that the text of the shape names nothing by ([`Compare::unnamed_row`]): words typed over a label that had a bold word leave
    /// the row of that word, and a field that is deleted leaves its own. **Row 0 of a text section formats the letters before the first mark**, so it says something while the shape shows words.
    pub(super) fn unnamed_section(&self, sheet: &SheetRef, section: &Section) -> bool {
        let name = section.name.as_str();
        if self.named_rows.is_none() || code_of(name).is_none() || !section.cells.is_empty() || !self.meter.charge(section.rows.len()) {
            return false;
        }
        let SheetRef::Shape(at) = sheet else { return false };
        let text = self.resolver_before().shape(at).and_then(|shape| shape.text.as_deref());
        // A hostile sheet holds many sections of one name, and each asks this: the words are charged before they are looked at.
        if !self.meter.charge(text.map_or(0, |text| text.parts.len())) {
            return false;
        }
        let shown = name != "Field" && text.is_some_and(shows_words);
        section.rows.iter().filter(|row| !row.del).all(|row| {
            let key = row.key(name);
            self.unnamed_row(name, key.as_ref()) && !(shown && key == Some(RowKey::Ix(0)))
        })
    }

    /// Whether the row is one of text formatting that the file holds as another row of its section: the reader of an `.odg` gives one row to formatting that is the same (**only for one**), so a row the
    /// drawing numbered anew for the same cells has no number of its own there.
    pub(super) fn shared_row(&self, sheets: &(SheetRef, SheetRef), section: &str, wanted: &Row, after: &Section) -> bool {
        if !self.reads_odg() || !matches!(section, "Character" | "Paragraph" | "Tabs") {
            return false;
        }
        // The row is looked for in every row of the file's section, and each is asked each of its cells: **charged before the scan is made**. A walk past its budget answers "held" (never a
        // difference that was not found), and ends at its next step.
        let scan = after.rows.len().saturating_mul(wanted.cells.len().max(1));
        if !self.meter.charge(scan) || self.first_row_gives(sheets, section, wanted, after) {
            return true;
        }
        after.rows.iter().any(|row| {
            !row.del
                && wanted.cells.iter().filter(|(name, _)| !name.as_str().starts_with("ODF")).all(|(name, cell)| {
                    // A formula of the cell's own is held only by the same formula in the file's row: the reader gives one row to formatting of one value, whatever formulas made it, and the
                    // formula that is not in that row is lost.
                    let formula_held = own_formula(cell).is_none_or(|own| {
                        row.cells.get(name.as_str()).and_then(own_formula).is_some_and(|found| same_formula(own, found) != Same::No)
                    });
                    // (A size left to the text, -1, is a cell the file's row does not hold.)
                    let unset = is_left_to_the_text(name.as_str(), cell);
                    // (or a cell that holds what the letters are drawn with where nothing gives it: the file's row leaves it out)
                    let says_nothing = !row.cells.contains_key(name.as_str())
                        && cell
                            .value
                            .as_ref()
                            .is_some_and(|v| self.is_unsaid_in_the_file(section, wanted.ix.unwrap_or(0), (name.as_str(), cell), v.text()));
                    formula_held
                        && (unset
                            || says_nothing
                            || row.cells.get(name.as_str()).is_some_and(|have| match (cell.value.as_ref(), have.value.as_ref()) {
                                // (the same value, or the same value in another form: a size in points and in inches, a colour spelt another way)
                                (Some(wanted), Some(found)) => {
                                    wanted.text() == found.text()
                                        || self
                                            .same(kind_of(Some(section), name.as_str(), cell), wanted.text(), found.text())
                                            .is_ok_and(|same| same != Same::No)
                                }
                                (None, None) => true,
                                _ => false,
                            }))
                })
        })
    }

    /// Whether `value` of the cell `cell` of the drawing's row `ix` of `section` is what the letters are drawn with in a file that leaves the cell out: what nothing gives a cell of its kind, or
    /// what a row past the first states to be whole.
    pub(super) fn is_unsaid_in_the_file(&self, section: &str, ix: u32, (name, cell): (&str, &Cell), value: &str) -> bool {
        let kind = kind_of(Some(section), name, cell);
        is_default(kind, value) || self.is_stated_to_be_whole(Side::File, (section, ix), (name, kind), value).is_ok_and(|same| same)
    }

    /// Whether the cell `before` at `place`, of a `Character` or `Paragraph` row past the first, is what the letters are drawn with in a file that leaves the cell out
    /// ([`Compare::is_unsaid_in_the_file`]).
    pub(super) fn is_unsaid_cell_in_the_file(&self, place: &Place<'_>, before: &Cell, value: &str) -> bool {
        let Some((section, _)) = place.section else { return false };
        let ix = number_of_row(place.row);
        ix > 0 && matches!(section, "Character" | "Paragraph") && self.is_unsaid_in_the_file(section, ix, (place.name, before), value)
    }

    /// Whether the row of the number of `wanted`, a row past the first of the drawing's text, is another in the file, `found`, and the file holds the formatting of `wanted` in some row of its section
    /// `after` (**only for a splice**): the reader numbers the rows by where their letters stand, so a line typed before a text moves the numbers of the rows after it. The look of each letter is
    /// compared, those on rows of one number among them ([`Compare::rows_of_characters`]).
    pub(super) fn is_renumbered(&self, sheets: &(SheetRef, SheetRef), section: &str, (wanted, found): (&Row, &Row), after: &Section) -> bool {
        self.splice.is_some() && wanted.ix.is_some_and(|ix| ix > 0) && wanted.cells != found.cells && self.shared_row(sheets, section, wanted, after)
    }

    /// Whether a row that the file adds is told by the letters that it formats, and not by its cells (**only for a splice**): the reader gives a row of their own to letters that a span of the file
    /// says the look of, which in the drawing are on the row of the letters round them. The look of each letter is compared ([`Compare::rows_of_characters`]).
    pub(super) fn is_told_by_its_letters(&self, section: &str, key: Option<&RowKey>) -> bool {
        self.splice.is_some() && matches!(section, "Character" | "Paragraph" | "Tabs") && matches!(key, Some(RowKey::Ix(ix)) if *ix > 0)
    }
}

/// The rows that the marks of `text` name for a letter or a field, and those of its fields, as (the section's code, `IX`).
pub(super) fn text_rows(text: Option<&Text>) -> HashSet<(u8, u32)> {
    let mut named = HashSet::new();
    let (mut character, mut paragraph, mut tabs) = (None, None, None);
    for part in text.into_iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => character = Some(*ix),
            TextPart::Pp(ix) => paragraph = Some(*ix),
            TextPart::Tp(ix) => tabs = Some(*ix),
            TextPart::Chars(chars) if !chars.is_empty() => {
                named.extend(character.map(|ix| (b'C', ix)));
                named.extend(paragraph.map(|ix| (b'P', ix)));
                named.extend(tabs.map(|ix| (b'T', ix)));
            }
            TextPart::Fld { ix, .. } => {
                named.insert((b'F', *ix));
                named.extend(character.map(|ix| (b'C', ix)));
                named.extend(paragraph.map(|ix| (b'P', ix)));
            }
            _ => {}
        }
    }
    named
}

/// The code of a section whose rows a text names.
fn code_of(section: &str) -> Option<u8> {
    match section {
        "Character" => Some(b'C'),
        "Paragraph" => Some(b'P'),
        "Tabs" => Some(b'T'),
        "Field" => Some(b'F'),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/rows_of_text/tests.rs"]
mod tests;
