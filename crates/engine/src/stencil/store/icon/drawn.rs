//! A master drawn as the icon a file keeps for it: an `.ico` of one picture, 32 by 32.
//!
//! The master is put alone on the page of a copy of its drawing, its ink is found in a frame, and the frame is drawn again to fit the picture. The icon of a line pattern of dashes and dots
//! is not its one piece but the line it makes ([`LinePicture`]). The picture is a 32-bit bitmap with its 1-bit mask. The work is counted: a master with too many shapes, one that draws nothing and one past the limits of a frame or of a save has no icon. A frame's limits are
//! far under a window's, since the steps of themed and unsaved cells and the characters of text are not in its units of work: a save bounds them by the number of its frames.

mod line_rgba;

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_doc::{Document, Master, ShapeList, SharedVec};
use diacraft_render::export::unpremultiply;
use diacraft_render::{Limits, Rendered, Renderer, SkipKind, View, page_paper_size};
use kurbo::Affine;

use super::LinePicture;
use crate::master_window::{WINDOW_PAGE, bare, page_of};
use crate::stencil::contact_sheet::{Ink, fitted_view, ink_in, pixels, whole};
use line_rgba::line_rgba;

/// The side of the picture, in pixels.
const SIDE: u32 = 32;

/// The bytes of one row of the picture: 32 pixels of four.
const ROW: usize = 128;

/// The bytes of the bitmap: its header of 40, 32 rows of pixels and 32 rows of mask.
const BITMAP_BYTES: u32 = 40 + 32 * 128 + 32 * 4;

/// The margin left round the ink, in pixels.
const MARGIN: u32 = 1;

/// The longer side of a frame that looks for the ink, in pixels.
const LOOK_SIDE: f64 = 256.0;

/// The most frames that look for the ink: the first, and wider ones while the ink reaches an edge.
const MOST_LOOKS: usize = 4;

/// The frame first looked at for a master whose page sheet gives no size, in paper inches.
const NO_SIZE: (f64, f64) = (8.5, 11.0);

/// The most shapes, members counted, of a master that is drawn.
const MOST_SHAPES: usize = 2_000;

/// The most masters one save draws.
const MOST_MASTERS: usize = 4_096;

/// The most units of work (`Limits::max_work`) the frames of one save take: past them the masters left get no icon.
const MOST_WORK: u64 = 32_000_000;

/// The most frames one save draws: a master takes three, and more where its ink is far from its page.
const MOST_FRAMES: usize = 4_096;

/// The most frames of one save that may run out of the steps of their cells, or meet a fault, before no more are drawn.
const MOST_SPOILED: usize = 4;

/// The most steps of themed cells, and as many of cells with no saved value, that one frame takes.
const FRAME_CELL_STEPS: u64 = 25_000;

/// The most units of work one frame takes.
const FRAME_WORK: u64 = 200_000;

/// Draws the icons of the masters of one drawing.
pub(crate) struct IconMaker {
    canvas: Document,
    renderer: Renderer,
    masters: usize,
    frames: usize,
    spoiled: usize,
}

impl IconMaker {
    /// Draws the masters of `owner`, with its styles, themes, colours and faces.
    pub(crate) fn new(owner: &Document) -> IconMaker {
        let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
        renderer.set_paper(None);
        renderer.set_limits(frame_limits());
        IconMaker { canvas: bare(owner), renderer, masters: MOST_MASTERS, frames: MOST_FRAMES, spoiled: 0 }
    }

    /// The icon of `master` as the base64 text a file holds; `None` for a master that has nothing to draw or cannot be drawn within the limits.
    pub(crate) fn icon_of(&mut self, master: &Master) -> Option<String> {
        self.pixels_of(master).map(|rgba| STANDARD.encode(ico_of(&rgba)))
    }

    /// The pixels of the icon of `master`, 32 by 32 of red, green, blue and straight alpha, the rows from the top; `None` as [`IconMaker::icon_of`].
    pub(crate) fn pixels_of(&mut self, master: &Master) -> Option<Vec<u8>> {
        if self.spent() || self.masters == 0 || !drawable(&master.shapes) {
            return None;
        }
        self.masters -= 1;
        self.canvas.pages = SharedVec::from_vec(vec![Arc::new(page_of(master))]);
        let ink = self.ink()?;
        let frame = self.frame(&fitted_view(ink, (SIDE, SIDE), MARGIN, f64::MAX))?;
        // A line pattern is read only once its piece was drawn within the limits of a frame and counted in those of the save: a file's master is hostile, and the reading
        // of its cells has no allowance of its own.
        if let Some(picture) = self.line_picture(master) {
            return Some(line_rgba(&picture));
        }
        (frame.width == SIDE && frame.height == SIDE).then(|| unpremultiply(&frame.rgba_premul))
    }

    /// The picture of `master` where it is a line pattern of dashes and dots.
    fn line_picture(&mut self, master: &Master) -> Option<LinePicture> {
        master.pattern_flags?;
        self.canvas.masters = SharedVec::from_vec(vec![Arc::new(master.clone())]);
        let picture = LinePicture::of(&self.canvas, master.id);
        self.canvas.masters = SharedVec::new();
        picture
    }

