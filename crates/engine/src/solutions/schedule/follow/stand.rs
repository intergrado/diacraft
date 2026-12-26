//! How a shape stands on the page, and where one that goes along belongs.

use diacraft_doc::{ShapeRef, SheetRef};

use crate::draw::Reader;
use crate::draw::route::P;

/// How far apart, in radians, two directions are that count as one.
pub(super) const SAME_WAY: f64 = 1e-9;

/// How a shape stands on the page: its pin, the direction of its own x axis (of length one) and its size.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    pub(super) pin: P,
    pub(super) way: P,
    pub(super) size: P,
}

/// Where a shape that goes along belongs on the page.
#[derive(Clone, Copy, Debug)]
pub(super) struct Goal {
    pub(super) pin: P,
    /// The direction of its x axis.
    pub(super) way: P,
    /// Its width; `None` when it keeps the one it has.
    pub(super) width: Option<f64>,
}

impl Stand {
    pub(super) fn read(reader: &Reader<'_>, at: &ShapeRef) -> Stand {
        let sheet = SheetRef::Shape(at.clone());
        let n = |name: &str| reader.number(&sheet, name);
        Stand { pin: reader.parent_to_page(at, (n("PinX"), n("PinY"))), way: reader.vector_to_page(at, (1.0, 0.0)), size: (n("Width"), n("Height")) }
    }
}

/// Whether two places, or two sizes, are more than `near` apart on an axis.
pub(super) fn apart(a: P, b: P, near: f64) -> bool {
    (a.0 - b.0).abs() > near || (a.1 - b.1).abs() > near
}

/// The turn that takes the direction `from` to the direction `to`, in radians, left turns above zero.
pub(super) fn turn(from: P, to: P) -> f64 {
    (from.0 * to.1 - from.1 * to.0).atan2(from.0 * to.0 + from.1 * to.1)
}

/// Whether two directions are one.
pub(super) fn same_way(a: P, b: P) -> bool {
    turn(a, b).abs() <= SAME_WAY
}
