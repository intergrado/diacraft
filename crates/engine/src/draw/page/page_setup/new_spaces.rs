//! The spacing cells of a new page made beside another: its space between shapes, block size and line spaces, and for the ones that page does not have, the usual ones of the new page's units
//! (`templates/README.md`).

use diacraft_doc::{Document, SheetRef};

use super::{Put, apply, held};
use crate::draw::Problem;
use crate::draw::page::spaces::{Spaces, usual_between};
use crate::draw::read::Reader;
use crate::stencil::Units;

const BETWEEN_CELLS: [&str; 2] = ["AvenueSizeX", "AvenueSizeY"];
const SPACE_CELLS: [&str; 6] = ["BlockSizeX", "BlockSizeY", "LineToNodeX", "LineToNodeY", "LineToLineX", "LineToLineY"];

/// Gives the new page `to` the spacing cells that the page `from` reads from its sheet or its styles. A block size or line space that `from` does not have is the usual one of `to`'s units,
/// times the scale of `to` where the space between shapes of `from` is the usual one times that scale, or where `from` has none. A space between shapes that `from` does not have stays
/// unwritten: the layout reads that one on paper.
pub(crate) fn take_spaces(doc: &mut Document, from: u32, to: u32) -> Result<(), Problem> {
    let units = Units::of_page(doc, to);
    let puts: Vec<Put> = {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Page(from);
        let between = held(&reader, &sheet, &BETWEEN_CELLS);
        let own = held(&reader, &sheet, &SPACE_CELLS);
        let k = reader.units_per_inch(to);
        let space = |name: &str| between.iter().find(|put| put.name == name).map_or(usual_between(units) * k, |put| put.value);
        let usual = Spaces::for_between(units, (space("AvenueSizeX"), space("AvenueSizeY")), k);
        let made: Vec<Put> = usual
            .written(k)
            .filter(|(name, ..)| own.iter().all(|put| put.name != *name))
            .map(|(name, length, unit)| Put::scale(name, unit.to_internal(length), unit.code()))
            .collect();
        between.into_iter().chain(own).chain(made).collect()
    };
    apply(doc, to, &puts)?;
    Ok(())
}
