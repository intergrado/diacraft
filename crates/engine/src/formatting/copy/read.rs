//! The runs and paragraphs of what a walk gathered, with the cells of their rows read as the renderer and the ribbon read them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, ShapeRef, SheetRef, lang};
use diacraft_fonts::FontDb;
use diacraft_render::with_face_reader;
use diacraft_text::{capital_letters, word_starts};

use super::super::Case;
use super::super::Direction;
use super::super::face::Faces;
use super::super::look::{Reader, SMALL_CAPS_BIT, eval_ctx, paragraph_props, row_addr, run_props};
use super::super::settings::{BulletSize, LineSpacing, MAX_SHARE_PERCENT, MAX_TEXT_INCHES, TabStop, read_stops};
use super::MAX_FONT_NAME;
use super::char_look::CharLook;
use super::gathered::Gathered;
use super::mark::{MAX_SIGN_CHARS, Mark};
use super::para::Para;
use super::piece::Piece;
use super::rich::{DEFAULT_TAB_INCHES, Rich};

/// The face of a mark of `Bullet` 2 where no cell names one: the letter `o` in a monospaced face.
const ROUND_MARK_FONT: &str = "Courier New";

/// What a `Paragraph` row says of its mark, before the paragraph's first run gives it a face, a size and a colour.
struct Bulleted {
    number: u8,
    own: String,
    font: String,
    size: BulletSize,
}

/// The looks read so far, each `Character` row once.
struct Looks<'r, 'd, 'c> {
    reader: &'r Reader<'d, 'c>,
    faces: &'r Faces<'r>,
    at: &'r ShapeRef,
    sheet: SheetRef,
    places: HashMap<u32, usize>,
    looks: Vec<CharLook>,
    /// The language of each look that shows initial capitals, by its place, as its `LangID` means.
    languages: HashMap<usize, String>,
    reading: lang::Tag,
}

impl Looks<'_, '_, '_> {
    /// The place of the look of the `Character` row `row`, read the first time the row is met.
    fn place(&mut self, row: u32) -> usize {
        if let Some(place) = self.places.get(&row) {
            return *place;
        }
        let run = run_props(self.reader, self.faces, self.at, row);
        let initial_caps = run.case == Case::InitialCaps;
        let place = self.looks.len();
        if initial_caps {
            let saved = lang::saved_value(&self.reader.res, &self.sheet, &row_addr("Character", row, "LangID"));
            self.languages.insert(place, lang::shaping_tag(saved, &self.reading));
        }
        self.looks.push(CharLook {
            font: run.font.clone().unwrap_or_default(),
            size: run.size,
            color: run.color,
            bold: run.style & 1 != 0,
            italic: run.style & 2 != 0,
            underline: run.single_underline(),
            double_underline: run.double_underline,
            strike: run.single_strike(),
            double_strike: run.double_strike,
            caps: run.case == Case::AllCaps,
            // A capital case draws no smaller capital under it.
            small_caps: run.style & SMALL_CAPS_BIT != 0 && run.case != Case::AllCaps,
            initial_caps,
            position: run.position,
        });
        self.places.insert(row, place);
        place
    }
}

/// `value` where it is a length of at most [`MAX_TEXT_INCHES`] either way, else 0.
fn length(value: f64, least: f64) -> f64 {
    if value.is_finite() && (least..=MAX_TEXT_INCHES).contains(&value) { value } else { 0.0 }
}

/// The `SpLine` of a row, within what the Text dialog takes.
fn line_spacing(value: f64) -> LineSpacing {
    match LineSpacing::from_cell(if value.is_finite() { value } else { -1.2 }) {
        LineSpacing::Percent(percent) => LineSpacing::Percent(percent.min(MAX_SHARE_PERCENT)),
        LineSpacing::Points(points) => LineSpacing::Points(points.min(MAX_TEXT_INCHES * 72.0)),
    }
}

/// The paragraph of the `Paragraph` row `row`, with no tab stops, mark or pieces yet, and what the row says of a mark. A string of the row is cut to what is
/// written of it, since it is kept and copied for every paragraph of the row.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the bullet number is clamped to 0 to 255")]
fn paragraph_of(reader: &Reader<'_, '_>, sheet: &SheetRef, row: u32) -> (Para, Bulleted) {
    let props = paragraph_props(reader, sheet, row);
    let cell = |name: &str| row_addr("Paragraph", row, name);
    let number = |name: &str, default: f64| reader.num(sheet, &cell(name), default);
    let text = |name: &str, most: usize| reader.text_of(sheet, &cell(name)).chars().take(most).collect::<String>();
    let para = Para {
        align: props.align,
        rtl: props.direction == Direction::RightToLeft,
        indent_start: length(number("IndLeft", 0.0), -MAX_TEXT_INCHES),
        indent_end: length(number("IndRight", 0.0), -MAX_TEXT_INCHES),
        indent_first: length(number("IndFirst", 0.0), -MAX_TEXT_INCHES),
        before: length(number("SpBefore", 0.0), 0.0),
        after: length(number("SpAfter", 0.0), 0.0),
        line: line_spacing(number("SpLine", -1.2)),
        ..Para::default()
    };
    let font = text("BulletFont", MAX_FONT_NAME);
    let bulleted = Bulleted {
        number: number("Bullet", 0.0).clamp(0.0, 255.0).round() as u8,
        own: text("BulletStr", MAX_SIGN_CHARS),
        font: if font == "0" { String::new() } else { font },
        size: BulletSize::from_cell(number("BulletFontSize", -1.0)),
    };
    (para, bulleted)
}

