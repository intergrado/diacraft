//! **The style links that an `.odg` cannot say** (`style.apply`), as cells of the shape: the copy that a save writes holds what the shape reads from its own style where another sheet
//! says something too, and has the links that the file can say. It looks the same by either.
//!
//! * **An instance.** Its own style goes before the shape of its master, and the file has no place for that order: a link to the root is no link in it, and one to the style of the
//!   theme is read as the master's where the master has it too. One on the style of the theme keeps its link, and follows the theme. One of the file whose links name another style keeps them, for its
//!   element names the style. Any other has none in the file, and holds beside what its new element states what that would leave out: an end of a line that the style takes off, the rows of the words.
//! * **A shape of the file whose links name different styles**: the file says one parent for the three. It keeps the one that most of them name.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, Family, Links, MAX_MASTER_CELLS, MAX_SHAPE_DEPTH, MasterCells, Owner, Page, Resolver, Shape, ShapeList, ShapeRef,
    SheetRef,
};

use super::flattened::Copies;
use super::{Basis, Flattened, TOO_MUCH, Work};
use crate::draw::page_mut;

/// What a cell and its address take in memory, about: what the copy is charged for each it is given.
const CELL_BYTES: u64 = 256;

const FAMILIES: [Family; 3] = [Family::Line, Family::Fill, Family::Text];

/// The cells that a new element states for a shape with no link that it can say ([`super::flattener`]).
const STATED: [&str; 6] = ["FillPattern", "FillForegnd", "LinePattern", "LineWeight", "LineColor", "LineCap"];

/// What a copy holds in the place of the links of a shape.
struct Held {
    at: ShapeRef,
    links: Links,
    cells: Vec<(CellAddr, Cell)>,
}

/// What the file says of the shapes of one page.
struct OfTheFile<'d> {
    basis: Basis<'d>,
    place: usize,
    page: &'d Page,
    /// The links that each shape of the page has in the file, by its `ID`: found when first asked.
    links: Option<HashMap<u32, Links>>,
}

/// How the copy of a shape has the look of its own style.
struct Kept {
    /// The links of the copy.
    links: Links,
    /// For which families the shape holds what its style gives it: beside the style that the copy is on, or beside its master alone (`None`).
    families: Vec<(Family, Option<u32>)>,
    /// Whether the shape is written as a new element that states its look ([`STATED`]) by the links that it has.
    is_stated: bool,
}

