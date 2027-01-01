//! Which shapes of a drawing wear a fill pattern master, and in which colors: what a file that holds a tile as a picture asks before it draws one.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, ShapeRef};

use super::TileColours;
use crate::cells::read::{Cx, eval_ctx, sheet_of};
use crate::cells::style::{FillLook, Looks};

/// A shape that wears a fill pattern master.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WornPattern {
    pub page: u32,
    pub shape: u32,
    /// The name the shape's `USE` holds.
    pub name: Arc<str>,
    pub colours: TileColours,
}

/// The shapes of every page, members of groups among them, whose fill is the tile of a master, in the order they are painted. A shape on a layer with a color is read as
/// if it were on none.
pub fn worn_fill_patterns(doc: &Document) -> Vec<WornPattern> {
    let mut ctx = eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    let mut out = Vec::new();
    for page in &doc.pages {
        let owner = Owner::Page(page.id);
        let tops = cx.res.shapes(owner).map_or(0, |tops| tops.len());
        let mut stack: Vec<ShapeRef> = (0..tops).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| ShapeRef::top(owner, i)).collect();
        while let Some(at) = stack.pop() {
            let Some(shape) = cx.res.shape(&at) else { continue };
            if shape.del {
                continue;
            }
            let sheet = sheet_of(&at);
            if let FillLook::Custom { used: Some(name), fore, back } = Looks::fill(&cx, &sheet, None, &|| "a shape that wears a pattern".to_owned()) {
                out.push(WornPattern { page: page.id, shape: shape.id, name, colours: TileColours { first: fore, second: back } });
            }
            if at.path.len() < MAX_SHAPE_DEPTH {
                for i in (0..shape.children.len()).rev() {
                    if let Ok(i) = u32::try_from(i) {
                        stack.push(at.child(i));
                    }
                }
            }
        }
    }
    out
}
