//! The rows of letters, paragraphs and tabs that a shape is written with: the ones its words use.
//!
//! A marker in the text of a shape names the row of `Character`, `Paragraph` or `Tabs` that formats what follows it, and a text with no marker takes the first row. In
//! the files of the program that opens ours **each row past the first is named by a marker**, and a shape on a page that shows
//! fewer formats than its master says so with a deleted row. A drawing here can hold a row that no words use: a master states one, or a person types over a
//! text of two formats. Such a row is not written, and one that the words of the master shape name is written as deleted.
//!
//! A row that no words used in the file saved into stays as that file has it, whoever wrote it. So does a row of a master that the words of one of its shapes name. Such a row is deleted on no
//! other shape of the master: the program that opens the file shows no word of a shape that deletes a row which the words of its master do not use. So a shape that marks such a row as deleted already is
//! written without the mark, where the words of the master named the row in the file.
//!
//! A formula can name such a row by its number (`Char.Size[2]`). The shape that has the formula, itself or from its master, keeps every row of that section.
//!
//! **The work and the marks are bounded.** Each shape of a page can delete every row of its master, so a small file could ask for the product of the two. A drawing gets
//! [`MOST_DELETED`] marks and [`MOST_LOOKS`] looks, and a shape that would pass either is written as it is.

pub(super) mod formula_rows;
mod instances;

use std::cell::{Cell, OnceCell};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{
    Document, FormulaSlot, MAX_ROWS_PER_SECTION, Owner, Page, Resolver, Row, Section, SectionKey, Shape, ShapeRef, SheetRef, Text, TextPart,
};
use diacraft_formula::reference_spans;

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;
use crate::pages::table_words;

use formula_rows::{cells_in, says_a_section, section_asked};
use instances::each_instance;

/// The sections whose rows the markers of a text name.
const SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// The most rows that the shapes of a drawing are given as deleted. The sample files hold 418 in all.
const MOST_DELETED: usize = 100_000;

/// The most rows of masters, parts of texts and cells that are looked at for the shapes of the pages, and bytes of the formulas that say a section's name.
const MOST_LOOKS: usize = 20_000_000;

/// How many bytes of a formula one look goes over for the name of a section.
const BYTES_A_LOOK: usize = 16;

/// What the walk of a drawing's shapes has found.
struct Walk<'d> {
    resolver: Resolver<'d>,
    /// The drawing that the file saved into reads as.
    held: Option<Resolver<'d>>,
    /// The master shapes that hold a row past the first.
    masters: HashMap<ShapeRef, OfMaster>,
    /// The rows of each master shape that the words of a shape standing for it name.
    lent: HashMap<ShapeRef, Rows>,
    /// The same for the master shapes of the file, gathered when a master first holds a row that nobody names. `None` in it when the looks were used up.
    lent_there: OnceCell<Option<HashMap<ShapeRef, Rows>>>,
    /// Whether a master shape has other rows than in the file, or words that name others: a shape on a page that did not change can then need other rows.
    changed: bool,
    /// What [`Walk::asked_by`] said of the master shapes that were looked at for a shape of theirs.
    asked: HashMap<ShapeRef, Asked>,
    found: Vec<Unused>,
    /// What is left of [`MOST_LOOKS`].
    looks: Cell<usize>,
    /// What is left of [`MOST_DELETED`].
    marks: Cell<usize>,
}

/// The rows past the first of a master shape.
struct OfMaster {
    /// The ones that its own words name: a shape that stands for it and shows fewer is given the others as deleted.
    named: Rows,
    /// The others that it is written with: a shape that stands for it and marks one as deleted is written without the mark.
    spare: Rows,
}

/// A shape as the file saved into holds it.
struct InFile<'d> {
    at: ShapeRef,
    shape: &'d Shape,
    /// The master shape that it stands for there.
    master: Option<&'d Shape>,
}

/// The rows of one shape that no words use.
struct Unused {
    at: ShapeRef,
    /// The ones that go from the shape, the marks that it loses among them.
    gone: Rows,
    /// The ones its master shape has, which it is given as deleted.
    deleted: Rows,
}

/// Whose words name a row past the first of a master shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keeper {
    /// The master shape's own: a shape that stands for it and shows fewer formats is given the row as deleted.
    ItsWords,
    /// Those of a shape that stands for it, and not its own: the row stays, and is deleted on no other shape.
    AShape,
    Nobody,
}

