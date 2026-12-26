//! `page.picture`: a page as a PNG in base64, with its size, for a program that must look at what it drew. It draws what `file.export` draws in a PNG, on white
//! paper. No file is written and none is read, no window is needed, and nothing in the drawing changes.

use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_color::Rgba;
use diacraft_doc::{Document, Page};
use diacraft_render::export::{export_limits, export_png_within};
use diacraft_render::{Limits, SkipKind, Skipped, page_paper_size};
use serde_json::{Value, json};

use crate::cmd::file::{export_page, export_renderer, skipped_json};
use crate::cmd::params::optional_whole;
use crate::cmd::{CommandSpec, has_document};
use crate::error::{bad, export_failed, failed};
use crate::{Result, Session};

/// The command's id.
const ID: &str = "page.picture";

/// The shortest longer side of a picture, in pixels.
const MIN_SIDE: u32 = 32;

/// The longest longer side of a picture, in pixels.
const MAX_SIDE: u32 = 4_096;

/// The longer side of a picture, in pixels, when `max_side` is left out.
const DEFAULT_SIDE: u32 = 1_024;

/// The most bytes of a PNG that are sent: 4 MiB.
const MOST_BYTES: usize = 4 * 1024 * 1024;

/// The time the drawing of a page may take. The app answers a request within 60 seconds or not at all, so a picture stops well inside that.
const PAGE_TIME: Duration = Duration::from_secs(20);

/// The part of [`PAGE_TIME`] that the layout of text may take, and that of the labels of placeholders.
const TEXT_TIME: Duration = Duration::from_secs(10);

/// The most steps down that [`scale_for`] takes; one is the most that a rounding has needed.
const SCALE_STEPS: u32 = 8;

/// A picture of a page, as the command answers it.
struct Picture {
    width: u32,
    height: u32,
    png: Vec<u8>,
    skipped: Vec<Skipped>,
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "page.picture",
        "Page Picture",
        [],
        None,
        "page: whole number, optional, the id of a page of the active document, as document.inspect lists it, a background page too (default: the first page that is not a background); \
         max_side: whole number from 32 to 4096, optional (default 1024), the length in pixels of the longer side of the picture. The answer holds the PNG in base64, and a program \
         over MCP uses the tool page_picture, which hands over the picture itself",
        has_document,
        page_picture
    )]
}

/// → `{page: {id, name}, width, height, bytes, skipped, png}`: the picture's size in pixels, the PNG's size in bytes, what the drawing left out or drew by a stand-in as `file.export` lists
/// it, and the PNG in base64 (the standard alphabet, padded, no line breaks). A query: no undo step, no unsaved mark, no line in the journal, no file. It is refused inside a batch, whose
/// answers would add up.
fn page_picture(s: &mut Session, p: &Value) -> Result<Value> {
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let max_side = max_side_of(p)?;
    let page = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let page = export_page(ID, doc, page)?;
    let made = picture(doc, page, max_side, MOST_BYTES, picture_limits())?;
    Ok(json!({
        "page": { "id": page.id, "name": page.name },
        "width": made.width,
        "height": made.height,
        "bytes": made.png.len(),
        "skipped": skipped_json(&made.skipped),
        "png": STANDARD.encode(&made.png),
    }))
}

/// `max_side`, or [`DEFAULT_SIDE`] when it is left out: a whole number from [`MIN_SIDE`] to [`MAX_SIDE`]. Any other value is refused with the same words.
fn max_side_of(p: &Value) -> Result<u32> {
    let words = || bad(ID, format!("`max_side` must be a whole number from {MIN_SIDE} to {MAX_SIDE}"));
    let side = optional_whole(p, "max_side", ID).map_err(|_| words())?.unwrap_or(DEFAULT_SIDE);
    if (MIN_SIDE..=MAX_SIDE).contains(&side) { Ok(side) } else { Err(words()) }
}

/// What drawing a picture may spend: the counts of an export, and [`PAGE_TIME`] with [`TEXT_TIME`] of it for text.
fn picture_limits() -> Limits {
    Limits { frame_time: Some(PAGE_TIME), text_time: Some(TEXT_TIME), label_time: Some(TEXT_TIME), ..export_limits() }
}

/// Pixels to the inch at which a page of `width` by `height` inches is `max_side` pixels on its longer side, rounded up as the view of a page rounds it, with no side longer. `None` for a
/// size that is no positive finite number, or that no finite number of pixels to the inch makes that long.
fn scale_for(width: f64, height: f64, max_side: u32) -> Option<f64> {
    if !(width.is_finite() && width > 0.0 && height.is_finite() && height > 0.0 && max_side > 0) {
        return None;
    }
    let longer = width.max(height);
    let mut scale = f64::from(max_side) / longer;
    // The quotient, multiplied by the side again, can round up to one pixel past `max_side`: the next number down is then taken.
    for _ in 0..SCALE_STEPS {
        if !(scale.is_finite() && scale > 0.0) {
            return None;
        }
        if (longer * scale).ceil() <= f64::from(max_side) {
            return Some(scale);
        }
        scale = scale.next_down();
    }
    None
}

/// `page` of `doc` drawn on white paper so that its longer side is `max_side` pixels, within `limits`. It is refused when the page has no size, when drawing it passed a time limit, and
/// when the PNG is over `most_bytes`: no part of a picture is sent.
fn picture(doc: &Document, page: &Page, max_side: u32, most_bytes: usize, limits: Limits) -> Result<Picture> {
    let no_size = || failed(ID, "the page has no size, so there is nothing to draw");
    let (width, height) = page_paper_size(doc, page.id).ok_or_else(no_size)?;
    let px_per_inch = scale_for(width, height, max_side).ok_or_else(no_size)?;
    let mut renderer = export_renderer();
    renderer.set_paper(Some(Rgba::WHITE));
    let made = export_png_within(&mut renderer, doc, page.id, px_per_inch, limits).map_err(|e| export_failed(ID, &e, || e.to_string()))?;
    if made.skipped.iter().any(|s| matches!(s.kind, SkipKind::FrameBudget | SkipKind::TextBudget)) {
        return Err(failed(ID, format!("the page takes longer than {} seconds to draw", PAGE_TIME.as_secs())));
    }
    if made.bytes.len() > most_bytes {
        let (found, most) = (size_words(made.bytes.len()), size_words(most_bytes));
        return Err(failed(ID, format!("the picture is {found}, and at most {most} are sent: ask for a smaller `max_side`")));
    }
    Ok(Picture { width: made.width, height: made.height, png: made.bytes, skipped: made.skipped })
}

/// `bytes` in the unit that suits it, rounded up to a tenth, so that a picture over the limit is never said to be as large as the limit.
fn size_words(bytes: usize) -> String {
    for (unit, name) in [(1024 * 1024, "MiB"), (1024, "KiB")] {
        if bytes >= unit {
            let tenths = bytes.saturating_mul(10).div_ceil(unit);
            return match tenths % 10 {
                0 => format!("{} {name}", tenths / 10),
                rest => format!("{}.{rest} {name}", tenths / 10),
            };
        }
    }
    format!("{bytes} bytes")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/page/picture/tests.rs"]
mod tests;
