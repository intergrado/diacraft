//! What a `Character` row says that a draw.io file has a place for, and whether it says something else.

use std::collections::HashMap;

use diacraft_doc::lang::LineLetters;
use diacraft_doc::{ShapeRef, SheetRef, lang};
use diacraft_mxfile::PaperScale;
use diacraft_mxfile::write_html::Script;
use diacraft_render::with_face_reader;

use super::{DEFAULT_FACE, colour_of, number_at, row_addr};
use crate::draw::read::Reader;
use crate::draw::{MAX_TEXT_CHARS, shown_parts};

/// How much two transparencies may differ and be the same.
const SAME_TRANS: f64 = 1e-9;

/// What a `Character` row says that a draw.io file has a place for, and whether it says something else.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct CharLook {
    pub(super) font: Option<String>,
    /// The size in px, rounded as it is written. `None` with [`CharLook::no_size`].
    pub(super) px: Option<String>,
    pub(super) colour: Option<String>,
    /// How see-through the letters are, from 0 (opaque) to 1 (nothing is drawn).
    pub(super) trans: f64,
    /// Bold 1, italic 2, underline 4, strikethrough 8.
    pub(super) bits: u32,
    pub(super) script: Script,
    /// The letters have no size, and draw nothing.
    pub(super) no_size: bool,
    /// The row has a format the file has no place for.
    pub(super) lost: bool,
}

impl CharLook {
    /// Whether two runs are written the same.
    pub(super) fn same_written(&self, other: &CharLook) -> bool {
        (&self.font, &self.px, &self.colour, self.bits, self.script, self.no_size)
            == (&other.font, &other.px, &other.colour, other.bits, other.script, other.no_size)
            && (self.trans - other.trans).abs() <= SAME_TRANS
    }

    /// Whether the letters of this look are not drawn.
    pub(super) fn hidden(&self) -> bool {
        self.no_size || self.trans >= 1.0
    }

    /// The opacity in percent, 100 when the letters are not see-through.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a share of 0 to 1 as a whole percent from 0 to 100")]
    pub(super) fn opacity(&self) -> u32 {
        (100.0 * (1.0 - self.trans)).round().clamp(0.0, 100.0) as u32
    }

    /// The size a run of this look says in a paragraph of a label whose cell has the look `cell`, where the paragraph's letters are `block` px (`None` for the cell's): its px when
    /// it differs, and whether it says it has none.
    pub(super) fn run_size(&self, cell: &CharLook, block: Option<f64>) -> (Option<f64>, bool) {
        if self.no_size {
            return (None, !cell.no_size);
        }
        let around = block.or_else(|| cell.size());
        (self.size().filter(|px| Some(*px) != around), false)
    }

    /// The size in px as a number.
    pub(super) fn size(&self) -> Option<f64> {
        self.px.as_ref().and_then(|px| px.parse().ok())
    }

    /// The colour a run of this look says: nothing clear is drawn (`rgba()` of 0), a run more see-through than the cell says its opacity beside the cell's, and any other one its
    /// colour where it differs.
    pub(super) fn run_colour(&self, cell: &CharLook) -> Option<String> {
        let clear = self.trans >= 1.0;
        if clear || self.trans > cell.trans + SAME_TRANS {
            let hex = self.colour.as_deref().or(cell.colour.as_deref()).unwrap_or("#000000");
            let part = |at: usize| hex.get(at..at.saturating_add(2)).and_then(|two| u8::from_str_radix(two, 16).ok()).unwrap_or(0);
            let alpha = if clear { 0.0 } else { (1000.0 * (1.0 - self.trans) / (1.0 - cell.trans)).round() / 1000.0 };
            return Some(format!("rgba({},{},{},{alpha})", part(1), part(3), part(5)));
        }
        self.colour.clone().filter(|colour| Some(colour) != cell.colour.as_ref())
    }
}

/// The looks of the `Character` rows `rows` of the shape at `at`.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the style is filtered to 0 to 255, and a position casts toward zero")]
pub(super) fn char_looks(reader: &Reader<'_>, at: &ShapeRef, rows: &[u32], paper: PaperScale) -> HashMap<u32, CharLook> {
    let sheet = SheetRef::Shape(at.clone());
    // The face, and the colour of a group's words that their cell does not say, are read by the renderer's own functions, as the window's controls do.
    let drawn: Vec<_> = with_face_reader(reader.doc(), |read| rows.iter().map(|ix| (read.named_font(at, *ix), read.words_colour(at, *ix))).collect());
    let mut document_language = None;
    let letters = LineLetters::of(&shown_parts(reader.doc(), at), MAX_TEXT_CHARS);
    rows.iter()
        .zip(drawn)
        .map(|(ix, (font, words))| {
            let ix = *ix;
            // A `Font` of 0 or empty names no face: the run is drawn in the default face, so the file says that face.
            let font = font.or_else(|| Some(DEFAULT_FACE.to_owned()));
            let n = |name: &str| number_at(reader, &sheet, &row_addr("Character", ix, name));
            let size = n("Size");
            let px = size.filter(|size| *size > 0.0).map(|size| paper.number(paper.letters(paper.px(size))));
            let no_size = size.is_some_and(|size| size <= 0.0);
            let style = n("Style").filter(|v| (0.0..256.0).contains(v)).map_or(0, |v| v as u32);
            let on = |name: &str| n(name).is_some_and(|v| v != 0.0);
            let bits = (style & 7) | if on("DblUnderline") { 4 } else { 0 } | if on("Strikethru") || on("DoubleStrikethrough") { 8 } else { 0 };
            let script = match n("Pos").map(|v| v as i64) {
                Some(1) => Script::Super,
                Some(2) => Script::Sub,
                _ => Script::Normal,
            };
            let trans = n("ColorTrans").unwrap_or(0.0).clamp(0.0, 1.0);
            let language = lang::saved_value(reader.resolver(), &sheet, &row_addr("Character", ix, "LangID")).is_some_and(|value| {
                let document = document_language.get_or_insert_with(|| lang::document_language(reader.doc(), None));
                let run = lang::shaping_tag(Some(value), document);
                // A language that only the letters gave is no loss: it is found again from them.
                !(run.is_empty() || run == lang::shaping_tag(None, document) || (letters.holds(ix) && run == letters.given_to(document)))
            });
            let lost = language
                || style & 8 != 0
                || n("Case").is_some_and(|v| v != 0.0)
                || n("Letterspace").is_some_and(|v| v != 0.0)
                || n("FontScale").is_some_and(|v| v != 0.0 && (v - 1.0).abs() > 1e-9)
                || ["DblUnderline", "Overline", "DoubleStrikethrough"].iter().any(|name| n(name).is_some_and(|v| v != 0.0));
            let colour = words.map(|c| format!("#{}", c.hex())).or_else(|| colour_of(reader, &sheet, &row_addr("Character", ix, "Color")));
            (ix, CharLook { font, px, colour, trans, bits, script, no_size, lost })
        })
        .collect()
}
