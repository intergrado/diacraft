//! No Style on a shape of a stencil that came from an `.odg`: such a file has no name for the root style, and a link to it is taken for one that the reader gave ([`diacraft_doc::LeftLinks`]). So the shape
//! holds what the root says over its master as cells of its own, and has no link to it.

use diacraft_calc::CellAddress;
use diacraft_doc::{Cell, CellAddr, Document, Family, Links, MAX_MASTER_CELLS, MasterCells, Resolver, ShapeRef, SheetRef, is_from_odg};

use crate::draw::Problem;
use crate::draw::shapes::instance_links::too_many;

/// What one shape holds in the place of its links to the root.
struct Held {
    sheet: SheetRef,
    links: Links,
    cells: Vec<(CellAddr, Cell)>,
}

/// Does so for those of `places` that have a link to the root. → the cells written.
pub(super) fn hold_the_root(doc: &mut Document, places: &[ShapeRef]) -> Result<Vec<CellAddress>, Problem> {
    let held = {
        let res = Resolver::new(doc);
        let mut cells = MasterCells::new(&res, MAX_MASTER_CELLS);
        places.iter().map(|at| held_by(&res, &mut cells, at)).collect::<Result<Vec<Option<Held>>, Problem>>()?
    };
    let mut written = Vec::new();
    for Held { sheet, links, cells } in held.into_iter().flatten() {
        let mut counted = doc.counted_mut(&sheet).ok_or_else(|| Problem::failed("a shape is no longer there"))?;
        counted.sheet.links = links;
        for (addr, cell) in cells {
            counted.set_cell(&addr, cell).map_err(|refused| Problem::failed(refused.to_string()))?;
            written.push(CellAddress::new(sheet.clone(), addr));
        }
    }
    Ok(written)
}

/// What the shape at `at` is to hold; `None` for one of no such file, of no master, and with no link to the root.
fn held_by(res: &Resolver<'_>, cells: &mut MasterCells<'_, '_>, at: &ShapeRef) -> Result<Option<Held>, Problem> {
    let Some(shape) = res.shape(at).filter(|shape| is_from_odg(shape)) else { return Ok(None) };
    let on_the_root: Vec<Family> =
        [Family::Line, Family::Fill, Family::Text].into_iter().filter(|family| shape.sheet.links.get(*family) == Some(0)).collect();
    if on_the_root.is_empty() || !matches!(res.master_step(at), Ok(Some(_))) {
        return Ok(None);
    }
    let (mut links, mut said) = (shape.sheet.links, Vec::new());
    for family in on_the_root {
        said.extend(cells.said_by_own_style(at, family, Some(0)).map_err(too_many)?);
        links = links.with(family, None);
    }
    Ok(Some(Held { sheet: SheetRef::Shape(at.clone()), links, cells: said }))
}
