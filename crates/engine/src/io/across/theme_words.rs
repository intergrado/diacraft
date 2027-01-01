//! **The colour of words on a dark fill, as a VSDX file says it to other programs** (of `docs/commands/themes.md`).
//!
//! On a theme of DiaCraft's own the words that follow the theme take a colour that reads on what they stand on. DiaCraft works it out where it draws, and no cell says it: another
//! program shows the colour of the theme's lists, which is the dark one on a dark fill too. The cells of a Quick Style can ask the lists for the colour shown ([`diacraft_calc::WordsCells`]), so a file
//! holds them: `QuickStyleFontMatrix` for most shapes, `QuickStyleFontColor` too for a block arrow that takes the lists of connectors, and `QuickStyleVariation` where it steps the words.
//!
//! * **They are the file's and not the drawing's**: [`put_in`] gives them to the copy that is written, and the list of what it gave takes them off a drawing that becomes what the file reads as. So a
//!   fill or a theme that is changed later finds old numbers only in a drawing that was opened from such a file.
//! * The picture is the same with the numbers and without them. A shape on which it would be another is left alone.
//! * A shape that holds the colour of its words as what the theme's call of its master came to, as a group with words of its own does, goes without that cell in the file ([`calls`]).
//! * A page that no edit touched is written as the file holds it, unless an edit elsewhere, of a theme or of a master, changed the colour of words on it.
//! * A number that is there stays where its colour reads, and a formula in one of the cells stays always.

mod calls;
mod compared;

pub(crate) use compared::without_those_given;

use std::collections::HashSet;
use std::ops::Range;

use diacraft_calc::{Budget, WordsCells};
use diacraft_color::Rgba;
use diacraft_container::par::{Ordered, run_ordered};
use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Resolver, SchemeId, Shape, ShapeList, ShapeRef, ShapeType, SheetRef, Value,
};
use diacraft_render::{FaceReader, with_face_reader_among};
use diacraft_vsdx::AddedCells;

use super::untouched::{is_the_same_beside, is_the_same_page};
use calls::Call;

/// The most shapes of a page that one reader looks at, on a thread of its own where a save has several. It does not go by the number of threads, so the file is the same bytes at any.
const SHARE: usize = 1_024;

/// The most readers at once: each holds an eighth of what one reading may.
const READERS: usize = 8;

/// The most memory that they hold together: that of the two evaluators of one reading.
const HELD: u64 = Budget::DEFAULT_BYTES * 2;

/// The steps that one save may spend on the words of a drawing, in equal parts for the shares: some 250 a shape for the largest page there may be, of the 100 that a shape of a few looks takes.
const STEPS: u64 = 256_000_000;

/// What a shape needs to say the colour of its words.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Told {
    at: ShapeRef,
    /// The cells by which the lists of the theme give it.
    cells: Option<WordsCells>,
    /// The runs whose colour the shape holds as what the theme's call came to ([`calls`]).
    calls: Vec<Call>,
}

/// The drawing with the numbers on each shape whose words another program would show in another colour, and the list of the cells given. `None` when no shape needs one. `file` is the drawing as its
/// file reads, for a save into that file.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<(Document, AddedCells)> {
    if !holds_a_theme_of_ours(doc) {
        return None;
    }
    let told = needed(doc, file);
    let (with, given) = with_told(doc, &told)?;
    // The words of a group stand on its members, and its own cells answer for a fill that it may not paint. A call that is worked out again may come to another colour than the one that was saved. Only
    // the picture says whether both are as they were.
    let is_looked_at = |one: &&Told| !one.calls.is_empty() || doc.shape(&one.at).is_some_and(|shape| !shape.children.is_empty());
    let doubtful: Vec<&Told> = told.iter().filter(is_looked_at).collect();
    let changed = other_looks(doc, &with, &doubtful);
    if changed.is_empty() {
        return Some((with, given));
    }
    let same: Vec<Told> = told.into_iter().filter(|one| !changed.contains(&one.at)).collect();
    with_told(doc, &same)
}

fn holds_a_theme_of_ours(doc: &Document) -> bool {
    doc.themes.iter().any(|theme| [&theme.effect_scheme_id, &theme.connector_scheme_id].into_iter().flatten().any(SchemeId::is_ours))
}

/// What the pages of `doc` need and do not hold. Of a page that is as `file` has it, only those that it did not need there.
fn needed(doc: &Document, file: Option<&Document>) -> Vec<Told> {
    let same_beside = file.is_some_and(|file| is_the_same_beside(doc, file));
    let (mut touched, mut untouched, mut held) = (Vec::new(), Vec::new(), Vec::new());
    for page in doc.pages.iter() {
        match file.and_then(|file| file.page(page.id)).filter(|there| is_the_same_page(page, there)) {
            None => touched.push(&**page),
            Some(there) if !same_beside => {
                untouched.push(&**page);
                held.push(there);
            }
            Some(_) => {}
        }
    }
    let mut told = numbers_on(doc, &touched);
    if let Some(file) = file.filter(|_| !untouched.is_empty()) {
        let before: HashSet<Told> = numbers_on(file, &held).into_iter().collect();
        told.extend(numbers_on(doc, &untouched).into_iter().filter(|one| !before.contains(one)));
    }
    told
}

