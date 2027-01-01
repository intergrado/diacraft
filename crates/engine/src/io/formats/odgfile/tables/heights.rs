//! The heights that a save writes for the rows and the frame of a table, after a changed word and after a new size. They are written when a row has grown by its words, when a new
//! size was laid out from rows as they were drawn, or when opening would find other heights than the drawing shows from the file's own heights, the words as they are now and the height of the
//! frame that the save writes. A cell over several rows that begins in the first writes its last row as high as another program shows it.

use std::collections::HashMap;

use diacraft_doc::{CellMark, Document, Page, RawNode, Shape, TableMark, local_name};

use super::found::{Member, Table, need};
use super::frames::Frame;
use crate::draw::tables::opening::rows_for_words;

/// How far two heights in inches of the page may be apart and be the same.
const SAME: f64 = 1e-4;

/// How far the heights of a layout and of the drawing may be apart and be the same: a hundredth of a millimetre, since another program works in whole hundredths.
const HUNDREDTH: f64 = 0.01 / 25.4 + 1e-9;

/// The hundredths of a millimetre in an inch.
const PER_INCH: f64 = 2540.0;

/// The heights of a table as its file holds them, in inches of the page.
#[derive(Clone, Debug)]
pub(crate) struct FileRows {
    /// The height that each row states.
    pub stated: Vec<f64>,
    /// The height of the frame.
    pub frame: f64,
}

/// One table as a save asks for its heights.
pub(super) struct Asked<'a, 'd> {
    pub doc: &'d Document,
    pub page: &'d Page,
    pub table: &'a Table<'d>,
    pub cells: &'a [Member<'d>],
    /// The table as it was last read or saved, with its cells.
    pub was: Option<(&'a Table<'d>, &'a [Member<'d>])>,
    /// What a length of the drawing was on the page as it was last read or saved ([`page_factor`]).
    pub was_factor: f64,
    /// What the file holds of it.
    pub file: FileRows,
    /// The cells listed to the writer.
    pub listed: &'a [&'a Member<'d>],
    /// Whether a word of the table changed.
    pub changed: bool,
}

/// What a save writes of the heights of one table.
pub(super) struct Heights {
    /// Every row in inches of the page when the file is to state them, and none else.
    pub rows: Vec<f64>,
    pub frame: Frame,
    /// What the file holds once the save has written.
    pub file: FileRows,
}

/// What the rows of a table that a save writes anew state, in the element it keeps.
enum Stated {
    /// The group keeps no element of a table, so no row is written.
    Absent,
    /// A row states nothing that says what it gets at opening: the file is to state every row.
    Unknown,
    /// The height of each row in inches of the page.
    Rows(Vec<f64>),
}

/// The heights of the tables of a file that a save has written, by page `ID` and the `ID` of the table's object shape. A table it does not name has what it was opened with.
pub(crate) type Files = HashMap<(u32, u32), FileRows>;

