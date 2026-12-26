//! The geometry element of a file that a shape is written with as it was.

use crate::ext::fingerprint::Fp;

/// The geometry element of a file that a shape is written with as it was.
#[derive(Debug)]
pub(in crate::write::elements::shapes) struct HeldGeometry {
    /// Its markup, with the declarations it needs where it is written.
    pub(in crate::write::elements::shapes) text: String,
    /// The fingerprint of the outline it says, as the reader makes it of the element written: DiaCraft's data that rests on the outline is stamped with it. `None` where the
    /// namespace of a name is not known.
    pub(in crate::write::elements::shapes) outline: Option<Fp>,
}
