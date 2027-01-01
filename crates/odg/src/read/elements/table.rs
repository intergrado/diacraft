//! A frame's `table:table` drawn from its cells: the grid of each table is read here, beside the object shape its frame stays, and
//! is handed over with the pages' `ID`s for a group of shapes to be made of it.

mod borders;
mod cells;
pub(crate) mod content;
mod grid;
mod places;
pub(crate) mod sizes;

use std::collections::HashMap;

use diacraft_container::xml::El;

use self::borders::Places;
use self::cells::{CellLook, Table};
use self::content::Looked;
use self::grid::{Counted, Element, RawGrid, Track};
use self::places::Placed;
use self::sizes::CellWidth;
use super::shapes::Cx;
use crate::error::OdgError;
use crate::index::{PageSource, ShapeIndex};
use crate::read::styling::styles::File;
use crate::read::styling::styles::table_styles::TableStyles;
use crate::read::values::names::{Names, Ns};
use crate::read::values::units::HUNDREDTHS_PER_INCH;
use crate::read::{ITEMS_PER_CELL, Reader};
use crate::table::{Grid, GridCell, LeftOut, PageTable, Tracks, Words};

/// The items of one cell of a grid, its words apart.
const CELL_ITEMS: usize = 4;

/// What a read holds of tables: what the styles say of them, the tables found and what is not drawn of them.
#[derive(Default)]
pub(crate) struct Collected {
    pub(crate) styles: TableStyles,
    found: Vec<(PageSource, u32, Grid)>,
    /// The places of the tables drawn so far.
    places: usize,
    too_large: u64,
    past_drawing: u64,
    /// The cells drawn solid whose style asks for a gradient, hatch or picture.
    other_fills: u64,
}

/// The place of each placed cell's element, and of the other elements under its span.
struct Cells<'a, 't> {
    element: Option<&'a Element<'t>>,
    covered: Vec<&'a Element<'t>>,
}

/// Where a frame's table stands: the page it is on, the `ID` of its object shape and the frame's size in inches.
pub(crate) type At = (PageSource, u32, [f64; 2]);

impl Collected {
    /// Keeps the grid of the object shape `shape` of `source`.
    fn keep(&mut self, source: PageSource, shape: u32, grid: Grid) {
        self.found.push((source, shape, grid));
    }

    /// The tables with the `ID`s of the pages they stand on; a table on a master page that is no page of the drawing has none.
    fn on_pages(&mut self, index: &ShapeIndex) -> Vec<PageTable> {
        let ids: HashMap<PageSource, u32> =
            (0..index.pages()).filter_map(|at| index.page(at)).filter_map(|page| Some((page.source, page.page_id()?))).collect();
        std::mem::take(&mut self.found)
            .into_iter()
            .filter_map(|(source, shape, grid)| Some(PageTable { page: *ids.get(&source)?, shape, grid }))
            .collect()
    }
}

