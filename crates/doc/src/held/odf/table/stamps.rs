//! The two stamps of a table's members: one over their places and looks, one over the words of their cells.
//!
//! **Values, never formula text**: the members' formulas name the group by `ID`, which changes in a copy. A number is fed rounded to a millionth of an inch, so a value written and read again in another
//! file's text stamps the same.

use super::MemberMark;
use crate::held::stamp::{Digest, Stamp};
use crate::parts::shape::{Shape, TextPart};
use crate::sheet::cell::Cell;
use crate::sheet::{Row, Sheet};

/// The cells of a member that say where it is and how it looks.
const LOOK_CELLS: [&str; 23] = [
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "Angle",
    "FlipX",
    "FlipY",
    "FillPattern",
    "FillForegnd",
    "FillForegndTrans",
    "LinePattern",
    "LineColor",
    "LineWeight",
    "LineColorTrans",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
    "TextDirection",
    "TxtAngle",
];

/// The sections of a cell that say how its words look.
const WORD_SECTIONS: [&str; 3] = ["Paragraph", "Character", "Tabs"];

/// The stamp of the places and looks of `members`, without words: for each member, in order, its mark's place, its cells above and the points of its outline.
pub fn looks_stamp<'a>(members: impl IntoIterator<Item = &'a Shape>) -> Stamp {
    let mut digest = Digest::new("table-looks");
    let mut count = 0_u64;
    for member in members {
        count = count.saturating_add(1);
        feed_mark(&mut digest, member);
        for name in LOOK_CELLS {
            feed_cell(&mut digest, member.sheet.cells.get(name));
        }
        feed_outline(&mut digest, &member.sheet);
    }
    digest.bytes(&count.to_le_bytes());
    digest.finish()
}

/// The stamp of the words of the cells among `members` that are not marked as changed: their characters and markers, and the values of the rows that give them their look.
pub fn words_stamp<'a>(members: impl IntoIterator<Item = &'a Shape>) -> Stamp {
    let mut digest = Digest::new("table-words");
    let mut count = 0_u64;
    for member in members {
        if !matches!(mark_of(member), Some(MemberMark::Cell(cell)) if cell.old_height.is_none()) {
            continue;
        }
        count = count.saturating_add(1);
        feed_mark(&mut digest, member);
        feed_text(&mut digest, member);
        feed_word_looks(&mut digest, &member.sheet);
    }
    digest.bytes(&count.to_le_bytes());
    digest.finish()
}

/// The stamp of the values of the rows that give the words of `member` their look, without its characters: Bold on a whole cell changes these alone.
pub fn word_looks_stamp(member: &Shape) -> Stamp {
    let mut digest = Digest::new("table-word-looks");
    feed_word_looks(&mut digest, &member.sheet);
    digest.finish()
}

fn feed_word_looks(digest: &mut Digest, sheet: &Sheet) {
    for name in WORD_SECTIONS {
        feed_section(digest, sheet, name);
    }
}

/// The mark of `member`, when it has one.
fn mark_of(member: &Shape) -> Option<MemberMark> {
    member.ext.get().and_then(|data| MemberMark::of(&data.odf))
}

/// The mark's place: what kind of member it is and where.
fn feed_mark(digest: &mut Digest, member: &Shape) {
    match mark_of(member) {
        None => digest.bytes(&[0]),
        Some(MemberMark::Lines) => digest.bytes(&[1]),
        Some(MemberMark::Cell(cell)) => {
            digest.bytes(&[2]);
            for n in [cell.row, cell.column, cell.rows_spanned, cell.columns_spanned] {
                digest.bytes(&n.to_le_bytes());
            }
            digest
        }
    };
}

/// A cell's value: absent, a number to a millionth, or its text.
fn feed_cell(digest: &mut Digest, cell: Option<&Cell>) {
    let Some(value) = cell.and_then(|cell| cell.value.as_ref()) else {
        digest.bytes(&[0]);
        return;
    };
    match value.number() {
        Some(n) if n.is_finite() => {
            let millionths = (n * 1.0e6).round();
            // (A zero with no sign: the two zeros are one value.)
            let millionths = if millionths == 0.0 { 0.0 } else { millionths };
            digest.bytes(&[1]).bytes(&millionths.to_bits().to_le_bytes());
        }
        _ => {
            digest.bytes(&[2]).text(value.text());
        }
    }
}

/// The rows of the `Geometry` sections: their types and points.
fn feed_outline(digest: &mut Digest, sheet: &Sheet) {
    for section in sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
        for row in &section.rows {
            digest.text(row.row_type.as_deref().unwrap_or(""));
            feed_cell(digest, row.cells.get("X"));
            feed_cell(digest, row.cells.get("Y"));
        }
    }
}

/// The characters and markers of the text. The markup a reader kept inside it says nothing of its words, and what a field shows is worked out from its formula.
fn feed_text(digest: &mut Digest, member: &Shape) {
    let Some(text) = &member.text else {
        digest.bytes(&[0]);
        return;
    };
    for part in &text.parts {
        let (tag, ix, chars): (u8, u32, &str) = match part {
            TextPart::Chars(chars) => (1, 0, chars),
            TextPart::Cp(ix) => (2, *ix, ""),
            TextPart::Pp(ix) => (3, *ix, ""),
            TextPart::Tp(ix) => (4, *ix, ""),
            TextPart::Fld { ix, .. } => (5, *ix, ""),
            TextPart::Hidden(chars) => (6, 0, chars),
            TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => continue,
        };
        digest.bytes(&[tag]).bytes(&ix.to_le_bytes()).text(chars);
    }
}

/// The rows of the sections called `name`: each row's number and its cells by name.
fn feed_section(digest: &mut Digest, sheet: &Sheet, name: &str) {
    for section in sheet.sections.iter().filter(|section| section.name.as_str() == name && !section.del) {
        for row in section.rows.iter().filter(|row| !row.del) {
            feed_row(digest, row);
        }
    }
}

/// A row: its number, its name and each cell that holds a value.
fn feed_row(digest: &mut Digest, row: &Row) {
    digest.bytes(&row.ix.unwrap_or(u32::MAX).to_le_bytes());
    for (name, cell) in &row.cells {
        digest.text(name.as_str());
        feed_cell(digest, Some(cell));
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/doc/src/held/odf/table/stamps/tests.rs"]
mod tests;
