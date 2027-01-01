//! Where the nodes and the connectors of a page stand: its values worked out, its connectors routed, and a graph with no layout of its own laid out by Re-Layout Page's flowchart style with
//! the page fitted round it.

mod drawn;
mod rank_lines;

pub(crate) use drawn::{Drawn, Named, to_margins};
pub(crate) use rank_lines::RankLines;

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use diacraft_calc::rules::{KEY_BYTES, MEMO_ENTRY_BYTES};
use diacraft_calc::{Budget, Changes, Scope, commit_changed, commit_in, commit_scratch_estimate};
use diacraft_doc::{CellAddr, Document, SheetRef};
use diacraft_layout::{Direction, Style};
use diacraft_sheetxml::model::SharedUnits;

use super::NoMemory;
use crate::draw::relayout::{self, Request, Routing};
use crate::draw::{self, Beside, MAX_ROUTED_PER_EDIT};
use crate::drawiofile::room::{Room, observe};

/// The white space round a drawing that an import lays out, on every side of the page, in inches. A file that gives the places keeps them, with none.
pub(crate) const MARGIN: f64 = 0.5;

/// The most the evaluator remembers of the shapes it works out together, in bytes, by its own estimate: 64 MiB. What it remembers of a page grows with its shapes and is let go when a commit
/// ends, so a page is worked out in parts: the largest graphs would not fit in the memory otherwise. A part is counted by what its shapes hold and not by their number, for a shape with many
/// members has hundreds of cells (a task of a BPMN model has 12 shapes, and is remembered in 0.4 MB).
const REMEMBERED: u64 = 64 << 20;

/// What the arranging did beside placing the drawing.
#[derive(Default)]
pub(crate) struct Arranged {
    /// Why the graph was not laid out, or its page not fitted, in the words of the command that would not.
    pub(crate) refused: Option<String>,
    /// The connectors that keep a straight first guess, past the most one open routes.
    pub(crate) left_unrouted: u64,
}

/// How a graph with no layout of its own is laid out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flowing {
    /// The way the ranks follow each other.
    pub(crate) direction: Direction,
    /// The least space between the nodes of a rank, and between two ranks, in inches.
    pub(crate) gaps: (f64, f64),
    /// How the connectors run from rank to rank.
    pub(crate) lines: RankLines,
    /// A straight connector bends at the lane the layout kept for it (`relayout::Request::straight_bends`).
    pub(crate) straight_bends: bool,
}

impl Flowing {
    /// Whether the ranks follow each other across the page.
    fn is_level(&self) -> bool {
        matches!(self.direction, Direction::LeftToRight | Direction::RightToLeft)
    }
}

/// Runs `arrange`, which works the values of `doc` out and moves things, within `room` bytes for the drawing and the work. `arrange` says nothing when the memory ran out under it.
pub(crate) fn within<T>(doc: &mut Document, room: u64, arrange: impl FnOnce(&mut Document) -> Option<T>) -> Result<T, NoMemory> {
    crate::drawiofile::show_in(doc, &[], crate::template::system_units());
    let meter = Room::new(doc, room).ok_or(NoMemory)?;
    // A page is worked out in parts, which needs far less than the whole of it would.
    if !meter.finish_fits(doc, REMEMBERED) {
        return Err(NoMemory);
    }
    let arranged = meter.enter(|| arrange(doc));
    arranged.filter(|_| meter.accepted(doc)).ok_or(NoMemory)
}

/// Works out every value of `page`, whose equal sheets and sections are one allocation after it. `None` when the memory ran out.
pub(crate) fn work_out(doc: &mut Document, page: u32) -> Option<()> {
    work_out_in_parts(doc, page, REMEMBERED)
}

/// Works out what the cells `written` of `page` changed: those cells, and the cells that read them, on any shape of the page (a member of a
/// figure, a connector glued to one, a container), without routing a connector, moving a container or writing a label's place, as an import
/// leaves them. Equal sheets and sections are one allocation afterwards. `None` when the memory ran out.
///
/// The written cells are weighed against the whole page's scratch estimate: once they are as many as every formula cell that the estimate
/// counts (`KEY_BYTES` and `MEMO_ENTRY_BYTES` each), the commit over their readers has as much to hold as the whole page and its reader index,
/// which walks every formula of the page anyway, costs more; the page is then worked out in parts as [`work_out`] does. When the commit runs out
/// of steps and not memory, the whole page is worked out with [`work_out`] and its answer given.
pub(crate) fn work_out_written(doc: &mut Document, page: u32, written: Vec<(SheetRef, CellAddr)>) -> Option<()> {
    work_out_written_within(doc, page, written, &Budget::default())
}

/// [`work_out_written`] with `budget` for the commit over the cells `written` and what reads them.
fn work_out_written_within(doc: &mut Document, page: u32, written: Vec<(SheetRef, CellAddr)>, budget: &Budget) -> Option<()> {
    let mut seen = HashSet::new();
    let written: Vec<(SheetRef, CellAddr)> = written.into_iter().filter(|cell| seen.insert(cell.clone())).collect();
    if written.is_empty() {
        return Some(());
    }
    let entry = KEY_BYTES.saturating_add(MEMO_ENTRY_BYTES);
    let short = u64::try_from(written.len()).unwrap_or(u64::MAX).saturating_mul(entry);
    if short >= commit_scratch_estimate(doc, Scope::Page(page)) {
        return work_out(doc, page);
    }
    let changes = Changes { cells: written, ..Changes::default() };
    let done = commit_changed(doc, budget, crate::measure::eval_options(), page, &changes);
    if done.memory_exhausted {
        return None;
    }
    if done.budget_exhausted {
        return work_out(doc, page);
    }
    let count = doc.page(page)?.shapes.len();
    let mut units = SharedUnits::default();
    hold_once(doc, page, 0..count, &mut units)?;
    observe(doc).ok()?;
    Some(())
}

