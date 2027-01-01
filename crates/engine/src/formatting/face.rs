//! What a run is drawn in where its cells do not say it: the face the window's Font box and `shape.formatting` name for a run's text (`docs/commands/format.md`).
//!
//! The name is the one the renderer sets the run in, read by the function its own layout uses (`diacraft_render::FaceReader::named_font`), so the two
//! cannot read different cells, and it is **the document's or the theme's, as written**. Where no cell names a face it is the family of the
//! font database's default (`FontDb::default_family`), which depends on the faces the machine has. The database is the one the application shared
//! with the engine (`measure::set_measure_fonts`, `scan_fonts_with`) **if it is in hand, and never waited for**: the window reads this in its
//! frame, and the scan of the machine's faces can take seconds. While the scan is going, or when nothing is shared (a library, a test, the control
//! channel without a window), the bundled faces answer. A caller that has the renderer's database asks [`look_of_in`](super::look_of_in) with it.
//!
//! The colour of a group's words on a theme of DiaCraft's is the renderer's to find too (`diacraft_render::FaceReader::words_colour`), and is read here with the face.

use std::cell::OnceCell;
use std::sync::{Arc, OnceLock};

use diacraft_color::Rgba;
use diacraft_doc::ShapeRef;
use diacraft_fonts::FontDb;

use super::Rgb;

/// The face names of the runs of one document, as the window shows them, and the colours of words that no cell says.
pub(super) struct Faces<'r> {
    named: &'r dyn Fn(&ShapeRef, u32) -> Option<String>,
    coloured: &'r dyn Fn(&ShapeRef, u32) -> Option<Rgba>,
    fonts: &'r FontDb,
    /// The name of the default, asked of the database once for all the runs a call reads.
    default: OnceCell<Option<String>>,
}

impl<'r> Faces<'r> {
    /// `named` reads the face the cells of a run name, and `coloured` the colour the renderer gives a run in place of its cell's; `fonts` is the database the renderer would draw an unnamed run in.
    pub(super) fn new(
        named: &'r dyn Fn(&ShapeRef, u32) -> Option<String>,
        coloured: &'r dyn Fn(&ShapeRef, u32) -> Option<Rgba>,
        fonts: &'r FontDb,
    ) -> Faces<'r> {
        Faces { named, coloured, fonts, default: OnceCell::new() }
    }

    /// The face the run `run` of the shape `at` is set in: the name its cells give, else the name of the default.
    pub(super) fn font_of(&self, at: &ShapeRef, run: u32) -> Option<String> {
        (self.named)(at, run).or_else(|| self.default.get_or_init(|| self.default_name()).clone())
    }

    /// The colour the run `run` of the shape `at` is drawn in, where it is not the one its cell holds.
    pub(super) fn colour_of(&self, at: &ShapeRef, run: u32) -> Option<Rgb> {
        (self.coloured)(at, run).map(|colour| Rgb(colour.r, colour.g, colour.b))
    }

    fn default_name(&self) -> Option<String> {
        crate::tally::core::default_looked_up();
        self.fonts.default_family()
    }
}

/// The faces `shape.formatting` names a default from: the application's shared database when it is in hand, else the bundled faces, built once. A
/// view of the window that was read before the scan ended is read again when it has.
pub(super) fn query_fonts() -> Arc<FontDb> {
    static BUNDLED: OnceLock<Arc<FontDb>> = OnceLock::new();
    crate::measure::measure_fonts_now().unwrap_or_else(|| Arc::clone(BUNDLED.get_or_init(|| Arc::new(FontDb::bundled()))))
}
