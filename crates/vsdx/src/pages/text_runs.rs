//! The runs of a text with the numbers that the program that opens a VSDX file gives them (of `docs/commands/file.md`).
//!
//! That program does not look for the row that a mark names. It gives row 0 of `Character` to the first run of a text, row 1 to the second, and so on, and the same for `Paragraph` and `Tabs`. A drawing
//! here can say one row for several runs, or have words before the first mark: the readers of the other formats make such texts, and DiaCraft reads them by the numbers. So a text is written with the marks 0, 1, 2
//! of each kind in order, the first before the first word, and with a row for each. A row that takes the place of another says all that the other said, with what it took from the master, the style and the
//! theme, and **each row of letters and paragraphs past the first states every cell**, for that program takes one that is left out from nowhere.
//!
//! **A shape that the file saved into holds with this text and these rows is left as it is**, whoever wrote the file. One whose words or formats were edited is numbered: its text is written anew then, and
//! the numbers that it had show the wrong formats in that program.
//!
//! **Masters go first.** The words of a master shape are numbered, and each shape that shows them, that lays rows of its own over the master's, or whose words read the master's first row by having no mark,
//! is given its rows by what it read before. A row that a formula names by its number stays where it stands ([`named_rows`]).
//!
//! **The work and the cells are bounded.** A text of 20,000 runs takes 20,000 rows of 17 cells. A drawing gets [`MOST_LOOKS`] looks at parts of texts, rows and formulas and [`MOST_CELLS`] cells, and what would pass
//! either is written with the numbers it has. So is a drawing with two pages, or two masters, of one number, which no place in it can be told by.

mod blanks;
mod change;
mod each_kind;
mod kind;
mod named_rows;
mod new_rows;
mod numbering;
mod of_master;
mod on_first_rows;
mod row_set;
mod stretch;

pub use on_first_rows::on_first_rows_again;

use std::borrow::Cow;
use std::cell::{Cell as Counter, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::lang::{KeptStyles, LineLetters, Tag, fallback_language, parse};
use diacraft_doc::whole_row::Unsaid;
use diacraft_doc::{Document, Owner, Resolver, RowKey, Shape, ShapeList, ShapeRef, SheetRef, Text};

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;
use crate::pages::table_words;

use change::Change;
use each_kind::{EachKind, RunRows};
use kind::Kind;
use named_rows::NamedRows;
use new_rows::{NewRows, NotMade, RowMaker, section_of};
use numbering::{Numbering, numbering};
use of_master::{OfMaster, moved};

/// The cells that a whole row states, at the most: a row of letters.
pub(crate) const CELLS_OF_A_ROW: u64 = 17;
/// The most XML items of one cell of a row that is made: the element and four attributes.
pub(crate) const MOST_ITEMS_A_CELL: u64 = 5;
/// The most XML items of a row beside its cells: the row with its attributes, and its section where the shape had none. (A row that `text_rows` writes as deleted takes no more.)
pub(crate) const MOST_ITEMS_A_ROW: u64 = 5;
/// The XML items of one mark of a text: its element and its attribute.
pub(crate) const MOST_ITEMS_A_MARK: u64 = 2;

/// The most parts of texts, rows, cells and formulas that are looked at.
const MOST_LOOKS: usize = 50_000_000;

/// The most cells that the rows of a drawing are given: rows of letters for 110,000 runs.
const MOST_CELLS: usize = 2_000_000;

/// What the walk of a drawing's shapes needs to know.
struct Walk<'d> {
    /// The drawing as it was given.
    given: Resolver<'d>,
    /// The drawing that the file saved into reads as.
    held: Option<&'d Document>,
    /// The rows that formulas name.
    named: NamedRows,
    /// The master shapes whose rows have other numbers than they had.
    masters: HashMap<ShapeRef, OfMaster>,
    styles_past_first: bool,
    /// What a row says for its face and its language where the drawing says none.
    unsaid: Unsaid<'d>,
    /// The drawing's language, for the runs that take theirs from their letters.
    language: Tag,
    /// The kept styles of the drawing, listed once for all its shapes.
    kept: KeptStyles,
    /// What is left of [`MOST_LOOKS`].
    looks: Counter<usize>,
    /// What is left of [`MOST_CELLS`].
    cells: Counter<usize>,
}

/// A shape on its way through the walk.
struct Here<'s> {
    at: ShapeRef,
    shape: &'s Shape,
    /// The shape of the master that it stands for, as the drawing holds it.
    master: Option<ShapeRef>,
}

