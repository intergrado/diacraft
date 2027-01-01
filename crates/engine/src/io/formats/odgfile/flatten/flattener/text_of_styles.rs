//! **The formatting a style sheet gives the text of a shape** ([`Flattener::text_of_styles`]): its size, font, color, style, alignment and the rest, which the copy holds as cells of its own. The copy
//! has no link to the style sheet, and another program draws the text from the shape alone, so a cell that only the style sheet holds is said on the shape, as its fill and its line are.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Family, FormulaSlot, Reading, Resolved, Row, RowKey, Section, SectionKey, Sheet, SheetRef, Source, Text, TextPart,
    Value, root_face,
};

use super::super::Work;
use super::{Flattener, MAX_ROWS, names_what_the_copy_lacks};
use crate::formatting::LookVal;

/// The cells of a run that name a face.
const FACES: [&str; 3] = ["Font", "AsianFont", "ComplexScriptFont"];

/// The rows a text is formatted by.
pub(super) struct NamedRows {
    pub(super) characters: BTreeSet<u32>,
    pub(super) paragraphs: BTreeSet<u32>,
    /// The rows of tab stops that a marker names. A text with no such marker is laid out by row 0, which is not among them.
    pub(super) tabs: BTreeSet<u32>,
    pub(super) fields: BTreeSet<u32>,
}

/// The cells that style sheets give the row `ix` of a section, and its place among the rows the copy holds when it holds the row.
struct GivenRow {
    place: Option<usize>,
    ix: u32,
    cells: Vec<(CellName, Cell)>,
}

/// How the copy holds the cells that a style sheet gives a row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RowsAs {
    /// As its own, for it has no link to the style sheet.
    Own,
    /// As inherited ones (`F="Inh"`): the copy keeps its link to the style.
    Inherited,
    /// As inherited ones, in a text of a file that is written again: with the size and the face that the text has when it states none, which the writer says of a new text alone.
    WrittenAgain,
}

/// What a style sheet gives a cell.
pub(super) enum Given {
    /// Nothing: the shape, its master or the root style says the cell, or nothing does.
    Nothing,
    Cell(Cell),
    /// A cell that comes to no value.
    NoValue,
}

