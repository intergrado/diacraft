//! The choice of a `switch`: the first child that this reader can say it supports (it supports no extension, and reads English). Web
//! content is not drawn, so it is passed over for a later child that shows something.

use diacraft_container::xml::El;

use super::{Placed, Walker};
use crate::read::error::ReadError;
use crate::read::scene::Item;
use crate::read::xml::read_cost;

impl<'t> Walker<'t> {
    /// Draws the child of `placed` that the `switch` chooses. Web content with nothing to fall back to is chosen, and so refused.
    pub(super) fn switch(&mut self, placed: &Placed<'t>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        match self.choice(placed.el)? {
            Some(child) => self.element(child, &placed.context, out),
            None => Ok(()),
        }
    }

    fn choice(&mut self, switch: &'t El) -> Result<Option<&'t El>, ReadError> {
        let mut web = None;
        for child in switch.elements() {
            self.walked.take(read_cost(child))?;
            let Some(name) = self.scope.svg_name_declaring(child)? else { continue };
            let able = child.attr("requiredExtensions").is_none_or(|v| v.trim().is_empty())
                && child.attr("systemLanguage").is_none_or(|v| v.split(',').any(|l| l.trim() == "en" || l.trim().starts_with("en-")));
            if !able {
                continue;
            }
            if name == "foreignObject" {
                web = web.or(Some(child));
            } else if web.is_none() || draws(name) {
                return Ok(Some(child));
            }
        }
        Ok(web)
    }
}

/// Whether an element of this name shows something of its own: what web content can be fallen back from.
fn draws(name: &str) -> bool {
    matches!(name, "g" | "a" | "svg" | "use" | "switch" | "text" | "image" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "path")
}
