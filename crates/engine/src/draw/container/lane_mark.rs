//! The multi-instance mark of a lane of a BPMN pool: three upright bars at the bottom middle of the lane's body, the lane without its title.
//!
//! The mark is a `Geometry` section of the lane's own outline, so it moves and is drawn with the lane. A shape has one fill and one line, and the bars take the line's colour: a bar is not filled,
//! it is a run of strokes so close that they touch. **The section is there while the lane's row is true or holds a formula**, and a lane whose row is off keeps the outline it has. Its `NoShow`
//! follows the row and the size of the body, and its lengths the scale of the page, so the figure stays right in a program that changes those cells alone.
//!
//! With the mark go the tick of the menu item and the word a screen reader hears, each a formula and each only where the lane holds none of its own.

use std::sync::Arc;

use diacraft_doc::alt_text::{AltText, DESCRIPTION_ROW, value_addr};
use diacraft_doc::{Cell, CellAddr, CellName, Counted, Document, Lookup, Owner, RowKey, Section, SectionKey, Shape, ShapeRef, SheetRef, Value};

use super::settings::POOL_STRIP_INCHES;
use crate::draw::{Reader, shape_mut};
use crate::stencil::container::{BAND_ROW, HEADING_ROW, STYLE_ROW, Side, find_style};
use crate::stencil::swimlane::{BPMN_POOL_ROW, LANE_ITEM, MULTI_INSTANCE};
use crate::stencil::{flagged_section, length_formula, number_text, row};

/// The mark's bars, in inches of the paper: how high one is, how wide, and the clear gap between two.
const HEIGHT: f64 = 0.25;
const BAR: f64 = 0.03;
const GAP: f64 = 0.03;
/// How far the bars stand above the lower edge of the body.
const ABOVE: f64 = 0.02;
/// The least body that shows the mark, its width and its height.
const LEAST: (f64, f64) = (0.2, 0.35);
/// The weight of the line of a pool's lane, 0.75 pt: half of it lies outside the points of a stroke.
const LINE: f64 = 0.75 / 72.0;
/// Where the strokes of a bar stand across it, from the first to the last. Four of them leave no gap in a bar down to a line of half a point.
const STROKES: [f64; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];

/// The drawing units to an inch of the paper, as a formula of the page's scale.
const PAPER: &str = "ThePage!DrawingScale/ThePage!PageScale";
/// The most `Geometry` sections a lane may hold for its mark to be made.
const MAX_SECTIONS: usize = 1_024;
/// The word a screen reader hears of a lane whose mark shows.
const SPOKEN: &str = "multi-instance";

/// A coordinate or a size as a formula and the value it has.
type Length = (String, f64);

/// The mark of a lane, as its `Geometry` section `ix`.
///
/// `title` is the side of the lane its title is on and how deep it is, `size` the lane's width and height, both in drawing units, of which `k` make an inch of the paper. `many` says whether the
/// lane's row is true, for the value of `NoShow`.
pub(crate) fn lane_mark(ix: u32, title: (Side, f64), size: (f64, f64), k: f64, many: bool) -> Section {
    let mut section = flagged_section(ix, false);
    let shown = many && is_large_enough(title, size, k);
    section.cells.put("NoShow", Cell::with_formula(&hidden_when(title), Some(truth(!shown))));
    // Nothing snaps to the bars.
    section.cells.put("NoSnap", Cell::constant(truth(true)));
    let (middle, bottom) = foot(title, size);
    let x = |at: f64| on_paper(&middle, at, k);
    let y = |at: f64| on_paper(&bottom, at, k);
    let (low, high) = (ABOVE + LINE / 2.0, ABOVE + HEIGHT - LINE / 2.0);
    let mut next = 1;
    for bar in [-1.0, 0.0, 1.0] {
        let left = bar * (BAR + GAP) - BAR / 2.0 + LINE / 2.0;
        // Up one stroke and down the next, in one run.
        for (n, share) in STROKES.into_iter().enumerate() {
            let ends = if n.is_multiple_of(2) { [low, high] } else { [high, low] };
            for (end, at) in ends.into_iter().enumerate() {
                let kind = if n == 0 && end == 0 { "MoveTo" } else { "LineTo" };
                section.rows.push(row(next, Some(kind), vec![("X", x(left + share * (BAR - LINE))), ("Y", y(at))]));
                next += 1;
            }
        }
    }
    section
}