/// What becomes of a row past the first where a shape on a page is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// It is written as it is.
    Stays,
    /// The shape is written without it.
    Goes,
    /// The shape is written with it marked as deleted.
    Deleted,
}

/// The `IX` of rows past the first, for each of [`SECTIONS`].
type Rows = [BTreeSet<u32>; 3];

/// Of which of [`SECTIONS`] a formula names a row past the first by its number.
type Asked = [bool; 3];

impl<'d> Walk<'d> {
    /// The master shapes that hold a row past the first.
    fn masters(&mut self) {
        for master in self.resolver.document().masters.iter() {
            if !self.resolver.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
                continue;
            }
            let old = self.held.as_ref().and_then(|held| held.master(master.id));
            let filed = Filed::of(old.map(|old| &old.shapes));
            each_shape(&master.shapes, |path, shape| {
                let own = rows_of(shape);
                self.changed = self.changed || (old.is_some() && self.is_changed(&own, &filed, shape));
                if shape.del || is_empty(&own) {
                    return;
                }
                let at = ShapeRef { owner: Owner::Master(master.id), path: path.to_vec() };
                let (used, lent) = (named(shape.text.as_deref()), self.lent.get(&at));
                let keeper = |section, ix| keeper_of(has(&used, section, ix), lent.is_some_and(|lent| has(lent, section, ix)));
                let idle = pick(&own, |section, ix| keeper(section, ix) == Keeper::Nobody);
                // The shape is written with all its rows when the looks are used up.
                let before = self.in_the_file(at.owner, &filed, shape);
                let gone = self.gone_from_a_master(idle, before.as_ref()).unwrap_or_default();
                let named = pick(&own, |section, ix| keeper(section, ix) == Keeper::ItsWords);
                let spare = pick(&own, |section, ix| keeper(section, ix) != Keeper::ItsWords);
                self.masters.insert(at.clone(), OfMaster { named, spare });
                if !is_empty(&gone) {
                    self.found.push(Unused { at, gone, deleted: Rows::default() });
                }
            });
        }
    }

    /// The rows of `idle`, which neither the words of a master shape nor those of a shape that stands for it name, that go from it: [`Walk::without_the_files`], where a row that a shape used there did not
    /// stand unused. `None` when the looks are used up.
    fn gone_from_a_master(&self, idle: Rows, before: Option<&InFile<'_>>) -> Option<Rows> {
        let (Some(old), Some(held), false) = (before, self.held.as_ref(), is_empty(&idle)) else { return Some(idle) };
        let lent = self.lent_there.get_or_init(|| lent_in(held, |looks| takes(&self.looks, looks))).as_ref()?.get(&old.at);
        self.without_the_files(idle, before, |old, _| pick(&rows_of(old.shape), |section, ix| !lent.is_some_and(|lent| has(lent, section, ix))))
    }

    /// Whether the file holds the master shape `shape`, whose rows past the first are `own`, with other rows, or with words that name others.
    fn is_changed(&self, own: &Rows, filed: &Filed<'_>, shape: &Shape) -> bool {
        let old = filed.shape(shape.id);
        if !takes(&self.looks, parts_of(shape).saturating_add(old.map_or(0, parts_of))) {
            return false;
        }
        old.map(rows_of).unwrap_or_default() != *own || named(old.and_then(|old| old.text.as_deref())) != named(shape.text.as_deref())
    }

    /// Settles which rows go from the master shapes: none of a section that a formula names a row of by its number, one of the master shape itself or one of a shape that stands for it, which reads the
    /// row there. Then takes the ones that go out of what the master shapes are written with.
    fn settle_masters(&mut self) {
        if self.found.is_empty() {
            return;
        }
        // With no looks left every section counts as asked for, and the shape is written with all its rows.
        let asked_by = |shape: &Shape| self.asked_by(shape).unwrap_or([true; 3]);
        let own = |unused: &Unused| self.resolver.shape(&unused.at).map_or([true; 3], |shape| asked_by(shape));
        let mut asked: HashMap<ShapeRef, Asked> = self.found.iter().map(|unused| (unused.at.clone(), own(unused))).collect();
        each_instance(&self.resolver, |shape, master| {
            if let Some(held) = master().and_then(|at| asked.get_mut(&at)).filter(|held| **held != [true; 3]) {
                *held = either(*held, asked_by(shape));
            }
        });
        for unused in &mut self.found {
            let asked = asked.get(&unused.at).copied().unwrap_or_default();
            unused.gone = pick(&unused.gone, |section, _| !is_asked(asked, section));
            if let Some(of_master) = self.masters.get_mut(&unused.at) {
                of_master.spare = pick(&of_master.spare, |section, ix| !has(&unused.gone, section, ix));
            }
        }
        self.found.retain(|unused| !is_empty(&unused.gone));
    }

    /// The shapes of the page that hold a row past the first, themselves or by their masters. A page that the file holds as it is keeps its rows, unless a master changed.
    fn page(&mut self, page: &'d Page) {
        let old = self.held.as_ref().and_then(|held| held.page(page.id));
        if !self.changed && old.is_some_and(|old| old.shapes == page.shapes) {
            return;
        }
        let filed = Filed::of(old.map(|old| &old.shapes));
        each_shape(&page.shapes, |path, shape| {
            let own = rows_of(shape);
            let linked = shape.master.is_some() || shape.master_shape.is_some();
            if shape.del || (is_empty(&own) && !(linked && !self.masters.is_empty())) {
                return;
            }
            let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
            let step = self.resolver.master_step(&at).ok().flatten();
            let of_master = step.as_ref().and_then(|step| self.masters.get(&step.shape));
            if is_empty(&own) && of_master.is_none() {
                return;
            }
            // A shape with no text of its own shows its master's, whose markers name the shape's rows too.
            let shown = shape.text.as_deref().or_else(|| step.as_ref().and_then(|step| self.resolver.shape(&step.shape))?.text.as_deref());
            if !takes(&self.looks, of_master.map_or(0, |rows| count(&rows.named)).saturating_add(shown.map_or(0, |text| text.parts.len()))) {
                return;
            }
            let used = named(shown);
            let lost = |rows: &OfMaster| pick(&marks_of(shape), |section, ix| loses_its_mark(has(&used, section, ix), has(&rows.spare, section, ix)));
            let lost = of_master.map(lost).unwrap_or_default();
            let of_master = of_master.map(|rows| shown_here(shape, &rows.named)).unwrap_or_default();
            let fate = |section, ix| fate_of(has(&used, section, ix), has(&of_master, section, ix));
            // A row of the shape's own that is to be marked goes too: the file may hold no such row in the shape, and no mark either.
            let gone = pick(&own, |section, ix| fate(section, ix) != Fate::Stays);
            let deleted = pick(&of_master, |section, ix| fate(section, ix) == Fate::Deleted);
            if is_empty(&gone) && is_empty(&deleted) && is_empty(&lost) {
                return;
            }
            // The looks may end between two questions: the shape is then written as it is, and never with a part of the change.
            let before = self.in_the_file(at.owner, &filed, shape);
            let Some(gone) = self.without_the_files(gone, before.as_ref(), |old, _| rows_of(old.shape)) else { return };
            let Some(deleted) = self.without_the_files(deleted, before.as_ref(), unmarked_in) else { return };
            let Some(lost) = self.without_the_files(lost, before.as_ref(), |old, _| spare_marks_in(old)) else { return };
            if is_empty(&gone) && is_empty(&deleted) && is_empty(&lost) {
                return;
            }
            let Some(asked) = self.asked_of(shape, step.as_ref().map(|step| &step.shape)) else { return };
            let deleted = pick(&deleted, |section, _| !is_asked(asked, section));
            // A row that is marked is replaced where it stands, so that its section keeps what else it holds.
            let gone = pick(&joined(gone, lost), |section, ix| !is_asked(asked, section) && !has(&deleted, section, ix));
            if (!is_empty(&gone) || !is_empty(&deleted)) && takes(&self.marks, count(&deleted)) {
                self.found.push(Unused { at, gone, deleted });
            }
        });
    }

    /// `shape`, one of `owner`, as the file holds it, standing for the same master shape. `None` where the file does not say which of its rows stay.
    fn in_the_file(&self, owner: Owner, filed: &Filed<'d>, shape: &Shape) -> Option<InFile<'d>> {
        let (path, old) = filed.placed(shape.id).filter(|(_, old)| (old.master, old.master_shape) == (shape.master, shape.master_shape))?;
        // The words of a shape with none of its own are its master's, which it now shows no more.
        if old.text.is_none() && shape.text.is_some() {
            return None;
        }
        let held = self.held.as_ref()?;
        let at = ShapeRef { owner, path: path.to_vec() };
        let step = held.master_step(&at).ok().flatten();
        Some(InFile { at, shape: old, master: step.and_then(|step| held.shape(&step.shape)).map(Arc::as_ref) })
    }

    /// The rows of `idle`, which no words of a shape use, without the ones that stand so in the file: `there` says the row of the shape as the file holds it, `before`, and its words use the row no more
    /// than the ones of the shape do now. `None` when the looks are used up: nobody knows then which rows the file has.
    fn without_the_files(&self, idle: Rows, before: Option<&InFile<'_>>, there: impl Fn(&InFile<'_>, &Rows) -> Rows) -> Option<Rows> {
        if is_empty(&idle) {
            return Some(idle);
        }
        let Some(old) = before else { return Some(idle) };
        // The master shape is asked for each shape that stands for it: its sections count too.
        let rows = |shape: &Shape| shape.sheet.sections.iter().map(|section| section.rows.len().saturating_add(1)).fold(0, usize::saturating_add);
        let looks = |shape: &Shape| rows(shape).saturating_add(parts_of(shape));
        if !takes(&self.looks, looks(old.shape).saturating_add(old.master.map_or(0, looks))) {
            return None;
        }
        // A shape with no text of its own showed the words of its master there too.
        let shown = old.shape.text.as_deref().or_else(|| old.master?.text.as_deref());
        let (stood, used) = (there(old, &idle), named(shown));
        Some(pick(&idle, |section, ix| !stays_as_filed(has(&stood, section, ix), has(&used, section, ix))))
    }

    /// [`Walk::asked_by`] of a shape on a page and of the master shape at `master` that it stands for, whose formulas are its own too.
    fn asked_of(&mut self, shape: &Shape, master: Option<&ShapeRef>) -> Option<Asked> {
        let own = self.asked_by(shape)?;
        let Some(at) = master else { return Some(own) };
        if let Some(known) = self.asked.get(at) {
            return Some(either(own, *known));
        }
        // The looks that end at a master shape are not asked for again by its next shape: it counts as asked for everywhere, so that its shapes are written as they are.
        let of_master = self.resolver.shape(at).map_or(Some(Asked::default()), |shape| self.asked_by(shape)).unwrap_or([true; 3]);
        self.asked.insert(at.clone(), of_master);
        Some(either(own, of_master))
    }

    /// The sections of which a formula of `shape` names a row past the first by its number. `None` when the looks are used up: each cell takes one and one more for every [`BYTES_A_LOOK`] of its formula,
    /// and a formula that says a section's name one for each byte, for it is read again to find what it names.
    fn asked_by(&self, shape: &Shape) -> Option<Asked> {
        let mut asked = Asked::default();
        for cell in cells_in(&shape.sheet) {
            let source = if let FormulaSlot::Local(formula) = &cell.formula { &*formula.source } else { "" };
            if !takes(&self.looks, (source.len() / BYTES_A_LOOK).saturating_add(1)) {
                return None;
            }
            if !says_a_section(source) {
                continue;
            }
            if !takes(&self.looks, source.len()) {
                return None;
            }
            for span in reference_spans(source).into_iter().flatten() {
                if let Some(slot) = section_asked(&span.reference).and_then(|section| asked.get_mut(section)) {
                    *slot = true;
                }
            }
        }
        Some(asked)
    }
}

