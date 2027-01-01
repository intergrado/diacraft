//! The way an end of a part looks in the part's own frame.

use diacraft_doc::{CellAddr, RowKey, SheetRef};

use super::Point;
use super::parts::MAX_POINTS;
use crate::draw::{Reader, own_way_out};

/// The direction in which a pipe leaves the end `number` of the part at `sheet`, as the part's flips leave it and its turn does not change it; `None` for an end that looks at the
/// reader or away, and for no end. The cells of an end may face into the part or out of it: [`own_way_out`] says which.
pub(super) fn facing(reader: &Reader<'_>, sheet: &SheetRef, number: u32) -> Option<Point> {
    let SheetRef::Shape(at) = sheet else { return None };
    let index = number.checked_sub(1)?;
    let point = reader.connection_points_within(at, MAX_POINTS)?.into_iter().find(|point| point.index == index)?;
    let out = own_way_out(reader, at, &point)?;
    let against = if out.0 * point.dir_x + out.1 * point.dir_y < 0.0 { -1.0 } else { 1.0 };
    let share = |cell: &str| against * reader.addr_number(sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(index), cell));
    let (x, y) = (share("DirX"), share("DirY"));
    let length = x.hypot(y);
    if !length.is_finite() || length <= 1e-6 {
        return None;
    }
    let sign = |flip: &str| if reader.number(sheet, flip) == 0.0 { 1.0 } else { -1.0 };
    Some((sign("FlipX") * x / length, sign("FlipY") * y / length))
}
