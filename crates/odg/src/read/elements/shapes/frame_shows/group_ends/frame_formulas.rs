//! The formulas of a group's own frame that DiaCraft's entry of the group holds, put over the cells the reader rebuilt, and how near a value has to be for that.

use diacraft_doc::Sheet;

use super::super::{FRAME_FORMULA_CELLS, number_of, put};
use crate::OdgError;
use crate::read::Reader;

/// How far a group's `Angle` in its entry may be from the one rebuilt and be it still, radians (a member group's `Angle` within 1E-9 radians).
const SAME_FRAME_ANGLE: f64 = 1e-9;

/// How far the frame formulas of a group are held against the cells the reader made: the read tolerance of `sheet`, whose largest side and turn measure the group round them.
pub(in crate::read::elements::shapes::frame_shows) fn group_read_tolerance(sheet: &Sheet) -> f64 {
    let largest = ["Width", "Height"].iter().filter_map(|name| number_of(sheet, name)).fold(0.0, |m: f64, v| m.max(v.abs()));
    let [angle, _, _] = crate::write::elements::groups::turn_of_sheet(sheet);
    crate::write::elements::groups::read_tolerance(largest, crate::write::elements::groups::off_axes(angle))
}

/// **A group's own frame formulas put over the cells the reader rebuilt**: each takes its place while the value the entry holds for it is the rebuilt one at the read's precision
/// (0.0008 inch on paper or 1E-9 of the group round the formulas' largest length, whichever is more, and 1.75E-4 of it more when that group is turned off the quarter turns; an `Angle` within 1E-9
/// radian; a flip exactly). A value that does not agree, as another program that moved a member and kept the document file makes it, leaves the rebuilt cell without the formula, and the read says so
/// once. A value that is no number counts for 0 (`own::frame_number`). Each cell put is charged.
pub(in crate::read::elements::shapes::frame_shows) fn put_frame_formulas(
    r: &mut Reader,
    sheet: &mut Sheet,
    formulas: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>,
    lengths: f64,
) -> Result<(), OdgError> {
    if formulas.is_empty() {
        return Ok(());
    }
    let mut stale = false;
    for (name, cell) in formulas {
        let Some(name) = FRAME_FORMULA_CELLS.into_iter().find(|n| *n == name.as_str()) else { continue };
        // A turn or a flip the reader made no cell for is 0.
        let rebuilt = number_of(sheet, name).unwrap_or(0.0);
        let near = match name {
            "Angle" => SAME_FRAME_ANGLE,
            "FlipX" | "FlipY" => 0.0,
            _ => lengths,
        };
        let held = cell.value.as_ref().map(|value| value.number().unwrap_or(0.0));
        if held.is_some_and(|v| (v - rebuilt).abs() <= near) {
            put(r, sheet, name, cell)?;
        } else {
            stale = true;
        }
    }
    if stale {
        r.report.carry.stale = r.report.carry.stale.saturating_add(1);
        r.warn_once("diacraft_group_frame_stale", || {
            "DiaCraft's frame of a group is left out where another program moved, resized, added or took away a member of the group: the group is read as the box of its members".to_owned()
        });
    }
    Ok(())
}
