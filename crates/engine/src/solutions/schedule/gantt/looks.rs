//! What names a part of a Gantt chart from one build to the next, so that a part made again takes the look of the one it replaces. A part of a task goes with its task, though the task moves
//! to another row; a column, a timescale cell and a band go with their place.

use diacraft_doc::{CellAddr, Document};

use super::super::parts::{Looks, PageRead, prop, user};
use super::Task;
use crate::draw::Problem;

/// A part of a chart. Its task numbers are those the chart held when the part was read.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    Bar(u32),
    Row(u32),
    Entry(u32, String),
    Column(usize),
    /// A timescale cell: of the primary row (`true`) or the secondary, and its place in it.
    Cell(bool, usize),
    Band(usize),
    Link(u32, u32),
}

/// The task number the cell `addr` of the part `id` holds.
pub(super) fn task_number(at: &PageRead<'_>, id: u32, addr: &CellAddr) -> Option<u32> {
    let n = at.number_of(id, addr).filter(|n| *n >= 1.0 && *n < f64::from(u32::MAX))?;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held from 1 to below 2^32 just above")]
    let n = n.round() as u32;
    Some(n)
}

/// The parts `ids`, each under its name. The columns, the cells and the bands are counted in the order given, which is the order a build makes them in.
fn named(at: &PageRead<'_>, ids: &[u32]) -> Vec<(Part, u32)> {
    let (mut columns, mut primary, mut secondary, mut bands) = (0_usize, 0_usize, 0_usize, 0_usize);
    let next = |count: &mut usize| {
        *count = count.saturating_add(1);
        *count
    };
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let task = |addr: CellAddr| task_number(at, id, &addr);
        let part = match at.master_id(id) {
            Some("gantt.task-bar" | "gantt.milestone") => task(prop("TaskID")).map(Part::Bar),
            Some("gantt.row") => task(user("Task")).map(Part::Row),
            Some("gantt.text-entry") => task(user("Task")).zip(at.text_of(id, &user("Field"))).map(|(n, (field, _))| Part::Entry(n, field)),
            Some("gantt.column") => Some(Part::Column(next(&mut columns))),
            Some("gantt.pri-scale-cell") => Some(Part::Cell(true, next(&mut primary))),
            Some("gantt.sec-scale-cell") => Some(Part::Cell(false, next(&mut secondary))),
            Some("gantt.non-working-time") => Some(Part::Band(next(&mut bands))),
            Some("gantt.link-lines") => task(user("FromTask")).zip(task(user("ToTask"))).map(|(a, b)| Part::Link(a, b)),
            _ => None,
        };
        out.extend(part.map(|part| (part, id)));
    }
    out
}

/// The looks of the parts `ids` of a chart, taken before they are deleted.
pub(super) fn take(doc: &Document, page: u32, ids: &[u32]) -> Looks<Part> {
    let at = PageRead::new(doc, page);
    Looks::of(doc, named(&at, ids).into_iter().filter_map(|(part, id)| at.shape(id).map(|shape| (part, &**shape, None))))
}

/// Gives each part of the chart `frame` just built from `tasks` the look of the part it replaces: that of its task's old number.
pub(super) fn give(doc: &mut Document, page: u32, frame: u32, tasks: &[Task], looks: &Looks<Part>) -> Result<(), Problem> {
    if looks.is_empty() {
        return Ok(());
    }
    let built = {
        let at = PageRead::new(doc, page);
        named(&at, &at.tied("GanttChart", frame))
    };
    let was = |n: u32| usize::try_from(n).ok().and_then(|n| n.checked_sub(1)).and_then(|k| tasks.get(k)).and_then(|task| task.was);
    for (part, id) in built {
        let old = match part {
            Part::Bar(n) => was(n).map(Part::Bar),
            Part::Row(n) => was(n).map(Part::Row),
            Part::Entry(n, field) => was(n).map(|n| Part::Entry(n, field)),
            Part::Link(from, to) => was(from).zip(was(to)).map(|(from, to)| Part::Link(from, to)),
            placed @ (Part::Column(_) | Part::Cell(..) | Part::Band(_)) => Some(placed),
        };
        if let Some(old) = old {
            looks.give(doc, page, &old, id)?;
        }
    }
    Ok(())
}
