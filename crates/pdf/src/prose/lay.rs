//! The two passes of a layout: where everything stands, then the sheets one by one.
//!
//! The first pass lays every text out, keeps its height and drops it. The second lays it out again, now that every heading has its sheet, and gives each sheet away when it
//! is full. So one sheet is in memory at a time, however long the report is.

use std::collections::BTreeMap;

use diacraft_fonts::FontDb;
use diacraft_report::{Anchor, Block, Report, Run};

use super::breaks::{Breaks, Extent, breaks};
use super::press::Press;
use super::prose_error::ProseError;
use super::prose_options::ProseOptions;
use super::sheet::Sheet;
use super::style::Style;
use super::walk::Walk;

/// Where everything in a report stands, as [`plan`] worked it out.
#[derive(Clone, Debug)]
pub struct Plan {
    /// How many sheets the report takes: one at the least.
    pub sheets: usize,
    /// The place of every heading that has a name, and of every listed one.
    pub places: BTreeMap<Anchor, Place>,
    pub(super) breaks: Breaks,
}

/// A place on a sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The number of the sheet, counted from 1.
    pub sheet: usize,
    /// How far down the sheet, in inches from its top.
    pub y: f64,
}

/// Works out where everything in `report` stands on the paper of `options`, in the faces of `db`. `go_on` is asked at least once for each sheet; when it answers false the work ends with
/// [`ProseError::Stopped`].
pub fn plan(report: &Report, db: &FontDb, options: &ProseOptions, go_on: &dyn Fn() -> bool) -> Result<Plan, ProseError> {
    if text_bytes(report) > options.most_text() {
        return Err(ProseError::TooMuchText { most: options.most_text() });
    }
    let style = Style::of(db, options).in_language(report.lang.as_deref());
    let rooms = style.rooms();
    let too_many = ProseError::TooManySheets { most: options.most_sheets() };
    let (mut bands, mut names): (Vec<Extent>, Vec<(Anchor, usize)>) = (Vec::new(), Vec::new());
    // The height that the most sheets hold: a report that is taller is not laid out to its end.
    let highest = u64::from(rooms.upright.max(rooms.turned)).saturating_mul(u64::try_from(options.most_sheets()).unwrap_or(u64::MAX));
    let mut height = 0u64;
    let mut keep = |band: super::band::Band| {
        height = height.saturating_add(u64::from(band.extent.line).saturating_mul(u64::from(band.extent.lines)));
        if height > highest {
            return Err(too_many);
        }
        if let Some(anchor) = band.anchor {
            names.push((anchor, bands.len()));
        }
        bands.push(band.extent);
        Ok(())
    };
    Walk::new(report, &style, None, go_on, &mut keep).run()?;
    let breaks = breaks(&bands, rooms, options.most_sheets()).ok_or(too_many)?;
    let mut places = BTreeMap::new();
    let mut pieces = breaks.pieces.iter();
    for (anchor, at) in names {
        // Names and pieces are both in the order of the bands, so one pass finds the first piece of each.
        let Some(piece) = pieces.by_ref().find(|piece| piece.band == at) else { break };
        let turned = breaks.sheets.get(piece.sheet).copied().unwrap_or(false);
        places.entry(anchor).or_insert(Place { sheet: piece.sheet.saturating_add(1), y: style.down(turned, piece.y) });
    }
    Ok(Plan { sheets: breaks.sheets.len(), places, breaks })
}

/// Lays `report` out as `plan` says and gives each sheet to `sink`, in order. The report, the faces and the options are those the plan was made from. `go_on` is asked at least once for
/// each sheet; when it answers false, or `sink` fails, no more sheets are made.
pub fn sheets(
    report: &Report,
    db: &FontDb,
    options: &ProseOptions,
    plan: &Plan,
    go_on: &dyn Fn() -> bool,
    sink: &mut dyn FnMut(Sheet) -> Result<(), ProseError>,
) -> Result<(), ProseError> {
    if plan.sheets > options.most_sheets() {
        return Err(ProseError::TooManySheets { most: options.most_sheets() });
    }
    let style = Style::of(db, options).in_language(report.lang.as_deref());
    let mut press = Press::new(&style, &report.title, plan, go_on, sink);
    Walk::new(report, &style, Some(&plan.places), go_on, &mut |band| press.put(band)).run()?;
    press.finish()
}

/// The bytes of all text of `report` that is laid out.
fn text_bytes(report: &Report) -> usize {
    let of_runs = |runs: &[Run]| runs.iter().fold(0usize, |sum, run| sum.saturating_add(run.text.len()));
    let of_block = |block: &Block| match block {
        Block::Text { runs, .. } => of_runs(runs),
        Block::Table(table) => {
            table.header.iter().chain(table.rows.iter().flatten()).fold(0, |sum: usize, cell| sum.saturating_add(of_runs(&cell.runs)))
        }
        Block::Picture(picture) => of_runs(&picture.caption),
        Block::Rule => 0,
    };
    let front =
        [&report.title, &report.subtitle, &report.contents_title].into_iter().chain(report.facts.iter().flat_map(|(name, value)| [name, value]));
    let front = front.fold(0usize, |sum, text| sum.saturating_add(text.len()));
    report.blocks().iter().fold(front, |sum, block| sum.saturating_add(of_block(block)))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/lay/tests.rs"]
mod tests;
