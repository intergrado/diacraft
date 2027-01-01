//! The cells of a run's or a paragraph's row that no attribute of its style gives back.

use diacraft_doc::{Cell, Row, Value};

use crate::read::values::label_widths::{DEFAULT_TAB, SHARES, gap_of_the_stops, lines_of, near, widths_of_new};

fn number(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// Whether a cell says another value than "none": a number of 0, the text 0 and an empty text name no face, which is the document's own, and show no bullet.
pub(super) fn says_another(cell: &Cell) -> bool {
    match cell.value.as_ref() {
        Some(value) => match value.number() {
            Some(place) => place != 0.0,
            None => !matches!(value.text().trim(), "" | "0"),
        },
        None => false,
    }
}

/// **Whether a style of the file has no attribute for the cell `name`** of a run's row, or of a paragraph's (`paragraph`): the transparency of a run, a size of its own for complex scripts, a cell of
/// another format. A text that rides with its rows keeps such a cell in DiaCraft's data.
pub(crate) fn has_no_attribute(name: &str, cell: &Cell, paragraph: bool) -> bool {
    match (paragraph, name) {
        (true, "HorzAlign" | "Flags" | "IndLeft" | "IndRight" | "IndFirst" | "SpBefore" | "SpAfter" | "SpLine") => false,
        (true, "Bullet" | "BulletStr" | "BulletFont" | "BulletFontSize") => false,
        (false, "Size" | "Style" | "DblUnderline" | "Strikethru" | "DoubleStrikethrough" | "Overline" | "Case" | "Pos" | "Color") => false,
        (false, "Letterspace" | "FontScale" | "Font" | "AsianFont" | "ComplexScriptFont" | "LangID") => false,
        // A share from 0 to 1 is `loext:opacity`; no other number is one.
        (false, "ColorTrans") => !cell.value.as_ref().and_then(Value::number).is_some_and(|share| (0.0..=1.0).contains(&share)),
        // A share of the size, -1: what a run holds when nothing gives it a size for complex scripts. It needs no attribute at that value.
        (false, "ComplexScriptSize") => cell.value.as_ref().and_then(Value::number) != Some(-1.0),
        _ => true,
    }
}

/// **Whether the cell `name` of `row` is left out of what the row writes**, as one that no attribute says is ([`has_no_attribute`]). The gap after a bullet is not left out in a row that shows one: the
/// widths of its list say it.
pub(super) fn left_out_of_row(row: &Row, name: &str, cell: &Cell, paragraph: bool) -> bool {
    let gap_of_a_bullet = paragraph && name == "TextPosAfterBullet" && number(row, "Bullet").is_some_and(|kind| kind != 0.0);
    !gap_of_a_bullet && has_no_attribute(name, cell, paragraph)
}

/// **Whether the list style of a bulleted paragraph does not give back what `row` holds**: a gap of 0 or the one the stops give, which no cell reads back, a size in inches or of 0,
/// a share of the letters that LibreOffice does not draw, and indents that the widths of a list cannot say (the bullet left of the text's edge, or a first line that hangs by more than twice the gap).
pub(super) fn lost_by_the_list(row: &Row) -> bool {
    if number(row, "Bullet").is_none_or(|kind| kind == 0.0) {
        return false;
    }
    let size = number(row, "BulletFontSize").filter(|size| *size != -1.0);
    let not_drawn = size.is_some_and(|size| !(SHARES.0..=SHARES.1).contains(&-size));
    let (left, first) = (number(row, "IndLeft"), number(row, "IndFirst"));
    let gap = number(row, "TextPosAfterBullet");
    let of_the_stops = gap_of_the_stops(left.unwrap_or(0.0), first.unwrap_or(0.0), DEFAULT_TAB);
    let unread_gap = gap.is_some_and(|gap| gap <= 0.0 || near(gap, of_the_stops));
    let gap = gap.filter(|_| !unread_gap);
    let unsaid_place = !widths_of_new(left, first, gap).serves(lines_of(left, first, gap));
    not_drawn || unread_gap || unsaid_place
}

/// **Whether `row` holds a cell that its style is written with and that the reader does not give back**: the attribute has no value for it, or a paragraph that is
/// no list's item has no place to say it. The rows of the text then ride in DiaCraft's data, as those with a formula do. **A row alone
/// does not tell of a face or a bullet that is "none"**: no attribute says that, and it reads back as nothing at all. That is no loss while nothing above the row gives another value, as with the
/// defaults that the engine's own rows hold ([`super::says_none_over_another`]).
pub(crate) fn row_holds_unsaid(row: &Row, paragraph: bool) -> bool {
    if !paragraph {
        // A size of 0 is written as the least a file takes, and of two strike-throughs the file says the double one. A transparency of 0 is what a run with no `loext:opacity` shows: the style says
        // nothing of it, and the row reads back without the cell.
        let both = number(row, "Strikethru") == Some(1.0) && number(row, "DoubleStrikethrough") == Some(1.0);
        return both || number(row, "Size") == Some(0.0) || number(row, "ColorTrans") == Some(0.0);
    }
    // `normal` is the height the font gives, which no cell says. A row from 1 that says no alignment, or no line spacing, shows its master's or the one every row of a drawing starts from, and the reader
    // gives it the file's own, which is the left at a single line.
    let later = row.ix.is_some_and(|ix| ix > 0);
    if number(row, "SpLine") == Some(0.0)
        || (later && (number(row, "HorzAlign").is_none() || number(row, "SpLine").is_none()))
        || lost_by_the_list(row)
    {
        return true;
    }
    // The bullet's own cells are the list style's, and a paragraph that shows no bullet is in no list. A share of the size, -1, is the cell's default.
    let shows_a_bullet = number(row, "Bullet").is_some_and(|kind| kind != 0.0);
    let size = row.cells.get("BulletFontSize").is_some_and(|cell| cell.value.is_some() && number(row, "BulletFontSize") != Some(-1.0));
    let characters = row.cells.get("BulletStr").and_then(|cell| cell.value.as_ref()).is_some_and(|value| !value.text().is_empty());
    !shows_a_bullet && (size || characters || row.cells.get("BulletFont").is_some_and(says_another))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/unsaid/tests.rs"]
mod tests;
