//! The cells a row written whole holds: the ones a format writes, with what the source row resolves to for the ones it lacks.

use std::collections::BTreeMap;

use diacraft_doc::{Cell, CellName, SheetRef, Value};

use super::super::super::look::{Reader, Val, row_addr};
use super::super::super::runs::Kind;
use super::super::TextFormat;
use super::row_changes;

/// The names of the cells a format writes. `doubled` says whether a row of the text has a double line under it, and whether one has one through it: that
/// cell is then named too, so that a row written whole says whether it has one. A text with no double line names no double cell.
pub(super) fn touched(kind: Kind, f: &TextFormat, doubled: [bool; 2]) -> Vec<&'static str> {
    match kind {
        Kind::Run => touched_run(f, doubled),
        Kind::Paragraph => touched_paragraph(f),
    }
}

/// Whether a row among `rows` of the shape has a double line under its text, and whether one has one through it.
pub(super) fn doubled_rows(reader: &Reader<'_, '_>, sheet: &SheetRef, rows: impl Iterator<Item = u32> + Clone) -> [bool; 2] {
    ["DblUnderline", "DoubleStrikethrough"].map(|name| rows.clone().any(|row| reader.num(sheet, &row_addr("Character", row, name), 0.0) != 0.0))
}

/// A row written whole holds every cell the command writes, with what its source row resolves to there (the cell's own default
/// when that is nothing). A reader that carries a cell from one run to the next one that does not hold it, as LibreOffice does, then shows the
/// row as it is, and not as the run before it, which is the one the command changed.
pub(super) fn fill_touched(
    reader: &Reader<'_, '_>,
    sheet: &SheetRef,
    kind: Kind,
    source: u32,
    names: &[&'static str],
    cells: &mut BTreeMap<CellName, Cell>,
) {
    for name in names {
        if cells.contains_key(*name) {
            continue;
        }
        let text = match reader.val(sheet, &row_addr(kind.section(), source, name)) {
            Val::Num(n) => Value::from_number(n).map(|v| v.text().to_owned()),
            Val::Colour(c) => Some(c.hex()),
            Val::Text(t) => Some(t.to_string()),
            Val::Missing => default_text(name),
        };
        if let Some(text) = text {
            cells.insert(CellName::new(name), Cell::constant(Value::from_text(&text)));
        }
    }
}

/// Gives `cells`, the cells of a new row that stands for the row `source`, the automatic colour that the source row resolves to, where they hold no colour: the letters of a run that is cut in two
/// stay automatic in both parts.
pub(super) fn keep_automatic_colour(reader: &Reader<'_, '_>, sheet: &SheetRef, source: u32, cells: &mut BTreeMap<CellName, Cell>) {
    if cells.contains_key("Color") {
        return;
    }
    let found = reader.res.resolve_or_root(sheet, &row_addr(Kind::Run.section(), source, "Color"));
    if found.and_then(|found| found.value.cell).is_some_and(Cell::is_automatic_colour) {
        cells.insert(CellName::new("Color"), Cell::automatic_colour());
    }
}

/// [`touched`] for a row of `Character`.
fn touched_run(f: &TextFormat, [under, through]: [bool; 2]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (name, given) in [
        ("Font", f.font.is_some()),
        ("AsianFont", f.asian_font.is_some()),
        ("ComplexScriptFont", f.complex_font.is_some()),
        ("Size", f.size.is_some()),
        ("Style", f.bold.is_some() || f.italic.is_some() || f.underline.is_some() || f.double_underline.is_some() || f.case.is_some()),
        ("DblUnderline", f.double_underline.is_some() || under),
        ("Case", f.case.is_some()),
        ("Strikethru", f.strike.is_some() || f.double_strike.is_some()),
        ("DoubleStrikethrough", f.double_strike.is_some() || through),
        ("Color", f.color.is_some()),
        ("Pos", f.position.is_some()),
        ("LangID", f.language.is_some()),
        ("ColorTrans", f.transparency.is_some()),
        ("FontScale", f.scale.is_some()),
        ("Letterspace", f.spacing.is_some()),
    ] {
        if given {
            out.push(name);
        }
    }
    out
}

/// [`touched`] for a row of `Paragraph`.
fn touched_paragraph(f: &TextFormat) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if f.align.is_some() {
        out.push("HorzAlign");
    }
    if f.bullet.is_some() {
        out.extend(["Bullet", "IndLeft", "IndFirst"]);
    }
    if f.indent.is_some() && f.bullet.is_none() {
        out.push("IndLeft");
    }
    if f.direction.is_some() {
        out.push("Flags");
    }
    for (name, given) in [
        ("IndLeft", f.ind_left.is_some()),
        ("IndFirst", f.ind_first.is_some()),
        ("IndRight", f.ind_right.is_some()),
        ("SpBefore", f.space_before.is_some()),
        ("SpAfter", f.space_after.is_some()),
        ("SpLine", f.line.is_some()),
        ("BulletStr", f.bullet_chars.is_some() || row_changes::is_a_mark(f)),
        ("BulletFont", row_changes::is_a_mark(f)),
        ("BulletFontSize", f.bullet_size.is_some()),
        ("TextPosAfterBullet", f.text_position.is_some()),
    ] {
        if given && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// What a cell holds for a row that resolves to nothing there: the cell's own default.
fn default_text(name: &str) -> Option<String> {
    match name {
        "Font"
        | "AsianFont"
        | "ComplexScriptFont"
        | "Style"
        | "DblUnderline"
        | "Strikethru"
        | "DoubleStrikethrough"
        | "Color"
        | "Case"
        | "Bullet"
        | "BulletFont"
        | "IndLeft"
        | "IndFirst"
        | "Flags" => Some("0".to_owned()),
        "Size" => Value::from_number(1.0 / 6.0).map(|v| v.text().to_owned()),
        "HorzAlign" => Some("1".to_owned()),
        "Pos" | "ColorTrans" | "Letterspace" | "IndRight" | "SpBefore" | "SpAfter" | "TextPosAfterBullet" => Some("0".to_owned()),
        "FontScale" => Some("1".to_owned()),
        "SpLine" => Some("-1.2".to_owned()),
        "BulletFontSize" => Some("-1".to_owned()),
        "BulletStr" => Some(String::new()),
        _ => None,
    }
}
