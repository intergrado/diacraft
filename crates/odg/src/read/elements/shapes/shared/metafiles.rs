//! How much of each metafile and SVG a read has met DiaCraft draws: a part is parsed once, however many frames name it, and a read parses only so much.

use crate::read::{ITEM_BYTES, Reader, cost};

use super::PLACE;

use diacraft_metafile::{Drawn, parse};
use diacraft_svg::read::{Limits as SvgLimits, read};

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The most metafiles and SVGs a read parses to choose among a frame's pictures, and the most that the metafiles' display lists and the SVGs' bytes may add up to. Past either, a frame keeps the
/// picture it has chosen by then.
const MOST_PARSED: u32 = 128;
const MOST_HELD: u64 = 256 * 1024 * 1024;

/// The metafiles and SVGs of a read.
#[derive(Default)]
pub(in crate::read) struct Metafiles {
    parts: RefCell<HashMap<String, Drawable>>,
    parsed: Cell<u32>,
    held: Cell<u64>,
}

/// How much of a picture DiaCraft draws; a later variant is more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::read::elements::shapes) enum Drawable {
    /// No picture comes out of it: a placeholder draws.
    Nothing,
    /// A metafile that draws with something left out. (An SVG draws whole or not at all.)
    InPart,
    Whole,
}

impl Metafiles {
    /// What is drawn of the metafile `bytes`, or of the SVG (`svg`), the part `name`'s when it is one; `None` once the read has parsed its share.
    pub(in crate::read::elements::shapes) fn drawable(&self, r: &mut Reader, name: Option<&str>, bytes: &[u8], svg: bool) -> Option<Drawable> {
        if let Some(told) = name.and_then(|name| self.parts.borrow().get(name).copied()) {
            return Some(told);
        }
        if self.parsed.get() >= MOST_PARSED || self.held.get() >= MOST_HELD {
            return None;
        }
        self.parsed.set(self.parsed.get().saturating_add(1));
        r.report.work.scanned_bytes = r.report.work.scanned_bytes.saturating_add(bytes.len() as u64);
        let (told, held) = if svg { of_svg(bytes) } else { of_metafile(bytes) };
        self.held.set(self.held.get().saturating_add(held));
        if let Some(name) = name {
            r.holds_for_later(PLACE.saturating_add(cost::text(name.len()).div_ceil(ITEM_BYTES)));
            self.parts.borrow_mut().insert(name.to_owned(), told);
        }
        Some(told)
    }
}

/// What is drawn of the metafile `bytes`, and the size of its display list.
fn of_metafile(bytes: &[u8]) -> (Drawable, u64) {
    match catch_unwind(AssertUnwindSafe(|| parse(bytes))) {
        Ok(Ok(picture)) => {
            // A symbol font is in no drawing and in no font of ours: without it the letters are not drawn.
            let symbols = picture.items.iter().any(|item| matches!(&item.drawn, Drawn::Text(text) if text.font.symbol));
            (if picture.report.is_empty() && !symbols { Drawable::Whole } else { Drawable::InPart }, picture.cost())
        }
        Ok(Err(_)) | Err(_) => (Drawable::Nothing, 0),
    }
}

/// Whether the SVG `bytes` is drawn, and its size. The judge is the SVG reader as Insert, Pictures asks it: a picture it refuses, and one of which it leaves something out, is not drawn.
fn of_svg(bytes: &[u8]) -> (Drawable, u64) {
    let drawn = catch_unwind(AssertUnwindSafe(|| read(bytes, &SvgLimits::default()).is_ok())).unwrap_or(false);
    (if drawn { Drawable::Whole } else { Drawable::Nothing }, bytes.len() as u64)
}
