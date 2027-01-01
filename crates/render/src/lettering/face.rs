//! The face a run of a shape's text is set in, read from the cells in one place: for the renderer that draws the run, and for whatever must
//! say what the renderer draws it in (the window's Font box, `shape.formatting`).
//!
//! The rule is ([`run_font`]). The name is the document's, or the theme's,
//! as it is written: Calibri stays Calibri where Carlito draws it. Which face draws a name is the font database's choice (`FontDb::resolve`:
//! the name, then its stand-in, then the default), not read here.

mod generic_family;

pub use generic_family::{GenericFamily, generic_family};

use std::collections::BTreeSet;

use diacraft_calc::WordsCells;
use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, Document, Reading, RowKey, SectionKey, SheetRef, TextPart};
use diacraft_fonts::script::FontSlot;

use crate::cells::read::{Allowance, Cx, eval_ctx};
use crate::lettering::text::{automatic, text_of, words_cells};

/// Reads the faces the renderer sets text in, from a document, as the renderer reads them. Made by [`with_face_reader`].
pub struct FaceReader<'x, 'a, 'c> {
    cx: &'x Cx<'a, 'c>,
}

impl FaceReader<'_, '_, '_> {
    /// The face the cells of the `Character` row `run` of `shape` name for its text, as the renderer reads them (`run_font`): `None` when no
    /// cell names one, and the renderer then draws the font database's default (`FontDb::default_family` names it). A shape that is not in the
    /// document reads as one with no cells, and names none.
    pub fn named_font(&self, shape: &diacraft_doc::ShapeRef, run: u32) -> Option<String> {
        self.cx.reads_shape(shape);
        let name = run_font(self.cx, &SheetRef::Shape(shape.clone()), run);
        (!name.is_empty()).then_some(name)
    }

    /// The face a letter of the slot `slot` reads in the `Character` row `run` of `shape`: that of the slot's own cell, and where that cell names none the one of
    /// [`FaceReader::named_font`], as the layout reads them. `None` when neither names one.
    pub fn slot_font(&self, shape: &diacraft_doc::ShapeRef, run: u32, slot: FontSlot) -> Option<String> {
        let cell = match slot {
            FontSlot::Latin => return self.named_font(shape, run),
            FontSlot::Asian => "AsianFont",
            FontSlot::Complex => "ComplexScriptFont",
        };
        self.cx.reads_shape(shape);
        let name = face_name(self.cx, &SheetRef::Shape(shape.clone()), &row_cell("Character", run, cell));
        if name.is_empty() { self.named_font(shape, run) } else { Some(name) }
    }

    /// The faces the `Font` cells name for the words `shape` shows, its own or its master's: one for each run that shows a letter or a field, in the order of the runs' rows. A run
    /// that names none has no entry, and a shape with no words has none.
    pub fn shown_fonts(&self, shape: &diacraft_doc::ShapeRef) -> Vec<String> {
        let sheet = SheetRef::Shape(shape.clone());
        self.shown_runs(shape).into_iter().map(|run| run_font(self.cx, &sheet, run)).filter(|name| !name.is_empty()).collect()
    }

    /// The `Character` rows of the words `shape` shows, its own or its master's: those that show a letter or a field. None for a shape with no words.
    pub fn shown_runs(&self, shape: &diacraft_doc::ShapeRef) -> BTreeSet<u32> {
        self.cx.reads_shape(shape);
        let Some(text) = text_of(self.cx, shape) else { return BTreeSet::new() };
        let mut run = 0;
        let mut shown = BTreeSet::new();
        for part in &text.parts {
            match part {
                TextPart::Cp(ix) => run = *ix,
                TextPart::Chars(chars) if !chars.is_empty() => {
                    shown.insert(run);
                }
                TextPart::Fld { text, .. } if !text.is_empty() => {
                    shown.insert(run);
                }
                _ => {}
            }
        }
        shown
    }

    /// The cells that say the colour in which the words of the `Character` row `run` of `shape` are drawn to a program that goes by the theme's lists alone. `None` where the lists say it by themselves
    /// or cannot say it, for words that ask no theme and on a theme that is none of DiaCraft's.
    pub fn words_cells(&self, shape: &diacraft_doc::ShapeRef, run: u32) -> Option<WordsCells> {
        self.cx.reads_shape(shape);
        words_cells::of(self.cx, &SheetRef::Shape(shape.clone()), &row_cell("Character", run, "Color"))
    }

    /// Whether the page `page` has a theme of DiaCraft's own.
    pub fn has_a_theme_of_ours(&self, page: u32) -> bool {
        self.cx.page_words(&SheetRef::Page(page)).is_some()
    }

    /// The colour and the style bits that the words of the `Character` row `run` of `shape` are drawn in.
    pub fn drawn_words(&self, shape: &diacraft_doc::ShapeRef, run: u32) -> (Option<Rgba>, f64) {
        let sheet = SheetRef::Shape(shape.clone());
        let colour = self.words_colour(shape, run).or_else(|| self.cx.colour_at(&sheet, &row_cell("Character", run, "Color")));
        (colour, self.cx.num_at(&sheet, &row_cell("Character", run, "Style"), 0.0))
    }

    /// The colour the renderer draws the words of the `Character` row `run` of `shape` in **in place of the one its cell holds** (`automatic.rs`): the black or white of an automatic colour, and
    /// that of words which lie on other shapes, on a theme of DiaCraft's own, where the theme's answer, or the root style's black of a group, does not read. `None` for all other words, whose cell says
    /// it.
    pub fn words_colour(&self, shape: &diacraft_doc::ShapeRef, run: u32) -> Option<Rgba> {
        self.cx.reads_shape(shape);
        automatic::drawn_colour(self.cx, &SheetRef::Shape(shape.clone()), &row_cell("Character", run, "Color"))
    }
}

