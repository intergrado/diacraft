//! The records from the text handle of an event that the open of a file dropped, and that the part has still.

use std::collections::HashSet;

use diacraft_doc::Connect;
use diacraft_doc::handle_glue::HANDLE_CELL;
use diacraft_opc::xml::El;

use super::part_row::PartRow;
use crate::ns::Scope;
use crate::passthrough::read_u32;

/// Tells the rows of a `Connects` that the open of the file dropped, because the handle does not stand at the point they name ([`diacraft_doc::handle_glue::drop_loose`]): the baseline does not
/// hold them, and the part as it is written again does not either.
pub(in crate::write) struct DroppedRecords<'m> {
    /// The two shapes and the point of each record from a text handle that the baseline holds.
    held: HashSet<(Option<u32>, Option<u32>, Option<&'m str>)>,
}

impl<'m> DroppedRecords<'m> {
    /// The records that the part of the baseline `base` has beside those of `base`.
    pub(in crate::write) fn beside(base: impl Iterator<Item = &'m Connect>) -> DroppedRecords<'m> {
        let of_a_handle = base.filter(|row| is_handle(row.from_cell.as_deref()));
        DroppedRecords { held: of_a_handle.map(|row| (Some(row.from_sheet), Some(row.to_sheet), row.to_cell.as_deref())).collect() }
    }

    /// Whether `el`, inside which `sc` is the scope, is such a record.
    pub(in crate::write) fn holds(&self, el: &El, sc: &Scope) -> bool {
        let id = |name: &str| el.attr(name).and_then(|value| read_u32(value).0);
        is_handle(el.attr("FromCell")) && Connect::modelled(el, sc) && !self.held.contains(&(id("FromSheet"), id("ToSheet"), el.attr("ToCell")))
    }
}

fn is_handle(cell: Option<&str>) -> bool {
    cell.is_some_and(|cell| cell.eq_ignore_ascii_case(HANDLE_CELL))
}
