//! Giving a style to shapes: a link for each family that it includes, and their local formatting kept or taken off.

use std::collections::HashSet;

use diacraft_calc::CellAddress;
use diacraft_doc::{
    Cell, CellAddr, Document, Family, FormulaSlot, Links, MAX_MASTER_CELLS, MasterCells, Resolver, RowKey, ShapeRef, Sheet, SheetRef, cell_info,
};

use super::held_root::hold_the_root;
use super::{require_style, work_out};
use crate::draw::Problem;
use crate::draw::shapes::instance_links::too_many;

/// The style that a call gives.
struct Given {
    id: u32,
    /// The families that it includes: a shape gets no link to it for another.
    families: Vec<Family>,
    /// Whether the shapes keep their formatting.
    preserve: bool,
}

/// What giving a style to one shape writes.
struct Restyle {
    at: ShapeRef,
    links: Links,
    /// The cells of its own that go.
    gone: Vec<CellAddr>,
    /// The cells that it holds itself from now on.
    held: Vec<(CellAddr, Cell)>,
}

/// Gives the style `id` to the shapes `ids` of `page`, a group to its members, for each of text, line and fill that it includes; with `preserve` off, their own formatting of these goes, the guarded
/// cells aside. → how many shapes changed.
pub(crate) fn apply_style(doc: &mut Document, page: u32, ids: &[u32], id: u32, preserve: bool) -> Result<usize, Problem> {
    require_style(doc, id)?;
    let targets = crate::formatting::targets_reached(doc, page, ids)?;
    let plans: Vec<Restyle> = {
        let res = Resolver::new(doc);
        let mut cells = MasterCells::new(&res, MAX_MASTER_CELLS);
        let families = [Family::Line, Family::Fill, Family::Text].into_iter().filter(|family| !res.leaves_out(id, *family)).collect();
        let given = Given { id, families, preserve };
        let planned = targets.iter().map(|target| plan((&res, &mut cells), &target.at, &given)).collect::<Result<Vec<_>, _>>()?;
        planned.into_iter().flatten().collect()
    };
    let before = doc.clone();
    let mut written = Vec::new();
    let places: Vec<ShapeRef> = plans.iter().map(|plan| plan.at.clone()).collect();
    for plan in plans {
        written.extend(restyle(doc, plan)?);
    }
    written.extend(hold_the_root(doc, &places)?);
    let changed = places.len();
    work_out(doc, &before, written)?;
    Ok(changed)
}

/// What the shape at `at` is written when it is given the style; `None` for one that stays as it is.
fn plan((res, cells): (&Resolver<'_>, &mut MasterCells<'_, '_>), at: &ShapeRef, given: &Given) -> Result<Option<Restyle>, Problem> {
    let sheet = &res.shape(at).ok_or_else(|| Problem::failed("a shape is no longer there"))?.sheet;
    let links = given.families.iter().fold(sheet.links, |links, family| links.with(*family, Some(given.id)));
    let relinked = links != sheet.links;
    let formatting = formatting_of(sheet, &given.families);
    if !given.preserve {
        let gone: Vec<CellAddr> = formatting.into_iter().map(|(addr, _)| addr).collect();
        return Ok((relinked || !gone.is_empty()).then(|| Restyle { at: at.clone(), links, gone, held: Vec::new() }));
    }
    if !relinked {
        return Ok(None);
    }
    // A value kept beside an inherited formula is the last answer of the formula that the style takes the place of.
    let gone = formatting.into_iter().filter(|(_, cell)| matches!(cell.formula, FormulaSlot::Inherit)).map(|(addr, _)| addr).collect();
    Ok(Some(Restyle { at: at.clone(), links, gone, held: shown_of_the_master(cells, at, given)? }))
}

/// What the shape at `at` shows from a cell that its master holds as a plain value, and would lose to the style, as cells of its own. A cell that the master works out by a formula, as the theme's, is
/// the style's to say.
fn shown_of_the_master(cells: &mut MasterCells<'_, '_>, at: &ShapeRef, given: &Given) -> Result<Vec<(CellAddr, Cell)>, Problem> {
    let is_plain = |cell: &Cell| matches!(cell.formula, FormulaSlot::Absent | FormulaSlot::NoFormula);
    let mut held = Vec::new();
    for family in &given.families {
        let hidden = cells.hidden_by_style(at, *family, given.id).map_err(too_many)?;
        let plain = hidden.into_iter().filter(|(_, found)| found.formula.cell.is_some_and(is_plain));
        held.extend(plain.filter_map(|(addr, found)| Some((addr, found.own_cell_here()?))));
    }
    Ok(held)
}

/// Writes the links and the cells of one shape → the cells that stand differently.
fn restyle(doc: &mut Document, plan: Restyle) -> Result<Vec<CellAddress>, Problem> {
    let sheet = SheetRef::Shape(plan.at);
    let mut counted = doc.counted_mut(&sheet).ok_or_else(|| Problem::failed("a shape is no longer there"))?;
    counted.sheet.links = plan.links;
    let mut written: Vec<CellAddress> = Vec::new();
    let mut seen: HashSet<CellAddr> = HashSet::new();
    for addr in plan.gone {
        counted.remove_cell(&addr);
        seen.insert(addr.clone());
        written.push(CellAddress::new(sheet.clone(), addr));
    }
    for (addr, cell) in plan.held {
        counted.set_cell(&addr, cell).map_err(|refused| Problem::failed(refused.to_string()))?;
        if !seen.contains(&addr) {
            written.push(CellAddress::new(sheet.clone(), addr));
        }
    }
    // A change of links alone still works the shape out again.
    if written.is_empty() {
        written.push(CellAddress::new(sheet, CellAddr::direct("LineWeight")));
    }
    Ok(written)
}

/// The local cells of `sheet` that belong to one of `families` and are not guarded.
fn formatting_of<'s>(sheet: &'s Sheet, families: &[Family]) -> Vec<(CellAddr, &'s Cell)> {
    let taken = |section: Option<&str>, name: &str| cell_info(section, name).class.family().is_some_and(|family| families.contains(&family));
    let mut found: Vec<(CellAddr, &'s Cell)> = (&sheet.cells)
        .into_iter()
        .filter(|(name, cell)| !cell.is_guarded() && taken(None, name.as_str()))
        .map(|(name, cell)| (CellAddr::direct(name.as_str()), cell))
        .collect();
    for section in &sheet.sections {
        let name_of = section.name.as_str();
        for row in &section.rows {
            let Some(key) = row.name.clone().map(RowKey::Name).or_else(|| row.ix.map(RowKey::Ix)) else { continue };
            found.extend(
                (&row.cells)
                    .into_iter()
                    .filter(|(name, cell)| !cell.is_guarded() && taken(Some(name_of), name.as_str()))
                    .map(|(name, cell)| (CellAddr::in_row(name_of, section.ix, key.clone(), name.as_str()), cell)),
            );
        }
    }
    found
}
