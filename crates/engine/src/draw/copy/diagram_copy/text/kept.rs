//! An HTML label's own text given back to the file: the writer reads the text the reader kept, with the reader's own rules, beside the
//! keys it is about to write, and gives it back only when that gives what the shape shows now: the characters, the placeholders, the format of each run, what each paragraph says with its
//! gaps, and the ground behind the words. A row that a drawing from elsewhere holds can so not say in draw.io what DiaCraft does not show.

mod budget;

use std::collections::HashMap;

use diacraft_doc::{CellAddr, Owner, ShapeRef, SheetRef};
use diacraft_mxfile::html::{Keep, addresses_of, keep_of, placeholder_in_tag};
use diacraft_mxfile::limits::MAX_KEPT_LABEL_BYTES;
use diacraft_mxfile::write::style as style_of_keys;
use diacraft_mxfile::{LabelSource, PaperScale, read_label};

use super::super::data::{self, PageIds, PropNames};
use super::super::outline;
use super::super::shape::{Mapper, user_text};
use super::{
    Block, CellData, CharLook, Label, Parsed, Piece, background_of, case_of, cell_keys, char_looks, number_at, para_look, read_text, row_addr,
    rows_with_stops, with_border,
};
use crate::draw::read::Reader;
use crate::drawiofile::Written;
pub(in crate::draw::copy::diagram_copy) use budget::KeptBudget;

/// The `User` row the reader keeps a label's own text in (M-KEEP).
const ROW: &str = "drawio_label";

/// The style key of the ground behind the words, which a label's own markup may give by itself.
const GROUND_KEY: &str = "labelBackgroundColor";

/// The most rows of letters, and of paragraphs, that are looked at for the cell's look, and the most sets of keys that are made of them.
const ROWS_LOOKED_AT: usize = 8;
const KEY_SETS: usize = 6;

/// The paragraph cells a run of the label can set, beside what [`Set`] says.
const PARAGRAPH_CELLS: [&str; 7] = ["IndFirst", "IndLeft", "IndRight", "SpBefore", "SpAfter", "SpLine", "Bullet"];

/// What a shape shows of its words, in a form that two readings are compared in.
#[derive(PartialEq)]
struct Shown {
    lines: Vec<(Set, [i64; 7], Vec<Run>)>,
    placeholders: bool,
    fields_as_text: usize,
    ground: (Option<String>, i64),
}

/// What the cell of the shape says beside its label, for the keys that go with it and for reading the kept text.
pub(super) struct Beside<'a> {
    pub(super) sheet: &'a SheetRef,
    pub(super) data: Option<&'a CellData<'a>>,
    pub(super) block: &'a Block,
    /// The space above the first line and below the last, which the kept markup says too.
    pub(super) ends: (f64, f64),
    /// Whether the shape shows no words.
    pub(super) blank: bool,
    pub(super) one_d: bool,
    pub(super) hidden: bool,
}

/// How a paragraph is set but for its lengths: its alignment, its way, whether it has a bullet, and whether it has a format that the file has no place for.
type Set = (u8, u8, bool, bool);

/// A stretch of a paragraph in one format: whether it is a placeholder, its characters or name, and its look.
type Run = (bool, String, CharLook);

/// The label of the shape at `at` with its kept text as the value, when reading that text beside the style keys gives what the shape shows now; `None` for a shape that keeps no label,
/// and for one whose words, formats or gaps were changed. The style keys are of the cell's own look ([`cell_key_sets`]), and not of its first letters.
pub(super) fn give_back(
    mapper: &mut Mapper<'_, '_>,
    at: &ShapeRef,
    text: &Parsed,
    looks: &HashMap<u32, CharLook>,
    beside: &Beside<'_>,
) -> Option<Label> {
    let reader = mapper.reader;
    let raw = user_text(reader, beside.sheet, ROW)?;
    let budget = mapper.kept_budget;
    let (properties, placeholders) = beside.data.map_or((&[][..], false), |data| (data.wrapper.properties.as_slice(), data.wrapper.placeholders));
    // The limits and the list of what is never kept are looked at again (M-KEEP): a drawing of another program may hold any row.
    if raw.len() > MAX_KEPT_LABEL_BYTES || !budget.fits(raw.len()) || !may_say(&raw, beside.data.and_then(|data| data.link), placeholders) {
        return None;
    }
    let paper = mapper.page.paper;
    let key_sets = cell_key_sets(reader, text, looks, beside);
    let shown = shown_of(reader, at, text, paper);
    let vars = budget.vars(reader.doc());
    let cost = budget.reading_cost(reader.doc(), raw.len(), properties, placeholders);
    for keys in key_sets.into_iter().flat_map(|keys| candidates(keys, &raw)) {
        if !budget.read(cost) {
            break;
        }
        let styled = style_of_keys(&keys);
        let source = LabelSource { label: &raw, style: &styled, properties, placeholders, paper, page_name: "", page_number: 1, page_count: 1, vars };
        if read_shown(&source).is_some_and(|read| read == shown) {
            budget.give(raw.len());
            note_losses(mapper, at, beside);
            let style = with_border(reader, beside.sheet, keys, beside.blank);
            return Some(Label { value: raw, html: true, placeholders: text.placeholders, style });
        }
    }
    None
}

/// The notes a label written anew would get for its box. What its paragraphs and runs lose, a kept text holds.
fn note_losses(mapper: &mut Mapper<'_, '_>, at: &ShapeRef, beside: &Beside<'_>) {
    let block = beside.block;
    if beside.blank {
        return;
    }
    if block.lost {
        let case = case_of(mapper.reader, at);
        mapper.written.note("drawio_write_text_format_dropped", || case);
    }
    if !beside.one_d && !block.hidden && block.moved {
        let case = case_of(mapper.reader, at);
        mapper.written.note("drawio_write_text_moved", || case);
    }
}

