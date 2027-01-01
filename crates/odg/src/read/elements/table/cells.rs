//! The look and the words of one cell.

use std::rc::Rc;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{CellAddr, Sheet};

use super::borders::{BOTTOM, LEFT, RIGHT, Side, TOP};
use super::content::{self, Looked};
use super::grid::{Element, Track};
use super::places::Placed;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::{Cx, rows_of_text};
use crate::read::elements::text;
use crate::read::kept::held;
use crate::read::styling::props::{Serves, View};
use crate::read::styling::sheets;
use crate::read::styling::styles::table_styles::{FillKind, Line, Look, TableStyles, Template};
use crate::read::styling::styles::{Family, File, Resolved};
use crate::read::values::cells;
use crate::read::values::names::{Names, Ns};
use crate::table::{Dash, Fill, Margins, VerticalAlign, Words};

/// The fill of a cell that no style gives one.
const DEFAULT_FILL: &str = "#729FCF";

/// The letter size of a cell that no style gives one, inches: 18 pt.
const LETTERS: f64 = 18.0 / 72.0;

/// The paddings of a cell with no template, inches: 2.5 mm at the sides, 1.25 mm above and below.
const PLAIN_PADDING: [f64; 4] = [2.5 / 25.4, 1.25 / 25.4, 2.5 / 25.4, 1.25 / 25.4];

/// The padding of the template named `default` when the file has none of that name: 1 mm.
const UNSTYLED_PADDING: f64 = 1.0 / 25.4;

/// The stated width of that template's lines, hundredths of a millimetre, which is drawn 0.26 mm wide.
const UNSTYLED_LINE: i64 = 15;

/// What the table says that every cell reads.
pub(super) struct Table<'a> {
    pub styles: &'a TableStyles,
    pub template: Option<&'a Template>,
    /// The template is named `default` and the file has none of that name.
    pub unstyled: bool,
    /// The switches of the template, in the order of its parts: first row, last row, first column, last column, banded rows, banded columns.
    pub on: [bool; 6],
    pub rows: usize,
    pub columns: usize,
    pub file: File,
}

/// The look of one cell.
pub(super) struct CellLook {
    pub fill: Option<Fill>,
    /// The style asks for a gradient, hatch or picture: the cell is solid in its fill colour.
    pub other_fill: bool,
    pub margins: Margins,
    pub vertical_align: VerticalAlign,
    /// Whether the words run down the cell.
    pub vertical: bool,
    pub sides: [Option<Side>; 4],
    /// The chain the words read through, nearest first.
    pub layers: Vec<(Rc<Resolved>, Serves)>,
    /// The letter size, inches.
    pub size: f64,
    /// What decides the look: the cell's own style and the template's part.
    pub key: (Option<usize>, Option<usize>),
}

/// The template part that a cell at `placed` takes: the first that fits the place, is present and is switched on.
fn part<'a>(table: &Table<'a>, placed: &Placed) -> Option<&'a str> {
    let template = table.template?;
    let [first_row, last_row, first_column, last_column, rows, columns] = table.on;
    let even = |n: usize, of_even: usize| if n.is_multiple_of(2) { of_even } else { of_even + 1 };
    let candidates = [
        (first_row && placed.row == 0, 0),
        (last_row && placed.row + 1 == table.rows, 1),
        (first_column && placed.column == 0, 2),
        (last_column && placed.column + 1 == table.columns, 3),
        (rows, even(placed.row, 4)),
        (columns, even(placed.column, 6)),
        (true, 8),
    ];
    candidates.into_iter().filter(|(fits, _)| *fits).find_map(|(_, at)| template.parts.get(at)?.as_deref())
}

/// The first of the styles in `chain` that states `of`.
fn first<T>(styles: &TableStyles, chain: &[usize], of: impl Fn(&Look) -> Option<T>) -> Option<T> {
    chain.iter().find_map(|&at| of(&styles.get(at)?.look))
}

/// The fill of a cell, solid in its fill colour, and whether the style asks for a gradient, hatch or picture, which is not drawn.
fn fill(styles: &TableStyles, chain: &[usize], unstyled: bool) -> (Option<Fill>, bool) {
    let kind = first(styles, chain, |l| l.fill).unwrap_or(if unstyled { FillKind::None } else { FillKind::Solid });
    if kind == FillKind::None {
        return (None, false);
    }
    let colour = first(styles, chain, |l| l.colour.clone()).unwrap_or_else(|| Arc::from(DEFAULT_FILL));
    (Some(Fill { colour, transparency: first(styles, chain, |l| l.transparency).unwrap_or(0.0) }), kind == FillKind::Other)
}

fn side(styles: &TableStyles, chain: &[usize], side: usize, unstyled: bool) -> Option<Side> {
    match first(styles, chain, |l| l.lines.get(side)?.clone()) {
        Some(line) => line.map(|line| Side { line, widths: first(styles, chain, |l| l.widths.get(side).copied().flatten()) }),
        None => unstyled
            .then(|| Side { line: Line { width: UNSTYLED_LINE, dash: Dash::Solid, double: false, colour: Arc::from("#000000") }, widths: None }),
    }
}

