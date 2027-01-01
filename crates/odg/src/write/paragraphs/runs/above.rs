//! What stands above the rows of a text for the four cells whose "none" no attribute of a style says: the three faces and the bullet.
//!
//! A run that names no face, and a paragraph that shows no bullet, are written with no attribute. That reads back as nothing at all where nothing above gives another value, and as the value
//! above where something does: the master's shape, a style sheet, the root, or in a save into a file a style that the text was read through.

mod layers;
mod shown;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{
    Cell, CellAddr, Document, HeldStyleValue, KeptStyle, Lookup, OdfParagraph, OdfTextStyle, RawElement, Resolver, Row, RowKey, Sheet, SheetRef,
    Text, TextGroup, local_name,
};

use super::unsaid::says_another;
use crate::write::runs_model::{ModelPara, characters_stamp};
use crate::write::styling::stylemap::{CellVal, complement_percent, is_colour};
use layers::Layers;
pub(super) use shown::Shown;

/// The faces of a run's row.
const FACES: [&str; 3] = ["Font", "AsianFont", "ComplexScriptFont"];

/// The cells whose "none" no attribute says, by the section their rows are in.
const CELLS: [(&str, &[&str]); 2] = [("Character", &FACES), ("Paragraph", &["Bullet"])];

/// **What stands above the words of a text, as far as their colour and the share that lets the page through go** (item 4, R48 items 2, 3 and 5): what a run says of them
/// besides what its row says ([`Above::say`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Above {
    /// Something may say the letters are see-through: an opaque run says that it is ([`see_through_over`]).
    pub(super) full: bool,
    /// The share the words inherit, as `loext:opacity` says it, when it is not opaque.
    pub(super) share: Option<String>,
    /// The colour the words are drawn in where their run names none.
    pub(super) shown: Shown,
    /// Something gives a colour: a run of the automatic one says `style:use-window-font-color="true"`. The styles that the file's shape names are asked by [`Above::with_styles`].
    pub(super) coloured: bool,
}