/// A truth value, as a cell holds it.
fn truth(is: bool) -> Value {
    Value::from_text(if is { "1" } else { "0" })
}

/// How deep the title is, 0 for none and for a depth that is no length.
fn depth((_, deep): (Side, f64)) -> f64 {
    if deep.is_finite() { deep.max(0.0) } else { 0.0 }
}

/// Whether the body, the lane without its title, is large enough for the mark.
fn is_large_enough(title: (Side, f64), (width, height): (f64, f64), k: f64) -> bool {
    let (across, up) = if title.0.is_vertical() { (width - depth(title), height) } else { (width, height - depth(title)) };
    across >= LEAST.0 * k && up >= LEAST.1 * k
}

/// The formula of what hides the mark: the row that is off, or a body that is too small.
fn hidden_when(title: (Side, f64)) -> String {
    let deep = depth(title);
    let less = |name: &str| if deep > 0.0 { format!("{name}-{}", number_text(deep)) } else { name.to_owned() };
    let (across, up) = if title.0.is_vertical() { (less("Width"), "Height".to_owned()) } else { ("Width".to_owned(), less("Height")) };
    let (least, lowest) = (number_text(LEAST.0), number_text(LEAST.1));
    format!("OR(NOT(Prop.{MULTI_INSTANCE}),{across}<{least}*{PAPER},{up}<{lowest}*{PAPER})")
}

/// The middle of the body and its lower edge, in the lane's own frame.
fn foot(title: (Side, f64), (width, _): (f64, f64)) -> (Length, Length) {
    let deep = depth(title);
    let middle = ("Width*0.5".to_owned(), width * 0.5);
    let edge = (String::new(), 0.0);
    if deep == 0.0 {
        return (middle, edge);
    }
    let half = number_text(deep * 0.5);
    match title.0 {
        Side::Left => ((format!("Width*0.5+{half}"), middle.1 + deep * 0.5), edge),
        Side::Right => ((format!("Width*0.5-{half}"), middle.1 - deep * 0.5), edge),
        Side::Top => (middle, edge),
        Side::Bottom => (middle, (number_text(deep), deep)),
    }
}

/// The cell of a coordinate `at` inches of the paper on from `from`.
fn on_paper(from: &Length, at: f64, k: f64) -> Cell {
    let sign = match (at < 0.0, from.0.is_empty()) {
        (true, _) => "-",
        (false, true) => "",
        (false, false) => "+",
    };
    length_formula(&format!("{}{sign}{}*{PAPER}", from.0, number_text(at.abs())), from.1 + at * k)
}

/// The mark the outline of the shape at `at` takes as its section `ix`, for an outline with its title on `title` and of `size`: none for a shape that is no lane of a pool, and none for a lane whose
/// row keeps the mark away.
pub(super) fn of(doc: &Document, at: &ShapeRef, ix: usize, title: (Side, f64), size: (f64, f64)) -> Option<Section> {
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at.clone()));
    let many = says(&reader, &sheet)?;
    let Owner::Page(page) = at.owner else { return None };
    Some(lane_mark(u32::try_from(ix).ok()?, title, size, reader.units_per_inch(page), many))
}

/// What the row of a lane says, for a lane that takes the mark: whether it is true. `None` for a shape that is no lane of a pool, and for a lane whose row is off by a value.
fn says(reader: &Reader<'_>, sheet: &SheetRef) -> Option<bool> {
    if !reader.is_set(sheet, &user(BPMN_POOL_ROW)) {
        return None;
    }
    let addr = multi_instance();
    let found = reader.resolver().resolve(sheet, &addr)?;
    let many = reader.worked().number_of(sheet, &addr, &found).is_some_and(|n| n != 0.0);
    let follows = found.formula.cell.and_then(|cell| cell.formula.text()).is_some_and(|text| !is_literal(text));
    (many || follows).then_some(many)
}

/// Whether a formula is a truth value or a number written as one, which no other cell changes.
fn is_literal(text: &str) -> bool {
    let text = text.trim().trim_start_matches('=').trim();
    text.eq_ignore_ascii_case("TRUE") || text.eq_ignore_ascii_case("FALSE") || text.parse::<f64>().is_ok()
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn multi_instance() -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(MULTI_INSTANCE), "Value")
}

