//! The orders cells are read in, **each held once** (a place keeps the order its cells were read in, [`diacraft_doc::Cells`]).
//!
//! A file holds few orders and many places that hold each: every row of a path is `X` then `Y`, and every instance of a master holds the same cells. So a reader keeps a table of the
//! orders it has met, and a place that was read in one of them shares its list. The table holds at most [`ORDERS_MOST`] lists, and an order past that is a list of the place's own,
//! charged to the reader's budget as every list is.

mod held;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::CellName;

use super::price;
use held::Held;

/// Most distinct orders a reader keeps to share.
pub(crate) const ORDERS_MOST: usize = 4_096;

/// The orders one reader has met.
#[derive(Default)]
pub(crate) struct Orders {
    table: HashSet<Held>,
    /// What the lists of the table were charged, with their entries and with the names that are no other's.
    bytes: u64,
}

impl Orders {
    /// The list of the table that holds `order`, if there is one.
    pub(crate) fn find(&self, order: &[CellName]) -> Option<Arc<Vec<CellName>>> {
        self.table.get(order).map(|held| Arc::clone(&held.0))
    }

    /// Whether the table takes another list.
    pub(crate) fn has_room(&self) -> bool {
        self.table.len() < ORDERS_MOST
    }

    /// Puts `list` in the table, which has room for it ([`Orders::has_room`]).
    pub(crate) fn keep(&mut self, list: &Arc<Vec<CellName>>) {
        if self.has_room() && self.table.insert(Held(Arc::clone(list))) {
            let names = list.iter().filter(|name| name.is_allocated()).map(|name| price::arc_str(name.as_str().len())).fold(0, u64::saturating_add);
            let whole = price::order_list_bytes(list.len()).saturating_add(price::ORDER_ENTRY_BYTES).saturating_add(names);
            self.bytes = self.bytes.saturating_add(price::with_margin(whole));
        }
    }

    /// What the lists of the table were charged: they outlive the places that were read in them.
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }
}
