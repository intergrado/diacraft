//! What the display forms of a style do beside the cells written natively.

use diacraft_doc::{Cell, Sheet};

/// **What the display forms of a style do beside the cells written natively**: a visible shadow, a gradient or a hatch is written for the programs that draw it, and the cells that go
/// with it ride in DiaCraft's data, so the reader (which makes a stand-in for each from the markup) gives back more than the model's cells say, and gives some of the model's fingerprinted
/// cells another value than the model has. The writer says both, so that the rebuild it predicts is the reader's.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Display {
    /// The cells the reader makes from the markup written whatever the model holds (a visible shadow gives `ShapeShdwType` 1, a gradient `FillGradientDir`): rebuilt as a cell the model's own
    /// is carried against, so that a model that lacks one has it taken out again, in tier 2.
    pub adds: Vec<&'static str>,
    /// The sections the reader makes the same way (the stops of a gradient: `FillGradient`).
    pub adds_sections: Vec<&'static str>,
    /// The fingerprinted cells whose native output the markup says another value for than the model's cell does (a hatch's `FillPattern` reads back as the solid stand-in 1, its `FillForegnd` as
    /// the ground): the cell the reader makes, or none.
    pub native: Vec<(&'static str, Option<Cell>)>,
    /// The fingerprinted cells that are **not judged** (no fingerprint is made for them): a cell whose native output is no more than a value the style chain may give as well (a hatch's
    /// `FillPattern` reads as the solid 1, which LibreOffice's parent style `standard` gives too, and the reader then leaves no local cell: a plain save of the file would call the carried
    /// pattern stale and drop it).
    pub unjudged: Vec<&'static str>,
    /// The shadow the style says, as the reader will make it (`write::styling::shadow`): what the fingerprints of the shadow's items stand for.
    pub shadow: Option<Box<Sheet>>,
    /// The cells of the block of its words that the reader makes of the element and its styles, each with its formula.
    pub given: Vec<(&'static str, String)>,
    /// The cap the writer said of a shape that holds no `LineCap` (5), which the reader would make a cell of. DiaCraft's data holds its fingerprint
    /// where that cell would be in the way ([`super::said_cap`]), so that the reader makes none.
    pub cap_said: Option<f64>,
    /// The cells of the look written natively that the reader takes from a style above the shape, where the shape would show another value
    /// ([`LeftOut`](crate::write::styling::left_out::LeftOut)): the reader makes none of them, and each is judged by the value written.
    pub left_out: Vec<&'static str>,
    /// The line ends among them whose marker is another program's: each is judged by that, for the number of its cell says one of DiaCraft's own.
    pub other_ends: Vec<&'static str>,
}
