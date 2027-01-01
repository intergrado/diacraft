//! The state a read keeps for fragments: one sheet reader for the whole document, and where its warnings go.

use diacraft_sheetxml::{Caps, SheetReader, Warnings};

use crate::ext::body::SameRows;
use crate::ext::fingerprint::RowDigests;
use crate::ext::units::shared_units::SharedUnits;

/// The state a read keeps for fragments: one sheet reader for the whole document, where its warnings go, the digests of the rows of
/// text formatting that judge DiaCraft's data, and the sections that units made and the rows of the data, which shapes share.
pub(crate) struct ReadState {
    pub sheets: SheetReader,
    pub notes: Warnings,
    pub formats: RowDigests,
    pub units: SharedUnits,
    pub rows: SameRows,
}

impl ReadState {
    pub(crate) fn new(caps: Caps) -> ReadState {
        ReadState {
            sheets: SheetReader::new(caps).with_known_formulas(),
            notes: Warnings::new(0),
            formats: RowDigests::default(),
            units: SharedUnits::default(),
            rows: SameRows::default(),
        }
    }
}
