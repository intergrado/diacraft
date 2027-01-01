//! A shape's text as the model writer sees it: the paragraphs of a [`Text`] with the
//! rows its markers name, every one of them written, none refused for what a row holds.
//!
//! The splice writer refuses a text it cannot rewrite in place; the model writer has no file bytes to keep, so here a carriage return is a paragraph
//! break and the exact text is carried ([`ModelText::carriage_returns`]); a cell the file cannot say (a formula, a font number with no name) is left
//! out of the style and said ([`ModelRows::props`]), and the text is carried too; a field, or a mark the `.odg` reader kept, is an inline element of
//! the paragraph ([`Inline`]); held markup is matched to a paragraph by the stamp of its characters ([`characters_stamp`]).
//!
//! Every walk is counted in `steps` by the part it goes over, and the sizes are told before a character is copied.
mod builder;
mod slot_cursor;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Digest, Document, FormulaSlot, RawNode, Reading, Row, Sheet, Stamp, Text, TextPart, Value};

use diacraft_fonts::script::FontSlot;

use crate::ext::hidden_runs;
use crate::ext::line_breaks::LineBreaks;
use crate::read::values::label_widths::DEFAULT_TAB;
use crate::read::values::units::LenUnit;
use crate::write::markup::lengths::length_text;
use crate::write::paragraphs::runs::{Above, Props, Shares, row_holds_unsaid, row_props, row_props_in, slot_number};
use crate::write::paragraphs::stop_gap;
use crate::write::paragraphs::tab_paragraphs::{Paragraphs, Rows};
use crate::write::styling::stylemap::Val;
use builder::Builder;
pub(crate) use slot_cursor::SlotCursor;

/// The most characters of text the model writer holds beside the model's own (the same bound as a retext's).
pub(crate) const MOST_TEXT: usize = super::super::paragraphs::text::MOST_EDITED_TEXT;

/// The most faces of the document's table that a face is looked up in by its place.
const MOST_FACES: usize = 1 << 17;

/// The words of a refusal of a text with more characters than [`MOST_TEXT`].
pub(crate) const WORDS_TEXT_SIZE: &str = "a text of more than 16 MiB (a save writes at most that much text in one shape)";

/// An element inside a paragraph that is no run of characters.
#[derive(Clone, Debug)]
pub(crate) enum Inline<'t> {
    /// A field: it shows `len` characters from `at` (they are in the paragraph's characters, at `bytes`), and the `Field` row `ix` says what it is.
    Field { at: usize, len: usize, ix: u32, bytes: (usize, usize) },
    /// A zero-width node the `.odg` reader kept whole (a bookmark, a reference mark, a soft page break), at `at`.
    Mark { at: usize, node: &'t RawNode },
}

/// What a stretch of a paragraph's characters is, as the reader holds it, for the stamp of its characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PieceKind {
    Text,
    Field,
    Mark,
}

/// One piece of a paragraph as the reader holds it: its bytes in the paragraph's characters, and the `Character` row it was read on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Piece {
    pub kind: PieceKind,
    pub bytes: (usize, usize),
    pub row: u32,
}

/// A stretch of a paragraph under one `Character` row, in characters.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stretch {
    pub start: usize,
    pub end: usize,
    pub row: u32,
}

/// A paragraph of the model path's text.
#[derive(Debug, Default)]
pub(crate) struct ModelPara<'t> {
    /// The characters, a field's shown text among them.
    pub chars: String,
    /// How many characters those are.
    pub count: usize,
    /// The `Paragraph` row in force at the paragraph's end (`pp`).
    pub pp: u32,
    /// The `Character` row in force at the paragraph's end, which gives a line with no letter its height.
    pub end_row: u32,
    /// The `Tabs` row in force at the paragraph's first character, whose stops it uses.
    pub tp: u32,
    /// The runs, by the `Character` row in force: a stretch for each change of row.
    pub stretches: Vec<Stretch>,
    pub inlines: Vec<Inline<'t>>,
    pub pieces: Vec<Piece>,
}

