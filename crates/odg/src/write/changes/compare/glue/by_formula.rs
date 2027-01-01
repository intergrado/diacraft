//! The ends that no connection of the model glues, and that their own formulas glue.

use std::collections::{HashMap, HashSet};

use diacraft_doc::formula_glue::ends_on_points;
use diacraft_doc::{Resolver, Shape};

use super::super::args::ComparePage;
use super::super::{GlueTo, Joined, Nodes, PageDiff};
use crate::write::{WriteError, WriteWork};

/// Finds what the own formulas of each end that the model let go name ([`GlueEdit::by_formula`](super::super::GlueEdit::by_formula)): a person who types the formulas of a glue into the cells of an end glues
/// it when the file is opened, and the drawing has no connection for it until then.
///
/// A page whose connectors lost no glue costs nothing, and any other a pass over its shapes and two when such a formula is found.
pub(in crate::write::changes::compare) fn find(
    page: &mut PageDiff,
    ctx: &ComparePage<'_, '_>,
    nodes: &Nodes<'_>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let let_go: HashSet<u32> = page.glue.iter().filter(|end| end.to.is_none()).map(|end| end.ord).collect();
    if let_go.is_empty() {
        return Ok(());
    }
    work.charge_steps(nodes.doc.len().saturating_mul(2).saturating_add(page.new.len()).saturating_add(page.glue.len()))?;
    let shapes: HashMap<u32, &Shape> = nodes.doc.iter().filter(|node| let_go.contains(&node.ord)).map(|node| (node.ord, node.shape)).collect();
    let mut edits: Vec<_> = page.glue.iter_mut().filter(|end| end.to.is_none() && shapes.contains_key(&end.ord)).collect();
    let ends: Vec<(&Shape, bool)> = edits.iter().filter_map(|end| Some((*shapes.get(&end.ord)?, end.start))).collect();
    let made: HashSet<u32> = page.new.iter().map(|new| new.shape.id).collect();
    let joined = |target: u32| if made.contains(&target) { Some(Joined::New(target)) } else { ctx.indexes.0.ordinal(target).map(Joined::Ord) };
    for (end, glued) in edits.iter_mut().zip(ends_on_points(&Resolver::new(ctx.fills.document), ctx.doc, &ends)) {
        end.by_formula = glued.and_then(|(target, part)| Some(GlueTo { target, part, at: joined(target)? }));
    }
    Ok(())
}
