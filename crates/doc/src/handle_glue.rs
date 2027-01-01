//! The glue of the text handle of an event that is attached to a task or a collapsed sub-process (`docs/commands/containers.md`): a
//! `Connect` from the handle, `Controls.Row_1`, to a connection point of the activity, **and** the handle's own `X` and `Y`, which both hold a formula that names that point. An event may be glued by
//! its pin too ([`crate::event_glue`]).
//!
//! The `Connect` alone attaches nothing: a drawing that is opened loses it without a word ([`drop_loose`]). A record from another handle, or from the handle of a shape that is no event, is
//! not looked at.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_formula::{Expr, Qualifier};

use crate::formula_glue::{TO_CONNECTION_BASE, shape_refs};
use crate::parts::document::Document;
use crate::parts::part::{Connect, Connects, Page};
use crate::parts::shape::Shape;
use crate::sheet::cell::FormulaSlot;
use crate::sheet::resolve::Resolver;
use crate::sheet::sheet_ref::SheetRef;
use crate::{CellAddr, Lookup, RowKey};

/// The row of the `Control` section that is the text handle of an event.
pub const HANDLE_ROW: &str = "Row_1";

/// The cell a `Connect` row names for the text handle of an event.
pub const HANDLE_CELL: &str = "Controls.Row_1";

/// The `FromPart` of a record from the first handle of a shape.
pub const HANDLE_PART: u32 = 100;

/// The most nodes of a handle's formula looked at.
const MAX_NODES_LOOKED_AT: usize = 4_096;

/// The connection point of an activity that the handle of an event is glued to, as a `Connect` row says it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HandleGlue {
    /// The `ID` of the activity.
    pub to: u32,
    /// The point's row, `connections.11` for the cell `Connections.X11` and `connections.tally.` for `Connections.Tally.X`: a name is the same in any letter case.
    point: String,
    /// The number that the `ToPart` of the record gives the point, from 1.
    part: Option<u32>,
}

/// The connection points that a formula, or both formulas of a handle, name.
struct Points {
    /// The `ID` of the shape and the row, spelt as [`HandleGlue::point`] is.
    named: HashSet<(u32, String)>,
    /// The `ID` of each of those shapes, and whether the row is given by its number.
    kinds: HashSet<(u32, bool)>,
}

impl HandleGlue {
    /// What the row says, when it is from the text handle and to a connection point.
    pub fn of_row(from_cell: &str, to: u32, to_cell: &str) -> Option<HandleGlue> {
        from_cell.eq_ignore_ascii_case(HANDLE_CELL).then(|| point_of(to_cell.split('.')).map(|point| HandleGlue { to, point, part: None }))?
    }

    /// [`HandleGlue::of_row`] of a record of the drawing.
    pub fn of_connect(row: &Connect) -> Option<HandleGlue> {
        let glue = HandleGlue::of_row(row.from_cell.as_deref()?, row.to_sheet, row.to_cell.as_deref()?)?;
        let place = row.to_part.and_then(|part| part.checked_sub(TO_CONNECTION_BASE));
        Some(HandleGlue { part: place.and_then(|place| place.checked_add(1)), ..glue })
    }

    /// The number of the point's row, from 1. A row that is given by its name has the number that the `ToPart` of the record says, and `None` without one.
    pub fn row(&self) -> Option<u32> {
        number_of(&self.point).or(self.part)
    }

    /// Whether the handle of `event` is at the point: its own `X` and `Y` both hold a formula that names it.
    pub fn holds(&self, event: &Shape) -> bool {
        self.is_among(&points_of(event))
    }

    /// Whether the point is one of `points`. A row that one of the two gives by its name and the other by its number is taken for the same: the shape is, and only its section tells the rest.
    fn is_among(&self, points: &Points) -> bool {
        let is_numbered = number_of(&self.point).is_some();
        points.kinds.contains(&(self.to, !is_numbered)) || points.named.contains(&(self.to, self.point.clone()))
    }
}

/// The connection points that the handle of `event` stands at: those that the formulas of its own `X` and `Y` both name. The formulas are gone through once, whatever the number of records asked of
/// them.
fn points_of(event: &Shape) -> Points {
    let mut named = named_in(event, "X");
    if !named.is_empty() {
        let up = named_in(event, "Y");
        named.retain(|point| up.contains(point));
    }
    let kinds = named.iter().map(|(shape, point)| (*shape, number_of(point).is_some())).collect();
    Points { named, kinds }
}