/// What the model path found in a text, besides its paragraphs.
#[derive(Debug, Default)]
pub(crate) struct ModelText<'t> {
    pub paras: Vec<ModelPara<'t>>,
    /// The text holds a carriage return (written as a paragraph break; the exact text is carried).
    pub carriage_returns: bool,
    /// The text holds a part a file has no place for: a tab stop marker, VSDX markup, markup a newer DiaCraft kept (the text is carried).
    pub unsaid_parts: bool,
    /// How many fields hold characters the field's element cannot show as the reader reads them back (white space or a line break in them): they are written as plain text.
    pub fields_as_text: usize,
}

/// The rows of one section of a sheet by `IX`, each as a [`Props`] **that leaves out what a file cannot say** and tells that it did.
pub(crate) struct ModelRows<'a> {
    rows: HashMap<u32, &'a Row>,
    paragraph: bool,
    palette: &'a dyn Fn(i64) -> Option<String>,
    fonts: &'a dyn Fn(i64) -> Option<String>,
    /// What each row comes to for each script type a run can be in (a row with no `LangID` comes to the same for all three).
    done: HashMap<(u32, u8), Made>,
    /// The cells of each row that a file can say, made once for a row however many script types it is asked for.
    kept: HashMap<u32, (Row, bool)>,
    stamps: HashMap<u32, Stamp>,
    /// What stands above the words, where the rows are a text's: what a run says of its share besides what its row says.
    above: Option<Above>,
    /// The paragraph rows as said over the letters of a paragraph ([`ModelRows::props_over`]).
    shares: Shares,
    /// The distance between the default tab stops, for the gap of a bulleted row that states none ([`stop_gap`]).
    default_tab: f64,
    /// What the paragraphs say of their tabs, where the rows are those of a text's paragraphs.
    tabs: Option<Paragraphs>,
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ the rows

/// What a row comes to: its [`Props`] and whether it left a cell out, or `None` for a row the sheet does not have or one with no cell.
type Made = Option<(Arc<Props>, bool)>;