/// The drawing `doc` with the rows that its words use, or `None` when it holds no others (the common case, which copies nothing).
///
/// `held` is the drawing the file reads as, for a save into it. With no `held`, every row that no words use goes.
pub(crate) fn text_rows(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let (looks, marks) = (Cell::new(MOST_LOOKS), Cell::new(MOST_DELETED));
    let resolver = Resolver::new(doc);
    let lent = lent_in(&resolver, |_| true).unwrap_or_default();
    let mut walk = Walk {
        resolver,
        held: held.map(Resolver::new),
        masters: HashMap::new(),
        lent,
        lent_there: OnceCell::new(),
        changed: false,
        asked: HashMap::new(),
        found: Vec::new(),
        looks,
        marks,
    };
    walk.masters();
    walk.settle_masters();
    for page in doc.pages.iter() {
        if walk.resolver.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            walk.page(page);
        }
    }
    if walk.found.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    for unused in &walk.found {
        take_out(&mut out, unused);
    }
    table_words::stamped_again(doc, &mut out);
    Some(out)
}

/// Finds the rows that the shapes of the pages of a drawing use of their master shapes. A shape whose words name such a row reads its cells there, also beside a row of its own.
/// `may_look` is asked before a text is looked at; the answer is `None` when it says no.
fn lent_in(resolver: &Resolver<'_>, may_look: impl Fn(usize) -> bool) -> Option<HashMap<ShapeRef, Rows>> {
    let (mut lent, mut ended) = (HashMap::<ShapeRef, Rows>::new(), false);
    each_instance(resolver, |shape, master| {
        ended = ended || !may_look(parts_of(shape).saturating_add(1));
        let used = if ended { Rows::default() } else { named(shape.text.as_deref()) };
        if is_empty(&used) {
            return;
        }
        if let Some(at) = master() {
            for (all, more) in lent.entry(at).or_default().iter_mut().zip(used) {
                all.extend(more);
            }
        }
    });
    (!ended).then_some(lent)
}