/// `"1 one"`, or `"n many"`.
fn counted(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Puts the tables into the report, with what was not drawn of them.
pub(crate) fn hand_over(r: &mut Reader, index: &ShapeIndex) {
    let tables = r.scope.tables.on_pages(index);
    let (in_cells, shapes) = tables.iter().fold((0u64, 0u64), |(tables, shapes), table| {
        let left = table.grid.left_out;
        (tables + u64::from(left.tables_in_cells), shapes + u64::from(left.shapes_in_cells))
    });
    r.report.tables = tables;
    let (large, past) = (r.scope.tables.too_large, r.scope.tables.past_drawing);
    let (table_limit, drawing_limit) = (r.limits.max_table_cells, r.limits.max_drawing_table_cells);
    if large > 0 {
        let what = counted(large, "table with more than", "tables with more than");
        let shown = if large == 1 { "is shown as a box" } else { "are shown as boxes" };
        r.warn_counted("table_too_large", large, || format!("{what} {table_limit} cells {shown}"));
    }
    if past > 0 {
        let what = counted(past, "table is", "tables are");
        r.warn_counted("table_past_drawing_limit", past, || {
            format!("the tables of the drawing hold more than {drawing_limit} cells: {what} shown as a box")
        });
    }
    let filled = r.scope.tables.other_fills;
    if filled > 0 {
        let what = counted(filled, "table cell", "table cells");
        let is = if filled == 1 { "is" } else { "are" };
        r.warn_counted("table_fill", filled, || {
            format!("{what} with a gradient, hatch or picture fill {is} drawn in the fill colour; the file keeps the fill")
        });
    }
    if in_cells > 0 {
        let what = counted(in_cells, "table", "tables");
        r.warn_counted("table_in_cell", in_cells, || format!("{what} inside a table cell not drawn; the file keeps what it holds"));
    }
    if shapes > 0 {
        let what = counted(shapes, "drawing element", "drawing elements");
        r.warn_counted("shape_in_cell", shapes, || format!("{what} inside a table cell not drawn; the file keeps what it holds"));
    }
}

/// Whether the frame's table is drawn from its cells: it is the frame's first child and within the limits. Its grid is kept for the report.
pub(crate) fn of_frame<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &mut Cx<'_>, frame: &'t El, at: At) -> Result<bool, OdgError> {
    let Some(first) = frame.elements().next() else { return Ok(false) };
    let mark = names.enter(first);
    let drawn = if names.is(first, Ns::Table, "table") { read(r, names, cx, first, at) } else { Ok(false) };
    names.leave(mark);
    drawn
}

fn read<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &mut Cx<'_>, table: &'t El, (source, shape, size): At) -> Result<bool, OdgError> {
    let limit = u64::try_from(r.limits.max_table_cells).unwrap_or(u64::MAX);
    let raw = match grid::read(r, names, table, limit) {
        Counted::Grid(raw) => raw,
        Counted::TooLarge => {
            r.scope.tables.too_large += 1;
            return Ok(false);
        }
        Counted::Empty => return Ok(false),
    };
    let places = r.scope.tables.places.saturating_add(raw.places.len());
    if places > r.limits.max_drawing_table_cells {
        r.scope.tables.past_drawing += 1;
        return Ok(false);
    }
    r.scope.tables.places = places;
    // The table stays in the file whole, so the styles its words name are held as markup names them, and what the styles keep without a cell is nothing to count.
    let found = cx.set.found_so_far();
    let kept = r.report.kept.clone();
    let styles = std::mem::take(&mut r.scope.tables.styles);
    let grid = build(r, names, cx, (&styles, table), &raw, size);
    r.scope.tables.styles = styles;
    cx.set.let_go(found);
    r.report.kept = kept;
    r.scope.tables.keep(source, shape, grid?);
    Ok(true)
}

/// Inches as whole hundredths of a millimetre.
#[expect(clippy::cast_possible_truncation, reason = "a frame's size and a padding are far below the range")]
fn hundredths(inches: f64) -> i64 {
    (inches * HUNDREDTHS_PER_INCH).round() as i64
}

#[expect(clippy::cast_precision_loss, reason = "sizes are far below 2^52 hundredths")]
fn inches(sizes: &[i64]) -> Vec<f64> {
    sizes.iter().map(|&s| s as f64 / HUNDREDTHS_PER_INCH).collect()
}

/// What the table's own element says: its template and the switches of the template's parts.
fn table_of<'a, 't>(
    r: &mut Reader,
    names: &Names<'t>,
    file: File,
    (styles, table): (&'a TableStyles, &'t El),
    rows: usize,
    columns: usize,
) -> Table<'a> {
    let attrs = names.attrs(table);
    r.saw_attrs(attrs.len());
    let name = attrs.peek(Ns::Table, "template-name");
    let template = name.and_then(|name| styles.template(name));
    let on = ["use-first-row-styles", "use-last-row-styles", "use-first-column-styles", "use-last-column-styles"]
        .into_iter()
        .chain(["use-banding-rows-styles", "use-banding-columns-styles"])
        .map(|local| attrs.peek(Ns::Table, local) == Some("true"));
    let mut switches = [false; 6];
    switches.iter_mut().zip(on).for_each(|(slot, on)| *slot = on);
    Table { styles, template, unstyled: template.is_none() && name == Some("default"), on: switches, rows, columns, file }
}

