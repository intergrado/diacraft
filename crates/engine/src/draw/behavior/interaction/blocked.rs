//! Why a shape keeps the way it is handled, as a line or a box: each reason with its test and the words it is said in.

use diacraft_doc::{Cell, CellAddr, ShapeRef, SheetRef};

use crate::draw::Reader;
use crate::draw::connector_split::is_connector;

/// The cells of the frame that a `GUARD` formula keeps a box from being a line by.
const HELD_CELLS: [&str; 5] = ["Width", "Height", "Angle", "PinX", "PinY"];

/// Why a shape keeps the way it is handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// A connector stays a line.
    Connector,
    /// A `GUARD` formula holds the size, the angle or the place of a box, so it stays one. A line may always become a box, whatever its `GUARD`s tie to its ends.
    Guard,
}

impl Blocked {
    /// What a person reads of it, and what a refusal says.
    pub fn words(self) -> &'static str {
        match self {
            Blocked::Connector => crate::said!("A connector stays a line."),
            Blocked::Guard => crate::said!("A formula with GUARD holds the size, angle or place of the shape, so it stays a box."),
        }
    }

    /// Why the shape at `at` keeps the way it is handled, `None` when it may be made over.
    pub(crate) fn of(reader: &Reader<'_>, at: &ShapeRef) -> Option<Blocked> {
        let sheet = SheetRef::Shape(at.clone());
        if reader.is_one_d(&sheet) {
            return is_connector(reader, &sheet).then_some(Blocked::Connector);
        }
        let guarded = |name: &str| {
            let found = reader.resolver().resolve(&sheet, &CellAddr::direct(name));
            found.and_then(|f| f.formula.cell).is_some_and(Cell::is_guarded)
        };
        HELD_CELLS.into_iter().any(guarded).then_some(Blocked::Guard)
    }
}