/// What a save writes of the heights of the table; `None` for a group whose rows cannot be read.
pub(super) fn heights(asked: &Asked<'_, '_>) -> Option<Heights> {
    let factor = page_factor(asked.page);
    let rows = asked.table.mark.rows as usize;
    let stated = &asked.table.mark.row_heights;
    let drawn = row_heights(asked.table.group, asked.cells, rows, factor, stated)?;
    let held = asked.was.and_then(|(was, cells)| Some((row_heights(was.group, cells, rows, asked.was_factor, stated)?, &was.mark)));
    let mut raised = drawn.clone();
    raise_first_spans(asked, &mut raised);
    // A resize scales the table as the file has it, the rows without what words added; a row that its words changed is not that row scaled.
    let before = held.as_ref().map(|(held, mark)| without_growth(held, mark));
    let now = without_growth(&drawn, &asked.table.mark);
    let scale = before.filter(|before| *before > 0.0).map_or(1.0, |before| now / before);
    // A table that was resized: its old height is the one that the save writes for the new size. Another drawing scale gives it another size on paper.
    let wider = asked.was.is_some_and(|(was, _)| (width(was.group) * asked.was_factor - width(asked.table.group) * factor).abs() > SAME);
    // A new size laid out from rows as they were drawn states them in the table's mark: the file must say the new heights.
    let restated = asked.was.is_some_and(|(was, _)| differ(&was.mark.row_heights, &asked.table.mark.row_heights));
    let resized = wider || restated || before.is_some_and(|before| (now - before).abs() > SAME);
    let old_frame = if resized { sum(&drawn) } else { asked.file.frame };
    let grown = held.as_ref().is_some_and(|(held, _)| grew(&raised, held, scale));
    // A row that states no height is worked out from the frame at opening, so after a new size the file states every row.
    let open = resized && asked.table.mark.open_rows;
    let turned = asked.table.group.sheet.cell("Angle").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|angle| angle != 0.0);
    let higher = held.as_ref().is_some_and(|(held, _)| (sum(&drawn) - sum(held)).abs() > SAME);
    // A turned frame keeps its height where only another program would have it higher.
    let stands = if turned { &drawn } else { &raised };
    // A table that the file does not hold is written from the element it keeps: its rows state what that element's styles say.
    let anew = asked.was.is_none().then(|| element_rows(asked, sum(stands)));
    let write = match &anew {
        Some(Stated::Absent) => false,
        Some(Stated::Unknown) => true,
        Some(Stated::Rows(rows)) => lays_other(asked, rows, &drawn, sum(stands)),
        None => {
            restated || open || (asked.changed && grown) || ((asked.changed || resized) && lays_other(asked, &asked.file.stated, &drawn, old_frame))
        }
    };
    let written = match (write, held.is_some()) {
        (true, _) => stands.iter().map(|height| whole(*height)).sum(),
        // What the drawing itself changed of its height goes into the file; else the file keeps what it has.
        (false, true) if higher || resized => sum(&drawn),
        (false, true) => asked.file.frame,
        (false, false) => sum(stands),
    };
    let said: Vec<f64> = if write { raised.iter().map(|height| whole(*height)).collect() } else { Vec::new() };
    let frame = Frame { written: written / factor, held: asked.was.map(|_| asked.file.frame / factor), unchanged: false };
    let stated = match anew {
        _ if write => said.clone(),
        Some(Stated::Rows(rows)) => rows,
        _ => asked.file.stated.clone(),
    };
    let file = FileRows { stated, frame: written };
    Some(Heights { rows: said, frame, file })
}

fn sum(rows: &[f64]) -> f64 {
    rows.iter().sum()
}

/// The width of the table's group, in drawing units.
pub(super) fn width(group: &Shape) -> f64 {
    group.sheet.cell("Width").and_then(|cell| cell.value.as_ref()?.number()).unwrap_or_default()
}

/// `inches` as a whole number of hundredths of a millimetre, as a row's height is written.
fn whole(inches: f64) -> f64 {
    (inches * PER_INCH).round() / PER_INCH
}

/// A cell over several rows that begins in the first asks its last row for its whole height in another program.
fn raise_first_spans(asked: &Asked<'_, '_>, rows: &mut [f64]) {
    for cell in asked.listed.iter().filter(|cell| cell.mark.row == 0 && cell.mark.rows_spanned > 1) {
        let Some(need) = need(asked.doc, asked.page, asked.table, cell) else { continue };
        let last = (cell.mark.rows_spanned as usize).min(rows.len()).saturating_sub(1);
        if let Some(height) = rows.get_mut(last)
            && need > *height + SAME
        {
            *height = need;
        }
    }
}

/// The heights that the rows of the element that the table keeps state, `frame` the height of the frame that the save writes: a row with none has an equal share of what the others leave of it.
fn element_rows(asked: &Asked<'_, '_>, frame: f64) -> Stated {
    let kept = asked.table.group.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter());
    let element = kept.into_iter().find_map(|placed| match &placed.node {
        RawNode::Element(element) if local_name(&element.name) == "table" => Some(element),
        _ => None,
    });
    let Some(element) = element else { return Stated::Absent };
    let styles = asked.doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default();
    let heights = diacraft_odg::table::stated_row_heights(element, styles, asked.page.background);
    let said: f64 = heights.iter().flatten().map(|height| inches(*height)).sum();
    let none = heights.iter().filter(|height| height.is_none()).count();
    let share = u32::try_from(none).map_or(0.0, |none| (frame - said) / f64::from(none.max(1)));
    if heights.len() != asked.table.mark.rows as usize || (none > 0 && share <= SAME) {
        return Stated::Unknown;
    }
    Stated::Rows(heights.iter().map(|height| height.map_or(share, inches)).collect())
}