impl<'d> Walk<'d> {
    /// The changes of the master shapes. What becomes of their rows is kept for the shapes that stand for them.
    fn masters(&mut self) -> Result<Vec<Change>, NotMade> {
        let doc = self.given.document();
        let mut changes = Vec::new();
        for (place, master) in doc.masters.iter().enumerate() {
            let old = self.held.and_then(|held| held.masters.iter().find(|old| old.id == master.id));
            if old.is_some_and(|old| old.shapes == master.shapes) {
                continue;
            }
            let filed = Filed::of(old.map(|old| &old.shapes));
            let mut found: Vec<(ShapeRef, OfMaster)> = Vec::new();
            let mut ended = Ok(());
            each_shape(&master.shapes, |path, shape| {
                if ended.is_err() || shape.del || !may_need_numbers(shape) || is_as_filed(shape, &filed) {
                    return;
                }
                let here = Here { at: ShapeRef { owner: Owner::Master(master.id), path: path.to_vec() }, shape, master: None };
                match self.change_of(&here, place, &self.given) {
                    Ok((change, runs)) => {
                        changes.extend(change);
                        found.extend(OfMaster::of(&runs).map(|rows| (here.at, rows)));
                    }
                    Err(why) => ended = Err(why),
                }
            });
            ended?;
            self.masters.extend(found);
        }
        Ok(changes)
    }

    /// The changes of the shapes of the pages, which stand for the masters of `written`. `None` where the bounds end while a shape has to follow its master.
    fn pages(&self, written: &Document) -> Option<Vec<Change>> {
        let under = Resolver::new(written);
        let mut changes = Vec::new();
        for (place, page) in self.given.document().pages.iter().enumerate() {
            let old = self.held.and_then(|held| held.pages.iter().find(|old| old.id == page.id));
            if self.masters.is_empty() && old.is_some_and(|old| old.shapes == page.shapes) {
                continue;
            }
            let filed = Filed::of(old.map(|old| &old.shapes));
            let mut ended = false;
            each_shape(&page.shapes, |path, shape| {
                let linked = shape.master.is_some() || shape.master_shape.is_some();
                if ended || shape.del || !(linked || may_need_numbers(shape)) {
                    return;
                }
                let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
                let master = if linked { self.given.master_step(&at).ok().flatten().map(|step| step.shape) } else { None };
                let follows = master.as_ref().is_some_and(|master| self.masters.contains_key(master));
                if !follows && (!may_need_numbers(shape) || is_as_filed(shape, &filed)) {
                    return;
                }
                match self.change_of(&Here { at, shape, master }, place, &under) {
                    Ok((change, _)) => changes.extend(change),
                    // A shape that does not follow a master is written as it is, and so are the ones after it.
                    Err(_) => ended = true,
                }
            });
            if ended {
                return self.masters.is_empty().then_some(changes);
            }
        }
        Some(changes)
    }

