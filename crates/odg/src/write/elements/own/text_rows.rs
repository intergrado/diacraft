//! The words of a shape and the rows they are on: what changed of them, and whether the rows ride in DiaCraft's data.

use diacraft_doc::{Section, SectionKey, Shape, ShapeType, Sheet};

use super::save_same::tabs_same;
use super::{Tier2Delta, is_drawn_group, words_same};
use crate::write::elements::picture_words;
use crate::write::paragraphs::highlight;
use crate::write::paragraphs::runs::{has_no_attribute, kinds_kept, rides_anew, row_holds_unsaid};
use crate::write::paragraphs::text::{FollowedLinks, TextChange, text_edit};

/// **Whether the text's rows of `sheet` ride whole in DiaCraft's data**: one of its `Character` or `Paragraph` sections holds a formula, which no run's or paragraph's style can
/// say, or a cell that no attribute says or whose value its style does not give back ([`has_no_attribute`], [`row_holds_unsaid`]). The retext then writes the values
/// ([`crate::write::paragraphs::runs::Rows::of_values`]), and a row that no character uses is no loss.
pub(crate) fn text_rows_ride(sheet: &Sheet, steps: &mut u64) -> bool {
    let rides = |section: &diacraft_doc::Section, paragraph: bool, steps: &mut u64| {
        let unsaid = |row: &diacraft_doc::Row| {
            row_holds_unsaid(row, paragraph) || row.cells.iter().any(|(name, cell)| has_no_attribute(name.as_str(), cell, paragraph))
        };
        holds_a_formula(section, steps) || section.rows.iter().any(|row| unsaid(row))
    };
    sheet.sections.iter().any(|section| match section.name.as_str() {
        "Character" => rides(section, false, steps),
        "Paragraph" => rides(section, true, steps),
        _ => false,
    })
}

/// Whether a cell of `section`, its own or a row's, holds a formula of its own or one it inherits. A step for each row.
fn holds_a_formula(section: &diacraft_doc::Section, steps: &mut u64) -> bool {
    let formula = |c: &diacraft_doc::Cell| matches!(c.formula, diacraft_doc::FormulaSlot::Local(_) | diacraft_doc::FormulaSlot::Inherit);
    *steps = steps.saturating_add(section.rows.len() as u64);
    section.cells.values().any(formula) || section.rows.iter().any(|r| r.cells.values().any(formula))
}

/// What changed of the words of a shape and their rows. A text is compared when its characters or markers differ, or a row of the runs or paragraphs does (the rows are compared by their cells there), or
/// where one of its links stands.
pub(super) fn change_of_words(
    old: &Shape,
    new: &Shape,
    palette: &dyn Fn(i64) -> Option<String>,
    steps: &mut u64,
    room: &mut u64,
) -> Result<TextChange, &'static str> {
    // A picture's text goes in its `draw:image`; an object frame has no place for one, and a text set on it is refused in words and not written where it would read back as none.
    let foreign = old.kind == ShapeType::Foreign || new.kind == ShapeType::Foreign;
    let refused = if foreign { picture_words::refused(old, new) } else { None };
    // (Words that were taken out and typed again are the same words, and may have no link on them.)
    // A highlight is written on the runs, so a change of the shape's text background writes them again though the words stand.
    let repaint = !foreign && highlight::changes(old, new, palette);
    // (A field whose row says another kind is another field, though no character or marker of the text changes.)
    let same_words = words_same(old, new, steps) && kinds_kept(old, new, steps);
    // (Other tab stops are another style for the paragraphs, though no word changes. A picture's words are left as they are.)
    let restopped = !foreign && new.text.is_some() && !tabs_same(&old.sheet, &new.sheet, steps);
    let as_they_were = !repaint && !restopped && same_words && (refused.is_some() || !FollowedLinks::moved(old, new, steps));
    // **A group's own text is its face's**: a `draw:g` holds no paragraph, and the save writes the face again with the words
    // (`compare::face_edit`), so no element of the group is retexted. Its rows are the group's (its entry carries them, the face writes what they say).
    if as_they_were || is_drawn_group(old) || is_drawn_group(new) {
        return Ok(TextChange { edit: None, rows_alone: false });
    }
    if let Some(words) = refused {
        return Err(words);
    }
    text_edit(old, new, palette, steps, room)
}

/// What DiaCraft's data carries of a text besides what the comparison of the sheets found ([`super::sheet_compare::text_rows`]): a text that holds what no markup says and the file's does not
/// ([`rides_anew`]). A marker that names another row of the same look (`remarked`) is no edit of a paragraph, and it is one of a text that rides with its rows. **Rows that no character is on ride
/// whole** (`rows_alone`, [`TextChange::rows_alone`]): the format of a shape with no words, or of an empty line, is said by no paragraph that is written.
pub(super) fn beside_the_words(
    (old, new): (&Shape, &Shape),
    (remarked, rows_alone): (bool, bool),
    palette: &dyn Fn(i64) -> Option<String>,
    delta: &mut Option<Tier2Delta>,
    steps: &mut u64,
) {
    if is_drawn_group(new) {
        return;
    }
    let anew = rides_anew(old, new, palette, steps);
    if anew || (remarked && text_rows_ride(&new.sheet, steps)) {
        delta.get_or_insert_with(Tier2Delta::default).text_rides(anew);
    }
    if rows_alone && !text_rows_ride(&new.sheet, steps) {
        carry_whole(&old.sheet, &new.sheet, delta.get_or_insert_with(Tier2Delta::default));
    }
}

/// Puts the text of `new` in `delta` with its `Character` and `Paragraph` sections, and says that those `old` has and `new` has not are gone: an empty paragraph of the file may say rows that the
/// shape has no more.
pub(crate) fn carry_whole(old: &Sheet, new: &Sheet, delta: &mut Tier2Delta) {
    let of_a_text = |name: &str| matches!(name, "Character" | "Paragraph");
    let key = |s: &Section| SectionKey { name: s.name.clone(), ix: s.ix };
    delta.text = true;
    delta.sections.retain(|s| !of_a_text(s.name.as_str()));
    delta.removed_sections.retain(|k| !of_a_text(k.name.as_str()));
    delta.sections.extend(new.sections.iter().filter(|s| of_a_text(s.name.as_str())).cloned());
    for gone in old.sections.iter().filter(|s| of_a_text(s.name.as_str())).map(|s| key(s)) {
        if !new.sections.iter().any(|s| key(s) == gone) && !delta.removed_sections.contains(&gone) {
            delta.removed_sections.push(gone);
        }
    }
}