impl<'a> ModelRows<'a> {
    /// The rows of the sheet's `Character` (or, for `paragraph`, `Paragraph`) sections, the first row of each `IX` standing for it. `palette` names a colour by its index and `fonts` a
    /// face by its place in the document's table.
    pub(crate) fn of(
        sheet: &'a Sheet,
        paragraph: bool,
        palette: &'a dyn Fn(i64) -> Option<String>,
        fonts: &'a dyn Fn(i64) -> Option<String>,
        steps: &mut u64,
    ) -> ModelRows<'a> {
        let name = if paragraph { "Paragraph" } else { "Character" };
        let mut rows: HashMap<u32, &'a Row> = HashMap::new();
        for section in sheet.sections.iter().filter(|s| s.name.as_str() == name) {
            for row in section.rows.iter() {
                // A step for the row, and two for each cell: [`ModelRows::props`] tries each alone and then the row as it stays. **Charged here, before any row is made.**
                *steps = steps.saturating_add(1).saturating_add((row.cells.len() as u64).saturating_mul(2));
                if let Some(ix) = row.ix {
                    rows.entry(ix).or_insert(row);
                }
            }
        }
        ModelRows {
            rows,
            paragraph,
            palette,
            fonts,
            done: HashMap::new(),
            kept: HashMap::new(),
            stamps: HashMap::new(),
            above: None,
            shares: Shares::default(),
            default_tab: stop_gap::own_tab(sheet).unwrap_or(DEFAULT_TAB),
            tabs: None,
        }
    }

    /// Makes every row asked from here on state the gap of a bullet under the tab distance `tab` ([`stop_gap`]).
    pub(crate) fn say_the_tab(&mut self, tab: f64) {
        self.default_tab = tab;
    }

    /// Makes [`ModelRows::props_of_paragraph`] say what the paragraphs say of their tabs.
    pub(crate) fn say_the_tabs(&mut self, tabs: Paragraphs) {
        self.tabs = Some(tabs);
    }

    /// [`ModelRows::props_over`] of the paragraph that uses the rows `rows`, with what it says of its tabs.
    pub(crate) fn props_of_paragraph(&mut self, rows: Rows, letters: Option<&Row>) -> Option<(Arc<Props>, bool)> {
        let said = self.props_over(rows.0, letters);
        let lossy = said.as_ref().is_some_and(|(_, lossy)| *lossy);
        let Some(tabs) = self.tabs.as_mut() else { return said };
        tabs.over(said.map(|(props, _)| props), rows).map(|props| (props, lossy))
    }

    /// The stamp of row `ix` as [`diacraft_doc::stamp_text_row`] makes it (a row the sheet lacks stamps as one with no cell), **made once for each row**.
    pub(crate) fn stamp(&mut self, ix: u32) -> Stamp {
        if let Some(stamp) = self.stamps.get(&ix) {
            return *stamp;
        }
        let stamp = match self.row(ix) {
            Some(row) => diacraft_doc::stamp_text_row(row),
            None => diacraft_doc::stamp_text_row(&Row::default()),
        };
        let stamp = if hidden_runs::is_hidden(ix) { hidden_runs::stamp(stamp) } else { stamp };
        self.stamps.insert(ix, stamp);
        stamp
    }

    /// The row `ix` of the section, when the sheet has it.
    pub(crate) fn row(&self, ix: u32) -> Option<&'a Row> {
        self.rows.get(&hidden_runs::row_of(ix)).copied()
    }

    /// The `IX` of every row that holds a cell, in no order: the rows a text could be using.
    pub(crate) fn ixs(&self) -> impl Iterator<Item = u32> + '_ {
        self.rows.iter().filter(|(_, row)| !row.cells.is_empty()).map(|(ix, _)| *ix)
    }

    /// Makes every row asked from here on say what its share needs under `above` ([`Above::say`]).
    pub(crate) fn say_under(&mut self, above: Above) {
        self.above = Some(above);
    }

    /// Give a fitted block's text span its resolved size when its row has no explicit size. Only the display row an ODF style is made from changes.
    /// The original row and its formula remain on the model and in tier 2.
    pub(crate) fn supply_run_size(&mut self, ix: u32, resolve: impl FnOnce() -> Option<Cell>) -> Result<(), diacraft_doc::DocError> {
        let ix = hidden_runs::row_of(ix);
        if self.kept.contains_key(&ix) {
            return Ok(());
        }
        let row = self.row(ix);
        let (mut kept, mut lossy) = row.map(|r| lenient(r, false, self.palette, self.fonts)).unwrap_or_default();
        if !kept.cells.contains_key("Size")
            && let Some(cell) = resolve()
        {
            kept.put_cell(&CellName::new("Size"), cell)?;
            lossy = true;
        }
        self.kept.insert(ix, (kept, lossy));
        Ok(())
    }

    /// What row `ix` comes to for text of the Latin type (a paragraph's row, or a run's where only its faces are asked) and whether it left a cell out: `None` for a row the sheet does not
    /// have or one with no cell.
    pub(crate) fn props(&mut self, ix: u32) -> Option<(Arc<Props>, bool)> {
        self.props_in(ix, FontSlot::Latin)
    }

    /// [`ModelRows::props`] of the paragraph row `ix` as it is said over the letters of the row `letters` ([`Shares::said`]).
    pub(crate) fn props_over(&mut self, ix: u32, letters: Option<&Row>) -> Option<(Arc<Props>, bool)> {
        self.props(ix).map(|(props, lossy)| (self.shares.said(ix, props, letters), lossy))
    }

    /// What row `ix` comes to for a run whose letters are mostly of the script type `slot`, and whether it left a cell out: the run's language is written into the triplet of that type.
    pub(crate) fn props_in(&mut self, ix: u32, slot: FontSlot) -> Option<(Arc<Props>, bool)> {
        let at = (ix, slot_number(slot));
        if let Some(done) = self.done.get(&at) {
            return done.clone();
        }
        let held = hidden_runs::row_of(ix);
        if !self.kept.contains_key(&held)
            && let Some(row) = self.rows.get(&held)
        {
            self.kept.insert(held, lenient(row, self.paragraph, self.palette, self.fonts));
        }
        let made = self.kept.get(&held).and_then(|(kept, lossy)| {
            let props = row_props_in(kept, self.paragraph, self.palette, Some(slot)).ok().flatten();
            // A row whose every cell was left out still says so: the text it formats is carried whole in DiaCraft's data.
            let props = props.map(|props| self.above.as_ref().map_or_else(|| Arc::clone(&props), |above| above.say(&props)));
            let props = props.map(|props| stop_gap::with_gap(props, self.default_tab));
            props.or_else(|| lossy.then(|| Arc::new(Props::nothing()))).map(|props| (props, *lossy))
        });
        // The words another program hid are said to be hidden beside what their row says, when it says something and when it says nothing.
        let made = match hidden_runs::is_hidden(ix) {
            true => {
                hidden_runs::said(ix, made.as_ref().map(|(props, _)| Arc::clone(props))).map(|props| (props, made.is_some_and(|(_, lossy)| lossy)))
            }
            false => made,
        };
        self.done.insert(at, made.clone());
        made
    }
}