/// What the shapes of `pages`, which are pages of `doc`, need, in their order. A share that a bug ended says none.
fn numbers_on(doc: &Document, pages: &[&Page]) -> Vec<Told> {
    let shares = |page: &'_ &Page| {
        (0..page.shapes.len()).step_by(SHARE).map(|from| from..page.shapes.len().min(from.saturating_add(SHARE))).collect::<Vec<_>>()
    };
    let shares: Vec<(&Page, Range<usize>)> = pages.iter().flat_map(|page| shares(page).into_iter().map(|places| (*page, places))).collect();
    let steps = STEPS / u64::try_from(shares.len()).unwrap_or(u64::MAX).max(1);
    let read = |(page, places): (&'_ Page, Range<usize>)| {
        with_face_reader_among(doc, READERS, steps, |reader| {
            let mut told = Vec::new();
            if reader.has_a_theme_of_ours(page.id) {
                let at = &mut ShapeRef { owner: Owner::Page(page.id), path: Vec::new() };
                numbers_in(&page.shapes, places, at, (&Resolver::new(doc), reader), &mut told);
            }
            told
        })
    };
    let tasks = shares.into_iter().map(|share| Ordered { charge: 1, task: Box::new(move || read(share)) }).collect();
    let found = run_ordered(crate::threads::save_threads_within(HELD).min(READERS), usize::MAX, tasks);
    found.into_iter().flat_map(Result::unwrap_or_default).collect()
}

/// What the shapes of `list` at `places` and their members need.
fn numbers_in(
    list: &ShapeList,
    places: Range<usize>,
    at: &mut ShapeRef,
    (res, reader): (&Resolver<'_>, &FaceReader<'_, '_, '_>),
    told: &mut Vec<Told>,
) {
    if at.path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for place in places {
        let (Some(shape), Ok(step)) = (list.get(place).filter(|shape| !shape.del), u32::try_from(place)) else { continue };
        at.path.push(step);
        told.extend(told_for(shape, at, res, reader));
        numbers_in(&shape.children, 0..shape.children.len(), at, (res, reader), told);
        at.path.pop();
    }
}

/// What the shape at `at` needs. `None` when it needs nothing.
fn told_for(shape: &Shape, at: &ShapeRef, res: &Resolver<'_>, reader: &FaceReader<'_, '_, '_>) -> Option<Told> {
    if shape.kind == ShapeType::Guide {
        return None;
    }
    let told = Told { at: at.clone(), cells: cells_for(shape, at, reader), calls: calls::on(res, shape, at) };
    (told.cells.is_some() || !told.calls.is_empty()).then_some(told)
}

/// The numbers that the shape needs. A shape with no words is asked for those that a person may type on it in another program, but for the parts of a group, on which nobody types.
fn cells_for(shape: &Shape, at: &ShapeRef, reader: &FaceReader<'_, '_, '_>) -> Option<WordsCells> {
    let runs = reader.shown_runs(at);
    let is_a_part = at.path.len() > 1 && shape.children.is_empty();
    let found = if !runs.is_empty() {
        runs.into_iter().find_map(|run| reader.words_cells(at, run))
    } else if is_a_part {
        None
    } else {
        reader.words_cells(at, 0)
    };
    let holds_a_formula = |name: &str| shape.sheet.cell(name).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)));
    found.filter(|cells| !cells.cells().any(|(name, _)| holds_a_formula(name)))
}

fn number_of(number: i64) -> Value {
    Value::from_text(&number.to_string())
}

/// The drawing with what is `told`, and the list of the cells given and taken.
fn with_told(doc: &Document, told: &[Told]) -> Option<(Document, AddedCells)> {
    let numbers = told.iter().flat_map(|one| {
        let sheet = SheetRef::Shape(one.at.clone());
        let cells = one.cells.into_iter().flat_map(WordsCells::cells);
        cells.map(move |(name, number)| (sheet.clone(), CellAddr::direct(name), Cell::constant(number_of(number))))
    });
    let calls::Changes { marked, taken } = calls::changes(doc, told);
    let mut given = AddedCells::default();
    let with = given.set_all(doc, numbers.chain(marked).collect());
    let without = given.take_all(with.as_ref().unwrap_or(doc), &taken);
    without.or(with).map(|with| (with, given))
}

/// Those of `told` whose words are drawn otherwise in `with` than in `doc`, or are not worked out within the steps of a save.
fn other_looks(doc: &Document, with: &Document, told: &[&Told]) -> HashSet<ShapeRef> {
    if told.is_empty() {
        return HashSet::new();
    }
    let looks = |doc: &Document| with_face_reader_among(doc, 1, STEPS, |reader| told.iter().map(|one| drawn(reader, &one.at)).collect::<Vec<_>>());
    let (now, then) = (looks(doc), looks(with));
    let others = told.iter().zip(now.iter().zip(&then)).filter(|(_, (now, then))| now != then);
    others.map(|(one, _)| one.at.clone()).collect()
}

/// The colour and the style that the words of the shape at `at` are drawn in, of each run that shows, or of the first for a shape with no words.
fn drawn(reader: &FaceReader<'_, '_, '_>, at: &ShapeRef) -> Vec<(Option<Rgba>, f64)> {
    let mut runs = reader.shown_runs(at);
    if runs.is_empty() {
        runs.insert(0);
    }
    runs.into_iter().map(|run| reader.drawn_words(at, run)).collect()
}