    /// What the shape `here`, on the page or in the master at `place`, is written with, and the rows that its own runs stood on. `under` holds the masters as they are written.
    fn change_of(&self, here: &Here<'_>, place: usize, under: &Resolver<'_>) -> Result<(Option<Change>, RunRows), NotMade> {
        let nothing = || (None, EachKind::default());
        let master = here.master.as_ref().and_then(|master| self.given.shape(master)).map(AsRef::as_ref);
        let own = here.shape.text.as_deref();
        let Some(shown) = own.or_else(|| master?.text.as_deref()) else { return Ok(nothing()) };
        if !takes(&self.looks, shown.parts.len().saturating_mul(3).saturating_add(1)) {
            return Err(NotMade::Bound);
        }
        let sheet = &here.shape.sheet;
        let other_style = sheet.links.text.is_some() && master.is_some_and(|master| master.sheet.links.text != sheet.links.text);
        let of_master = here.master.as_ref().and_then(|master| self.masters.get(master));
        let maker = RowMaker {
            given: &self.given,
            under,
            sheet: SheetRef::Shape(here.at.clone()),
            shape: here.shape,
            master: here.master.as_ref().and_then(|master| under.shape(master)).map(AsRef::as_ref),
            of_master,
            shows_the_master: own.is_none() && !other_style,
            styles_past_first: self.styles_past_first,
            unsaid: self.unsaid,
            letters: LineLetters::of(&shown.parts, usize::MAX),
            language: &self.language,
            kept: &self.kept,
            looks: &self.looks,
            cells: &self.cells,
            made: RefCell::default(),
        };
        // A deleted section, and a second one of the name, keep their marks: no row can be put there.
        let mut stays = EachKind::of(|kind| section_of(here.shape, kind).is_err());
        loop {
            let numbered = own.and_then(|text| self.numbers(here, text, &mut stays));
            let mut rows: EachKind<Option<NewRows>> = EachKind::default();
            let mut blocked = false;
            for kind in Kind::ALL {
                let of_own = numbered.as_ref().and_then(|numbered| numbered.runs.get(kind).as_deref());
                let runs = of_own.or_else(|| of_master.filter(|_| own.is_none())?.runs.get(kind).as_deref());
                let mut named = runs.map_or_else(|| Cow::Owned(rows_named(shown, kind)), Cow::Borrowed);
                // Words with no mark before them read the first row, which their master may be written with another one in place of.
                let is_another = of_master.is_some_and(|master| master.others.get(kind).contains(&0));
                if own.is_some() && is_another && !named.contains(&0) && begins_unmarked(shown, kind) {
                    named.to_mut().insert(0, 0);
                }
                match maker.rows(kind, &named, runs.is_some()) {
                    Ok(made) => *rows.get_mut(kind) = made,
                    // The text keeps the marks of the stops it has. (A second refusal is of stops that no mark moves.)
                    Err(NotMade::Stops) => {
                        blocked = blocked || !*stays.get(kind);
                        *stays.get_mut(kind) = true;
                    }
                    Err(NotMade::Bound) => return Err(NotMade::Bound),
                }
            }
            if blocked {
                continue;
            }
            let runs = numbered.as_ref().map(|numbered| numbered.runs.clone()).unwrap_or_default();
            let text = self.text_of(here.shape, numbered, &rows);
            let change = Change { owner: here.at.owner, place, path: here.at.path.clone(), text, rows };
            return Ok((Some(change).filter(|change| !change.is_empty()), runs));
        }
    }

    /// The runs of `text`, the shape's own, with their numbers. A kind of which a formula names a row that would say something else keeps its marks, and is one of `stays` then.
    fn numbers(&self, here: &Here<'_>, text: &Text, stays: &mut EachKind<bool>) -> Option<Numbering> {
        let says = EachKind::of(|kind| {
            let first = section_of(here.shape, kind).ok().flatten().and_then(|section| section.row(&RowKey::Ix(0)));
            first.is_some_and(|row| !row.del && !row.cells.is_empty())
        });
        loop {
            let numbered = numbering(&text.parts, says, *stays)?;
            let mut asks_another = false;
            for kind in Kind::ALL {
                let Some(runs) = numbered.runs.get(kind) else { continue };
                if self.named.holds_one_of(&here.at, here.master.as_ref(), kind, &moved(runs)) {
                    *stays.get_mut(kind) = true;
                    asks_another = true;
                }
            }
            if !asks_another {
                return Some(numbered);
            }
        }
    }

    /// The text of `shape` with the parts of `numbered`, where its marks are others, and with what an `.odg` named for its paragraphs and runs beside the rows as `rows` has them. `None` for a text that stays
    /// as it is.
    fn text_of(&self, shape: &Shape, numbered: Option<Numbering>, rows: &EachKind<Option<NewRows>>) -> Option<Arc<Text>> {
        let given = shape.text.as_ref()?;
        let (runs, parts) = numbered.map(|numbered| (numbered.runs, numbered.parts)).unzip();
        let stamped = change::restamped(shape, given, &runs.unwrap_or_default(), rows, &self.looks);
        let Some(parts) = parts else { return stamped };
        let mut text = stamped.unwrap_or_else(|| Arc::clone(given));
        Arc::make_mut(&mut text).parts = parts;
        Some(text)
    }
}

/// The drawing `doc` with the runs of its texts numbered, or `None` when they are so (the common case, which copies nothing). `held` is the drawing the file reads as, for a save into it. `unsaid` is what a
/// row says for its face and its language where the drawing says none; it is asked for when a text may need numbers.
pub(crate) fn text_runs<'u>(doc: &Document, held: Option<&Document>, unsaid: impl FnOnce() -> Unsaid<'u>) -> Option<Document> {
    if !asks_for_numbers(doc, held) || has_a_number_twice(doc) || held.is_some_and(has_a_number_twice) {
        return None;
    }
    let (looks, cells) = (Counter::new(MOST_LOOKS), Counter::new(MOST_CELLS));
    let given = Resolver::new(doc);
    let named = NamedRows::of(&given, |wanted| takes(&looks, wanted))?;
    let styles_past_first = doc.styles.iter().any(|style| {
        let of_text = style.sheet.sections.iter().filter(|section| Kind::ALL.iter().any(|kind| section.name.as_str() == kind.section()));
        of_text.flat_map(|section| section.rows.iter()).any(|row| row.ix.is_some_and(|ix| ix > 0))
    });
    let unsaid = unsaid();
    let language = parse(unsaid.language).unwrap_or_else(|_| fallback_language());
    let mut walk =
        Walk { given, held, named, masters: HashMap::new(), styles_past_first, unsaid, language, kept: KeptStyles::default(), looks, cells };
    let masters = walk.masters().ok()?;
    let with_masters = changed(doc, None, &masters);
    let pages = walk.pages(with_masters.as_ref().unwrap_or(doc))?;
    if pages.is_empty() { with_masters } else { changed(doc, with_masters, &pages) }
}

