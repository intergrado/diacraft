//! The block of the words of another program's connector on a route, by the box round the line that it draws (`docs/commands/connectors.md`, the label).

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Owner, Sheet, SheetRef, Value, WriteOrigin, route_row};

use super::automatic::{box_of, middle_of_box};
use super::{SAME, native_point, saved_position};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::snap::geometry::{Budget, PathBox, path_box};
use crate::stencil::number_text;

/// Where the words of the connector of `sheet` stand on the route through `corners`: where a person put them, else in the middle of the box.
pub(super) fn middle(sheet: &Sheet, corners: &[P], curved: bool) -> Option<P> {
    match saved_position(sheet) {
        Some((fraction, left)) => native_point(corners, fraction, left),
        None => middle_of_box(corners, curved),
    }
}

/// The edit that makes the block of the words of the connector of `sheet` as high as the box, so that words at its top or bottom stand by the box. None for another connector, none for words in the
/// middle, which stand there whatever the height, and none once a person put the words elsewhere: the block keeps its height and goes with them.
pub(super) fn height_edit(reader: &Reader<'_>, at: &SheetRef, sheet: &Sheet, (corners, curved): (&[P], bool)) -> Option<(CellAddr, CellEdit)> {
    if !route_row::words_in_box(sheet) || saved_position(sheet).is_some() || !at_an_edge(reader, at) {
        return None;
    }
    let (low, high) = box_of(corners, curved)?;
    let height = high.1 - low.1;
    ((reader.number(at, "TxtHeight") - height).abs() > SAME)
        .then(|| (CellAddr::direct("TxtHeight"), CellEdit::Value(Value::from_text(&number_text(height)))))
}

/// The write that gives the block of the words of the connector of `sheet` the height of the box of the line it draws, after an edit of their vertical place put them at the top or the bottom: no
/// route comes with that edit to do it ([`height_edit`]). `budget` pays for the paths that are built.
pub(super) fn height_write(reader: &Reader<'_>, sheet: &SheetRef, budget: &mut Budget) -> Option<CellWrite> {
    let SheetRef::Shape(at) = sheet else { return None };
    let Owner::Page(page) = at.owner else { return None };
    let held = &reader.doc().shape(at)?.sheet;
    if !route_row::words_in_box(held) || saved_position(held).is_some() || !at_an_edge(reader, sheet) {
        return None;
    }
    let units = reader.units_per_inch(page);
    let PathBox::Box(drawn) = path_box(reader, reader.doc(), at, units, budget) else { return None };
    let height = drawn.height() * units;
    if !height.is_finite() || height <= SAME || (reader.number(sheet, "TxtHeight") - height).abs() <= SAME {
        return None;
    }
    let edit = CellEdit::Value(Value::from_text(&number_text(height)));
    Some(CellWrite { addr: CellAddr::direct("TxtHeight"), edit, origin: WriteOrigin::Drawing })
}

/// Whether the words of the shape at `at` stand at the top or the bottom of their block: a cell says so, of the shape or of what it takes the place from.
fn at_an_edge(reader: &Reader<'_>, at: &SheetRef) -> bool {
    let place = CellAddr::direct("VerticalAlign");
    reader.is_set(at, &place) && (reader.addr_number(at, &place) - 1.0).abs() > SAME
}