impl Above {
    /// What stands above the words of the text at `at`, whose rows `now` holds; `read` is the sheet the file's text gave, in a save into a file ([`see_through_over`]). A step for each sheet looked
    /// at.
    pub(crate) fn of((res, at): (&Resolver<'_>, &SheetRef), (now, read): (&Sheet, Option<&Sheet>), steps: &mut u64) -> Above {
        let full = see_through_over((res, at), read, steps);
        // Asked only for a text that holds letters of the automatic colour.
        let coloured = holds_automatic_letters(now) && is_over((res, at), "Color", None, is_a_colour, steps);
        let root = res.style(0).map(|style| &*style.sheet);
        let sheets: Vec<&Sheet> = named(res, at).into_iter().chain(Layers::of(res, at, ("Character", "ColorTrans")).sheets).collect();
        *steps = steps.saturating_add(sheets.len() as u64);
        // The nearest of the sheets that gives the cell `cell` a value, and the cell.
        let nearest = |cell: &str| {
            let addr = CellAddr::in_row("Character", None, RowKey::Ix(0), cell);
            sheets.iter().find_map(|sheet| match res.lookup(sheet, &addr) {
                Lookup::Found(found) if found.value.is_some() => Some((*sheet, found)),
                _ => None,
            })
        };
        let share = nearest("ColorTrans")
            .and_then(|(_, cell)| CellVal::of(cell).ok())
            .filter(|share| share.number != Some(0.0))
            .and_then(|share| complement_percent(&share).ok());
        let drawn = |cell: &Cell| cell.value.as_ref().map(|value| value.text().to_ascii_lowercase()).filter(|hex| is_colour(hex));
        let shown = match nearest("Color") {
            Some((_, cell)) if cell.is_automatic_colour() => Shown::Automatic,
            Some((sheet, _)) if !root.is_some_and(|root| std::ptr::eq(root, sheet)) => Shown::Given,
            // The root's colour is black where no default style says one.
            found => Shown::OfTheRoot(found.and_then(|(_, cell)| drawn(cell)).unwrap_or_else(|| "#000000".to_owned())),
        };
        Above { full, share, shown, coloured }
    }

    /// The same with what the styles that the file's shape names say of a colour ([`super::ColouredStyles`]), which `are_coloured` tells. Asked only where a run says something else for it: a text of
    /// `now` with letters of the automatic colour, and one that takes a share back.
    pub(crate) fn with_styles(self, now: &Sheet, are_coloured: impl FnOnce() -> bool) -> Above {
        let coloured = self.coloured || ((self.full || holds_automatic_letters(now)) && are_coloured());
        Above { coloured, ..self }
    }

    /// The same above a style sheet whose own letters are automatic. It says so, as the file does, and has no colour beside a share: what the words under it stand on is not known.
    pub(crate) fn of_automatic_letters(self) -> Above {
        Above { shown: Shown::Unasked, coloured: true, ..self }
    }
}

/// **Whether a row of the text of the shape at `at`, whose sheet is `sheet`, says "none" where something above it gives another value**: a face, or a bullet. The text then rides with its rows in
/// DiaCraft's data, as one does whose cells no attribute says ([`super::has_no_attribute`]).
///
/// `read` is the sheet the file's text gave, in a save into a file: the reader put in its rows what the paragraph's style, the parents of that and the spans gave.
///
/// A row that says no "none" asks nothing, so most texts cost a step for each row.
pub(crate) fn says_none_over_another((res, at): (&Resolver<'_>, &SheetRef), sheet: &Sheet, read: Option<&Sheet>, steps: &mut u64) -> bool {
    for (section, cells) in CELLS {
        let rows = rows_of(sheet, section, steps);
        for cell in cells {
            let none: Vec<u32> = rows.iter().filter(|row| says_none(row, cell)).filter_map(|row| row.ix).collect();
            if none.is_empty() {
                continue;
            }
            let was_read = read.is_some_and(|read| rows_of(read, section, steps).iter().any(|row| row.cells.get(*cell).is_some_and(says_another)));
            if was_read || inherits_another((res, at), (section, *cell), &none, steps) {
                return true;
            }
        }
    }
    false
}

/// **Whether something above the runs of the text at `at` may say its letters are see-through**: a sheet they inherit from, the style sheet `at` names, or `read`, the sheet the file's text gave, in
/// whose rows the reader put what the styles of the file say. A run that goes back to opaque then says so (`loext:opacity="100%"`).
fn see_through_over(place: (&Resolver<'_>, &SheetRef), read: Option<&Sheet>, steps: &mut u64) -> bool {
    is_over(place, "ColorTrans", read, says_another, steps)
}

/// Whether a value of the cell `cell` that `is_another` says yes to stands above the runs of the text at `at`: in a row of `read`, in one of the style sheet `at` names, or in a sheet they inherit from.
fn is_over((res, at): (&Resolver<'_>, &SheetRef), cell: &str, read: Option<&Sheet>, is_another: fn(&Cell) -> bool, steps: &mut u64) -> bool {
    let says = |sheet: &Sheet, steps: &mut u64| rows_of(sheet, "Character", steps).iter().any(|row| row.cells.get(cell).is_some_and(is_another));
    read.is_some_and(|read| says(read, steps))
        || named(res, at).is_some_and(|named| says(named, steps))
        || Layers::of(res, at, ("Character", cell)).give(res, &CellAddr::in_row("Character", None, RowKey::Ix(0), cell), None, is_another, steps)
}

/// The style sheet that `at` names, when it is one.
fn named<'a>(res: &Resolver<'a>, at: &SheetRef) -> Option<&'a Sheet> {
    match at {
        SheetRef::Style(id) => res.style(*id).map(|style| &*style.sheet),
        _ => None,
    }
}

/// Whether a row of the text of `sheet` holds the automatic colour.
fn holds_automatic_letters(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|held| held.name.as_str() == "Character").flat_map(|held| held.rows.iter());
    rows.filter_map(|row| row.cells.get("Color")).any(Cell::is_automatic_colour)
}

/// Whether a `Color` cell gives a colour, and not the automatic one.
pub(super) fn is_a_colour(cell: &Cell) -> bool {
    cell.value.is_some() && !cell.is_automatic_colour()
}

/// Whether the row `now` says "none" for a face or a bullet that the row `was` gives.
pub(crate) fn says_none_over_row(now: &Row, was: &Row) -> bool {
    CELLS.iter().flat_map(|(_, cells)| cells.iter()).any(|cell| says_none(now, cell) && was.cells.get(*cell).is_some_and(says_another))
}

/// **Whether a row of the text of `sheet` says "none" for a face, and the style of a paragraph with no character gives one** in `read`, the text of the file that `doc` was read from. No row says what
/// that style gives, since the reader makes a run's row of the characters, and letters put into the paragraph would show its face.
pub(crate) fn says_no_face_where_none_was_read(doc: &Document, sheet: &Sheet, read: Option<&Text>, steps: &mut u64) -> bool {
    let paragraphs = read.and_then(|text| text.ext.get()).map(|data| data.odf.paragraphs.as_slice()).unwrap_or_default();
    *steps = steps.saturating_add(paragraphs.len() as u64);
    let of_empty: Vec<&OdfTextStyle> = paragraphs.iter().filter(|paragraph| holds_nothing(paragraph)).map(|paragraph| &paragraph.style).collect();
    !of_empty.is_empty() && rows_of(sheet, "Character", steps).into_iter().any(names_no_face) && a_style_gives_a_face(doc, &of_empty, steps)
}

/// Whether the paragraph had no character in the file.
fn holds_nothing(paragraph: &OdfParagraph) -> bool {
    let spans = paragraph.runs.iter().map(|run| (run.from, run.to));
    paragraph.runs.iter().all(|run| run.to == 0) && paragraph.characters == Some(characters_stamp(&ModelPara::default(), spans))
}

/// Whether one of the styles `named` of paragraphs, or a parent of one, names a face. Each parent is looked at once, however many name it.
fn a_style_gives_a_face<'a>(doc: &'a Document, named: &[&'a OdfTextStyle], steps: &mut u64) -> bool {
    // What the automatic style of a paragraph states itself stands with the paragraph.
    let of_a_face = |value: &HeldStyleValue| {
        matches!(value.group, TextGroup::Font | TextGroup::AsianFont | TextGroup::ComplexScriptFont) && !value.attrs.is_empty()
    };
    *steps = steps.saturating_add(named.iter().map(|style| style.held.len() as u64).sum());
    if named.iter().flat_map(|style| &style.held).any(of_a_face) {
        return true;
    }
    let kept = doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default();
    *steps = steps.saturating_add(kept.len() as u64).saturating_add(doc.styles.len() as u64);
    let is_automatic = |style: &&KeptStyle| matches!(&*style.family, "auto:paragraph" | "auto-styles:paragraph");
    let automatic: HashMap<&str, &RawElement> = kept.iter().filter(is_automatic).map(|style| (&*style.name, &*style.element)).collect();
    let common: HashMap<&str, (&Sheet, Option<&str>)> = doc
        .styles
        .iter()
        .filter_map(|style| {
            let odf = &style.ext.get().filter(|data| data.odf.family.as_deref() == Some("paragraph"))?.odf;
            Some((odf.name.as_deref()?, (&*style.sheet, odf.parent.as_deref())))
        })
        .collect();
    // The style of a paragraph is an automatic one where the file has one of its name, whose parent the drawing keeps with it. A parent is a common style.
    let names: HashSet<&str> = named.iter().filter_map(|style| style.name.as_deref()).collect();
    *steps = steps.saturating_add(names.len() as u64);
    let mut above: Vec<&str> = Vec::new();
    for name in names {
        match automatic.get(name) {
            Some(style) => above.extend(style.attrs.iter().find(|(key, _)| local_name(key) == "parent-style-name").map(|(_, parent)| parent)),
            None => above.push(name),
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    while let Some(name) = above.pop() {
        *steps = steps.saturating_add(1);
        let Some((sheet, parent)) = common.get(name).filter(|_| seen.insert(name)) else { continue };
        if rows_of(sheet, "Character", steps).iter().any(|row| FACES.iter().any(|cell| row.cells.get(*cell).is_some_and(says_another))) {
            return true;
        }
        above.extend(*parent);
    }
    false
}

/// Whether `row` says "none" for a face.
pub(crate) fn names_no_face(row: &Row) -> bool {
    FACES.iter().any(|cell| says_none(row, cell))
}

/// The rows of the sections `section` of `sheet`, a step for each.
fn rows_of<'s>(sheet: &'s Sheet, section: &str, steps: &mut u64) -> Vec<&'s Row> {
    let rows: Vec<&Row> =
        sheet.sections.iter().filter(|held| held.name.as_str() == section).flat_map(|held| held.rows.iter()).map(|row| &**row).collect();
    *steps = steps.saturating_add(rows.len() as u64);
    rows
}

/// Whether `row` holds a value of `cell` that is "none".
fn says_none(row: &Row, cell: &str) -> bool {
    row.cells.get(cell).is_some_and(|held| held.value.is_some() && !says_another(held))
}

/// Whether the rows `none` of the text at `at`, which say "none" for `cell` of `section`, would show another value if they said nothing.
///
/// The reader numbers the rows of a text by their first use, and a row that is not the first holds what the style sheets give every row (their row 0), whatever its master says. So a row is asked for
/// by its own number, by the first one's, and past the master.
fn inherits_another((res, at): (&Resolver<'_>, &SheetRef), (section, cell): (&str, &str), none: &[u32], steps: &mut u64) -> bool {
    let layers = Layers::of(res, at, (section, cell));
    let mut gives =
        |row: u32, skipped: Option<usize>| layers.give(res, &CellAddr::in_row(section, None, RowKey::Ix(row), cell), skipped, says_another, steps);
    let mut later = none.iter().copied().filter(|row| *row > 0).peekable();
    gives(0, None) || (later.peek().is_some() && layers.master.is_some() && gives(0, layers.master)) || later.any(|row| gives(row, None))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/above/tests.rs"]
mod tests;
