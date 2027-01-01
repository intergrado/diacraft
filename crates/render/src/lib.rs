//! A page of a document drawn to premultiplied RGBA pixels on `vello_cpu`, or onto any other [`Target`].
//!
//! [`Renderer::render`] takes a document, a page and a [`View`] and returns a [`Rendered`]: the pixels, and what the frame left out
//! or drew by a stand-in ([`Skipped`]), counted and never dropped. A frame draws what the file saved and recalculates nothing
//! (`read.rs`), so drawing never changes a document. Every frame has a budget ([`Limits`]), so a hostile page costs bounded time and
//! memory, and a frame is the same bytes at any thread count ([`Parallel`]).
//! [`print::Sheet::picture`] makes a sheet as large as a part of a page, for a picture of it.
//!
//! `docs/architecture.md`, "Rendering", gives the coordinates, what draws, the targets, the thin-line rule and the budgets; "Threads"
//! gives a frame on several threads.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "pixel sizes from f64 keep their clamps and range checks, and colour channels are clamped to 0 to 255"
)]

pub mod icon_image;

mod cells;
pub(crate) mod frames;
mod lettering;
pub(crate) mod output;
pub(crate) mod painting;

#[cfg(not(test))]
mod fault;
#[cfg(not(test))]
mod tally;

pub use cells::design_sketch::{DECOR_ROW, SKETCH_PAPER, design_mark, is_plain_ground, is_sketch_paper};
pub use cells::geometry::{geom_rows, geom_rows_worked};
pub use cells::own_drawing::OwnDrawing;
pub use diacraft_fonts::Face;
pub use diacraft_geom::corners::round as round_corners;
pub use diacraft_text::{Drawn, GlyphRun, Laid, Line, PlacedGlyph};
pub use frames::clock::Clock;
pub use lettering::face::{FaceReader, GenericFamily, generic_family, with_face_reader, with_face_reader_among};
pub use lettering::glyph_sheet::{MAX_SHEET_CELLS, glyph_sheet};
pub use lettering::handwriting::{HANDWRITING_ROW, is_handwritten};
pub use painting::effects::sketch::Cells as SketchCells;
pub use painting::fill::custom_pattern::{PatternDashes, TileColours, TilePicture, TileRepeat, WornPattern, fill_tile_picture, worn_fill_patterns};
pub use painting::line::custom_end::{END_PAINT_OWN, END_PAINT_ROW, END_ROW};
pub use painting::line::dash::line_pattern_lengths;
pub use painting::line::dash_styles::{BUTT, DASH_ROW, DASH_STYLES, DashStyle, ROUND, dash_style};
pub use painting::line::ends::{
    Art as LineEndArt, Form as LineEndForm, Paint as LineEndPaint, Piece as LineEndPiece, line_end_art, line_end_reach, line_end_trim,
};
pub use painting::line::points::{for_stroker, without_points};
pub use painting::picture::bmp::{bmp_is_read, le32, no_visible_pixels};
pub use painting::picture::metafile::bez_of;

pub use cells::layers::LayerRule;
pub use cells::read::{UNSAVED_STEPS, Val as CellValue, read_cell, read_cell_within, stop_without_theme};
pub use cells::worked::WorkedCache;
pub use frames::limits;
pub use frames::limits::{Cancel, Limits};
pub use frames::par::record::{Node, Op, Recorder, Recording};
pub use frames::par::{MAX_THREADS, ParStats, Parallel, default_threads};
pub use frames::pieces::{MAX_PIECES, Part, Pieces, Placed};
pub use frames::rendered::Rendered;
pub use frames::renderer::{PageId, Renderer};
pub use frames::skips::{SkipKind, Skipped, merge_skipped};
pub use frames::view::{View, page_paper_size};
pub use lettering::shape_text::ShapeText;
pub use lettering::text::{TextFit, TextMeasurer, with_text_measurer};
pub use output::{export, print};
pub use painting::effects::gray::gray_pixmap;
pub use painting::effects::soft::{blurred_pixels, ink_bounds};
pub use painting::extent::Extent;
pub use painting::picture::{Raw, pixels_decode, tiff_pixels};
pub use painting::target::{
    Gradient, GradientKind, GradientStop, ImageCell, Layer, LayerPixels, Paint, Refused, ShapeLabel, Target, TextCluster, TextRun, TextSource,
};
pub use vello_cpu::Pixmap;

use crate::cells::read::eval_ctx;

#[cfg(test)]
#[path = "../../../unit-tests/crates/render/src/lib/fault.rs"]
mod fault;

#[cfg(test)]
#[path = "../../../unit-tests/crates/render/src/lib/tally.rs"]
mod tally;

#[cfg(test)]
#[path = "../../../unit-tests/crates/render/src/lib/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/render/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/render/src/lib/kani_proofs.rs"]
mod kani_proofs;
