//! Putting on a page what a paste read from another program (`crate::external`). One edit: a refusal leaves the document as it was.
//!
//! Our rule. *Place.* At the place asked, the middle of what is pasted goes there; with none, to the middle of the page, and a further paste of the
//! same content a step right and down of where the paste before put it (the step: 3% of the page's longer side). A picture is as big as Insert, Pictures
//! makes it. Text is a text box as wide as its words with the block's margins, at most eight inches or four fifths of the page, and tall enough for its lines; lines past
//! that width break there. The shapes of an SVG keep their size on paper on a page of any drawing scale. Several pictures of a list of files step by it each. Every shape is new, on the active layers, in front, takes the page's theme as a drawn text box does, and an Auto Size page grows.

mod into_shape;
mod text_size;
pub(crate) mod words;

pub(crate) use into_shape::text_targets;

use diacraft_doc::{Document, Owner, SheetRef};

use crate::draw::pictures::{self, Where};
use crate::draw::{Clipboard, PasteRoute, Pasted, Placement, Problem};
use crate::external::{Content, External, Picture, Span};

/// The width of a letter, a line's height and the margins of a text box, in inches, as a rough measure of pasted text.
const LETTER: f64 = 0.09;
const LINE: f64 = 0.2;
const MARGIN: f64 = 0.1;
const MOST_WIDTH: f64 = 8.0;

/// The size in points of the letters that [`box_of`] is measured for, and the most that larger pasted letters make the box wider and taller.
const LETTER_POINTS: f64 = 12.0;
const MOST_LETTER_GROWTH: f64 = 8.0;

/// One shape more: the highest id given so far and the pasted list.
struct Made {
    ids: Vec<u32>,
    highest: u32,
    notes: Vec<String>,
}

/// How many times larger than a text box's own letters the largest of the pasted ones are, at least 1.
fn growth(spans: &[Span]) -> f64 {
    let largest = spans.iter().filter_map(|span| span.format.size).fold(LETTER_POINTS, f64::max);
    (largest / LETTER_POINTS).min(MOST_LETTER_GROWTH)
}

/// The size in paper inches of a text box for `text` on a page `page_width` by `page_height`, its letters `scale` times those of a text box.
fn box_of(text: &str, page_width: f64, page_height: f64, scale: f64) -> (f64, f64) {
    let longest = text.lines().map(|line| line.chars().count()).max().unwrap_or(0);
    let width = width_of(longest, page_width, scale);
    let letters = letters_across(width, scale);
    let lines: usize = text.split('\n').map(|line| line.chars().count().div_ceil(letters).max(1)).sum();
    (width, height_of(lines, page_height, scale))
}

/// The width of a text box whose longest line has `longest` letters.
#[expect(clippy::cast_precision_loss, reason = "a text holds at most MAX_TEXT_CHARS characters, exact in f64")]
fn width_of(longest: usize, page_width: f64, scale: f64) -> f64 {
    let widest = (0.8 * page_width).clamp(1.0, MOST_WIDTH);
    (longest as f64 * LETTER * scale + MARGIN).clamp(1.0, widest)
}

/// How many letters a line of a text box `width` wide takes.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the letters of a line are 1 to 87")]
fn letters_across(width: f64, scale: f64) -> usize {
    ((width - MARGIN) / (LETTER * scale)).max(1.0).floor() as usize
}

/// The height of a text box of `lines` lines.
#[expect(clippy::cast_precision_loss, reason = "a text holds at most MAX_TEXT_CHARS lines, exact in f64")]
fn height_of(lines: usize, page_height: f64, scale: f64) -> f64 {
    (lines as f64 * LINE * scale + MARGIN).clamp(crate::stencil::TEXT_BOX_HEIGHT, (0.8 * page_height).max(crate::stencil::TEXT_BOX_HEIGHT))
}

/// Writes the measured size of the text box `id` on `page`, keeping its middle and settling what reads them.
fn size_text_box(doc: &mut Document, page: u32, id: u32, width: f64, height: f64) -> Result<(), Problem> {
    let before = doc.clone();
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::failed("the shape went away"))?;
    let sheet = SheetRef::Shape(at);
    crate::draw::write_length(doc, &sheet, "Width", width)?;
    crate::draw::write_length(doc, &sheet, "Height", height)?;
    crate::draw::settle(doc, &before, page, &[id], &[])
}

/// Where a paste of another program's content goes, in paper inches: at `at`, else a step right and down of `last`, where the paste before put the same content, else the middle of the page.
pub(crate) fn external_centre(doc: &Document, page: u32, at: Option<(f64, f64)>, last: Option<(f64, f64)>) -> Result<(f64, f64), Problem> {
    crate::draw::require_page(doc, page)?;
    match (at, last) {
        (Some((x, y)), _) => Ok((crate::draw::checked("x", x)?, crate::draw::checked("y", y)?)),
        (None, Some((x, y))) => {
            let step = paper_step(doc, page);
            Ok((crate::draw::checked("x", x + step)?, crate::draw::checked("y", y - step)?))
        }
        (None, None) => middle(doc, page),
    }
}

/// The middle of the page.
fn middle(doc: &Document, page: u32) -> Result<(f64, f64), Problem> {
    let setup = crate::draw::read_setup(doc, page)?;
    Ok((setup.width / 2.0, setup.height / 2.0))
}

/// The page's paste step (3 % of the page's longer side, right and down alike) in paper inches.
pub fn paper_step(doc: &Document, page: u32) -> f64 {
    crate::draw::paste_step(doc, page) / crate::draw::units_per_inch(doc, page)
}