/// Takes the rows of `unused` out of its shape, and marks the ones of its master as deleted there.
fn take_out(doc: &mut Document, unused: &Unused) {
    // The walk found the shape in the drawing this is a copy of.
    let Some(mut counted) = doc.counted_mut(&SheetRef::Shape(unused.at.clone())) else { return };
    for ((name, gone), deleted) in SECTIONS.iter().zip(&unused.gone).zip(&unused.deleted) {
        let key = SectionKey::new(name, None);
        if !gone.is_empty()
            && let Ok(section) = counted.section_mut(&key)
        {
            section.retain_rows(|row| row.ix.is_none_or(|ix| !gone.contains(&ix)));
            if section.rows.is_empty() && section.cells.is_empty() {
                counted.remove_sections(|section| section.name.as_str() == *name && section.ix.is_none() && section.rows.is_empty());
            }
        }
        // Refused only where the shape holds as many sections as one may.
        if !deleted.is_empty()
            && let Ok(section) = counted.section_mut(&key)
        {
            mark_deleted(section, deleted);
            section.sort_rows_by_key(|row| row.ix);
        }
    }
}

/// Holds the rows `deleted` of `section` as deleted, as far as a section holds rows. A row that the section has is replaced where it stands, and the others are put after its rows **all at once**:
/// the unknown nodes of the section are moved by one reading of them, where a row made at a time reads them all for each row (many rows and many nodes: their product).
fn mark_deleted(section: &mut Section, deleted: &BTreeSet<u32>) {
    let row = |ix| Arc::new(Row { ix: Some(ix), del: true, ..Row::default() });
    let mut new = deleted.clone();
    for held in section.rows.iter_mut() {
        if let Some(ix) = held.ix.filter(|ix| new.remove(ix)) {
            *held = row(ix);
        }
    }
    let old = section.rows.len();
    section.rows.extend(new.into_iter().take(MAX_ROWS_PER_SECTION.saturating_sub(old)).map(row));
    let made: Vec<usize> = (old..section.rows.len()).collect();
    section.passthrough.children_inserted(section.cells.len(), old, &made, true);
}

