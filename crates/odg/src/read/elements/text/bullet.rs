//! The cells that the level of a list adds to the row of a bulleted paragraph.

use std::rc::Rc;

use super::super::shapes::Cx;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::props::{Serves, View};
use crate::read::styling::styles::{Kind, ListLevel, P, Resolved};
use crate::read::values;
use crate::read::values::label_widths::{DEFAULT_TAB, MARKS, NO_SIZE, SYMBOL_FACE, SYMBOL_MARKS, Widths, drawn_share, gap_of_the_stops, near};
use diacraft_doc::{Cell, Value};

/// Cells by their names, as the rows of a paragraph are built.
type Cells = Vec<(&'static str, Cell)>;

/// The distance between the default tab stops of a shape whose text chain is `layers`, as its style or the default one states it, in inches.
pub(super) fn tab_of(r: &mut Reader, cx: &Cx<'_>, layers: &[(Rc<Resolved>, Serves)]) -> f64 {
    let view = View { set: cx.set, layers: layers.to_vec() };
    view.length(r, Kind::Paragraph, P::TabStopDistance).map_or(DEFAULT_TAB, |length| length.inches)
}

/// Puts into `full`, the cells of a paragraph, those of the level `level` that bullets it. `base` is what the shape's row holds: a cell that says the same is inherited. The level's strings are the style set's,
/// held for as long as the cache of its texts lives (`texts.rs`), which is what lets each be one shared value.
pub(super) fn add_bullet<'s>(
    r: &mut Reader,
    cx: &mut Cx<'s>,
    level: &'s ListLevel,
    full: &mut Cells,
    base: &[(&'static str, Cell)],
    tab: f64,
) -> Result<(), OdgError> {
    if level.numbered {
        r.keep("numbered_list");
        return Ok(());
    }
    let Some(bullet) = level.bullet.as_deref() else {
        r.keep("list_level");
        return Ok(());
    };
    let mut made = glyph(r, cx, level, bullet)?;
    match level.widths() {
        Some(widths) => {
            drawn_size(r, level, &mut made);
            by_widths(full, base, widths, tab, &mut made);
        }
        None => by_alignment(r, level, &mut made),
    }
    for (name, cell) in made {
        full.retain(|(n, _)| *n != name);
        full.push((name, cell));
    }
    Ok(())
}

/// `Bullet`, `BulletStr` and `BulletFont`. **A mark of the symbol face that is one of its seven is the number alone only where DiaCraft wrote the list**: it says so at a size that a person chose,
/// and at its own size, 100 %, none is needed. The list of another program, as LibreOffice's usual one at 45 %, keeps its character, face and size.
fn glyph<'s>(r: &mut Reader, cx: &mut Cx<'s>, level: &'s ListLevel, bullet: &'s str) -> Result<Cells, OdgError> {
    let mut made = Vec::new();
    let mut chars = bullet.chars();
    let single = chars.next().filter(|_| chars.next().is_none());
    let declared = match level.font_name.as_deref() {
        Some(name) => cx.texts.face(r, name, cx.file)?,
        None => None,
    };
    // The family was cut of its white space and quotes when the list style was read.
    let face = declared.or(level.font_family.as_deref());
    let number = |marks: &[char; 7]| single.and_then(|c| marks.iter().zip(1u8..).find(|(mark, _)| **mark == c)).map(|(_, n)| n);
    let symbol = number(&SYMBOL_MARKS).filter(|_| face == Some(SYMBOL_FACE));
    let ours = level.number_said || level.font_size_percent.is_some_and(|percent| (percent - 100.0).abs() < 1e-9);
    if let Some(n) = symbol.filter(|_| ours) {
        made.push(("Bullet", values::cells::plain(f64::from(n))));
        return Ok(made);
    }
    match number(&MARKS).filter(|_| symbol.is_none()) {
        Some(n) => made.push(("Bullet", values::cells::plain(f64::from(n)))),
        None => {
            made.push(("Bullet", values::cells::plain(1.0)));
            // The file's characters, and its font's family below: one shared value for every paragraph that shows them.
            made.push(("BulletStr", Cell::constant(cx.texts.value(r, bullet)?)));
        }
    }
    if let Some(face) = face {
        made.push(("BulletFont", Cell::constant(cx.texts.value(r, face)?)));
    }
    Ok(made)
}

/// `BulletFontSize` of a level placed by widths: a share below 0 for a percentage, a length as it says, and the share that LibreOffice draws where the level states neither.
fn drawn_size(r: &mut Reader, level: &ListLevel, made: &mut Cells) {
    // The size relative to the letters has no cell and LibreOffice does not look at it.
    if level.relative_size {
        r.keep("property_value");
    }
    if let Some(l) = level.font_size_length {
        made.push(("BulletFontSize", values::cells::length(l.inches, l.unit.word())));
        return;
    }
    let share = match level.font_size_percent {
        Some(percent) => drawn_share(percent),
        None => {
            if level.font_size.is_some() {
                r.keep("property_value");
            }
            Some(NO_SIZE)
        }
    };
    if let Some(share) = share {
        made.push(("BulletFontSize", values::cells::plain(-share)));
    }
}

/// `IndLeft`, `IndFirst` and `TextPosAfterBullet` of a level placed by widths, from the paragraph's own margin and indent. No cell says what the row inherits.
fn by_widths(full: &mut Cells, base: &[(&'static str, Cell)], (widths, unit): (Widths, Option<&str>), tab: f64, made: &mut Cells) {
    let lines = widths.lines(inches_of(full, "IndLeft"), inches_of(full, "IndFirst"));
    for (name, value) in [("IndLeft", lines.left), ("IndFirst", lines.first)] {
        full.retain(|(n, _)| *n != name);
        match base.iter().find(|(n, _)| *n == name) {
            Some((_, held)) if (number_of(held) - value).abs() < 1e-9 => full.push((name, held.clone())),
            None if value.abs() < 1e-9 => {}
            _ => made.push((name, values::cells::length(value, unit))),
        }
    }
    // The gap that the stops give needs no cell.
    if !near(lines.gap, gap_of_the_stops(lines.left, lines.first, tab)) {
        made.push(("TextPosAfterBullet", values::cells::length(lines.gap, unit)));
    }
}

/// The margin and indent that a level's label alignment states, and a size it states as a length.
fn by_alignment(r: &mut Reader, level: &ListLevel, made: &mut Cells) {
    match (level.font_size.is_some(), level.font_size_length) {
        (_, Some(l)) => made.push(("BulletFontSize", values::cells::length(l.inches, l.unit.word()))),
        (true, None) => r.keep("property_value"),
        (false, None) => {}
    }
    for (name, length) in [("IndLeft", level.placing.margin_left), ("IndFirst", level.placing.text_indent)] {
        if let Some(l) = length {
            made.push((name, values::cells::length(l.inches, l.unit.word())));
        }
    }
}

/// The inches that the cell `name` of `cells` says, 0 when there is none.
fn inches_of(cells: &Cells, name: &str) -> f64 {
    cells.iter().find(|(n, _)| *n == name).map_or(0.0, |(_, cell)| number_of(cell))
}

fn number_of(cell: &Cell) -> f64 {
    cell.value.as_ref().and_then(Value::number).unwrap_or(0.0)
}
