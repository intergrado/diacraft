//! The page sheet of a definition master: the page its master is drawn on, the settings in its `User` rows and its layer.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Master, Row, RowKey, SectionKey, Sheet};

use super::super::definition::Definition;
use super::{GAP, GAP_ROW, HIDE_TEXT_ROW, NEXT_ROW, Rows, SHOW_BORDER_ROW, VISIBLE_ROW, constant, string, user_addr};
use crate::draw::Problem;
use crate::stencil::{Units, number_text};

/// The row of the page sheet whose meaning is not documented, written as it was read.
const USE_TYPE_ROW: &str = "visUSEType";
/// The name of the layer the members are on.
const LAYER: &str = "Data Graphic";

/// The size and scale of the page of a new master in a drawing of US units: a letter page at one inch to the inch.
const US_PAGE: [PageCell; 4] =
    [("PageWidth", "8.5", Some("IN")), ("PageHeight", "11", Some("IN")), ("PageScale", "1", Some("IN")), ("DrawingScale", "1", Some("IN"))];
/// Those of a metric drawing: an A4 page at one millimetre to the millimetre.
const METRIC_PAGE: [PageCell; 4] = [
    ("PageWidth", "8.26771653543307", None),
    ("PageHeight", "11.69291338582677", None),
    ("PageScale", "0.03937007874015748", Some("MM")),
    ("DrawingScale", "0.03937007874015748", Some("MM")),
];
/// The other cells of a new page sheet, whatever the drawing's units.
const PAGE_REST: [PageCell; 12] = [
    ("DrawingSizeType", "0", None),
    ("DrawingScaleType", "0", None),
    ("DrawingResizeType", "1", None),
    ("InhibitSnap", "0", Some("BOOL")),
    ("PageLockReplace", "0", Some("BOOL")),
    ("PageLockDuplicate", "0", Some("BOOL")),
    ("UIVisibility", "0", None),
    ("ShdwType", "0", None),
    ("ShdwObliqueAngle", "0", None),
    ("ShdwScaleFactor", "1", None),
    ("ShdwOffsetX", "0.125", Some("IN")),
    ("ShdwOffsetY", "-0.125", Some("IN")),
];

/// A cell of a new page sheet: its name, its value and its unit.
type PageCell = (&'static str, &'static str, Option<&'static str>);

/// The page sheet of a new definition master, for a drawing of `units`.
fn new_page_cells(sheet: &mut Sheet, units: Units) -> Result<(), Problem> {
    let page = match units {
        Units::Us => US_PAGE,
        Units::Metric => METRIC_PAGE,
    };
    for (name, value, unit) in page.into_iter().chain(PAGE_REST) {
        let cell = unit.map_or_else(|| constant(value), |u| constant(value).with_unit(u));
        sheet.set_cell(&CellAddr::direct(name), cell)?;
    }
    Ok(())
}

/// Writes the settings into the page sheet of a definition master, adding what a master lacks and leaving what it holds beside them as read. A new master's page is that of the drawing's `units`.
pub(super) fn write_page_sheet(master: &mut Master, definition: &Definition, next: u32, new: bool, units: Units) -> Result<(), Problem> {
    let sheet = Arc::make_mut(&mut master.sheet);
    if new {
        new_page_cells(sheet, units)?;
    }
    let held: HashMap<String, String> = {
        let rows = Rows::of(sheet);
        [USE_TYPE_ROW, VISIBLE_ROW, SHOW_BORDER_ROW, HIDE_TEXT_ROW, NEXT_ROW, GAP_ROW]
            .into_iter()
            .filter_map(|name| rows.value(name).map(|v| (name.to_owned(), v.to_owned())))
            .collect()
    };
    let flag = |on: bool| if on { "1" } else { "0" }.to_owned();
    let wanted = [
        // Written as read, their meaning not documented.
        (USE_TYPE_ROW, "1".to_owned(), false),
        (VISIBLE_ROW, flag(!definition.hidden), true),
        (SHOW_BORDER_ROW, flag(definition.show_border), true),
        (HIDE_TEXT_ROW, flag(definition.hides_text), true),
        (NEXT_ROW, next.to_string(), true),
        (GAP_ROW, number_text(GAP), false),
    ];
    for (name, value, replace) in wanted {
        let old = held.get(name);
        if old.is_some() && (!replace || old == Some(&value)) {
            continue;
        }
        sheet.set_cell(&user_addr(name), constant(&value))?;
        if old.is_none() {
            let prompt = if name == VISIBLE_ROW { "FALSE" } else { "" };
            sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(name), "Prompt"), string(prompt))?;
        }
    }
    add_layer(sheet)
}

/// Gives the master's page sheet the layer `Data Graphic` where it has none of that name.
fn add_layer(sheet: &mut Sheet) -> Result<(), Problem> {
    let key = SectionKey::new("Layer", None);
    let rows = sheet.section(&key).map(|s| s.rows.iter().filter(|r| !r.del));
    let named = |row: &Row| row.cells.get("Name").and_then(|c| c.value.as_ref()).is_some_and(|v| v.text().eq_ignore_ascii_case(LAYER));
    if rows.is_some_and(|mut rows| rows.any(|r| named(r))) {
        return Ok(());
    }
    let ix = sheet.section(&key).map_or(0, |s| s.rows.iter().filter_map(|r| r.ix).max().map_or(0, |ix| ix.saturating_add(1)));
    for (name, value) in [
        ("Name", string(LAYER)),
        ("Color", constant("255")),
        ("Status", constant("0")),
        ("Visible", constant("1").with_unit("BOOL")),
        ("Print", constant("1").with_unit("BOOL")),
        ("Active", constant("0").with_unit("BOOL")),
        ("Lock", constant("0").with_unit("BOOL")),
        ("Snap", constant("1").with_unit("BOOL")),
        ("Glue", constant("1").with_unit("BOOL")),
        ("NameUniv", string(LAYER)),
        ("ColorTrans", constant("0")),
    ] {
        sheet.set_cell(&CellAddr::in_row("Layer", None, RowKey::Ix(ix), name), value)?;
    }
    Ok(())
}