    /// The box of what the master on the canvas draws, `(left, bottom, right, top)` in paper inches: found in a frame of the page with a margin, made wider while the ink reaches
    /// its edge, then looked at again closely.
    fn ink(&mut self) -> Option<(f64, f64, f64, f64)> {
        let (width, height) = page_paper_size(&self.canvas, WINDOW_PAGE).unwrap_or(NO_SIZE);
        let (mut left, mut bottom, mut wide, mut high) = (-width / 4.0, -height / 4.0, width * 1.5, height * 1.5);
        let mut found = None;
        for _ in 0..MOST_LOOKS {
            let (ink, pixel) = self.look((left, bottom, wide, high))?;
            if let Some(ink) = ink {
                found = Some((ink.paper, pixel));
                if !ink.at_edge {
                    break;
                }
            }
            (left, bottom, wide, high) = (left - wide, bottom - high, wide * 3.0, high * 3.0);
        }
        let ((left, bottom, right, top), pixel) = found?;
        let pad = 2.0 * pixel;
        let close = (left - pad, bottom - pad, right - left + 2.0 * pad, top - bottom + 2.0 * pad);
        Some(self.look(close)?.0.map_or((left, bottom, right, top), |ink| ink.paper))
    }

    /// A frame of the area `(left, bottom, wide, high)` in paper inches: where its ink is, and how many inches a pixel of it is.
    fn look(&mut self, (left, bottom, wide, high): (f64, f64, f64, f64)) -> Option<(Option<Ink>, f64)> {
        let ppi = LOOK_SIDE / wide.max(high);
        if !(ppi.is_finite() && ppi > 0.0) {
            return None;
        }
        let (columns, rows) = (pixels((wide * ppi).ceil()).max(1), pixels((high * ppi).ceil()).max(1));
        let to_px = Affine::new([ppi, 0.0, 0.0, -ppi, -left * ppi, (bottom + high) * ppi]);
        let frame = self.frame(&View { to_px, width: columns, height: rows })?;
        Some((ink_in(&frame.rgba_premul, frame.width, ppi, (left, bottom + high)), 1.0 / ppi))
    }

    /// The canvas drawn through `view`; `None` for a frame that was not drawn whole, and once the save's frames are spent.
    fn frame(&mut self, view: &View) -> Option<Rendered> {
        if self.spent() {
            return None;
        }
        self.frames -= 1;
        let rendered = self.renderer.render(&self.canvas, WINDOW_PAGE, view);
        let spoiled = |kind| matches!(kind, SkipKind::ThemeUnanswered | SkipKind::UnsavedUnanswered | SkipKind::Recovered);
        if rendered.skipped.iter().any(|skipped| spoiled(skipped.kind)) {
            self.spoiled += 1;
            return None;
        }
        whole(rendered).ok()
    }

    /// Whether the save has drawn all that it may.
    fn spent(&self) -> bool {
        self.frames == 0 || self.spoiled >= MOST_SPOILED || self.renderer.work_done() >= MOST_WORK
    }
}

/// The limits of one frame of an icon.
fn frame_limits() -> Limits {
    Limits {
        max_shapes: MOST_SHAPES,
        max_rows: 20_000,
        max_text_chars: 2_000,
        max_label_chars: 500,
        max_theme_steps: FRAME_CELL_STEPS,
        max_unsaved_steps: FRAME_CELL_STEPS,
        max_work: FRAME_WORK,
        ..Limits::preview()
    }
}

/// Whether any shape is there to draw and the shapes are few enough.
fn drawable(shapes: &ShapeList) -> bool {
    if shapes.iter().all(|shape| shape.del) {
        return false;
    }
    let mut lists = vec![shapes];
    let mut held = 0_usize;
    while let Some(list) = lists.pop() {
        held = held.saturating_add(list.len());
        if held > MOST_SHAPES {
            return false;
        }
        lists.extend(list.iter().map(|shape| &shape.children));
    }
    true
}

/// An `.ico` of the one picture `rgba` (straight alpha, 32 by 32, the rows from the top): the directory, a bitmap header that gives twice the height, the pixels as blue, green, red
/// and alpha from the bottom row, and the mask, whose set bits are clear pixels.
pub(crate) fn ico_of(rgba: &[u8]) -> Vec<u8> {
    let mut picture = Vec::with_capacity(32 * ROW);
    let mut mask = Vec::with_capacity(32 * 4);
    for row in rgba.as_chunks::<ROW>().0.iter().rev() {
        let mut clear = 0_u32;
        for (at, &[red, green, blue, alpha]) in row.as_chunks::<4>().0.iter().enumerate() {
            picture.extend_from_slice(&[blue, green, red, alpha]);
            if alpha == 0 {
                clear |= 0x8000_0000 >> at;
            }
        }
        mask.extend_from_slice(&clear.to_be_bytes());
    }
    // The directory of one picture, 32 by 32, one plane of 32 bits.
    let mut out = vec![0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0];
    for word in [BITMAP_BYTES, 22, 40, SIDE, 2 * SIDE] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    // One plane of 32 bits, not compressed; the sizes and colour counts that follow are not used.
    out.extend_from_slice(&[1, 0, 32, 0]);
    for word in [0, BITMAP_BYTES - 40, 0, 0, 0, 0] {
        out.extend_from_slice(&u32::to_le_bytes(word));
    }
    out.extend_from_slice(&picture);
    out.extend_from_slice(&mask);
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/icon/drawn/tests.rs"]
mod tests;
