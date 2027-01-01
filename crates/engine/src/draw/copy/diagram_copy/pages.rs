//! A page's size, scale and background (M-OUT-PAGE), and which page is the colour page a draw.io `background` made (backwards).

use diacraft_doc::{CellAddr, Document, Owner, Page, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::write::share;
use diacraft_mxfile::{COLOUR_PAGE_NAMES, PRINT_PAPER_ROW, PRINT_SCALE_ROW, PaperScale};
use diacraft_render::limits::MAX_BACKGROUNDS;

use super::outline;
use super::shape::{paint, user_text};
use crate::draw::read::Reader;

/// Positions and sizes within this, in inches, are the same.
const NEAR: f64 = 0.01;

/// The most rows of outlines that looking for a plain color page reads.
const MOST_ROWS: usize = 10_000;

/// A page's size in drawing units and its scale.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sheet {
    pub width: f64,
    pub height: f64,
    /// `DrawingScale` over `PageScale`, within 0.001 to 1,000.
    pub scale: f64,
    /// Whether the page's own scale could not be used, and 1 is written.
    pub scale_lost: bool,
    /// What a size on paper is in the px of the written page.
    pub paper: PaperScale,
    /// The sizes on paper are written times `scale`: a drawing scale, and not draw.io's print scale.
    pub scaled: bool,
}

/// The size and scale of page `page`.
pub(super) fn sheet(reader: &Reader<'_>, page: u32) -> Sheet {
    let at = SheetRef::Page(page);
    let cell = |name: &str, absent: f64| {
        if reader.is_set(&at, &CellAddr::direct(name)) { reader.number(&at, name) } else { absent }
    };
    let positive = |n: f64, absent: f64| if n.is_finite() && n > 0.0 { n } else { absent };
    let width = positive(cell("PageWidth", 8.5), 8.5);
    let height = positive(cell("PageHeight", 11.0), 11.0);
    let (drawing, paper) = (cell("DrawingScale", 1.0), cell("PageScale", 1.0));
    let scale = drawing / paper;
    let kept = scale.is_finite() && (0.001..=1000.0).contains(&scale) && drawing > 0.0 && paper > 0.0;
    let scale = if kept { scale } else { 1.0 };
    let written = share(scale);
    let row = |name: &str| user_text(reader, &at, name);
    // A drawing may hold the print scale of its `.drawio` file as the page's scale, with the row that says so and none of the paper: nothing is written times it.
    let of_a_print = row(PRINT_PAPER_ROW).is_none() && row(PRINT_SCALE_ROW).is_some_and(|held| held == written);
    let scaled = written != "1" && !of_a_print;
    let paper = if scaled { PaperScale::as_written(scale) } else { PaperScale::default() };
    Sheet { width, height, scale, scale_lost: !kept, paper, scaled }
}

/// The colour of `page` when it is exactly what the import makes of a page colour: a background page named as a colour page is, "Background color" or its older spelling, with the number a second one has, that holds one rectangle with no text, the size of the
/// page and centred on it, filled and not see-through, with no line, and not to be selected. Such a page is not written; each page that names it gets its colour.
pub(super) fn colour_page(reader: &Reader<'_>, page: &Page, rows: &outline::RowBudget) -> Option<String> {
    if named_as_colour_page(&page.name) { page_colour(reader, page, rows) } else { None }
}

/// Whether `name` is one of [`COLOUR_PAGE_NAMES`], or one of them with the number a later colour page has in brackets, as "Background color (2)".
fn named_as_colour_page(name: &str) -> bool {
    COLOUR_PAGE_NAMES.iter().any(|&base| {
        name == base
            || name
                .strip_prefix(base)
                .and_then(|rest| rest.strip_prefix(" ("))
                .and_then(|rest| rest.strip_suffix(')'))
                .is_some_and(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
    })
}

/// [`colour_page`] of a background page of any name: the colour of one that shows nothing but its colour.
pub(super) fn page_colour(reader: &Reader<'_>, page: &Page, rows: &outline::RowBudget) -> Option<String> {
    if !page.background || page.shapes.len() != 1 {
        return None;
    }
    let shape = page.shapes.iter().next()?;
    if shape.del || shape.kind == ShapeType::Group || !shape.children.is_empty() {
        return None;
    }
    let at = ShapeRef { owner: Owner::Page(page.id), path: vec![0] };
    let sheet_of_shape = SheetRef::Shape(at.clone());
    let n = |name: &str| reader.number(&sheet_of_shape, name);
    if reader.is_one_d(&sheet_of_shape)
        || n("FillPattern") != 1.0
        // A see-through fill is not a page's colour, which is solid.
        || n("FillForegndTrans") != 0.0
        || n("LinePattern") != 0.0
        || n("LockSelect") != 1.0
        || n("FillGradientEnabled") != 0.0
        || n("Angle") != 0.0
        || !crate::draw::shown_parts_with(reader.worked(), &at).iter().all(|p| match p {
            diacraft_doc::TextPart::Chars(c) => c.is_empty(),
            diacraft_doc::TextPart::Fld { .. } => false,
            _ => true,
        })
    {
        return None;
    }
    let size = sheet(reader, page.id);
    let (w, h) = (n("Width"), n("Height"));
    let centre = reader.to_page(&at, (w / 2.0, h / 2.0));
    let near = |a: f64, b: f64| (a - b).abs() <= NEAR;
    if !(near(w, size.width) && near(h, size.height) && near(centre.0, size.width / 2.0) && near(centre.1, size.height / 2.0)) {
        return None;
    }
    let (sections, cut) = outline::shown(reader, &sheet_of_shape, rows);
    let [section] = sections.as_slice() else { return None };
    let box_size = Size::new(w, h);
    let steps = outline::walk(&section.rows, box_size)?;
    let keys = outline::named(section, &steps, box_size, n("Rounding"))?;
    if cut || section.no_fill || keys != [("rounded", "0".to_owned())] {
        return None;
    }
    paint(reader, &sheet_of_shape, "FillForegnd")
}

/// The color of the plain color page behind `page`, the nearest first.
pub(crate) fn background_colour(doc: &Document, page: u32) -> Option<String> {
    let reader = Reader::new(doc);
    let rows = outline::RowBudget::new(MOST_ROWS);
    doc.background_chain(page).into_iter().take(MAX_BACKGROUNDS).find_map(|back| page_colour(&reader, back, &rows))
}