/// Inserts `external` on `page` centred at `centre` (paper inches, [`external_centre`]). New ids are above `above`. A picture or text box made of it follows the page's theme
/// with `follow` (Apply Theme to New Shapes).
#[expect(clippy::cast_precision_loss, reason = "a pasted list holds at most MAX_FILES (64) pictures, exact in f64")]
pub(crate) fn insert(doc: &mut Document, page: u32, external: &External, centre: (f64, f64), above: u32, follow: bool) -> Result<Pasted, Problem> {
    crate::draw::require_page(doc, page)?;
    let mut made = Made { ids: Vec::new(), highest: above, notes: Vec::new() };
    match &external.content {
        Content::Picture(picture) => insert_picture(doc, page, picture, centre, &mut made, follow)?,
        Content::Files(files) => {
            let step = paper_step(doc, page);
            for (at, file) in files.pictures.iter().enumerate() {
                let offset = at as f64 * step;
                insert_picture(doc, page, &file.picture, (centre.0 + offset, centre.1 - offset), &mut made, follow)?;
            }
        }
        Content::Text(text) => insert_text(doc, page, crate::draw::Words { text, spans: &external.formats }, centre, &mut made, follow)?,
        Content::Shapes(fragment) => return insert_shapes(doc, page, fragment, centre, &made, &external.notes),
    }
    let created = made.ids.len();
    let mut notes = external.notes.clone();
    notes.extend(made.notes);
    Ok(Pasted { ids: made.ids, created, highest: made.highest, notes })
}

/// The shapes of an SVG, whose drawing units are inches, pasted as a copy of another drawing's with the middle of their box at `centre` (paper inches), and
/// resized as one to the page's drawing scale, so that they keep their size on paper. A model that says a scale of its own (a scaled draw.io page's) is
/// pasted as a copy of a page at that scale is.
fn insert_shapes(doc: &mut Document, page: u32, fragment: &[u8], centre: (f64, f64), made: &Made, notes: &[String]) -> Result<Pasted, Problem> {
    let reservation = crate::memory::reserve_read_brief();
    let limits =
        diacraft_native::Limits { max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET), ..diacraft_native::fragment::limits() };
    let copy = Clipboard::from_fragment(fragment, &limits)?;
    let k = crate::draw::read_setup(doc, page)?.units_per_inch;
    let (x, y) = (crate::draw::checked("x", centre.0 * k)?, crate::draw::checked("y", centre.1 * k)?);
    let scaled = crate::draw::clipboard::says_a_scale(&copy);
    let route = if scaled { PasteRoute::Paste } else { PasteRoute::PasteAsHeld };
    let mut pasted = crate::draw::paste_shapes(doc, page, &copy, Placement::CenterAt(x, y), made.highest, route)?;
    if !scaled && (k - 1.0).abs() > f64::EPSILON {
        let (left, bottom, right, top) = copy.bounds();
        let (width, height) = ((right - left) * k, (top - bottom) * k);
        crate::draw::resize_shapes(doc, page, &pasted.ids, (x - width / 2.0, y - height / 2.0, width, height))?;
    }
    crate::draw::fit_page(doc, page, &pasted.ids)?;
    pasted.notes.splice(0..0, notes.iter().cloned());
    Ok(pasted)
}

fn insert_picture(doc: &mut Document, page: u32, picture: &Picture, centre: (f64, f64), made: &mut Made, follow: bool) -> Result<(), Problem> {
    let place = Where { centre: Some(centre), ..Where::default() };
    let inserted = pictures::insert_picture(doc, page, &picture.info, picture.bytes.clone(), &place, made.highest)?;
    crate::theme::new_shapes(doc, page, &[inserted.id], follow)?;
    let (_fitted, notes) = crate::draw::container::arrive_made(doc, page, &[inserted.id], crate::snap::DEFAULT_ZOOM)?;
    made.notes.extend(notes);
    made.highest = inserted.id;
    made.ids.push(inserted.id);
    Ok(())
}

fn insert_text(
    doc: &mut Document,
    page: u32,
    words: crate::draw::Words<'_>,
    (x, y): (f64, f64),
    made: &mut Made,
    follow: bool,
) -> Result<(), Problem> {
    let setup = crate::draw::read_setup(doc, page)?;
    let k = setup.units_per_inch;
    let (width, height) = box_of(words.text, setup.width, setup.height, growth(words.spans));
    let info = crate::draw::add_text_box_above(doc, page, (x * k, y * k), (width * k, height * k), words.text, made.highest, false)?;
    // As a text box the person draws (`text.box`).
    crate::theme::new_shapes(doc, page, &[info.id], follow)?;
    if !words.spans.is_empty()
        && let Some(at) = doc.find_shape(Owner::Page(page), info.id)
    {
        crate::draw::put_words(doc, page, &[at], words)?;
    }
    if let Some((width, height)) = text_size::measured_box(doc, page, info.id, &setup) {
        size_text_box(doc, page, info.id, width, height)?;
    }
    crate::draw::layers::join_active(doc, page, info.id)?;
    crate::draw::fit_page(doc, page, &[info.id])?;
    let (_fitted, notes) = crate::draw::container::arrive_made(doc, page, &[info.id], crate::snap::DEFAULT_ZOOM)?;
    made.notes.extend(notes);
    made.highest = info.id;
    made.ids.push(info.id);
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/copy/external/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/copy/external/kani_proofs.rs"]
mod kani_proofs;