fn elements_of<'a, 't>(raw: &'a RawGrid<'t>, placed: &[Placed], owner: &[usize]) -> Vec<Cells<'a, 't>> {
    let element_at = |at: usize| raw.places.get(at).copied().flatten().and_then(|i| raw.elements.get(i));
    let mut cells: Vec<Cells<'a, 't>> = placed.iter().map(|p| Cells { element: p.element.and_then(element_at), covered: Vec::new() }).collect();
    for (at, &cell) in owner.iter().enumerate() {
        let origin = placed.get(cell).and_then(|p| p.element) == Some(at);
        if !origin
            && let Some(element) = element_at(at)
            && let Some(cell) = cells.get_mut(cell)
        {
            cell.covered.push(element);
        }
    }
    cells
}

/// The tables and drawing elements inside the cells, which are not drawn.
fn left_out<'t>(r: &mut Reader, names: &mut Names<'t>, raw: &RawGrid<'t>) -> LeftOut {
    let mut left = LeftOut::default();
    for element in &raw.elements {
        for child in element.el.elements() {
            r.saw_element();
            let mark = names.enter(child);
            match cells::left_out(names, child) {
                Some(true) => left.tables_in_cells = left.tables_in_cells.saturating_add(1),
                Some(false) => left.shapes_in_cells = left.shapes_in_cells.saturating_add(1),
                None => {}
            }
            names.leave(mark);
        }
    }
    left
}

/// The widths of the columns, as stated and as shown.
fn widths(of: &Table<'_>, raw: &RawGrid<'_>, placed: &[Placed], looks: &[CellLook], frame: Option<i64>) -> Tracks {
    let styles: Vec<_> = raw.columns.iter().map(|c| c.style.and_then(|name| of.styles.column(of.file, name)).unwrap_or_default()).collect();
    let (own, shares): (Vec<_>, Vec<_>) = styles.iter().map(|s| (s.width, s.share)).unzip();
    let stated = sizes::column_stated(&own, &shares, frame);
    let asked: Vec<CellWidth> = placed
        .iter()
        .zip(looks)
        .map(|(p, look)| {
            let least = sizes::least_width(hundredths(look.margins.left), hundredths(look.margins.right));
            CellWidth { column: p.column, columns: p.columns, least }
        })
        .collect();
    let shown = sizes::columns(&stated, &asked, frame);
    let open = own.iter().zip(&shares).map(|(own, share)| own.is_none().then(|| share.unwrap_or(1))).collect();
    Tracks { shown: inches(&shown), stated: inches(&stated), open }
}

/// The heights of the rows, as stated and as shown: scaled to the frame's height with no least height, so that opening moves nothing.
fn heights(of: &Table<'_>, raw: &RawGrid<'_>, placed: &[Placed], looks: &[CellLook], frame: Option<i64>) -> Tracks {
    let own: Vec<_> = raw.rows.iter().map(|row| row.style.and_then(|name| of.styles.row(of.file, name)).and_then(|s| s.height.or(s.least))).collect();
    let mut one_line = vec![0i64; raw.rows.len()];
    for (p, look) in placed.iter().zip(looks) {
        let margins = hundredths(look.margins.top).saturating_add(hundredths(look.margins.bottom));
        let line = margins.saturating_add(hundredths(look.size * 1.2));
        if let Some(slot) = one_line.get_mut(p.row) {
            *slot = (*slot).max(line);
        }
    }
    let stated = sizes::row_stated(&own, &one_line, frame);
    let shown = sizes::lay(&stated, &[], frame);
    let open = own.iter().map(|own| own.is_none().then_some(1)).collect();
    Tracks { shown: inches(&shown), stated: inches(&stated), open }
}