/// A cell of a row of a section.
pub(crate) fn row_cell(section: &str, ix: u32, name: &str) -> CellAddr {
    CellAddr { section: Some(SectionKey::new(section, None)), row: Some(RowKey::Ix(ix)), cell: diacraft_doc::CellName::new(name) }
}

/// A face name cell: `0` and empty say none is specified.
pub(crate) fn face_name(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> String {
    let name = cx.text_at(at, addr).map(|t| t.to_string()).unwrap_or_default();
    if name == "0" { String::new() } else { name }
}

/// The face the run `ix` of the shape `at` names for its text, as its `Font` cell is found by inheritance. Empty when that cell holds 0 or nothing
/// or no cell is found. A cell that holds the theme marker and gets no face from a theme reads the root style's.
/// **The one function the renderer's layout and the readers of [`FaceReader`] both use.**
///
/// The `Font` cell is found through the shape's own cells, its master and the style chain, and a shape that
/// finds none takes the root style's. For the theme marker `calc` runs the cell's own `THEMEVAL` call. A name that is empty or 0 names no
/// face wherever the cell was found, the root style included, and neither the root style's `Font`, the font table nor the
/// theme stands in for it: the reference app draws such a run in a default face, and the layout asks the font database for its
/// default (`FontDb::resolve("")`, `FontDb::default_family`).
pub(crate) fn run_font(cx: &Cx<'_, '_>, at: &SheetRef, ix: u32) -> String {
    let cell = row_cell("Character", ix, "Font");
    let font = face_name(cx, at, &cell);
    if font.is_empty() && holds_marker(cx, at, &cell) {
        return face_name(cx, &SheetRef::Style(0), &cell);
    }
    font
}

/// Whether the cell, found by inheritance, holds the theme marker and so no value of its own.
fn holds_marker(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> bool {
    cx.res.resolve_or_root(at, addr).and_then(|found| found.value.cell?.value.as_ref()).is_some_and(|value| value.reading() == Reading::Themed)
}

/// Runs `read` with a [`FaceReader`] of `doc`. The theme's answers are kept for as long as the reader lives, so many reads share them; the steps
/// `calc` may spend on them are the renderer's own bound for a frame.
pub fn with_face_reader<R>(doc: &Document, read: impl FnOnce(&FaceReader<'_, '_, '_>) -> R) -> R {
    let mut ctx = eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    read(&FaceReader { cx: &cx })
}

/// [`with_face_reader`] for a walk of many shapes of a drawing by at most `readers` readers at once: with `steps` for the cells that are the theme's and as many for those with no saved value, and with
/// its part of the memory that one reading may hold.
pub fn with_face_reader_among<R>(doc: &Document, readers: usize, steps: u64, read: impl FnOnce(&FaceReader<'_, '_, '_>) -> R) -> R {
    let allowed = Allowance::of_one_among(readers, steps);
    let mut ctx = allowed.themed_ctx();
    let cx = Cx::new(doc, &mut ctx).with(allowed);
    read(&FaceReader { cx: &cx })
}