/// Whether a section is a mark: a `Geometry` section whose `NoShow` reads the row.
fn is_mark(section: &Section) -> bool {
    section.name.as_str() == "Geometry" && section.cells.get("NoShow").is_some_and(|cell| cell.formula.text().is_some_and(reads_the_row))
}

fn reads_the_row(formula: &str) -> bool {
    formula.contains(MULTI_INSTANCE)
}

/// **After an edit wrote `cells`**: each lane whose row is among them is given its mark or loses it, whichever command wrote the row.
pub(crate) fn follow(doc: &mut Document, cells: &[(SheetRef, CellAddr)]) {
    for (sheet, addr) in cells {
        if let SheetRef::Shape(at) = sheet
            && matches!(&addr.row, Some(RowKey::Name(name)) if name.eq_ignore_ascii_case(MULTI_INSTANCE))
            && addr.section.as_ref().is_some_and(|section| section.name.as_str() == "Property")
            && addr.cell.as_str() == "Value"
        {
            redraw(doc, at);
        }
    }
}

/// Makes the mark of the lane at `at` what its row says, and leaves the rest of its outline as it is.
pub(crate) fn redraw(doc: &mut Document, at: &ShapeRef) {
    let Owner::Page(page) = at.owner else { return };
    let Some(held) = doc.shape(at).map(|shape| shape.sheet.sections.iter().filter(|section| is_mark(section)).cloned().collect::<Vec<_>>()) else {
        return;
    };
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at.clone()));
    if title_of(&reader, &sheet, at).is_none() {
        return;
    }
    let wanted = wanted(doc, at, !held.is_empty());
    if held.len() == usize::from(wanted.is_some()) && held.iter().zip(&wanted).all(|(a, b)| **a == *b) {
        return;
    }
    // The values a recalculation gave the master's mark on this lane are of the section the lane's own mark takes the place of.
    let place = wanted.as_ref().and_then(|mark| mark.ix);
    if let Some(shape) = shape_mut(doc, page, &at.path) {
        let mut counted = shape.counted_sheet();
        counted.remove_sections(|section| is_mark(section) || place.is_some() && section.name.as_str() == "Geometry" && section.ix == place);
        set(&mut counted, wanted);
    }
}

/// Whether the page of the lane at `at` is drawn at its size, as the page of a master is: the lengths of the master's mark are right on such a page alone.
fn is_drawn_at_its_size(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    matches!(at.owner, Owner::Page(page) if (reader.units_per_inch(page) - 1.0).abs() < 1.0e-9)
}

/// The mark the lane at `at` is to have, `holds` saying whether it has one of its own: none for an outline DiaCraft does not draw, or one whose master draws the mark as large as this page takes it.
fn wanted(doc: &Document, at: &ShapeRef, holds: bool) -> Option<Section> {
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at.clone()));
    let title = title_of(&reader, &sheet, at)?;
    let mut ix = 0;
    for key in reader.resolver().effective_sections_within(&sheet, "Geometry", MAX_SECTIONS)?.ok()? {
        let addr = CellAddr { section: Some(key.clone()), row: None, cell: CellName::new("NoShow") };
        let marks = reader.resolver().resolve(&sheet, &addr).and_then(|found| found.formula.cell?.formula.text()).is_some_and(reads_the_row);
        if marks && !holds && is_drawn_at_its_size(&reader, at) {
            return None;
        }
        if !marks {
            ix = key.ix.unwrap_or(0).checked_add(1)?;
        }
    }
    of(doc, at, usize::try_from(ix).ok()?, title, (reader.number(&sheet, "Width"), reader.number(&sheet, "Height")))
}

/// The side and the depth of the title of a lane whose outline is DiaCraft's: a pool's lane, which has a look of the container gallery, or an instance of the Lane master, which has no strip.
/// `None` for the figure of another program's master.
fn title_of(reader: &Reader<'_>, sheet: &SheetRef, at: &ShapeRef) -> Option<(Side, f64)> {
    let number = |addr: &CellAddr| reader.worked().number_at(reader.resolver(), sheet, addr);
    let style = user(STYLE_ROW);
    let style = reader.resolver().resolve(sheet, &style).and_then(|found| reader.worked().text_of(sheet, &style, &found));
    if style.is_some_and(|text| find_style(text.trim()).is_some()) {
        let side = number(&user(HEADING_ROW)).map_or(Side::Top, Side::from_number);
        let deep = number(&user(BAND_ROW)).or_else(|| number(&CellAddr::direct("TxtHeight"))).filter(|deep| deep.is_finite() && *deep > 0.0);
        let Owner::Page(page) = at.owner else { return None };
        return Some((side, deep.unwrap_or_else(|| POOL_STRIP_INCHES * reader.units_per_inch(page))));
    }
    crate::draw::actions::builtin_at(reader.doc(), at).filter(|spec| spec.id == "bpmn.lane").map(|_| (Side::Top, 0.0))
}