#[expect(clippy::cast_precision_loss, reason = "sizes are far below 2^52 hundredths")]
fn inches(hundredths: i64) -> f64 {
    hundredths as f64 / PER_INCH
}

/// Whether the file with its new words, the heights `stated` of its rows and `frame` as the height of its frame would be laid out with other heights than `drawn`.
fn lays_other(asked: &Asked<'_, '_>, stated: &[f64], drawn: &[f64], frame: f64) -> bool {
    let cells: Vec<(CellMark, Option<f64>)> = asked.cells.iter().map(|cell| (cell.mark, need(asked.doc, asked.page, asked.table, cell))).collect();
    let laid = rows_for_words(stated, &cells, frame);
    differ(&laid, drawn)
}

/// Whether two lists of heights differ by more than a hundredth of a millimetre anywhere.
pub(super) fn differ(a: &[f64], b: &[f64]) -> bool {
    a.len() != b.len() || a.iter().zip(b).any(|(a, b)| (a - b).abs() > HUNDREDTH)
}

/// What a length of the drawing is on the page: the page's scale over the drawing's, 1 for a page with no scale.
pub(super) fn page_factor(page: &Page) -> f64 {
    let number = |name: &str| page.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).filter(|n| *n > 0.0);
    match (number("PageScale"), number("DrawingScale")) {
        (Some(paper), Some(drawing)) => paper / drawing,
        _ => 1.0,
    }
}

/// The height of each row of the group as the drawing has it, in inches of the page: the distances between the edges of the cells. An edge that only spans cross is put in by the heights the file
/// states. `None` for a group with no height or a row no cell says.
fn row_heights(group: &Shape, cells: &[Member<'_>], rows: usize, factor: f64, stated: &[f64]) -> Option<Vec<f64>> {
    let number = |shape: &Shape, name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).filter(|n| n.is_finite());
    let height = number(group, "Height")?;
    if rows == 0 || rows > diacraft_odg::table::MAX_TABLE_CELLS || stated.len() != rows {
        return None;
    }
    // The edges from the top of the group.
    let mut edges: Vec<Option<f64>> = vec![None; rows.saturating_add(1)];
    for cell in cells {
        let bottom = number(cell.shape, "PinY")? - number(cell.shape, "LocPinY")?;
        let top = bottom + number(cell.shape, "Height")?;
        let first = cell.mark.row as usize;
        let after = first.saturating_add(cell.mark.rows_spanned as usize).min(rows);
        for (at, edge) in [(first, height - top), (after, height - bottom)] {
            if let Some(slot) = edges.get_mut(at) {
                slot.get_or_insert(edge);
            }
        }
    }
    if let Some(slot) = edges.first_mut() {
        *slot = Some(0.0);
    }
    if let Some(slot) = edges.last_mut() {
        *slot = Some(height);
    }
    let mut out = Vec::with_capacity(rows);
    let (mut from, mut last) = (0.0, 0);
    for (at, edge) in edges.iter().enumerate().skip(1) {
        let Some(edge) = *edge else { continue };
        let span = stated.get(last..at)?;
        let total: f64 = span.iter().sum();
        for part in span {
            let share = if total > 0.0 { part / total } else { 1.0 / u32::try_from(span.len()).map_or(1.0, f64::from) };
            out.push(((edge - from) * share * factor).max(0.0));
        }
        (from, last) = (edge, at);
    }
    (out.len() == rows).then_some(out)
}

/// The height of the table without what words added to its rows, which its mark holds as shares of the height.
fn without_growth(rows: &[f64], mark: &TableMark) -> f64 {
    sum(rows) * (1.0 - mark.row_growth.iter().sum::<f64>())
}

/// Whether a row of `now` is not the row of `before` scaled by `scale`.
fn grew(now: &[f64], before: &[f64], scale: f64) -> bool {
    now.len() != before.len() || now.iter().zip(before).any(|(now, before)| (now - before * scale).abs() >= SAME)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/tables/heights/tests.rs"]
mod tests;