/// Whether `raw` may be written at all: markup with nothing that is never kept, no address but the link the cell is written with (a link a person removed or changed is not brought back),
/// and, on a cell with placeholders, none that could write into a tag.
fn may_say(raw: &str, link: Option<&str>, placeholders: bool) -> bool {
    if keep_of(raw) != Keep::Markup || placeholders && placeholder_in_tag(raw) {
        return false;
    }
    let link: Option<String> = link.map(|link| link.chars().filter(|c| *c > ' ').collect());
    addresses_of(raw).iter().all(|address| link.as_ref() == Some(address))
}

/// The sets of keys that can be those of the cell's look, in the order they are tried: that of row 0 of `Character` and `Paragraph`, and then, each once, those of the other rows the
/// words are in. A `.vsdx` numbers the rows in the order of the words, so in a drawing that was one in between, the cell's look can be on another row. Whichever set
/// it is, the label is given back only when reading it with that set gives what the shape shows.
fn cell_key_sets(reader: &Reader<'_>, text: &Parsed, looks: &HashMap<u32, CharLook>, beside: &Beside<'_>) -> Vec<Vec<(&'static str, String)>> {
    let paragraphs: Vec<u32> = std::iter::once(0).chain(text.paragraph_keys().into_iter().map(|(pp, _)| pp)).take(ROWS_LOOKED_AT).collect();
    let mut sets = Vec::new();
    for cp in std::iter::once(0).chain(text.char_rows()).take(ROWS_LOOKED_AT) {
        let look = looks.get(&cp).cloned().unwrap_or_default();
        for &pp in &paragraphs {
            let keys = keys_of(reader, &look, pp, beside);
            if sets.len() < KEY_SETS && !sets.contains(&keys) {
                sets.push(keys);
            }
        }
    }
    sets
}

/// The keys of the cell beside a kept label, for the letters of `look` and the paragraph row `pp`.
fn keys_of(reader: &Reader<'_>, look: &CharLook, pp: u32, beside: &Beside<'_>) -> Vec<(&'static str, String)> {
    let para = para_look(reader, beside.sheet, pp, false);
    let mut keys = vec![("html", "1".to_owned())];
    cell_keys(&mut keys, look, look.bits, beside.block, (&para, beside.ends), beside.one_d, beside.hidden);
    keys
}

/// The keys in the order they are tried: for a shape with a ground, without its key first, so that a ground the markup gives by itself is not said twice (a key that says `none`
/// stays, as a label written anew has it), and, for a label with line feeds, with `nl2Br=0` last, which a label read with it needs to have no lines that the shape lacks.
fn candidates(keys: Vec<(&'static str, String)>, raw: &str) -> Vec<Vec<(&'static str, String)>> {
    let mut tried = Vec::new();
    let without: Vec<_> = keys.iter().filter(|(key, value)| *key != GROUND_KEY || value == "none").cloned().collect();
    if without.len() < keys.len() {
        tried.push(without);
    }
    tried.push(keys);
    if raw.contains(['\n', '\r']) {
        let mut with_no_breaks = tried.clone();
        for keys in &mut with_no_breaks {
            keys.push(("nl2Br", "0".to_owned()));
        }
        tried.append(&mut with_no_breaks);
    }
    tried
}

/// What the shape the reader makes of `source` shows, or `None` when the reader makes none.
fn read_shown(source: &LabelSource<'_>) -> Option<Shown> {
    let doc = read_label(source)?;
    let reader = Reader::new(&doc);
    let at = doc.find_shape(Owner::Page(1), 1)?;
    let rows = outline::RowBudget::new(outline::DRAWING_DATA_ROWS);
    let (_, _, names): (_, _, PropNames) = data::wrapper(&reader, &at, &PageIds::default(), &mut Written::default(), &rows).ok()?;
    let text = read_text(&reader, &at, Some(&names));
    Some(shown_of(&reader, &at, &text, source.paper))
}

fn shown_of(reader: &Reader<'_>, at: &ShapeRef, text: &Parsed, paper: PaperScale) -> Shown {
    let sheet = SheetRef::Shape(at.clone());
    let looks = char_looks(reader, at, &text.char_rows(), paper);
    let stops = rows_with_stops(reader, &sheet);
    let lines = text
        .lines
        .iter()
        .map(|line| {
            let para = para_look(reader, &sheet, line.pp, stops.contains(&line.tp));
            let cells = PARAGRAPH_CELLS.map(|name| exact(number_at(reader, &sheet, &row_addr("Paragraph", line.pp, name))));
            let mut runs: Vec<Run> = Vec::new();
            for segment in &line.segments {
                let look = looks.get(&segment.cp).cloned().unwrap_or_default();
                let (placeholder, words) = match &segment.piece {
                    Piece::Text(words) => (false, words),
                    Piece::Placeholder(name) => (true, name),
                };
                match runs.last_mut() {
                    Some(last) if !placeholder && !last.0 && last.2 == look => last.1.push_str(words),
                    _ => runs.push((placeholder, words.clone(), look)),
                }
            }
            ((para.halign, para.flags, para.bullet, para.lost), cells, runs)
        })
        .collect();
    let trans = number_at(reader, &sheet, &CellAddr::direct("TextBkgndTrans"));
    let ground = (background_of(reader, &sheet), exact(trans));
    Shown { lines, placeholders: text.placeholders, fields_as_text: text.fields_as_text, ground }
}

/// A number as two readings of one value make it, to a billionth.
#[expect(clippy::cast_possible_truncation, reason = "a finite number of a cell, saturating at i64's range")]
fn exact(value: Option<f64>) -> i64 {
    (value.unwrap_or(0.0) * 1e9).round() as i64
}
