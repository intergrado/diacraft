//! The shapes of another drawing's copy, brought into a drawing and put nowhere yet.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use super::{Clipboard, Ctx, adopt, copy_shape, each_shape, instance_stems, plain_names};
use crate::draw::Problem;
use crate::draw::names::Copies;

/// What [`bring_shapes`] made.
pub(in crate::draw) struct Brought {
    /// The shapes at the top of the copy, in its order.
    pub shapes: Vec<Arc<Shape>>,
    /// The highest `ID` given.
    pub highest: u32,
    /// What bringing them says beside what it made.
    pub notes: Vec<String>,
}

/// The shapes of `clip`, a copy of another drawing's, as a paste brings them into `doc` for `page` (with the styles, colours, faces and pictures they use), numbered from `first`
/// and not yet put anywhere: what builds a group of them (`convert_group`) puts them in it. A copy with glue between its shapes is not one this is for.
pub(in crate::draw) fn bring_shapes(doc: &mut Document, page: u32, clip: &Clipboard, first: u32) -> Result<Brought, Problem> {
    let c = &*clip.contents;
    let foreign = c.foreign.as_deref().ok_or_else(|| Problem::failed("the shapes are not another drawing's"))?;
    let adopted = adopt::adopt(doc, page, c, foreign)?;
    let names = Copies::new(page, plain_names(c)?);
    let mut ctx = Ctx {
        ids: HashMap::new(),
        masters: HashMap::new(),
        unglue: HashMap::new(),
        next: first,
        other_page: true,
        transfer: false,
        leaves: HashSet::new(),
        names,
        stems: instance_stems(c)?,
    };
    let mut numbered = first;
    for entry in &adopted.entries {
        each_shape(&entry.shape, |s| {
            if !s.del {
                ctx.ids.entry(s.id).or_insert(numbered);
                numbered = numbered.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            }
            Ok(())
        })?;
    }
    let mut shapes = Vec::with_capacity(adopted.entries.len());
    for entry in &adopted.entries {
        ctx.leaves = entry.leaves.iter().copied().collect();
        shapes.push(copy_shape(doc, &entry.shape, &mut ctx, 0)?);
    }
    Ok(Brought { shapes, highest: numbered.saturating_sub(1), notes: adopted.notes })
}
