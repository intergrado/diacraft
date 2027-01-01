//! The lines of a table as members of its group: a shape for each pen, over the whole group, with a stroke for each run of the pen.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, MemberMark, Shape, ShapeType, Sheet, Value};

use super::super::edges::{Edges, joined, lies_in};
use super::super::{Axis, Dash, Grid, Pen, Run};
use super::frame::Frame;
use super::outline::outline;
use super::shares::Shares;
use super::ties::Ties;

/// The least width, in inches, a crossing line counts with where a run ends on it: 0.26 mm, the thinnest line drawn.
const HAIRLINE: f64 = 0.26 / 25.4;

/// The most runs of one pen: a section holds 320,000 rows, two for a run.
const MOST_RUNS: usize = 160_000;

/// Where the runs of a table go: its grid lines, what crosses them, and the number of rows and columns.
struct Ground<'a> {
    shares: &'a Shares,
    edges: Edges,
    rows: u32,
    columns: u32,
}

/// Puts a member for each pen of `grid` that has lines at the end of `members`, which holds the cells, so the lines are drawn over them. `None` when an `ID` would pass 32 bits or a pen has too many runs.
pub(super) fn lines(members: &mut Vec<Arc<Shape>>, grid: &Grid, shares: &Shares, frame: &Frame, first_member: u32) -> Option<()> {
    let (rows, columns) = (u32::try_from(grid.rows.shown.len()).ok()?, u32::try_from(grid.columns.shown.len()).ok()?);
    let every = grid.pens.iter().flat_map(|pen| pen.runs.iter().map(|&run| (run, pen.width)));
    let ground = Ground { shares, edges: Edges::new(every, rows, columns), rows, columns };
    let mut ties = Ties::new(frame.id);
    for pen in &grid.pens {
        let runs: Vec<Run> = pen.runs.iter().copied().filter(|&run| lies_in(run, rows, columns)).collect();
        if runs.len() > MOST_RUNS {
            return None;
        }
        if runs.is_empty() {
            continue;
        }
        let id = first_member.checked_add(u32::try_from(members.len()).ok()?)?;
        let mut sheet = sheet_of(pen, frame, &mut ties);
        sheet.sections.push(Arc::new(outline(strokes(&joined(&runs), &ground), false)));
        let mut member = Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) };
        super::mark(&mut member, MemberMark::Lines);
        members.push(Arc::new(member));
    }
    Some(())
}

/// The sheet of the lines of `pen`: the whole group's box, no fill, the pen's line with flat ends, and the table's layer.
fn sheet_of(pen: &Pen, frame: &Frame, ties: &mut Ties) -> Sheet {
    let mut sheet = Sheet::default();
    let number = |n: f64| Cell::constant(Value::number9(n));
    let [x, y] = ties.middle(frame.width, frame.height);
    let cells = [
        ("PinX", ties.share("Width", 0.5, frame.width)),
        ("PinY", ties.share("Height", 0.5, frame.height)),
        ("Width", ties.share("Width", 1.0, frame.width)),
        ("Height", ties.share("Height", 1.0, frame.height)),
        ("LocPinX", x),
        ("LocPinY", y),
        ("FillPattern", number(0.0)),
        ("LinePattern", number(line_pattern(pen.dash))),
        ("LineColor", Cell::constant(Value::from_text(&pen.colour))),
        ("LineWeight", number(pen.width.max(0.0)).with_unit("IN")),
        ("LineColorTrans", number(pen.transparency.clamp(0.0, 1.0))),
        ("LineCap", number(1.0)),
    ];
    for (name, cell) in cells.into_iter().chain(frame.layer.clone().map(|layer| ("LayerMember", layer))) {
        sheet.cells.insert(CellName::new(name), cell);
    }
    sheet
}

/// The `LinePattern` that dashes as `dash` does.
fn line_pattern(dash: Dash) -> f64 {
    match dash {
        Dash::Solid => 1.0,
        Dash::Dotted => 23.0,
        Dash::Dashed => 2.0,
        Dash::FineDashed => 9.0,
        Dash::DashDot => 4.0,
        Dash::DashDotDot => 5.0,
    }
}

/// The points of the runs as shares of the group's box, from the lower left: a move and a line for each.
fn strokes(runs: &[Run], ground: &Ground<'_>) -> Vec<(bool, f64, f64)> {
    let mut points = Vec::with_capacity(runs.len().saturating_mul(2));
    for &run in runs {
        if let Some([start, end]) = stroke(run, ground) {
            points.push((true, start.0, start.1));
            points.push((false, end.0, end.1));
        }
    }
    points
}

/// The two ends of one run. An end that another line crosses goes on by half that line's width, so the corner is closed.
fn stroke(run: Run, ground: &Ground<'_>) -> Option<[(f64, f64); 2]> {
    let Ground { shares, edges, rows, columns } = ground;
    let past = |point: u32| edges.crossing_width(run.axis, run.edge, point).map_or(0.0, |width| width.max(HAIRLINE) / 2.0);
    let (before, after) = (past(run.from), past(run.to));
    Some(match run.axis {
        Axis::Across if run.edge <= *rows => {
            let y = 1.0 - (shares.row(run.edge)? + run.offset / shares.height);
            [(shares.column(run.from)? - before / shares.width, y), (shares.column(run.to)? + after / shares.width, y)]
        }
        Axis::Down if run.edge <= *columns => {
            let x = shares.column(run.edge)? + run.offset / shares.width;
            [(x, 1.0 - (shares.row(run.from)? - before / shares.height)), (x, 1.0 - (shares.row(run.to)? + after / shares.height))]
        }
        _ => return None,
    })
}
