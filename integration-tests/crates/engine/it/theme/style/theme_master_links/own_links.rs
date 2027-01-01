//! The drawing as it is where its shapes follow the `Theme` style by links of their own.

use std::sync::Arc;

use diacraft_doc::{Document, Links, MAX_MASTER_CELLS, MasterCells, Resolver, Shape, ShapeList};

use super::{standing, theme_id};

/// The drawing linked on its instances: each shape of `pages` that stands for a master's shape linked to the `Theme` style itself, for each family its master's shape links
/// to that style, and every master's shape back on the root style for it. A link of its own goes before the master, so each holds what its master says for its own, as a theme has it.
pub(super) fn as_linked_on_their_own(d: &Document, pages: &[u32]) -> Document {
    let theme = theme_id(d);
    let mut out = d.clone();
    let mut masters: Vec<(u32, Vec<usize>, Links)> = Vec::new();
    for &page in pages {
        for s in standing(d, page) {
            let give = |own: Option<u32>, theirs: Option<u32>| if own.is_none() && theirs == Some(theme) { Some(theme) } else { own };
            let links = Links { line: give(s.own.line, s.theirs.line), fill: give(s.own.fill, s.theirs.fill), text: give(s.own.text, s.theirs.text) };
            let page_at = out.pages.iter().position(|p| p.id == page).unwrap();
            let p = Arc::make_mut(out.pages.get_mut(page_at).unwrap());
            let shape = shape_at_mut(&mut p.shapes, &s.at.path);
            Arc::make_mut(&mut shape.sheet).links = links;
            let resolver = Resolver::new(d);
            for (addr, cell) in MasterCells::new(&resolver, MAX_MASTER_CELLS).hidden_by(&s.at, links).unwrap() {
                shape.counted_sheet().set_cell(&addr, cell).unwrap();
            }
            masters.push((s.master, s.path.clone(), s.theirs));
        }
    }
    for (master, path, theirs) in masters {
        let back = |l: Option<u32>| if l == Some(theme) { Some(0) } else { l };
        let at = out.masters.iter().position(|m| m.id == master).unwrap();
        let m = Arc::make_mut(out.masters.get_mut(at).unwrap());
        let shape = shape_at_mut_usize(&mut m.shapes, &path);
        Arc::make_mut(&mut shape.sheet).links = Links { line: back(theirs.line), fill: back(theirs.fill), text: back(theirs.text) };
    }
    out
}

fn shape_at_mut<'a>(list: &'a mut ShapeList, path: &[u32]) -> &'a mut Shape {
    let path: Vec<usize> = path.iter().map(|k| *k as usize).collect();
    shape_at_mut_usize(list, &path)
}

fn shape_at_mut_usize<'a>(list: &'a mut ShapeList, path: &[usize]) -> &'a mut Shape {
    let (first, rest) = path.split_first().unwrap();
    let shape = Arc::make_mut(list.get_mut(*first).unwrap());
    if rest.is_empty() { shape } else { shape_at_mut_usize(&mut shape.children, rest) }
}