/// The words of each cell. A repeated element with the same look is read once; its characters count each time against the reader's limit on words.
fn words_of<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &mut Cx<'_>, cells: &[Cells<'_, 't>], looks: &[CellLook]) -> Result<Vec<Words>, OdgError> {
    type Same = (usize, Option<usize>, Option<usize>, Vec<usize>);
    let address = |element: &Element<'_>| std::ptr::from_ref(element.el) as usize;
    // With the words, what reading them took: the items, the cells of their sheet and the bytes. A cell that repeats them takes it again, since it holds them again.
    let mut read: HashMap<Same, (Words, [usize; 3])> = HashMap::new();
    let mut looked = Looked::new();
    let mut out = Vec::with_capacity(cells.len());
    for (cell, look) in cells.iter().zip(looks) {
        let key: Same = (cell.element.map_or(0, address), look.key.0, look.key.1, cell.covered.iter().map(|e| address(e)).collect());
        if let Some((words, [items, cells, text_bytes])) = read.get(&key) {
            r.take_text(*text_bytes)?;
            r.take_cells(*cells)?;
            r.take_items(items.saturating_sub(cells.saturating_mul(ITEMS_PER_CELL)))?;
            out.push(words.clone());
            continue;
        }
        let (items, cells, text) = (r.report.work.items, r.report.stats.cells, r.text_left);
        let words = cells::words(r, names, cx, &mut looked, cell.element, &cell.covered, look)?;
        let items = usize::try_from(r.report.work.items.saturating_sub(items)).unwrap_or(usize::MAX);
        read.insert(key, (words.clone(), [items, r.report.stats.cells.saturating_sub(cells), text.saturating_sub(r.text_left)]));
        out.push(words);
    }
    Ok(out)
}

fn number(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn build<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    (styles, table): (&TableStyles, &'t El),
    raw: &RawGrid<'t>,
    [width, height]: [f64; 2],
) -> Result<Grid, OdgError> {
    let columns = raw.columns.len();
    let stated: Vec<_> = raw.places.iter().map(|at| at.and_then(|i| raw.elements.get(i)).map(|e| e.stated)).collect();
    let (placed, owner) = places::place(&stated, columns);
    r.take_items(placed.len().saturating_mul(CELL_ITEMS))?;
    let cells = elements_of(raw, &placed, &owner);
    let of = table_of(r, names, cx.file, (styles, table), raw.rows.len(), columns);
    let track = |list: &[Track<'t>], at: usize| list.get(at).copied().unwrap_or_default();
    let looks = placed
        .iter()
        .zip(&cells)
        .map(|(p, cell)| cells::look(r, cx, &of, p, cell.element, (track(&raw.rows, p.row), track(&raw.columns, p.column))))
        .collect::<Result<Vec<_>, _>>()?;
    let other_fills = looks.iter().filter(|look| look.other_fill).count();
    r.scope.tables.other_fills = r.scope.tables.other_fills.saturating_add(u64::try_from(other_fills).unwrap_or(u64::MAX));
    let frame = |size: f64| (size > 0.0).then(|| hundredths(size));
    let across = widths(&of, raw, &placed, &looks, frame(width));
    let down = heights(&of, raw, &placed, &looks, frame(height));
    let words = words_of(r, names, cx, &cells, &looks)?;
    let sides: Vec<_> = looks.iter().map(|l| l.sides.clone()).collect();
    let pens = Places { rows: raw.rows.len(), columns, owner: &owner, sides: &sides }.pens();
    r.take_items(pens.iter().map(|p| p.runs.len() + 1).sum())?;
    let cells = placed
        .iter()
        .zip(looks)
        .zip(words)
        .map(|((p, look), words)| GridCell {
            row: number(p.row),
            column: number(p.column),
            rows_spanned: number(p.rows),
            columns_spanned: number(p.columns),
            fill: look.fill,
            margins: look.margins,
            vertical_align: look.vertical_align,
            words,
        })
        .collect();
    Ok(Grid { columns: across, rows: down, cells, pens, left_out: left_out(r, names, raw) })
}