/// Whose words name a row past the first of a master shape (in `docs/commands/file.md`): its own (`named`), or only those of a shape that
/// takes the row from it (`lent`). One that nobody's name goes.
fn keeper_of(named: bool, lent: bool) -> Keeper {
    if named {
        Keeper::ItsWords
    } else if lent {
        Keeper::AShape
    } else {
        Keeper::Nobody
    }
}

/// What becomes of a row past the first in a shape on a page: one that the words it shows name (`named`) stays. Another goes, and is marked
/// as deleted where the shape has it from its master (`of_master`), whose own words name it.
fn fate_of(named: bool, of_master: bool) -> Fate {
    if named {
        Fate::Stays
    } else if of_master {
        Fate::Deleted
    } else {
        Fate::Goes
    }
}

/// Whether a row that no words name stays, because the file saved into holds it so: the row stood there, and no words of the file's shape named it either.
fn stays_as_filed(stood: bool, named_there: bool) -> bool {
    stood && !named_there
}

/// Whether a shape is written without the mark that says a row of its master as deleted: its master shape is written with the row, and its own words do not
/// name it (`spare`), so the program that opens the file would show no word of the shape. One that the words of the shape name (`named`) keeps the mark: without it they would take the look of the
/// master's row.
fn loses_its_mark(named: bool, spare: bool) -> bool {
    spare && !named
}

/// Whether a row may go at all: the first row always stays, for a text with no marker takes it.
fn is_past_the_first(ix: u32) -> bool {
    ix > 0
}

/// The rows past the first that the shape itself holds.
fn rows_of(shape: &Shape) -> Rows {
    SECTIONS.map(|name| {
        let held = sections_of(shape, name).filter(|section| !section.del).flat_map(|section| section.rows.iter());
        held.filter(|row| !row.del).filter_map(|row| row.ix).filter(|ix| is_past_the_first(*ix)).collect()
    })
}

