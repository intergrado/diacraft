//! The walk of what one shape says, its markup and its text, for the names of entries in it.

use crate::parts::package::{Ext, Kept};
use crate::parts::shape::{Shape, TextPart};
use crate::sheet::raw::{Passthrough, RawAttrs, RawElement, RawNode, local_name};

/// The most steps the walk of a drawing takes: a shape, an attribute and an element of kept markup are one each. A drawing past it has no names.
const MAX_STEPS: u64 = 60_000_000;

/// The most levels of elements in one another that are looked at.
pub(super) const MAX_ELEMENT_DEPTH: usize = 512;

/// The walk, with the steps it has left.
pub(super) struct Walk {
    room: u64,
}

impl Walk {
    /// A walk of nothing yet.
    pub(super) fn new() -> Walk {
        Walk { room: MAX_STEPS }
    }

    fn spend(&mut self, steps: usize) -> bool {
        match self.room.checked_sub(steps as u64) {
            Some(left) => {
                self.room = left;
                true
            }
            None => false,
        }
    }

    /// What a shape itself says, and not its members.
    pub(super) fn shape<'d>(&mut self, shape: &'d Shape, visit: &mut dyn FnMut(&'d str)) -> bool {
        if !self.spend(1) {
            return false;
        }
        if let Some(foreign) = shape.foreign.as_deref() {
            if let Some(picture) = foreign.picture.as_deref() {
                visit(&picture.part);
            }
            if !(self.slot(&foreign.ext, |kept| kept, visit) && self.nodes(&foreign.passthrough, visit)) {
                return false;
            }
        }
        if let Some(text) = shape.text.as_deref() {
            for part in &text.parts {
                let node = match part {
                    TextPart::Raw(node) => node,
                    TextPart::OdfRaw(node) | TextPart::NativeRaw(node) => node.as_ref(),
                    _ => continue,
                };
                if !self.node(node, 0, visit) {
                    return false;
                }
            }
            if !self.slot(&text.ext, |odf| &odf.kept, visit) {
                return false;
            }
        }
        self.slot(&shape.ext, |odf| &odf.kept, visit) && self.attrs(&shape.raw, visit) && self.nodes(&shape.passthrough, visit)
    }

    /// What a slot keeps of the markup of a file: that of an OpenDocument one, which `odf` gives, and what a newer DiaCraft wrote.
    fn slot<'d, T: Default + Clone + PartialEq>(&mut self, ext: &'d Ext<T>, odf: impl Fn(&'d T) -> &'d Kept, visit: &mut dyn FnMut(&'d str)) -> bool {
        ext.get().is_none_or(|data| self.kept(odf(&data.odf), visit) && self.kept(&data.native, visit))
    }

    fn kept<'d>(&mut self, kept: &'d Kept, visit: &mut dyn FnMut(&'d str)) -> bool {
        self.attrs(&kept.raw, visit) && self.nodes(&kept.kept, visit)
    }

    fn attrs<'d>(&mut self, attrs: &'d RawAttrs, visit: &mut dyn FnMut(&'d str)) -> bool {
        if !self.spend(attrs.len()) {
            return false;
        }
        for (name, value) in attrs.iter() {
            if local_name(name) == "href" && is_in_the_package(value) {
                visit(value);
            }
        }
        true
    }

    fn nodes<'d>(&mut self, kept: &'d Passthrough, visit: &mut dyn FnMut(&'d str)) -> bool {
        kept.iter().all(|placed| self.node(&placed.node, 0, visit))
    }

    fn node<'d>(&mut self, node: &'d RawNode, depth: usize, visit: &mut dyn FnMut(&'d str)) -> bool {
        let RawNode::Element(element) = node else { return true };
        self.element(element, depth, visit)
    }

    fn element<'d>(&mut self, element: &'d RawElement, depth: usize, visit: &mut dyn FnMut(&'d str)) -> bool {
        depth < MAX_ELEMENT_DEPTH
            && self.spend(1)
            && self.attrs(&element.attrs, visit)
            && element.children.iter().all(|child| self.node(child, depth.saturating_add(1), visit))
    }
}

/// Whether the reference `href` can name an entry: it is a path in the package, and no address, no place in the drawing and no file beside the package.
fn is_in_the_package(href: &str) -> bool {
    let first = href.split('/').next().unwrap_or_default();
    !(href.is_empty() || href.starts_with(['/', '#']) || first == ".." || first.contains(':'))
}