/// Puts `mark` after the other `Geometry` sections of a lane, with the tick of its item and the word a screen reader hears. With no mark the word goes, where it is the mark's own.
pub(super) fn set(sheet: &mut Counted<'_>, mark: Option<Section>) {
    let Some(mark) = mark else {
        forget_the_word(sheet);
        return;
    };
    let shown = mark.cells.get("NoShow").and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(0.0);
    let word = spoken(mark.ix.unwrap_or(0));
    let last = sheet.sheet.sections.iter().rposition(|section| section.name.as_str() == "Geometry");
    sheet.insert_section(last.map_or(usize::MAX, |last| last.saturating_add(1)), Arc::new(mark));
    let said = match sheet.sheet.lookup(&value_addr(DESCRIPTION_ROW)) {
        Lookup::Found(cell) => cell.formula.text().is_some_and(is_spoken),
        _ => true,
    };
    if said {
        let cell = Cell::with_formula(&word, Some(Value::from_text(if shown { SPOKEN } else { "" }))).with_unit("STR");
        // A sheet that takes no more rows says nothing of its mark.
        let _ = sheet.set_cell(&value_addr(DESCRIPTION_ROW), cell);
    }
    tick(sheet);
}

/// Gives the lane's item a tick that follows the row, where the item is the program's and has none.
fn tick(sheet: &mut Counted<'_>) {
    let item = sheet.sheet.section(&SectionKey::new("Actions", None)).and_then(|actions| actions.row(&RowKey::name(LANE_ITEM)));
    let bare = item.is_some_and(|item| !item.cells.contains_key("Checked") && !item.cells.contains_key("Action"));
    if !bare {
        return;
    }
    let value = match sheet.sheet.lookup(&multi_instance()) {
        Lookup::Found(cell) => cell.value.clone(),
        _ => None,
    };
    let checked = CellAddr::in_row("Actions", None, RowKey::name(LANE_ITEM), "Checked");
    // As for the word: an item with no tick still works.
    let _ = sheet.set_cell(&checked, Cell::with_formula(&format!("Prop.{MULTI_INSTANCE}"), value).with_unit("BOOL"));
}

/// The formula of the word a screen reader hears: the word while the mark, the section `ix`, shows.
fn spoken(ix: u32) -> String {
    format!("IF(Geometry{}.NoShow,\"\",\"{SPOKEN}\")", ix.saturating_add(1))
}

fn is_spoken(formula: &str) -> bool {
    formula.starts_with("IF(Geometry") && formula.ends_with(&format!(".NoShow,\"\",\"{SPOKEN}\")"))
}

/// Takes the description away that the mark gave the lane.
fn forget_the_word(sheet: &mut Counted<'_>) {
    let is_ours = matches!(sheet.sheet.lookup(&value_addr(DESCRIPTION_ROW)), Lookup::Found(cell) if cell.formula.text().is_some_and(is_spoken));
    if !is_ours {
        return;
    }
    if let Some(section) = sheet.sheet.sections.iter_mut().find(|section| section.name.as_str() == "User") {
        Arc::make_mut(section).retain_rows(|row| row.name.as_deref() != Some(DESCRIPTION_ROW));
    }
}

/// Whether all that `alt` says is the word of the mark, which tells nobody what the lane is for.
pub(crate) fn is_all_it_says(alt: &AltText<'_>) -> bool {
    !alt.title.has_text() && alt.description.formula.is_some_and(is_spoken)
}

/// Gives the shape of the Lane master, `width` by `height` inches, its mark: hidden until the row of an instance is true.
pub(crate) fn mark_master(shape: &mut Shape, size: (f64, f64)) {
    let ix = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    if let Ok(ix) = u32::try_from(ix) {
        set(&mut shape.counted_sheet(), Some(lane_mark(ix, (Side::Top, 0.0), size, 1.0, false)));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/container/lane_mark/tests.rs"]
mod tests;
