//! The language the runs of some text are in, and whether the shapes that hold it are left unchecked: what `language.at` answers.
//!
//! **What is read**. A range of one shape reads the runs it touches, and a point (`start` equal to `end`) the run
//! before it, the one text typed there joins (as `shape.formatting` reads a range). Shapes with no range read every run of the text each of them shows, a group through the
//! shapes inside it and its own words, as `text.format` writes them. A run's language is [`diacraft_doc::lang::effective`] of the `LangID` its row resolves to, so a run with no cell is
//! in the drawing's language and one with an empty value or `x-none` is in no language. **`NoProofing`** is a cell of each shape.
//!
//! **Cost.** One resolver and one reader for the whole call; each row is read once; at most [`MAX_RUNS_READ`] runs are read, and a reading cut there says so.

use diacraft_doc::lang::{self, Effective, Tag};
use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};

use super::look::{Reader, eval_ctx, row_addr, rows_of_range};
use super::runs::{Kind, rows_named};
use super::text::{check_range, single, total_chars};
use super::text_targets;
use crate::draw::worked::Worked;
use crate::draw::{Problem, shown_parts_with};

/// Most runs one reading looks at: a text of millions of markers is read as far as this, and the answer says it was cut.
pub const MAX_RUNS_READ: usize = 100_000;

/// What the runs read are in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// Every run is in this language, or in no language.
    One(Effective),
    /// The runs differ.
    Mixed,
}

/// Whether the shapes read are left unchecked (`NoProofing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// Every shape is.
    Every,
    /// No shape is.
    Never,
    /// Some are and some are not.
    Partly,
}

/// What [`read_language`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageRead {
    /// The language of all the runs read, or that they differ.
    pub said: Said,
    /// The language of the first run read: the run at the caret, or the first run of the first shape.
    pub first: Effective,
    /// Whether the shapes are left unchecked.
    pub unchecked: Unchecked,
    /// Whether the reading stopped at [`MAX_RUNS_READ`] runs.
    pub cut: bool,
}

/// What the runs read so far have in common.
#[derive(Default)]
struct Tally {
    first: Option<Effective>,
    mixed: bool,
    runs: usize,
    counted: (usize, usize),
}

impl Tally {
    fn run(&mut self, now: Effective) {
        self.runs = self.runs.saturating_add(1);
        match &self.first {
            None => self.first = Some(now),
            Some(first) => self.mixed |= *first != now,
        }
    }

    fn shape(&mut self, unchecked: bool) {
        self.counted.0 = self.counted.0.saturating_add(usize::from(unchecked));
        self.counted.1 = self.counted.1.saturating_add(1);
    }

    fn unchecked(&self) -> Unchecked {
        match self.counted {
            (0, _) => Unchecked::Never,
            (some, all) if some == all => Unchecked::Every,
            _ => Unchecked::Partly,
        }
    }
}

/// The language the runs of the shapes `ids` of a page are in, in a drawing whose language is `document`. With `range`, the characters `start..end` of the one shape named (a point is
/// the run before it); without, every run of every shape the text of `ids` reaches, as `text.format` does. An offset outside the text is refused as `text.format` refuses it.
pub fn read_language(doc: &Document, page: u32, ids: &[u32], range: Option<(usize, usize)>, document: &Tag) -> Result<LanguageRead, Problem> {
    let shapes = match range {
        Some(_) => vec![single(doc, page, ids)?],
        None => text_targets(doc, page, ids)?,
    };
    let res = Resolver::new(doc);
    let mut ctx = eval_ctx();
    let reader = Reader::new(doc, &mut ctx);
    // One reader for the texts of all the shapes.
    let worked = Worked::new(doc);
    let mut tally = Tally::default();
    let mut cut = false;
    'shapes: for at in &shapes {
        let sheet = SheetRef::Shape(at.clone());
        let shown = shown_parts_with(&worked, at);
        let rows = match range {
            Some((start, end)) => {
                let total = total_chars(&shown);
                check_range(start, end, total)?;
                rows_of_range(&shown, start, end, total).0
            }
            None => {
                let named = rows_named(&shown, Kind::Run);
                if named.is_empty() { vec![0] } else { named }
            }
        };
        tally.shape(reader.num(&sheet, &CellAddr::direct("NoProofing"), 0.0) != 0.0);
        for row in rows {
            if tally.runs >= MAX_RUNS_READ {
                cut = true;
                break 'shapes;
            }
            let saved = lang::saved_value(&res, &sheet, &row_addr("Character", row, "LangID"));
            tally.run(lang::effective(saved, document));
        }
    }
    let first = tally.first.clone().unwrap_or_else(|| Effective::Language(document.clone()));
    let said = if tally.mixed { Said::Mixed } else { Said::One(first.clone()) };
    Ok(LanguageRead { said, first, unchecked: tally.unchecked(), cut })
}