/// The copy of `doc` in which each such shape holds what its own style gives it, with the shapes of the pages that are copies. `None` where there is none, which nearly every drawing is. A shape that is as
/// the save before (`before`) held it is the very one that it held, so that nothing is taken for an edit of it.
pub(super) fn as_own_cells(
    doc: &Document,
    (basis, before): (Basis<'_>, &Flattened),
    theme: Option<u32>,
    work: &mut Work,
) -> Result<Option<(Document, Copies)>, String> {
    let mut found: Vec<Held> = Vec::new();
    let res = Resolver::new(doc);
    let mut cells = MasterCells::new(&res, MAX_MASTER_CELLS);
    for (place, page) in doc.pages.iter().enumerate() {
        let mut file = OfTheFile { basis, place, page, links: None };
        // (Each list with the places of the groups round it, and whether an earlier save made the outermost of them anew.)
        let mut open: Vec<(&ShapeList, Vec<u32>, bool)> = vec![(&page.shapes, Vec::new(), false)];
        while let Some((list, above, in_one_made)) = open.pop() {
            // (A shape with no link of its own, or with three to one style, costs a look at its links: the walks after this one count it.)
            for (at, shape) in list.iter().enumerate() {
                let Ok(at) = u32::try_from(at) else { break };
                let path = || above.iter().copied().chain([at]).collect::<Vec<u32>>();
                let is_made = in_one_made || before.was_flattened(page.id, shape.id);
                let is_anew = is_made || !holds(&file, shape);
                if !shape.del && shape.sheet.links != Links::default() {
                    let at = ShapeRef { owner: Owner::Page(page.id), path: path() };
                    let links = if matches!(res.master_step(&at), Ok(Some(_))) {
                        links_of_an_instance(shape, theme, is_anew)
                    } else if is_anew {
                        // (Its new element is on the root, and states the look of the styles that it is on.)
                        None
                    } else {
                        links_of_a_plain_shape(shape, &mut file, work)?
                    };
                    if let Some(kept) = links {
                        work.tick(1)?;
                        found.extend(held_by(&mut cells, at, shape, &kept, work)?);
                    }
                }
                if !shape.children.is_empty() && above.len() < MAX_SHAPE_DEPTH {
                    open.push((&shape.children, path(), is_made));
                }
            }
        }
    }
    if found.is_empty() {
        return Ok(None);
    }
    let mut out = doc.clone();
    let mut tops: BTreeSet<(Owner, u32)> = BTreeSet::new();
    for held in found {
        tops.extend(held.at.path.first().map(|top| (held.at.owner, *top)));
        let Some(mut counted) = out.counted_mut(&SheetRef::Shape(held.at)) else { continue };
        counted.sheet.links = held.links;
        for (addr, cell) in held.cells {
            counted.set_cell(&addr, cell).map_err(|refused| refused.to_string())?;
        }
    }
    let copies = as_before(&mut out, &tops, before);
    Ok(Some((out, copies)))
}

/// Puts in `out`, for each shape at `tops` that is as the save before held it, the very one that it held. → the shapes that stand there then.
fn as_before(out: &mut Document, tops: &BTreeSet<(Owner, u32)>, before: &Flattened) -> Copies {
    let mut copies = Copies::new();
    for (owner, place) in tops {
        let Owner::Page(id) = *owner else { continue };
        let Some(slot) = page_mut(out, id).and_then(|page| page.shapes.get_mut(usize::try_from(*place).ok()?)) else { continue };
        let key = (id, slot.id);
        if let Some(was) = before.own_styles.get(&key).filter(|was| ***was == **slot) {
            *slot = Arc::clone(was);
        }
        copies.insert(key, Arc::clone(slot));
    }
    copies
}

/// Whether the shape is one of the file.
fn holds(file: &OfTheFile<'_>, shape: &Shape) -> bool {
    file.basis.of_page(file.place, file.page).is_some_and(|held| held.holds(shape))
}

/// (`is_anew`: the shape is written as a new element, for the file has none of it, or one that a save of this session made. It names no style, and the copy that it is made of keeps the links, which say
/// what the held values of the shape rest on. Else the element of the file names the style that the shape was on.)
fn links_of_an_instance(shape: &Shape, theme: Option<u32>, is_anew: bool) -> Option<Kept> {
    let links = shape.sheet.links;
    let one = links.line.filter(|line| *line != 0 && links.fill == Some(*line) && links.text == Some(*line));
    if one.is_some() && one == theme {
        return Some(Kept { links, families: FAMILIES.map(|family| (family, None)).to_vec(), is_stated: false });
    }
    let is_said = one.is_some() && !is_anew;
    let links = if is_anew { links } else { Links::default() };
    (!is_said).then(|| Kept { links, families: FAMILIES.map(|family| (family, Some(0))).to_vec(), is_stated: is_anew })
}

/// The links that the copy of a shape of the file with no master has: those that the file can say, where it does not hold the shape with these links.
fn links_of_a_plain_shape(shape: &Shape, file: &mut OfTheFile<'_>, work: &mut Work) -> Result<Option<Kept>, String> {
    let links = shape.sheet.links;
    let [line, fill, text] = FAMILIES.map(|family| links.get(family).unwrap_or(0));
    if (line == fill && fill == text) || in_the_file(file, shape.id, work)? == Some(links) {
        return Ok(None);
    }
    let kept = if fill == text {
        fill
    } else if line == fill || line == text {
        line
    } else {
        0
    };
    let others = FAMILIES.into_iter().filter(|family| links.get(*family).unwrap_or(0) != kept).map(|family| (family, Some(kept))).collect();
    Ok(Some(Kept { links: Links { line: Some(kept), fill: Some(kept), text: Some(kept) }, families: others, is_stated: false }))
}

/// The links that the shape `id` has in the file, as a save gave it to the writer or as it was read.
fn in_the_file(file: &mut OfTheFile<'_>, id: u32, work: &mut Work) -> Result<Option<Links>, String> {
    if file.links.is_none() {
        let held = file.basis.held_page(file.place, file.page);
        file.links = Some(held.map(|page| links_on(page, work)).transpose()?.unwrap_or_default());
    }
    Ok(file.links.as_ref().and_then(|links| links.get(&id)).copied())
}

/// The links of every shape of `page`, by its `ID`.
fn links_on(page: &Page, work: &mut Work) -> Result<HashMap<u32, Links>, String> {
    let mut found = HashMap::new();
    let mut open: Vec<&ShapeList> = vec![&page.shapes];
    while let Some(list) = open.pop() {
        work.tick(list.len() as u64)?;
        for shape in list.iter() {
            found.entry(shape.id).or_insert(shape.sheet.links);
            open.extend((!shape.children.is_empty()).then_some(&shape.children));
        }
    }
    Ok(found)
}

/// What the copy of the shape at `at` holds; `None` where it is the shape as it is. What a new element states whatever says it is left out: a cell of a style would be taken for one that a person gave.
fn held_by(cells: &mut MasterCells<'_, '_>, at: ShapeRef, shape: &Shape, kept: &Kept, work: &mut Work) -> Result<Option<Held>, String> {
    let mut held = Vec::new();
    for (family, instead) in &kept.families {
        held.extend(cells.said_by_own_style(&at, *family, *instead).map_err(|_| TOO_MUCH.to_owned())?);
    }
    held.retain(|(addr, _)| !kept.is_stated || addr.section.is_some() || !STATED.contains(&addr.cell.as_str()));
    if held.is_empty() && kept.links == shape.sheet.links {
        return Ok(None);
    }
    let (given, replaced) = (held.len() as u64, work.price(shape));
    work.tick(given)?;
    work.charge(replaced, replaced.saturating_add(given.saturating_mul(CELL_BYTES)))?;
    Ok(Some(Held { at, links: kept.links, cells: held }))
}
