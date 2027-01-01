//! What a pattern looks like on a shape: a drawing of one page that a list of patterns shows.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, Document, Page, SharedVec, Sheet, SheetRef};

use super::{Reader, eval_ctx};
use crate::Session;
use crate::draw::pen::edit::add_drawn_shape_above;
use crate::draw::pen::{self, Settings, Tool};
use crate::formatting::{Paint, PatternMaster, Rgb, ShapeFormat, format_shapes, resolved_number};
use crate::session::DocId;
use crate::stencil::{Pattern, document_stencil, length};

/// The page of a sample.
const SAMPLE_PAGE: u32 = 1;

/// How many tiles of a fill pattern stand side by side on its sample, and the least and the most inches of paper that the longer side of the sample is.
const TILES_SHOWN: f64 = 2.25;
const SIDES: (f64, f64) = (0.25, 40.0);

/// The thickness in points of the line that shows a line pattern, which has the height of the line, and of the one that shows a line end.
const PATTERN_POINTS: f64 = 5.0;
const END_POINTS: f64 = 2.0;

/// The size class of the line end shown: the largest.
const END_SIZE: u8 = 6;

/// The part of the sample that a line runs over before the line end shown, whose drawing may reach past the end of the line.
const LINE_SHARE: f64 = 0.7;

/// A drawing that shows a pattern on a shape.
pub struct PatternSample {
    pub document: Document,
    pub page: u32,
    /// The size of the page, in inches.
    pub width: f64,
    pub height: f64,
}

impl Session {
    /// What the pattern `master` (its `ID`) of the stencil `stencil`, `document` or an open stencil file, looks like on a shape on paper of `width` by `height` inches: a rectangle filled with
    /// it, a line in `ink` drawn with it, or a line in `ink` that ends in it. The paper of a fill keeps its proportions and shows two copies of the tile. `None` for a master that is no pattern
    /// or is not there.
    pub fn pattern_sample(&self, stencil: &str, master: u32, (width, height): (f64, f64), ink: Rgb) -> Option<PatternSample> {
        if stencil == document_stencil::ID {
            return sample(&*self.document_of(&DocId::Drawing)?, master, (width, height), ink);
        }
        let opened = self.stencils().get(stencil)?;
        let entry = opened.find(&master.to_string())?;
        let (from, position) = opened.source(entry).ok()?;
        let id = from.masters.get(position)?.id;
        sample(&from, id, (width, height), ink)
    }
}

/// The longer side of the tile of the fill pattern `master`, in inches of paper under the master's own scale.
fn tile_side(doc: &Document, master: u32) -> f64 {
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    let number = |name: &str| {
        let found = resolved_number(&reader, &SheetRef::Master(master), &CellAddr::direct(name));
        found.filter(|n| n.is_finite() && *n > 0.0)
    };
    let scale = number("PageScale").unwrap_or(1.0) / number("DrawingScale").unwrap_or(1.0);
    let side = number("PageWidth").unwrap_or(0.0).max(number("PageHeight").unwrap_or(0.0)) * scale;
    if side.is_finite() { side } else { 0.0 }
}

fn sample(doc: &Document, master: u32, (width, height): (f64, f64), ink: Rgb) -> Option<PatternSample> {
    let pattern = doc.master(master)?.pattern_flags.and_then(Pattern::of_flags)?;
    let longer = width.max(height);
    if !(longer.is_finite() && width > 0.0 && height > 0.0) {
        return None;
    }
    let (width, height) = match pattern {
        Pattern::Fill { .. } => {
            let k = (tile_side(doc, master) * TILES_SHOWN).clamp(SIDES.0, SIDES.1) / longer;
            (width * k, height * k)
        }
        _ => (width, height),
    };
    let mut sheet = Sheet::default();
    for (name, value) in [("PageWidth", width), ("PageHeight", height), ("PageScale", 1.0), ("DrawingScale", 1.0)] {
        sheet.cells.insert(CellName::new(name), length(value));
    }
    let mut page = Page::new(SAMPLE_PAGE, "Pattern");
    page.sheet = Arc::new(sheet);
    let mut document = doc.clone();
    document.pages = SharedVec::from_vec(vec![Arc::new(page)]);
    let held = Some(PatternMaster::Held(master));
    let line = |weight: f64| ShapeFormat { line: Some(Paint::Colour(ink)), weight: Some(weight), ..ShapeFormat::default() };
    let level = |to: f64| [(0.0, height / 2.0), (to, height / 2.0)];
    let (tool, points, format) = match pattern {
        Pattern::Fill { .. } => {
            let format = ShapeFormat { line: Some(Paint::None), fill_pattern_master: held, ..ShapeFormat::default() };
            (Tool::Rectangle, [(0.0, 0.0), (width, height)], format)
        }
        Pattern::Line { .. } => (Tool::Line, level(width), ShapeFormat { line_pattern_master: held, ..line(PATTERN_POINTS) }),
        Pattern::End { .. } => {
            (Tool::Line, level(width * LINE_SHARE), ShapeFormat { end_arrow_master: held, end_arrow_size: Some(END_SIZE), ..line(END_POINTS) })
        }
    };
    let drawn = pen::draw(tool, &points, &Settings::default()).ok()?;
    let made = add_drawn_shape_above(&mut document, SAMPLE_PAGE, tool, &drawn, 0).ok()?;
    format_shapes(&mut document, SAMPLE_PAGE, &[made.id], &format).ok()?;
    Some(PatternSample { document, page: SAMPLE_PAGE, width, height })
}
