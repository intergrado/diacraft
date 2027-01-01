//! The pictures of the grid's rows. A row is one picture, drawn from the face's outlines; it is kept, and the oldest is let go.

use std::collections::{HashMap, VecDeque};

use diacraft_fonts::Face;
use diacraft_render::{Rendered, glyph_sheet};
use egui::{ColorImage, Context, TextureHandle, TextureOptions};

use super::subset::Subset;

/// The most pictures kept.
const MAX_SHEETS: usize = 200;

/// What tells one row's picture from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct SheetKey {
    /// The face read.
    pub(super) face: u64,
    /// A set and a block may start at the same character and draw it in other faces.
    pub(super) subset: Subset,
    /// The first character of the row.
    pub(super) first: char,
    /// The number of cells.
    pub(super) cells: usize,
    /// The side of a cell, in pixels.
    pub(super) side: u32,
    /// The letters, in pixels to the em.
    pub(super) letter: u32,
}

/// The pictures kept.
pub(super) struct Sheets {
    pictures: HashMap<SheetKey, TextureHandle>,
    /// The keys, the oldest first.
    order: VecDeque<SheetKey>,
}

impl Sheets {
    pub(super) fn new() -> Sheets {
        Sheets { pictures: HashMap::new(), order: VecDeque::new() }
    }

    /// The picture of the row `key`; `cells` is asked only when the picture has to be drawn. `None` when the row cannot be drawn.
    pub(super) fn get(&mut self, ctx: &Context, key: SheetKey, cells: impl FnOnce() -> Vec<(char, Face)>) -> Option<TextureHandle> {
        if let Some(kept) = self.pictures.get(&key) {
            return Some(kept.clone());
        }
        let image = white(glyph_sheet(&cells(), key.side, f64::from(key.letter)))?;
        let handle = ctx.load_texture("symbol_row", image, TextureOptions::LINEAR);
        while self.order.len() >= MAX_SHEETS {
            let Some(oldest) = self.order.pop_front() else { break };
            self.pictures.remove(&oldest);
        }
        self.order.push_back(key);
        self.pictures.insert(key, handle.clone());
        Some(handle)
    }
}

/// The sheet's black letters made white, so that a tint gives them a color of the theme: one picture serves light and dark.
fn white(sheet: Rendered) -> Option<ColorImage> {
    let size = [usize::try_from(sheet.width).ok()?, usize::try_from(sheet.height).ok()?];
    let mut pixels = sheet.rgba_premul;
    if size[0] == 0 || size[1] == 0 || pixels.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    for [r, g, b, a] in pixels.as_chunks_mut::<4>().0 {
        (*r, *g, *b) = (*a, *a, *a);
    }
    Some(ColorImage::from_rgba_premultiplied(size, &pixels))
}