/// Whether a field's shown text can be written as the content of a field element and read back as it is: the reader takes the text of the element as it stands, and the splice
/// writer's own check collapses its white space, so a text with a line break, a tab, or two white space characters together, or one that starts or ends with one, is written as plain text.
pub(crate) fn field_text_ok(shown: &str) -> bool {
    let mut previous_white = true;
    for c in shown.chars() {
        let white = matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{2028}');
        if white && (previous_white || c != ' ') {
            return false;
        }
        previous_white = white;
    }
    !shown.is_empty() && !previous_white
}

/// The paragraphs of `text`, one for each stretch between line breaks, **each built from the parts in one pass**. `Err` in words for a text past
/// [`MOST_TEXT`], one with a character XML does not allow, or one with more paragraphs than
/// [`MOST_PARAGRAPHS`](crate::write::paragraphs::runs::MOST_PARAGRAPHS). `steps` counts one for each part and each paragraph.
pub(crate) fn model_paragraphs<'t>(text: &'t Text, steps: &mut u64) -> Result<ModelText<'t>, &'static str> {
    let bytes: usize = text
        .parts
        .iter()
        .map(|p| match p {
            TextPart::Chars(c) | TextPart::Hidden(c) => c.len(),
            TextPart::Fld { text, .. } => text.len(),
            _ => 0,
        })
        .fold(0usize, usize::saturating_add);
    if bytes > MOST_TEXT {
        return Err(WORDS_TEXT_SIZE);
    }
    let mut b = Builder {
        out: ModelText::default(),
        current: ModelPara::default(),
        closed: Vec::new(),
        pp: 0,
        cp: 0,
        tp: 0,
        run_start: 0,
        breaks: LineBreaks::default(),
        steps: 0,
    };
    for part in &text.parts {
        b.steps = b.steps.saturating_add(1);
        match part {
            TextPart::Chars(chars) => {
                if super::super::splice::has_bad_char(chars) {
                    return Err(super::super::splice::WORDS_XML_CHAR);
                }
                b.chars(chars)?;
            }
            TextPart::Cp(ix) => b.switch_to(hidden_runs::row_of(*ix)),
            TextPart::Hidden(words) => {
                if super::super::splice::has_bad_char(words) {
                    return Err(super::super::splice::WORDS_XML_CHAR);
                }
                b.hidden(words)?;
            }
            TextPart::Pp(ix) => b.pp = *ix,
            TextPart::Tp(ix) => {
                b.out.unsaid_parts = true;
                b.tp = *ix;
                if b.current.count == 0 {
                    b.current.tp = *ix;
                }
            }
            TextPart::Raw(_) | TextPart::NativeRaw(_) => b.out.unsaid_parts = true,
            TextPart::Fld { ix, text } => {
                if super::super::splice::has_bad_char(text) {
                    return Err(super::super::splice::WORDS_XML_CHAR);
                }
                if !field_text_ok(text) {
                    // Its characters are plain text, broken into paragraphs where they hold a line break: the file has no element that shows them as they are.
                    b.out.fields_as_text = b.out.fields_as_text.saturating_add(1);
                    b.chars(text)?;
                    continue;
                }
                b.breaks.interrupt();
                let at = b.current.count;
                let len = text.chars().count();
                let start = b.current.chars.len();
                b.current.chars.push_str(text);
                b.current.count = b.current.count.saturating_add(len);
                let bytes = (start, b.current.chars.len());
                b.current.inlines.push(Inline::Field { at, len, ix: *ix, bytes });
                b.current.pieces.push(Piece { kind: PieceKind::Field, bytes, row: b.cp });
            }
            TextPart::OdfRaw(node) => {
                b.breaks.interrupt();
                let at = b.current.count;
                b.current.inlines.push(Inline::Mark { at, node });
                let end = b.current.chars.len();
                b.current.pieces.push(Piece { kind: PieceKind::Mark, bytes: (end, end), row: b.cp });
            }
        }
    }
    b.finish()?;
    *steps = steps.saturating_add(b.steps);
    Ok(b.out)
}

