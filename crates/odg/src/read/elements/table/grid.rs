//! The columns, rows and cells of a `table:table`: counted first, expanded only within the limit.

use std::rc::Rc;

use diacraft_container::xml::El;

use super::places::{Stated, counted, places};
use crate::read::Reader;
use crate::read::values::names::{Attrs, Names, Ns};
use crate::table::counts::count_of;

/// The deepest nesting of column and row groups that is walked.
const MOST_GROUPS: usize = 64;

/// A column or a row: its style and the style of its cells that have none.
#[derive(Clone, Copy, Default)]
pub(super) struct Track<'t> {
    pub style: Option<&'t str>,
    pub default_cell: Option<&'t str>,
}

/// One `table:table-cell` or `table:covered-table-cell`.
#[derive(Clone)]
pub(super) struct Element<'t> {
    pub el: &'t El,
    pub stated: Stated,
    pub style: Option<&'t str>,
    /// The elements from the table down to the row, whose namespace declarations hold for the cell.
    pub within: Rc<[&'t El]>,
}

/// The grid as the file says it.
pub(super) struct RawGrid<'t> {
    pub columns: Vec<Track<'t>>,
    pub rows: Vec<Track<'t>>,
    /// The element of each place, row by row: `None` where a row is shorter than the table is wide.
    pub places: Vec<Option<usize>>,
    pub elements: Vec<Element<'t>>,
}

/// What a table's markup gives.
pub(super) enum Counted<'t> {
    Grid(RawGrid<'t>),
    /// More places than the limit.
    TooLarge,
    /// No row, no column or no cell.
    Empty,
}

/// A column element or a row element with its repeats, and for a row its cells with theirs.
struct Listed<'t> {
    track: Track<'t>,
    repeats: u64,
    cells: Vec<(Element<'t>, u64)>,
}

/// What one walk looks for.
#[derive(Clone, Copy)]
struct Sought {
    element: &'static str,
    groups: [&'static str; 3],
    repeats: &'static str,
    limit: u64,
}

/// The tracks listed so far, the tracks they stand for and the widest row.
#[derive(Default)]
struct Found<'t> {
    listed: Vec<Listed<'t>>,
    total: u64,
    widest: u64,
}

fn attrs_of<'t>(r: &mut Reader, names: &Names<'t>, el: &'t El) -> Attrs<'t> {
    let attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    attrs
}

fn track_of<'t>(attrs: &Attrs<'t>) -> Track<'t> {
    Track { style: attrs.peek(Ns::Table, "style-name"), default_cell: attrs.peek(Ns::Table, "default-cell-style-name") }
}

/// The cells of one row element, and the columns it takes.
fn cells_of<'t>(r: &mut Reader, names: &mut Names<'t>, row: &'t El, within: &[&'t El], limit: u64) -> (Vec<(Element<'t>, u64)>, u64) {
    let path: Rc<[&'t El]> = within.iter().copied().chain([row]).collect();
    let mut cells = Vec::new();
    let mut wide = 0;
    for child in row.elements() {
        r.saw_element();
        let mark = names.enter(child);
        let covered = match names.element(child) {
            (Ns::Table, "table-cell") => Some(false),
            (Ns::Table, "covered-table-cell") => Some(true),
            _ => None,
        };
        if let Some(covered) = covered
            && wide <= limit
        {
            let attrs = attrs_of(r, names, child);
            let repeats = count_of(attrs.peek(Ns::Table, "number-columns-repeated"));
            let stated = Stated {
                covered,
                columns: count_of(attrs.peek(Ns::Table, "number-columns-spanned")),
                rows: count_of(attrs.peek(Ns::Table, "number-rows-spanned")),
            };
            wide = counted(wide, repeats, limit);
            cells.push((Element { el: child, stated, style: attrs.peek(Ns::Table, "style-name"), within: Rc::clone(&path) }, repeats));
        }
        names.leave(mark);
    }
    (cells, wide)
}

fn walk<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, within: &mut Vec<&'t El>, sought: Sought, found: &mut Found<'t>) {
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        let (ns, local) = names.element(child);
        if ns == Ns::Table && local == sought.element {
            if found.total <= sought.limit {
                let attrs = attrs_of(r, names, child);
                let repeats = count_of(attrs.peek(Ns::Table, sought.repeats));
                let (cells, wide) = if sought.element == "table-row" { cells_of(r, names, child, within, sought.limit) } else { (Vec::new(), 0) };
                found.total = counted(found.total, repeats, sought.limit);
                found.widest = found.widest.max(wide);
                found.listed.push(Listed { track: track_of(&attrs), repeats, cells });
            }
        } else if ns == Ns::Table && sought.groups.contains(&local) && within.len() < MOST_GROUPS {
            within.push(child);
            walk(r, names, child, within, sought, found);
            within.pop();
        }
        names.leave(mark);
    }
}

fn expanded<'a, 't>(listed: &'a [Listed<'t>]) -> impl Iterator<Item = &'a Listed<'t>> {
    listed.iter().flat_map(|one| std::iter::repeat_n(one, usize::try_from(one.repeats).unwrap_or(0)))
}

/// Reads the columns, rows and cells of `table`, whose namespace declarations `names` holds. A table of more than `limit` places is not expanded.
pub(super) fn read<'t>(r: &mut Reader, names: &mut Names<'t>, table: &'t El, limit: u64) -> Counted<'t> {
    let columns = Sought {
        element: "table-column",
        groups: ["table-columns", "table-header-columns", "table-column-group"],
        repeats: "number-columns-repeated",
        limit,
    };
    let rows =
        Sought { element: "table-row", groups: ["table-rows", "table-header-rows", "table-row-group"], repeats: "number-rows-repeated", limit };
    let mut within = vec![table];
    let (mut across, mut down) = (Found::default(), Found::default());
    walk(r, names, table, &mut within, columns, &mut across);
    walk(r, names, table, &mut within, rows, &mut down);
    let wide = across.total.max(down.widest);
    if places(wide, down.total, limit) > limit || wide > limit || down.total > limit {
        return Counted::TooLarge;
    }
    if wide == 0 || down.total == 0 || down.listed.iter().all(|row| row.cells.is_empty()) {
        return Counted::Empty;
    }
    let wide = usize::try_from(wide).unwrap_or(0);
    let mut grid =
        RawGrid { columns: expanded(&across.listed).map(|c| c.track).collect(), rows: Vec::new(), places: Vec::new(), elements: Vec::new() };
    grid.columns.resize(wide, Track::default());
    let first: Vec<usize> = down
        .listed
        .iter()
        .map(|row| {
            let first = grid.elements.len();
            grid.elements.extend(row.cells.iter().map(|(element, _)| element.clone()));
            first
        })
        .collect();
    for (row, first) in down.listed.iter().zip(first) {
        for _ in 0..row.repeats {
            grid.rows.push(row.track);
            let filled = grid.places.len().saturating_add(wide);
            for (at, (_, repeats)) in row.cells.iter().enumerate() {
                grid.places.extend(std::iter::repeat_n(Some(first + at), usize::try_from(*repeats).unwrap_or(0)));
            }
            grid.places.resize(filled, None);
        }
    }
    Counted::Grid(grid)
}