/// The rows past the first that the shape marks as deleted.
fn marks_of(shape: &Shape) -> Rows {
    SECTIONS.map(|name| {
        let held = sections_of(shape, name).filter(|section| !section.del).flat_map(|section| section.rows.iter());
        held.filter(|row| row.del).filter_map(|row| row.ix).filter(|ix| is_past_the_first(*ix)).collect()
    })
}

/// The rows of `rows` that the master shape of a shape held in the file and that the shape did not mark as deleted there. One that the master did not hold did not stand so in the file.
fn unmarked_in(old: &InFile<'_>, rows: &Rows) -> Rows {
    let of_master = old.master.map(rows_of).unwrap_or_default();
    pick(&shown_here(old.shape, rows), |section, ix| has(&of_master, section, ix))
}

/// The rows that the shape marked as deleted in the file, of those that its master shape held there and that the words of the master did not name.
fn spare_marks_in(old: &InFile<'_>) -> Rows {
    let of_master = old.master.map(rows_of).unwrap_or_default();
    let used = named(old.master.and_then(|master| master.text.as_deref()));
    pick(&marks_of(old.shape), |section, ix| has(&of_master, section, ix) && !has(&used, section, ix))
}

/// The rows of `rows`, a master shape's, without the ones that the shape deletes.
fn shown_here(shape: &Shape, rows: &Rows) -> Rows {
    let deleted = SECTIONS.map(|name| {
        let whole = sections_of(shape, name).any(|section| section.del);
        let some: BTreeSet<u32> =
            sections_of(shape, name).flat_map(|section| section.rows.iter()).filter(|row| row.del).filter_map(|row| row.ix).collect();
        (whole, some)
    });
    pick(rows, |section, ix| deleted.get(section).is_some_and(|(whole, some)| !whole && !some.contains(&ix)))
}

fn sections_of<'s>(shape: &'s Shape, name: &'s str) -> impl Iterator<Item = &'s Arc<Section>> {
    shape.sheet.sections.iter().filter(move |section| section.name.as_str() == name && section.ix.is_none())
}

/// How many parts the shape's own text has.
fn parts_of(shape: &Shape) -> usize {
    shape.text.as_deref().map_or(0, |text| text.parts.len())
}

/// The rows past the first that the markers of `text` name.
fn named(text: Option<&Text>) -> Rows {
    let mut rows = Rows::default();
    for part in text.into_iter().flat_map(|text| &text.parts) {
        let [letters, paragraphs, tabs] = &mut rows;
        match part {
            TextPart::Cp(ix) if *ix > 0 => letters.insert(*ix),
            TextPart::Pp(ix) if *ix > 0 => paragraphs.insert(*ix),
            TextPart::Tp(ix) if *ix > 0 => tabs.insert(*ix),
            _ => false,
        };
    }
    rows
}

fn either(one: Asked, other: Asked) -> Asked {
    std::array::from_fn(|section| is_asked(one, section) || is_asked(other, section))
}

fn is_asked(asked: Asked, section: usize) -> bool {
    asked.get(section).copied().unwrap_or(false)
}

/// The rows of `one` and of `other`.
fn joined(mut one: Rows, other: Rows) -> Rows {
    for (all, more) in one.iter_mut().zip(other) {
        all.extend(more);
    }
    one
}

/// The rows of `rows` that `keep` says, asked with the place of the section in [`SECTIONS`].
fn pick(rows: &Rows, keep: impl Fn(usize, u32) -> bool) -> Rows {
    let mut place = 0..rows.len();
    rows.each_ref().map(|held| {
        let section = place.next().unwrap_or(usize::MAX);
        held.iter().copied().filter(|ix| keep(section, *ix)).collect()
    })
}

fn has(rows: &Rows, section: usize, ix: u32) -> bool {
    rows.get(section).is_some_and(|held| held.contains(&ix))
}

fn is_empty(rows: &Rows) -> bool {
    rows.iter().all(BTreeSet::is_empty)
}

fn count(rows: &Rows) -> usize {
    rows.iter().map(BTreeSet::len).fold(0, usize::saturating_add)
}

/// Takes `wanted` from what is `left`. → whether there was as much; what is left stays when there was not.
fn takes(left: &Cell<usize>, wanted: usize) -> bool {
    let Some(rest) = left.get().checked_sub(wanted) else { return false };
    left.set(rest);
    true
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/pages/text_rows/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/vsdx/src/pages/text_rows/kani_proofs.rs"]
mod kani_proofs;