/// The stamp of a paragraph's characters as the reader made it (`read/elements/text.rs`, `characters_stamp`): the count, each piece, then where each of the file's spans began and ended.
/// `spans` are the places the held paragraph gives (`OdfRun::from` and `to`), so that the stamp is the one the file's paragraph had when the model's is the same text.
pub(crate) fn characters_stamp(para: &ModelPara<'_>, spans: impl Iterator<Item = (u32, u32)>) -> Stamp {
    let mut digest = Digest::new("characters");
    digest.bytes(&u64::try_from(para.count).unwrap_or(u64::MAX).to_le_bytes());
    for piece in &para.pieces {
        let text = para.chars.get(piece.bytes.0..piece.bytes.1).unwrap_or_default();
        match piece.kind {
            PieceKind::Text => {
                digest.text(text);
            }
            PieceKind::Field => {
                digest.bytes(&[1]).text(text);
            }
            PieceKind::Mark => {
                digest.bytes(&[2]);
            }
        }
    }
    for (from, to) in spans {
        digest.bytes(&u64::from(from).to_le_bytes()).bytes(&u64::from(to).to_le_bytes());
    }
    digest.finish()
}

/// Whether an attribute can hold each length of `props`, and a declaration name each face: a length past what a file holds and a family that is no name are left out of the style, so that no text
/// is refused for them.
fn can_be_said(props: &Props) -> bool {
    let list = props.list.as_ref();
    let of_the_list = list.map_or([None; 4], |list| [list.size, list.gap, list.ind_left, list.ind_first]).into_iter().flatten();
    let lengths = props.ops.iter().filter_map(|op| if let Val::Length(inches) = op.val { Some(inches) } else { None });
    let mut faces = props.faces.iter().map(|(_, family)| family).chain(list.and_then(|list| list.font.as_ref()));
    // (A pixel is the smallest unit a page is measured in, so its number is the largest.)
    lengths.chain(of_the_list).all(|inches| length_text(inches, LenUnit::Px).is_some()) && faces.all(|family| names_a_face(family))
}

/// Whether `family` can be the family of a declared face.
fn names_a_face(family: &str) -> bool {
    let name = family.trim().trim_matches(|c| c == '\'' || c == '"').trim();
    !name.is_empty() && !super::super::splice::has_bad_char(name) && !name.contains('\r')
}