fn margins(styles: &TableStyles, chain: &[usize], table: &Table<'_>) -> Margins {
    let by_default = match (table.template, table.unstyled) {
        (Some(_), _) => [0.0; 4],
        (None, true) => [UNSTYLED_PADDING; 4],
        (None, false) => PLAIN_PADDING,
    };
    let [left, top, right, bottom] =
        [LEFT, TOP, RIGHT, BOTTOM].map(|at| first(styles, chain, |l| l.padding.get(at).copied().flatten()).or_else(|| by_default.get(at).copied()));
    Margins { left: left.unwrap_or(0.0), top: top.unwrap_or(0.0), right: right.unwrap_or(0.0), bottom: bottom.unwrap_or(0.0) }
}

/// The look of the cell at `placed`, whose element and row and column are these: the cell's own style, then the template's part, then the default graphic style.
pub(super) fn look(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    table: &Table<'_>,
    placed: &Placed,
    element: Option<&Element<'_>>,
    (row, column): (Track<'_>, Track<'_>),
) -> Result<CellLook, OdgError> {
    let set = cx.set;
    let styles = table.styles;
    // Only one of the three names counts, stated or not.
    let own = element.and_then(|e| e.style).or(row.default_cell).or(column.default_cell).and_then(|name| styles.find(table.file, name));
    let of_part = part(table, placed).and_then(|name| styles.find(table.file, name));
    let mut chain: Vec<usize> = [own, of_part].into_iter().flatten().flat_map(|at| styles.chain(at)).collect();
    let cell_styles = chain.len();
    if table.template.is_some() {
        chain.extend(styles.default_style());
    }
    let mut layers = Vec::new();
    for &at in chain.iter().take(cell_styles) {
        if let Some(words) = styles.get(at).and_then(|style| style.words) {
            layers.push((cx.res.resolved(r, set, words)?, Serves::All));
        }
    }
    if table.template.is_some()
        && let Some(default) = set.default_of(Family::Graphic)
    {
        layers.push((cx.res.resolved(r, set, default)?, Serves::GraphicDefault));
    }
    let view = View { set, layers: layers.clone() };
    let size = sheets::view_size(r, set, cx.res, &view, LETTERS).unwrap_or(LETTERS);
    let (fill, other_fill) = fill(styles, &chain, table.unstyled);
    Ok(CellLook {
        fill,
        other_fill,
        margins: margins(styles, &chain, table),
        vertical_align: first(styles, &chain, |l| l.vertical_align).unwrap_or_default(),
        vertical: first(styles, &chain, |l| l.vertical).unwrap_or(false),
        sides: [LEFT, TOP, RIGHT, BOTTOM].map(|at| side(styles, &chain, at, table.unstyled)),
        layers,
        size,
        key: (own, of_part),
    })
}

/// The words of a cell: the paragraphs and lists of its element, then those of the cells under its span that hold words. Each reading is charged for what it looks
/// through, so that a repeated element cannot be read for nothing.
pub(super) fn words<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    looked: &mut Looked<'t>,
    element: Option<&Element<'t>>,
    covered: &[&Element<'t>],
    look: &CellLook,
) -> Result<Words, OdgError> {
    let mut sheet = Sheet::default();
    let base = text::base_cells(r, cx, &look.layers, look.size)?;
    sheets::apply(r, &mut sheet, base)?;
    let mut reading = text::Blocks::new(cx, &look.layers, look.size);
    for (element, covered) in element.into_iter().map(|e| (e, false)).chain(covered.iter().map(|e| (*e, true))) {
        let found = looked.entry(std::ptr::from_ref(element.el) as usize).or_insert_with(|| content::content(names, element));
        let paragraphs = if covered { &found.covered } else { &found.own };
        if paragraphs.list.is_empty() {
            continue;
        }
        r.take_items(paragraphs.items)?;
        let mut marks: Vec<usize> = element.within.iter().map(|&outer| names.enter(outer)).collect();
        marks.push(names.enter(element.el));
        for &paragraph in &paragraphs.list {
            reading.child(r, names, cx, paragraph)?;
        }
        for mark in marks.into_iter().rev() {
            names.leave(mark);
        }
    }
    let read = reading.finish(r, cx)?;
    rows_of_text(&mut sheet, &read)?;
    if look.vertical {
        r.take_cells(1)?;
        sheet.set_cell(&CellAddr::direct("TextDirection"), cells::plain(1.0)).map_err(OdgError::Model)?;
    }
    let odf = held::text_odf(r, &mut cx.shared.text_stamps, cx.set, &sheet, &read.odf)?;
    let mut text = read.text;
    if let (Some(odf), Some(text)) = (odf, text.as_mut()) {
        text.ext.make_mut().odf = odf;
    }
    Ok(Words { text: text.map(Arc::new), sheet })
}

/// Whether `el`, whose namespace declarations `names` holds, is a table inside a cell, or another drawing element inside one; neither is drawn.
pub(super) fn left_out(names: &Names<'_>, el: &El) -> Option<bool> {
    match names.element(el) {
        (Ns::Table, "table") => Some(true),
        (Ns::Draw, _) => Some(false),
        _ => None,
    }
}