/// [`work_out`] of as many shapes at a time as the evaluator remembers in `remembered` bytes, one at the least. All the shapes are on the page from the start, so what a cell reads of a shape of
/// another part is worked out for it: a connector reads the shapes it is glued to.
fn work_out_in_parts(doc: &mut Document, page: u32, remembered: u64) -> Option<()> {
    let count = doc.page(page)?.shapes.len();
    let mut units = SharedUnits::default();
    let mut from = 0;
    loop {
        let to = end_of_part(doc, page, from..count, remembered);
        let done = commit_in(doc, &Budget::default(), crate::measure::eval_options(), Scope::Shapes { page, from, to });
        if done.memory_exhausted {
            return None;
        }
        hold_once(doc, page, from..to, &mut units)?;
        observe(doc).ok()?;
        if to >= count {
            return Some(());
        }
        from = to;
    }
}

/// Where the part of the shapes at `places` ends that starts with the first of them and is remembered in `most` bytes: after one shape at the least.
fn end_of_part(doc: &Document, page: u32, places: Range<usize>, most: u64) -> usize {
    let mut held = 0_u64;
    let mut later = places.clone();
    let past = later.find(|at| {
        held = held.saturating_add(commit_scratch_estimate(doc, Scope::Shapes { page, from: *at, to: at.saturating_add(1) }));
        held > most && *at > places.start
    });
    past.unwrap_or(places.end)
}

/// Gives the shapes at `places` of `page` the sheets and sections that `units` has met before in the place of equal ones of their own.
fn hold_once(doc: &mut Document, page: u32, places: Range<usize>, units: &mut SharedUnits) -> Option<()> {
    let shapes = &mut draw::page_mut(doc, page)?.shapes;
    for at in places {
        units.share(shapes.get_mut(at)?);
    }
    Some(())
}

/// Routes the connectors `ids`, as many as one open routes. → how many keep the straight line they have.
pub(crate) fn route(doc: &mut Document, page: u32, ids: &[u32]) -> u64 {
    let tried = ids.get(..ids.len().min(MAX_ROUTED_PER_EDIT)).unwrap_or(ids);
    if tried.is_empty() {
        return 0;
    }
    let mut steps = Budget::DEFAULT_STEPS;
    // A page the engine will not route is as it was: its connectors keep the line they have.
    let routed = draw::route_imported(doc, page, tried, &HashMap::new(), &mut steps).map_or(0, |done| done.routed);
    u64::try_from(ids.len().saturating_sub(routed)).unwrap_or(u64::MAX)
}

/// Draws the connectors of each of `bundles`, which have the same two ends, beside each other. Where the engine will not, they lie on each other, as it routes
/// them.
pub(crate) fn part(doc: &mut Document, page: u32, bundles: &[Vec<Beside>]) {
    if !bundles.is_empty() {
        let _ = draw::set_beside(doc, page, bundles);
    }
}

/// Fits the page round what is on it, the labels of the connectors included, with `margin` inches of white space on every side. The page is as it was where this is refused, in words.
pub(crate) fn fit(doc: &mut Document, page: u32, drawn: &Drawn, margin: f64) -> Result<(), String> {
    let before = doc.clone();
    let round = draw::texts_box(doc, page, &drawn.texts);
    draw::fit_around(doc, page, round, Some(margin)).map(|_| ()).map_err(|problem| {
        *doc = before;
        problem.message
    })
}

/// Lays the page out and fits it with [`MARGIN`] round it, with more space between the ranks than `flowing` asks for where a label needs it. Where a page cannot hold that, the space is the one asked for.
pub(crate) fn lay_out(doc: &mut Document, page: u32, flowing: &Flowing, drawn: &Drawn) -> Arranged {
    let way = drawn.way(flowing.is_level());
    if way > flowing.gaps.1 {
        let before = doc.clone();
        let arranged = lay_out_with(doc, page, flowing, drawn, way);
        if arranged.refused.is_none() {
            return arranged;
        }
        *doc = before;
    }
    lay_out_with(doc, page, flowing, drawn, flowing.gaps.1)
}

/// Lays the page out with the space `between` two ranks, and fits it with [`MARGIN`] round it. A graph past what a layout takes keeps the grid it stands in, with its connectors routed by their glue.
fn lay_out_with(doc: &mut Document, page: u32, flowing: &Flowing, drawn: &Drawn, between: f64) -> Arranged {
    let beside = flowing.gaps.0;
    let (style, appearance) = flowing.lines.cells(Some(flowing.direction));
    let request = Request {
        style: Style::Flowchart(flowing.direction),
        // Along x and along y: the nodes of a rank stand beside each other across the way the ranks go.
        avenue: if flowing.is_level() { (between, beside) } else { (beside, between) },
        cells: Vec::new(),
        routing: Routing::Everywhere(style, appearance),
        resize_page: None,
        org: false,
        straight_bends: flowing.straight_bends,
    };
    let before = doc.clone();
    let mut arranged = Arranged::default();
    let mut own_ways = HashSet::new();
    match relayout::relayout(doc, page, None, &request) {
        Ok(done) => own_ways = done.own_ways,
        Err(problem) => {
            *doc = before;
            arranged = Arranged { left_unrouted: route(doc, page, &drawn.unrouted), refused: Some(problem.message) };
        }
    }
    part(doc, page, &drawn.beside_but(&own_ways));
    if let Err(why) = fit(doc, page, drawn, MARGIN) {
        arranged.refused.get_or_insert(why);
    }
    arranged
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphpage/arrange/tests.rs"]
mod tests;