/// The cells of `row` that a file can say, as a row of its own, and whether any was left out or said less than the model's. A cell stands or goes **alone**: a cell is tried as the
/// only cell of a row, so that one that has no attribute, a value its attribute cannot hold, or a font the table has no name for does not take the others with it. A formula's cell is
/// written as its cached value (and the row is told to have said less: the formula is carried).
#[expect(clippy::cast_possible_truncation, reason = "a font index is checked whole and below 1e9")]
fn lenient(row: &Row, paragraph: bool, palette: &dyn Fn(i64) -> Option<String>, fonts: &dyn Fn(i64) -> Option<String>) -> (Row, bool) {
    let mut kept = Row { ix: row.ix, ..Row::default() };
    // The row says less than the model's where its style gives a cell back as another, or as none.
    let mut lossy = row_holds_unsaid(row, paragraph);
    let shows_a_bullet = row.cells.get("Bullet").and_then(|cell| cell.value.as_ref()).and_then(Value::number).is_some_and(|kind| kind != 0.0);
    for (name, cell) in &row.cells {
        let mut candidate: Cell = cell.clone();
        if !matches!(candidate.formula, FormulaSlot::Absent | FormulaSlot::NoFormula) {
            lossy = true;
            candidate.formula = FormulaSlot::Absent;
        }
        if candidate.extra.is_some() || candidate.carries_attributes() || candidate.error.is_some() {
            lossy = true;
        }
        // The word that stands for the theme's face is no name of a face: the text says the face it is drawn in beside its rows (`unnamed_run_face`), and the row is carried.
        if matches!(name.as_str(), "Font" | "AsianFont" | "ComplexScriptFont")
            && candidate.value.as_ref().is_some_and(|v| v.reading() == Reading::Themed)
        {
            lossy = true;
            continue;
        }
        // A face given by its place in the document's table is the family the table names.
        if matches!(name.as_str(), "Font" | "AsianFont" | "ComplexScriptFont" | "BulletFont")
            && let Some(n) = candidate.value.as_ref().and_then(Value::number)
            && n != 0.0
        {
            match (n.fract() == 0.0 && n.abs() < 1e9).then(|| fonts(n as i64)).flatten() {
                Some(family) => candidate.value = Some(Value::from_text(&family)),
                None => {
                    lossy = true;
                    continue;
                }
            }
        }
        if candidate.value.is_none() {
            lossy = true;
            continue;
        }
        let mut alone = Row::default();
        // The size and the face of a bullet are said by the list of a paragraph that shows one, and are refused there; the gap after it is said where the row shows a bullet.
        if matches!(name.as_str(), "BulletFontSize" | "BulletFont") || (name.as_str() == "TextPosAfterBullet" && shows_a_bullet) {
            alone.cells.insert(CellName::new("Bullet"), Cell::constant(diacraft_doc::Value::from_text("1")));
        }
        alone.cells.insert(CellName::new(name.as_str()), candidate.clone());
        if !row_props(&alone, paragraph, palette).is_ok_and(|props| props.is_none_or(|props| can_be_said(&props))) {
            lossy = true;
            continue;
        }
        kept.cells.insert(name.clone(), candidate);
    }
    (kept, lossy)
}

/// The family of each face of the document's table by its place (`ID`), the first of a place.
pub(crate) fn faces_by_place(doc: &Document) -> HashMap<i64, String> {
    let mut faces = HashMap::new();
    for face in doc.fonts.iter().take(MOST_FACES) {
        if let Some(id) = face.raw.get("ID").and_then(|t| t.parse::<i64>().ok()) {
            faces.entry(id).or_insert_with(|| face.name_u.to_string());
        }
    }
    faces
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/runs_model/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/write/model/runs_model/kani_proofs.rs"]
mod kani_proofs;