/// The stops of the `Tabs` row `row`, those at a place a paragraph can have.
fn tabs_of(reader: &Reader<'_, '_>, sheet: &SheetRef, row: u32) -> Arc<[TabStop]> {
    let stops = read_stops(reader, sheet, row).into_iter().filter(|stop| length(stop.position, 0.0) == stop.position);
    stops.collect::<Vec<_>>().into()
}

/// The mark of a paragraph whose first run is set as `first`.
fn mark_of(bulleted: &Bulleted, first: &CharLook) -> Option<Mark> {
    let size = match bulleted.size {
        BulletSize::Percent(percent) => first.size * percent.min(MAX_SHARE_PERCENT) / 100.0,
        BulletSize::Points(points) => points.min(MAX_TEXT_INCHES * 72.0),
    };
    let font = if !bulleted.font.is_empty() {
        bulleted.font.clone()
    } else if bulleted.number == 2 && bulleted.own.is_empty() {
        ROUND_MARK_FONT.to_owned()
    } else {
        first.font.clone()
    };
    Mark::new(bulleted.number, &bulleted.own, font, size, first.color, bulleted.size)
}

/// Each piece of a look that shows initial capitals, with its letters as they show.
fn show_initial_capitals(paragraphs: &mut [Para], places: &[Vec<usize>], whole: &str, languages: &HashMap<usize, String>) {
    if languages.is_empty() {
        return;
    }
    let starts = word_starts(whole);
    let pieces = paragraphs.iter_mut().flat_map(|para| para.pieces.iter_mut());
    for (piece, places) in pieces.zip(places) {
        let Some(language) = languages.get(&piece.look) else { continue };
        let shown = piece
            .text
            .chars()
            .zip(places)
            .map(|(c, place)| if starts.get(*place).copied().unwrap_or(false) { capital_letters(c, language) } else { c.to_string() });
        piece.shown = Some(shown.collect());
    }
}

/// The runs and paragraphs of what was gathered of the text of the shape `at`.
pub(super) fn rich_of(doc: &Document, at: &ShapeRef, found: &Gathered, fonts: &FontDb) -> Rich {
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    let sheet = SheetRef::Shape(at.clone());
    let first = found.paragraphs.map_or(0, |(first, _)| first);
    let tab = reader.num(&sheet, &CellAddr::direct("DefaultTabStop"), DEFAULT_TAB_INCHES);
    with_face_reader(doc, |names| {
        let named = |shape: &ShapeRef, run: u32| names.named_font(shape, run);
        let coloured = |shape: &ShapeRef, run: u32| names.words_colour(shape, run);
        let faces = Faces::new(&named, &coloured, fonts);
        let mut looks = Looks {
            reader: &reader,
            faces: &faces,
            at,
            sheet: sheet.clone(),
            places: HashMap::new(),
            looks: Vec::new(),
            languages: HashMap::new(),
            reading: lang::reading_language(doc),
        };
        // Each row is read once, however many paragraphs name it.
        let mut read: HashMap<u32, (Para, Arc<Bulleted>)> = HashMap::new();
        let mut stops: HashMap<u32, Arc<[TabStop]>> = HashMap::new();
        let mut paragraphs = Vec::with_capacity(found.ends.len());
        let mut bullets = Vec::with_capacity(found.ends.len());
        for end in &found.ends {
            let (para, bulleted) = read.entry(end.paragraph_row).or_insert_with(|| {
                let (para, bulleted) = paragraph_of(&reader, &sheet, end.paragraph_row);
                (para, Arc::new(bulleted))
            });
            let tabs = stops.entry(end.tabs_row).or_insert_with(|| tabs_of(&reader, &sheet, end.tabs_row));
            paragraphs.push(Para { tabs: Arc::clone(tabs), ..para.clone() });
            bullets.push((Arc::clone(bulleted), *end));
        }
        // The places of the letters of each piece, in the order of the pieces of the paragraphs, which is the order of the stretches.
        let mut places = Vec::with_capacity(found.stretches.len());
        for stretch in &found.stretches {
            let look = looks.place(stretch.row);
            if let Some(paragraph) = paragraphs.get_mut(stretch.paragraph.saturating_sub(first)) {
                paragraph.pieces.push(Piece::new(look, stretch.text.clone()));
                places.push(stretch.places.clone());
            }
        }
        // The mark takes the face, the size and the colour of the paragraph's first run, and of the run where an empty one ends. One is made for
        // each `Paragraph` row and look, and shared by the paragraphs of both.
        let mut marks: HashMap<(u32, usize), Option<Arc<Mark>>> = HashMap::new();
        for (paragraph, (bulleted, end)) in paragraphs.iter_mut().zip(&bullets) {
            if bulleted.number == 0 {
                continue;
            }
            let look = paragraph.pieces.first().map(|piece| piece.look).unwrap_or_else(|| looks.place(end.run_row));
            let mark = marks
                .entry((end.paragraph_row, look))
                .or_insert_with(|| looks.looks.get(look).and_then(|first| mark_of(bulleted, first)).map(Arc::new));
            paragraph.mark.clone_from(mark);
        }
        show_initial_capitals(&mut paragraphs, &places, &found.whole, &looks.languages);
        let default_tab = if tab.is_finite() && tab > 0.0 && tab <= MAX_TEXT_INCHES { tab } else { DEFAULT_TAB_INCHES };
        Rich { looks: looks.looks, paragraphs, default_tab }
    })
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/read/kani_proofs.rs"]
mod kani_proofs;
