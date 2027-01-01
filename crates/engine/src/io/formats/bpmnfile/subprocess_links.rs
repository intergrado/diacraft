//! The `Hyperlink` rows that lead from a collapsed sub-process and from a call activity to the page that shows what it holds or calls.

use std::collections::{BTreeMap, HashMap};

use diacraft_bpmn::model::{Form, Kind, Node, Page};
use diacraft_doc::Document;

use crate::draw::subprocess::link::link_to_page;
use crate::draw::subprocess::takes::link_asks;
use crate::graphpage::{Meter, NoMemory};

/// What one shape's row takes of the memory of an import: its cells and the page's name in them.
const LINK_ROW_BYTES: usize = 4_096;

/// The shapes of one page that lead to one other page, by their `ID`s.
pub(super) struct Leading {
    page: u32,
    to: u32,
    shapes: Vec<u32>,
}

/// For a number of the file (an element's or a process's), the first two pages that have it, in the order of the file: enough to find the first that is not a given page.
type Holders = HashMap<usize, [Option<usize>; 2]>;

/// Which shapes lead where. `built` holds, in the order of `pages`, each page's `ID` and the `ID`s of its shapes in the order of the file's list. A sub-process leads to the first page whose
/// plane names it, and a call activity to the first page that shows the process it calls; neither leads to its own page.
pub(super) fn find(pages: &[Page], built: &[(u32, &[u32])]) -> Vec<Leading> {
    let (mut named, mut shown) = (Holders::new(), Holders::new());
    for (at, page) in pages.iter().enumerate() {
        if let Some(element) = page.plane_element {
            hold(&mut named, element, at);
        }
        page.processes.iter().for_each(|process| hold(&mut shown, *process, at));
    }
    let mut found: BTreeMap<(usize, usize), Vec<u32>> = BTreeMap::new();
    for (at, (page, (_, shapes))) in pages.iter().zip(built).enumerate() {
        for (node, shape) in page.nodes.iter().zip(*shapes) {
            if let Some(to) = target(node, at, &named, &shown) {
                found.entry((at, to)).or_default().push(*shape);
            }
        }
    }
    let leading = found.into_iter().filter_map(|((from, to), shapes)| Some(Leading { page: built.get(from)?.0, to: built.get(to)?.0, shapes }));
    leading.collect()
}

/// Writes the rows of `found` on the drawing, with what `meter` has left for them.
pub(super) fn make(doc: &mut Document, found: &[Leading], meter: &mut Meter) -> Result<(), NoMemory> {
    for leading in found {
        meter.charge(LINK_ROW_BYTES.saturating_mul(leading.shapes.len()))?;
        // A shape or a page no link can be made for is left without one: the page is in the drawing all the same, and nothing of the file is lost.
        let Ok(taken) = link_asks(doc, leading.page, &leading.shapes) else { continue };
        let _ = link_to_page(doc, leading.page, &taken, leading.to);
    }
    Ok(())
}

/// Notes that the page at `page` has `number`, keeping its first two pages.
fn hold(held: &mut Holders, number: usize, page: usize) {
    match held.entry(number).or_default() {
        [first @ None, _] => *first = Some(page),
        [Some(first), second @ None] if *first != page => *second = Some(page),
        _ => {}
    }
}

/// The page the shape of `node`, which stands on the page at `own`, leads to.
fn target(node: &Node, own: usize, named: &Holders, shown: &Holders) -> Option<usize> {
    let Kind::Activity { form, .. } = &node.kind else { return None };
    let other = |held: &Holders, number: usize| held.get(&number)?.iter().flatten().copied().find(|page| *page != own);
    match form {
        Form::CallOfProcess => other(shown, node.calls?),
        Form::SubProcess | Form::EventSubProcess | Form::Transaction | Form::AdHoc { .. } if !node.is_expanded => other(named, node.number),
        _ => None,
    }
}