/// The connection points that the formula of the cell `cell` of the event's own handle names, by the `ID` of their shape.
fn named_in(event: &Shape, cell: &str) -> HashSet<(u32, String)> {
    let mut points = HashSet::new();
    let addr = CellAddr::in_row("Control", None, RowKey::name(HANDLE_ROW), cell);
    let Lookup::Found(cell) = event.sheet.lookup(&addr) else { return points };
    let FormulaSlot::Local(formula) = &cell.formula else { return points };
    let Ok(root) = formula.ast.as_ref() else { return points };
    let mut stack: Vec<&Expr> = vec![root];
    for _ in 0..MAX_NODES_LOOKED_AT {
        let Some(expr) = stack.pop() else { break };
        match expr {
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => stack.extend([a.as_ref(), b.as_ref()]),
            Expr::Call(call) => stack.extend(call.args.iter().flatten()),
            Expr::Ref(cell) => {
                let point = point_of(cell.path.iter().map(|segment| segment.name.as_ref()));
                points.extend(sheet_of(&cell.qualifiers).zip(point));
            }
            _ => {}
        }
    }
    points
}

/// Takes out of every page of `doc` the records from the text handle of an event whose handle does not stand at the point they name, and says how many: an open of a file does it. A page
/// that holds no record from such a handle costs one look at each of its rows.
pub fn drop_loose(doc: &mut Document) -> usize {
    let found: Vec<(usize, HashSet<usize>)> = {
        let resolver = Resolver::new(doc);
        let loose = doc.pages.iter().enumerate().map(|(at, page)| (at, loose_rows(&resolver, page)));
        loose.filter(|(_, rows)| !rows.is_empty()).collect()
    };
    let mut dropped = 0_usize;
    for (at, rows) in found {
        let Some(page) = doc.pages.get_mut(at) else { continue };
        let page = Arc::make_mut(page);
        dropped = dropped.saturating_add(rows.len());
        let kept: Vec<Connect> = page.connects.iter().enumerate().filter(|(row, _)| !rows.contains(row)).map(|(_, held)| held.clone()).collect();
        page.connects = Connects::from_vec(kept);
    }
    dropped
}

/// The places of the records of `page` that [`drop_loose`] takes out.
fn loose_rows(resolver: &Resolver<'_>, page: &Page) -> HashSet<usize> {
    let glued: Vec<(usize, u32, HandleGlue)> =
        page.connects.iter().enumerate().filter_map(|(at, row)| Some((at, row.from_sheet, HandleGlue::of_connect(row)?))).collect();
    if glued.is_empty() {
        return HashSet::new();
    }
    let places = shape_refs(page);
    // Each event is read once, however many records a hostile file gives it: the points its handle stands at, and `None` for a shape that is no event or is not there.
    let mut stands: HashMap<u32, Option<Points>> = HashMap::new();
    let mut loose = HashSet::new();
    for (row, event, glue) in glued {
        let points = stands.entry(event).or_insert_with(|| {
            let at = places.get(&event)?;
            let shape = resolver.shape(at)?;
            is_event(resolver, &SheetRef::Shape(at.clone())).then(|| points_of(shape))
        });
        if points.as_ref().is_some_and(|points| !glue.is_among(points)) {
            loose.insert(row);
        }
    }
    loose
}

/// Whether the sheet is a BPMN event's: its `BpmnElementType`, its own or its master's, says so.
fn is_event(resolver: &Resolver<'_>, sheet: &SheetRef) -> bool {
    let kind = CellAddr::in_row("Property", None, RowKey::name("BpmnElementType"), "Value");
    let Some(found) = resolver.resolve(sheet, &kind) else { return false };
    found.value.cell.and_then(|cell| cell.value.as_ref()).is_some_and(|value| value.text().trim().eq_ignore_ascii_case("Event"))
}

/// The row of a connection point whose `X` or `Y` cell is spelt by `path`, in small letters: `Connections`, `X11` is `connections.11`, and `Connections`, `Tally`, `X` is
/// `connections.tally.`. `None` for the cell of anything else.
fn point_of<'p>(path: impl Iterator<Item = &'p str>) -> Option<String> {
    let mut path: Vec<&str> = path.collect();
    let cell = path.pop()?;
    let row = cell.strip_prefix(['X', 'Y', 'x', 'y'])?;
    let is_point = path.first().is_some_and(|section| section.eq_ignore_ascii_case("Connections")) && (path.len() > 1 || !row.is_empty());
    is_point.then(|| format!("{}.{row}", path.join(".")).to_ascii_lowercase())
}

/// The number of the connection point whose cell is `cell`, from 1: 11 for `Connections.X11`. `None` for a row that is given by its name, and for the cell of anything else.
pub(crate) fn number_of_cell(cell: &str) -> Option<u32> {
    number_of(&point_of(cell.split('.'))?)
}

/// The number that `point`, spelt as [`point_of`] spells it, gives its row; `None` for a row that is given by its name.
fn number_of(point: &str) -> Option<u32> {
    point.strip_prefix("connections.")?.parse().ok()
}

/// The `ID` that the qualifiers of a reference give, when they are the sheet of a shape: 12 for `Sheet.12!`.
fn sheet_of(qualifiers: &[Qualifier]) -> Option<u32> {
    let [Qualifier::Path(segments)] = qualifiers else { return None };
    let [sheet, number] = segments.as_slice() else { return None };
    sheet.name.eq_ignore_ascii_case("Sheet").then(|| number.name.parse().ok())?
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/handle_glue/tests.rs"]
mod tests;
