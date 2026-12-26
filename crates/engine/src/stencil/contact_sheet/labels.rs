//! The name under a tile: centred, two lines at most, cut with an ellipsis, in the renderer's own text.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use diacraft_render::{Rendered, Renderer, View};
use diacraft_text::{BlockFormat, CharFormat, Laid, ParaFormat, Run, lay_out};
use kurbo::Affine;

use super::grid::{NAME_LINES, NAME_PER_TILE};

/// The most characters of a name that are laid out: far more than two lines hold.
const MAX_NAME_CHARS: usize = 256;

/// The pixels to the inch of a picture at scale 1.
pub(super) const PPI: f64 = 96.0;

/// The space at each side of a name as a share of the tile's width.
const SIDE: u32 = 32;

/// The box of a name, in pixels, and the pixels to the inch of the picture.
#[derive(Clone, Copy)]
pub(super) struct Room {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) ppi: f64,
}

/// The block a name is laid out in, in paper inches.
#[derive(Clone, Copy)]
struct Block {
    width: f64,
    size: f64,
    height: f64,
}

/// The picture of `name` set in the room under a tile of `room.width` pixels, on nothing; `None` for a name with no characters.
pub(super) fn picture(renderer: &mut Renderer, doc: &Document, name: &str, room: Room) -> Option<Rendered> {
    let inset = room.width / SIDE;
    let width = f64::from(room.width.saturating_sub(inset.saturating_mul(2))) / room.ppi;
    let size = f64::from(room.width) * NAME_PER_TILE / room.ppi;
    let text: String = name.chars().take(MAX_NAME_CHARS).collect();
    let block = Block { width, size, height: f64::from(room.height) / room.ppi };
    let laid = fitted(renderer.fonts(), &text, block)?;
    let to_px = Affine::new([room.ppi, 0.0, 0.0, -room.ppi, f64::from(inset), f64::from(room.height)]);
    Some(renderer.render_text(doc, &laid, &View { to_px, width: room.width, height: room.height }))
}

/// `text` laid out in `block`, cut to the most of it that fits two lines with an ellipsis where it is cut.
fn fitted(fonts: &FontDb, text: &str, block: Block) -> Option<Laid> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let whole = set(fonts, text, block);
    if fits(&whole, block.width) {
        return Some(whole);
    }
    let cut = |count: usize| {
        let head: String = text.chars().take(count).collect();
        set(fonts, &format!("{}\u{2026}", head.trim_end()), block)
    };
    // The longest head that fits, by halving: a longer head takes no fewer lines.
    let (mut fitting, mut over) = (0, text.chars().count());
    while over - fitting > 1 {
        let middle = fitting + (over - fitting) / 2;
        if fits(&cut(middle), block.width) {
            fitting = middle;
        } else {
            over = middle;
        }
    }
    Some(cut(fitting))
}

fn fits(laid: &Laid, width: f64) -> bool {
    laid.lines.len() <= usize::from(NAME_LINES) && laid.lines.iter().all(|line| line.width <= width + 1.0e-9)
}

fn set(fonts: &FontDb, text: &str, block: Block) -> Laid {
    let chars = Arc::new(CharFormat { size: block.size, ..CharFormat::default() });
    let runs = [Run::new(text, chars, Arc::new(ParaFormat { halign: 1, ..ParaFormat::default() }))];
    let format = BlockFormat { vertical_align: 0, height: Some(block.height), ..BlockFormat::default() };
    lay_out(&runs, &format, Some(block.width), fonts)
}
