//! **Letters that draw nothing**: those of a `Character` row whose `Size` is 0 or whose colour has no opacity. A draw.io label has them where its markup
//! was pasted with it, and the draw.io reader holds them as hidden words (`TextPart::Hidden`): they are not drawn, not found and not counted, as the words that
//! another program hid in an `.odg` are. What is particular to them is here: a save to a `.drawio` writes them back, and typed words do not take their row.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Resolver, RowKey, Shape, ShapeRef, SheetRef, TextPart, Value};

/// Whether letters on the `Character` row `row` of `sheet` draw nothing.
pub(crate) fn draws_nothing(res: &Resolver<'_>, sheet: &SheetRef, row: u32) -> bool {
    let number = |name: &str| {
        let addr = CellAddr::in_row("Character", None, RowKey::Ix(row), name);
        res.resolve(sheet, &addr).and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number))
    };
    number("Size").is_some_and(|size| size <= 0.0) || number("ColorTrans").is_some_and(|clear| clear >= 1.0)
}

/// The rows of the shape's own `Character` section whose letters draw nothing (a row of a master is the master's to say).
pub(crate) fn empty_rows(shape: &Shape) -> HashSet<u32> {
    let number = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Character")
        .flat_map(|section| section.rows.iter())
        .filter(|row| number(row, "Size").is_some_and(|size| size <= 0.0) || number(row, "ColorTrans").is_some_and(|clear| clear >= 1.0))
        .map(|row| row.ix.unwrap_or_default())
        .collect()
}

/// The rows that hidden words of `parts` stand on and whose letters draw nothing.
fn rows_of_hidden_letters(res: &Resolver<'_>, sheet: &SheetRef, parts: &[TextPart]) -> HashSet<u32> {
    let mut row = 0;
    let mut out = HashSet::new();
    for part in parts {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Hidden(_) if draws_nothing(res, sheet, row) => {
                out.insert(row);
            }
            _ => {}
        }
    }
    out
}

/// The characters of a part that shows, when it holds any.
fn letters(part: &TextPart) -> Option<&str> {
    match part {
        TextPart::Chars(chars) => Some(chars),
        TextPart::Fld { text, .. } => Some(text),
        _ => None,
    }
}

/// Gives the `count` characters at `start` of `parts`, typed or put there, the row of letters that show, when they took the row of hidden letters (in a label that holds nothing else they
/// would): what a person types is seen. The characters stand in one `Chars` part, as `text_edit::spliced` leaves them.
pub(crate) fn keep_typed_seen(res: &Resolver<'_>, at: &ShapeRef, parts: Vec<TextPart>, start: usize, count: usize) -> Vec<TextPart> {
    let hidden = rows_of_hidden_letters(res, &SheetRef::Shape(at.clone()), &parts);
    if count == 0 || hidden.is_empty() {
        return parts;
    }
    // The part that holds the character at `start`, its row and the character's place in it, and the rows of the shown characters before and after.
    let (mut row, mut pos, mut home) = (0_u32, 0_usize, None);
    let (mut before, mut after) = (None, None);
    for (n, part) in parts.iter().enumerate() {
        if let TextPart::Cp(ix) = part {
            row = *ix;
        }
        let Some(text) = letters(part) else { continue };
        let end = pos.saturating_add(text.chars().count());
        if matches!(part, TextPart::Chars(_)) && (pos..end).contains(&start) {
            home = Some((n, row, start - pos));
        }
        if end > pos && !hidden.contains(&row) {
            if end <= start {
                before = Some(row);
            } else if pos >= start && after.is_none() {
                after = Some(row);
            }
        }
        pos = end;
    }
    let Some((n, was, offset)) = home else { return parts };
    if !hidden.contains(&was) {
        return parts;
    }
    let seen = before.or(after).unwrap_or(0);
    let mut out = parts;
    let Some(TextPart::Chars(chars)) = out.get(n).cloned() else { return out };
    let cut = |k: usize| chars.char_indices().nth(k).map_or(chars.len(), |(byte, _)| byte);
    let (from, to) = (cut(offset), cut(offset.saturating_add(count)));
    let piece = |range: std::ops::Range<usize>| chars.get(range).filter(|s| !s.is_empty()).map(|s| TextPart::Chars(Arc::from(s)));
    let made = [piece(0..from), Some(TextPart::Cp(seen)), piece(from..to), Some(TextPart::Cp(was)), piece(to..chars.len())];
    out.splice(n..=n, made.into_iter().flatten());
    out
}