impl Flattener<'_, '_, '_> {
    /// Puts into `sheet`, the copy's, each cell of a row that formats `text`, the text the shape at `at` shows, that a style sheet other than the root gives the shape and that neither the shape nor its master
    /// holds (`sheet` has theirs already). **Each has the value that holds for the shape.** A cell that says what the root says is left to the root, which a shape of a file with no link reads.
    ///
    /// A shape with no text gets the cells of row 0 too: a text typed later looks as the style sheet says. **A shape whose text stands on no style sheet but the root costs no step.** → Whether a cell was left that comes to no value, which is told.
    pub(super) fn text_of_styles(&self, at: &SheetRef, text: Option<&Text>, sheet: &mut Sheet, work: &mut Work) -> Result<bool, String> {
        self.text_rows_of_styles(at, text, RowsAs::Own, sheet, work)
    }

    /// [`Flattener::text_of_styles`], with the cells held as `held` says.
    pub(super) fn text_rows_of_styles(
        &self,
        at: &SheetRef,
        text: Option<&Text>,
        held: RowsAs,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<bool, String> {
        if !matches!(at, SheetRef::Shape(shape) if self.style_of(shape, Family::Text).is_some()) {
            return Ok(false);
        }
        let mut left = false;
        work.tick(text.map_or(0, |text| text.parts.len()) as u64)?;
        let mut rows = named_rows(text);
        rows.tabs.insert(0);
        for (section, rows) in [("Character", &rows.characters), ("Paragraph", &rows.paragraphs), ("Tabs", &rows.tabs)] {
            left |= self.rows_of_styles(at, (section, held), rows.iter().copied(), sheet, work)?;
        }
        Ok(left)
    }

    /// The rows `rows` of `section` ([`Flattener::text_of_styles`]). A row or a section the shape deletes stays deleted. **The rows of the copy are looked at once**, however many are asked for, and a
    /// section of more rows than a save writes is refused before one is put in.
    pub(super) fn rows_of_styles(
        &self,
        at: &SheetRef,
        (section, as_held): (&str, RowsAs),
        rows: impl ExactSizeIterator<Item = u32>,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<bool, String> {
        let place = sheet.sections.iter().position(|held| held.name.as_str() == section && held.ix.is_none());
        let held = place.and_then(|place| sheet.sections.get(place));
        if held.is_some_and(|held| held.del) {
            return Ok(false);
        }
        let holds = held.map_or(0, |held| held.rows.len());
        work.tick((sheet.sections.len() as u64).saturating_add(holds as u64))?;
        let mut places: HashMap<u32, usize> = HashMap::new();
        for (place, row) in held.iter().flat_map(|held| held.rows.iter()).enumerate() {
            if let Some(ix) = row.ix {
                places.entry(ix).or_insert(place);
            }
        }
        within_the_rows_written(section, rows.len())?;
        let section_key = SectionKey::new(section, None);
        let (mut given, mut left): (Vec<GivenRow>, bool) = (Vec::new(), false);
        for ix in rows {
            let row_key = RowKey::Ix(ix);
            let Some(names) = self.look.res.row_cell_names(at, &section_key, &row_key) else { continue };
            work.tick((names.len() as u64).saturating_add(1))?;
            let place = places.get(&ix).copied();
            let held_row = place.and_then(|place| held?.rows.get(place));
            if held_row.is_some_and(|row| row.del) {
                continue;
            }
            let mut cells: Vec<(CellName, Cell)> = Vec::new();
            for name in names.into_iter().filter(|name| !held_row.is_some_and(|row| row.cells.contains_key(name.as_str()))) {
                let addr = CellAddr { section: Some(section_key.clone()), row: Some(row_key.clone()), cell: name.clone() };
                match self.of_a_style(at, &addr, work)? {
                    Given::Cell(cell) if as_held != RowsAs::Own => cells.push((name, Cell { formula: FormulaSlot::Inherit, ..cell })),
                    Given::Cell(cell) => cells.push((name, cell)),
                    Given::NoValue => left = true,
                    Given::Nothing => {}
                }
            }
            if as_held != RowsAs::Own {
                // A cell of the row itself that takes the theme's value (`Themed`, as a part of a text that is formatted alone holds) is said as what it shows.
                let themed = held_row.iter().flat_map(|row| row.cells.iter()).filter(|(_, cell)| takes_the_themes(cell));
                cells.extend(themed.filter_map(|(name, _)| self.shown_in_row(at, &section_key, ix, name)));
            }
            if section == "Character" && as_held == RowsAs::WrittenAgain {
                let stated =
                    |name: &str| held_row.is_some_and(|row| row.cells.contains_key(name)) || cells.iter().any(|(given, _)| given.as_str() == name);
                let unstated: Vec<&str> = ["Size", "Font"].into_iter().filter(|name| !stated(name)).collect();
                cells.extend(unstated.into_iter().filter_map(|name| self.shown_unstated(at, ix, name)));
            }
            if !cells.is_empty() {
                given.push(GivenRow { place, ix, cells });
            }
        }
        if !given.is_empty() {
            put_rows(sheet, place, section, given);
        }
        Ok(left)
    }

    /// What a style sheet other than the root gives the shape at `at` for the cell `addr`.
    pub(super) fn of_a_style(&self, at: &SheetRef, addr: &CellAddr, work: &mut Work) -> Result<Given, String> {
        work.tick(1)?;
        let Some(found) = self.look.res.resolve(at, addr) else { return Ok(Given::Nothing) };
        let source = if found.value.cell.is_some() { &found.value.source } else { &found.formula.source };
        if !matches!(source, Source::Style { id, .. } if *id != 0) {
            return Ok(Given::Nothing);
        }
        let mut cell = self.rebuilt(at, addr, &found, work)?;
        // The theme answers for the style sheet the copy has no link to: the cell is what the theme gives it, as a color of the fill is.
        let of_the_theme = found.reads_theme() || matches!(&cell.formula, FormulaSlot::Local(formula) if names_what_the_copy_lacks(&formula.source));
        if of_the_theme {
            cell.formula = FormulaSlot::Absent;
            cell.value = self.shown_value(at, addr);
        }
        if cell.value.is_none() && !matches!(cell.formula, FormulaSlot::Local(_)) {
            return Ok(if says_something(&found) { Given::NoValue } else { Given::Nothing });
        }
        Ok(if self.root_says(addr, &cell) { Given::Nothing } else { Given::Cell(cell) })
    }

    /// Gives each cell of `sheet` that holds the word for the theme's value, in a row that formats `text`, the value it shows, as an inherited cell. Whether there was such a cell.
    pub(super) fn show_themed_cells(&self, at: &SheetRef, text: &Text, sheet: &mut Sheet, work: &mut Work) -> Result<bool, String> {
        let named = named_rows(Some(text));
        let mut given = false;
        for (name, used) in [("Character", &named.characters), ("Paragraph", &named.paragraphs)] {
            let place = sheet.sections.iter().position(|section| section.name.as_str() == name && section.ix.is_none() && !section.del);
            let Some(section) = place.and_then(|place| sheet.sections.get(place)) else { continue };
            let key = SectionKey::new(name, None);
            let mut rows = Vec::new();
            for (place, row) in section.rows.iter().enumerate().filter(|(_, row)| !row.del) {
                let Some(ix) = row.ix.filter(|ix| used.contains(ix)) else { continue };
                work.tick(row.cells.len() as u64)?;
                let themed = row.cells.iter().filter(|(_, cell)| takes_the_themes(cell));
                let cells: Vec<_> = themed.filter_map(|(name, _)| self.shown_in_row(at, &key, ix, name)).collect();
                if !cells.is_empty() {
                    rows.push(GivenRow { place: Some(place), ix, cells });
                }
            }
            if !rows.is_empty() {
                given = true;
                put_rows(sheet, place, name, rows);
            }
        }
        Ok(given)
    }

    /// **Words that name no face are in DiaCraft's own** ([`root_face::DEFAULT_FACE`], which the 0 of a face cell stands for), and another program draws a face that no style names in a serif of its own:
    /// each row of `sheet` that formats `text` with no other face holds it, as an inherited cell.
    pub(super) fn say_the_face(&self, at: &SheetRef, text: &Text, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        let place = sheet.sections.iter().position(|section| section.name.as_str() == "Character" && section.ix.is_none() && !section.del);
        let named = named_rows(Some(text)).characters;
        within_the_rows_written("Character", named.len())?;
        // (The rows of the copy are looked at once, however many the text names.)
        let held = place.and_then(|place| sheet.sections.get(place));
        work.tick(held.map_or(0, |held| held.rows.len()) as u64)?;
        let mut places: HashMap<u32, usize> = HashMap::new();
        for (place, row) in held.iter().flat_map(|held| held.rows.iter()).enumerate() {
            if let Some(ix) = row.ix {
                places.entry(ix).or_insert(place);
            }
        }
        let mut rows = Vec::new();
        for ix in named {
            work.tick(1)?;
            let face = self.shown_value(at, &CellAddr::in_row("Character", None, RowKey::Ix(ix), "Font"));
            if face.is_some_and(|face| face.number() != Some(0.0) && !face.text().is_empty()) {
                continue;
            }
            let cell = Cell { formula: FormulaSlot::Inherit, ..Cell::constant(Value::from_text(root_face::DEFAULT_FACE)) };
            rows.push(GivenRow { place: places.get(&ix).copied(), ix, cells: vec![(CellName::new("Font"), cell)] });
        }
        if !rows.is_empty() {
            put_rows(sheet, place, "Character", rows);
        }
        Ok(())
    }

    /// The value that the cell `name` of the row `ix` of `section` shows, as an inherited cell. **A face for which the theme gives no value is the drawing's own**, the 0 that a style names no face for: a style of the
    /// file that names the face of a theme before loses it.
    fn shown_in_row(&self, at: &SheetRef, section: &SectionKey, ix: u32, name: &CellName) -> Option<(CellName, Cell)> {
        let addr = CellAddr { section: Some(section.clone()), row: Some(RowKey::Ix(ix)), cell: name.clone() };
        let shown = self.shown_value(at, &addr).filter(|value| !matches!(value.reading(), Reading::Empty | Reading::Themed));
        let value = shown.or_else(|| FACES.contains(&name.as_str()).then(|| Value::from_text("0")))?;
        Some((name.clone(), Cell { formula: FormulaSlot::Inherit, ..Cell::constant(value) }))
    }

    /// The size or the face (`name`) that the characters of the row `ix` have though no cell of the shape, its master or a style but the root states it, as an inherited cell; a size to a thousandth of a
    /// point, as the writer says one of a new text.
    fn shown_unstated(&self, at: &SheetRef, ix: u32, name: &str) -> Option<(CellName, Cell)> {
        let value = self.shown_value(at, &CellAddr::in_row("Character", None, RowKey::Ix(ix), name))?;
        let value = match (name, value.number()) {
            ("Size", Some(inches)) if inches.is_finite() && inches > 0.0 => Value::from_number((inches * 72_000.0).round() / 72_000.0)?,
            ("Font", None) if !matches!(value.reading(), Reading::Empty | Reading::Themed) => value,
            _ => return None,
        };
        Some((CellName::new(name), Cell { formula: FormulaSlot::Inherit, ..Cell::constant(value) }))
    }

    /// The value the cell shows, as a value a cell can hold.
    fn shown_value(&self, at: &SheetRef, addr: &CellAddr) -> Option<Value> {
        match self.look.val(at, addr) {
            LookVal::Missing => None,
            LookVal::Num(n) => Value::from_number(n),
            LookVal::Colour(color) => Some(Value::from_text(&color.hex())),
            LookVal::Text(text) => Some(Value::from_shared(text)),
        }
    }

    /// Whether the root style says of `addr` what `cell` does: the same value, unit and formula, and a colour that is automatic in both or in neither.
    fn root_says(&self, addr: &CellAddr, cell: &Cell) -> bool {
        self.look.res.resolve(&SheetRef::Style(0), addr).and_then(|found| found.value.cell).is_some_and(|root| {
            root.value.as_ref().map(Value::text) == cell.value.as_ref().map(Value::text)
                && root.unit == cell.unit
                && root.formula.text() == cell.formula.text()
                && root.is_automatic_colour() == cell.is_automatic_colour()
        })
    }
}

/// Whether a cell holds no value of its own but the word that stands for the theme's.
pub(super) fn takes_the_themes(cell: &Cell) -> bool {
    cell.value.as_ref().is_some_and(|value| value.reading() == Reading::Themed)
}

/// The rows that the markers of `text` name, with row 0 of the characters and of the paragraphs, which a text with no marker of its own is formatted by.
pub(super) fn named_rows(text: Option<&Text>) -> NamedRows {
    let mut rows = NamedRows { characters: BTreeSet::from([0]), paragraphs: BTreeSet::from([0]), tabs: BTreeSet::new(), fields: BTreeSet::new() };
    for part in text.map_or(&[][..], |text| &text.parts[..]) {
        match part {
            TextPart::Cp(ix) => rows.characters.insert(*ix),
            TextPart::Pp(ix) => rows.paragraphs.insert(*ix),
            TextPart::Tp(ix) => rows.tabs.insert(*ix),
            TextPart::Fld { ix, .. } => rows.fields.insert(*ix),
            _ => false,
        };
    }
    rows
}

/// Whether a cell of the text block resolves to a number other than the default of the block (the number a file says by having no cell): more than a billionth of one plus the default's size apart. False for
/// equal numbers and for a number that is not one (a comparison with it is false).
pub(super) fn block_differs(now: f64, default: f64) -> bool {
    (now - default).abs() > 1e-9 * (1.0 + default.abs())
}

/// Refuses a `section` to which a style sheet gives more rows than a save writes: it is called before one is put in.
pub(super) fn within_the_rows_written(section: &str, rows: usize) -> Result<(), String> {
    if rows > MAX_ROWS {
        return Err(format!("a style sheet gives a new shape a {section} section of {rows} rows, and an .odg save writes at most {MAX_ROWS}"));
    }
    Ok(())
}

/// Whether the cell that was found holds a value or a formula at all.
fn says_something(found: &Resolved<'_>) -> bool {
    found.value.cell.is_some_and(|cell| cell.value.is_some()) || found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

/// Puts `rows` into the section at `place` of `sheet`, which is made when it is not there: the cells of a row it holds go in that row, and the other rows after the ones it holds.
fn put_rows(sheet: &mut Sheet, place: Option<usize>, section: &str, rows: Vec<GivenRow>) {
    let place = place.unwrap_or_else(|| {
        sheet.sections.push(Arc::new(Section::new(section, None)));
        sheet.sections.len().saturating_sub(1)
    });
    let Some(held) = sheet.sections.get_mut(place).map(Arc::make_mut) else { return };
    for GivenRow { place, ix, cells } in rows {
        if let Some(row) = place.and_then(|place| held.rows.get_mut(place)) {
            Arc::make_mut(row).cells.extend(cells);
        } else {
            let mut row = Row { ix: Some(ix), ..Row::default() };
            row.cells.extend(cells);
            held.append_row(Arc::new(row));
        }
    }
}
