//! Where something of a run is in the drawing.

/// A shape on a page, or a resource of the drawing's list. It holds nothing of the drawing, so it can be kept while the drawing changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// The shape with this `ID` on the page with this `ID`.
    Shape { page: u32, id: u32 },
    /// The resource with this number.
    Resource(u32),
}
