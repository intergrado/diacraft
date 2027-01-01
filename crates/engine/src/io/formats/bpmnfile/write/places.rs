//! Where each element of a file stands on its page, with its labels and colors (section J). The plain values say what each page holds by keys; the
//! drawing says where: the box of each shape, the corners of each connector's path, the block of each label and the colors each draws.

mod bounds;
mod colours;
mod labels;
mod lines;
mod model_order;
mod order;
mod paths;
mod shapes;
mod units;
mod wanted;

use diacraft_bpmn::write::model::File;
use diacraft_doc::Document;

use self::order::Drawn;
use self::units::Units;
use crate::bpmnfile::written::Told;
use crate::draw::{Problem, Reader};

/// What the places of one page are read from.
struct Sheet<'r, 'd> {
    reader: &'r Reader<'d>,
    units: Units,
    drawn: Drawn,
    page: u32,
}

/// Gives the shapes and edges of `file` their places: the diagram of each page gets its units, its own place, and a shape or an edge for every element, pool, lane and flow. The lists of
/// the model then follow the order of the planes.
pub(super) fn fill(doc: &Document, file: &mut File, told: &mut Told) -> Result<(), Problem> {
    let reader = Reader::new(doc);
    let mut asked = wanted::wanted(file);
    for page in &mut file.pages {
        let Some(held) = doc.page(page.page) else { continue };
        let mut wanted = asked.remove(&page.page).unwrap_or_default();
        let sheet = Sheet { reader: &reader, units: Units::of(&reader, page.page), drawn: Drawn::of(held), page: page.page };
        order::arrange(&sheet.drawn, &mut wanted);
        page.diagram.resolution = sheet.units.resolution;
        page.diagram.page = sheet.units.page();
        page.diagram.shapes = shapes::made(&sheet, &wanted, told);
        page.diagram.edges = lines::made(&sheet, &wanted, told);
        units::settle(&mut page.diagram);
    }
    model_order::follow_the_planes(file);
    Ok(())
}
