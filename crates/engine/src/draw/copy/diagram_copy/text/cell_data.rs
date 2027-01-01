//! What the cell of a label carries beside it.

use diacraft_mxfile::write_file::Wrapper;

use super::super::data::PropNames;

/// The names the cell's properties are written under, the wrapper that holds them, and the cell's link.
pub(in crate::draw::copy::diagram_copy) struct CellData<'a> {
    pub(in crate::draw::copy::diagram_copy) names: &'a PropNames,
    pub(in crate::draw::copy::diagram_copy) wrapper: &'a Wrapper,
    pub(in crate::draw::copy::diagram_copy) link: Option<&'a str>,
}