/// The drawing `doc`, or `out` where it was copied already, with the changes `changes`. `None` where there are none.
fn changed(doc: &Document, out: Option<Document>, changes: &[Change]) -> Option<Document> {
    if changes.is_empty() {
        return out;
    }
    let mut out = out.unwrap_or_else(|| doc.clone());
    for change in changes {
        change.write(&mut out);
    }
    table_words::stamped_again(doc, &mut out);
    Some(out)
}

/// Whether two pages, or two masters, have one number.
fn has_a_number_twice(doc: &Document) -> bool {
    let (mut pages, mut masters) = (HashSet::new(), HashSet::new());
    !doc.pages.iter().all(|page| pages.insert(page.id)) || !doc.masters.iter().all(|master| masters.insert(master.id))
}

/// Whether `shape` holds a section of text rows, or a mark in its words. Any other shape is written as it is.
fn may_need_numbers(shape: &Shape) -> bool {
    let marked = || shape.text.as_deref().is_some_and(|text| text.parts.iter().any(|part| Kind::of_mark(part).is_some()));
    let rows = || shape.sheet.sections.iter().any(|section| Kind::ALL.iter().any(|kind| section.name.as_str() == kind.section()));
    rows() || marked()
}

/// Whether a shape of the drawing may need numbers that the file does not hold so. (The walk itself is made only then.)
fn asks_for_numbers(doc: &Document, held: Option<&Document>) -> bool {
    let asks = |shapes: &ShapeList, old: Option<&ShapeList>| {
        if old.is_some_and(|old| old == shapes) {
            return false;
        }
        let mut found = false;
        each_shape(shapes, |_, shape| found = found || may_need_numbers(shape));
        found
    };
    let old_page = |id| held.and_then(|held| held.pages.iter().find(|page| page.id == id)).map(|page| &page.shapes);
    let old_master = |id| held.and_then(|held| held.masters.iter().find(|master| master.id == id)).map(|master| &master.shapes);
    doc.masters.iter().any(|master| asks(&master.shapes, old_master(master.id))) || doc.pages.iter().any(|page| asks(&page.shapes, old_page(page.id)))
}

/// Whether the file holds the shape with this text, these rows and this master.
fn is_as_filed(shape: &Shape, filed: &Filed<'_>) -> bool {
    let words = |shape: &Shape| shape.text.as_deref().map(|text| text.parts.clone());
    filed.shape(shape.id).is_some_and(|old| {
        let same_rows = |kind: Kind| match (section_of(old, kind), section_of(shape, kind)) {
            (Ok(old), Ok(now)) => old == now,
            (old, now) => old.is_err() && now.is_err(),
        };
        (old.master, old.master_shape) == (shape.master, shape.master_shape) && (words(old) == words(shape)) && Kind::ALL.into_iter().all(same_rows)
    })
}

/// The rows of `kind` that the marks of `text` name, each once; the first, which a text with no mark reads, only where one names it.
fn rows_named(text: &Text, kind: Kind) -> Vec<u32> {
    let named: BTreeSet<u32> = text.parts.iter().filter_map(Kind::of_mark).filter(|(of, _)| *of == kind).map(|(_, ix)| ix).collect();
    named.into_iter().collect()
}

/// Whether `text` has words before the first mark of `kind`.
fn begins_unmarked(text: &Text, kind: Kind) -> bool {
    let first = text.parts.iter().find(|part| numbering::draws(part) || Kind::of_mark(part).is_some_and(|(of, _)| of == kind));
    first.is_some_and(numbering::draws)
}

/// Takes `wanted` from what is `left`. → whether there was as much; what is left stays when there was not.
fn takes(left: &Counter<usize>, wanted: usize) -> bool {
    let Some(rest) = left.get().checked_sub(wanted) else { return false };
    left.set(rest);
    true
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/pages/text_runs/tests.rs"]
mod tests;
