//! Where the data graphics that follow a link may be put.

/// Where the data graphics that follow a link may be put.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GraphicRoom {
    /// The `ID`s of the new shapes are above it.
    pub above: u32,
    /// Whether the file that the drawing is saved in has a place for a data graphic, which brings a master with it. A flat OpenDocument drawing has none, and a save of one would be refused:
    /// a link there gives no graphic, so that the drawing with its links can be saved.
    pub in_the_file: bool,
}

impl GraphicRoom {
    /// What a link that gave `shapes` of the shapes no graphic says when the file has no place for one.
    pub(super) fn no_place(shapes: usize) -> String {
        crate::counted!(
            shapes,
            "{n} linked shape got no data graphic: the flat file (.fodg) this drawing is saved in has no place for one. Save the drawing as an .odg or a .diacraft file to use data graphics",
            "{n} linked shapes got no data graphic: the flat file (.fodg) this drawing is saved in has no place for one. Save the drawing as an .odg or a .diacraft file to use data graphics",
        )
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/data_linking/graphic_room/tests.rs"]
mod tests;
