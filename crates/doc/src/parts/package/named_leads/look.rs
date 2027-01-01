//! The walk of the shapes of a page or a master for the relationship `Id`s they hold: the `Rel` of a `ForeignData`, and the attributes of the markup a shape keeps.

use std::collections::HashMap;

use crate::parts::package::{Ext, Kept};
use crate::parts::shape::{MAX_SHAPE_DEPTH, Shape, ShapeList, TextPart};
use crate::sheet::Sheet;
use crate::sheet::raw::{Passthrough, RawAttrs, RawElement, RawNode};

/// The relationships namespace.
const NS_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// The most levels of elements in one another that are looked at: what a part of a package is read to.
const MAX_ELEMENT_DEPTH: usize = 512;

/// How sure it is that an attribute names a relationship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Care {
    /// Its prefix is bound to the relationships namespace where it stands, or it is `r` and declared nowhere, which the root of a part binds. A picture that was read is held whole, and the row that
    /// led to it is no lead of the drawing: another row of its `Id` is not the one it names.
    Named,
    /// It has a prefix, whatever that is bound to: for a caller that must not miss one.
    MayBe,
}

/// The walk, at the place it is.
struct Look<'d, 'w> {
    care: Care,
    /// Whether the `Id` of a picture that was read counts.
    read_pictures: bool,
    /// For each prefix, the declarations of it that are in force, the innermost last: whether each binds it to the relationships namespace. A lookup is one step, however many prefixes an element
    /// declares and however deep it stands.
    declared: HashMap<&'d str, Vec<bool>>,
    /// The attributes of the elements around the shape being looked at, the innermost last, each with the depth of the shapes that its declarations are in force for.
    around: Vec<(usize, &'d RawAttrs)>,
    /// The steps that are left.
    room: &'w mut u64,
}

impl<'d, 'w> Look<'d, 'w> {
    /// `in_a_part` says whether the page or master that is looked at has a part.
    fn new(care: Care, in_a_part: bool, room: &'w mut u64) -> Look<'d, 'w> {
        Look { care, read_pictures: counts_read_pictures(care, in_a_part), declared: HashMap::new(), around: Vec::new(), room }
    }

    /// Takes `steps` from the room. → whether there was so much.
    fn spend(&mut self, steps: usize) -> bool {
        crate::work::lead_looks(steps);
        match self.room.checked_sub(steps as u64) {
            Some(left) => {
                *self.room = left;
                true
            }
            None => false,
        }
    }

    /// Whether `prefix` is bound to the relationships namespace here.
    fn binds(&self, prefix: &str) -> bool {
        self.declared.get(prefix).and_then(|bound| bound.last().copied()).unwrap_or(prefix == "r")
    }

    /// Puts the declarations among `attrs` in force. (Where every prefix counts, none is asked for.)
    fn enter(&mut self, attrs: &'d RawAttrs) {
        if self.care == Care::Named {
            for (prefix, uri) in declarations(attrs) {
                self.declared.entry(prefix).or_default().push(uri == NS_REL);
            }
        }
    }

    /// Takes the declarations that [`Look::enter`] put in force out again. Lists are left in the opposite order to that they were entered in.
    fn leave(&mut self, attrs: &'d RawAttrs) {
        if self.care == Care::Named {
            for (prefix, _) in declarations(attrs) {
                if let Some(bound) = self.declared.get_mut(prefix) {
                    bound.pop();
                }
            }
        }
    }

    /// Puts the declarations of an element around the shapes of the depth `level` in force, until [`Look::come_out`].
    fn go_round(&mut self, level: usize, attrs: &'d RawAttrs) {
        self.enter(attrs);
        self.around.push((level, attrs));
    }

    /// Takes the declarations of the elements around shapes deeper than `depth` out again.
    fn come_out(&mut self, depth: usize) {
        while let Some((_, attrs)) = self.around.pop_if(|(level, _)| *level > depth) {
            self.leave(attrs);
        }
    }

    fn attrs(&mut self, attrs: &'d RawAttrs, visit: &mut dyn FnMut(&'d str)) -> bool {
        if !self.spend(attrs.len()) {
            return false;
        }
        for (name, value) in attrs.iter() {
            let Some((prefix, _)) = name.split_once(':').filter(|(prefix, _)| !matches!(*prefix, "xmlns" | "xml")) else { continue };
            if self.care == Care::MayBe || self.binds(prefix) {
                visit(value);
            }
        }
        true
    }

    fn nodes(&mut self, kept: &'d Passthrough, visit: &mut dyn FnMut(&'d str)) -> bool {
        kept.iter().all(|placed| self.node(&placed.node, 0, visit))
    }

    fn node(&mut self, node: &'d RawNode, depth: usize, visit: &mut dyn FnMut(&'d str)) -> bool {
        let RawNode::Element(element) = node else { return true };
        self.element(element, depth, visit)
    }

    fn element(&mut self, element: &'d RawElement, depth: usize, visit: &mut dyn FnMut(&'d str)) -> bool {
        if depth >= MAX_ELEMENT_DEPTH || !self.spend(1) {
            return false;
        }
        self.enter(&element.attrs);
        let whole = self.attrs(&element.attrs, visit) && element.children.iter().all(|child| self.node(child, depth.saturating_add(1), visit));
        self.leave(&element.attrs);
        whole
    }

    /// What a slot keeps of the elements that no field holds.
    fn rest<T: Default + Clone + PartialEq>(&mut self, ext: &'d Ext<T>, visit: &mut dyn FnMut(&'d str)) -> bool {
        ext.get().is_none_or(|data| data.vsdx.0.iter().all(|(_, kept)| self.attrs(&kept.raw, visit) && self.nodes(&kept.kept, visit)))
    }

    fn sheet(&mut self, sheet: &'d Sheet, visit: &mut dyn FnMut(&'d str)) -> bool {
        self.nodes(&sheet.passthrough, visit)
            && self.attrs(&sheet.raw, visit)
            && sheet.sections.iter().all(|section| {
                self.spend(section.rows.len())
                    && self.attrs(&section.raw, visit)
                    && self.nodes(&section.passthrough, visit)
                    && section.rows.iter().all(|row| self.attrs(&row.raw, visit) && self.nodes(&row.passthrough, visit))
            })
    }

    /// What a shape itself holds, and not its members. The declarations of its own element are in force already.
    fn shape(&mut self, shape: &'d Shape, visit: &mut dyn FnMut(&'d str)) -> bool {
        if let Some(foreign) = &shape.foreign {
            if let Some(id) = foreign.rel_id.as_deref()
                && counts(self.read_pictures, foreign.is_picture(), foreign.picture.is_some())
            {
                visit(id);
            }
            if !(self.attrs(&foreign.attrs, visit) && self.nodes(&foreign.passthrough, visit) && self.rest(&foreign.ext, visit)) {
                return false;
            }
        }
        if let Some(text) = &shape.text {
            for part in &text.parts {
                if let TextPart::Raw(node) = part
                    && !self.node(node, 0, visit)
                {
                    return false;
                }
            }
        }
        self.attrs(&shape.raw, visit) && self.nodes(&shape.passthrough, visit) && self.rest(&shape.ext, visit) && self.sheet(&shape.sheet, visit)
    }
}

/// Gives `visit` each relationship `Id` that a shape of `list`, or a member of one, holds, with the shape. `around` are the attributes of the elements around the list, the outermost first, and
/// `room` the steps the walk may take. → whether the walk came to its end: one past the room, or past the depth of the model, has not seen every shape.
pub fn each_named_id<'d>(
    list: &'d ShapeList,
    around: &[&'d RawAttrs],
    care: Care,
    room: &mut u64,
    visit: &mut dyn FnMut(&'d Shape, &'d str),
) -> bool {
    walk(list, around, Look::new(care, true, room), visit)
}

/// [`each_named_id`] for the shapes of a page or master that has no part, such as the copy of a page that no save has given one yet. The `Id` of a picture that was read is never given: the picture
/// is held whole, the row that led to it was of a part that this page is not in, and nothing says which. To take it for a name of every row with the `Id` would hold what a person deleted.
pub(super) fn each_id_of_no_part<'d>(
    list: &'d ShapeList,
    around: &[&'d RawAttrs],
    care: Care,
    room: &mut u64,
    visit: &mut dyn FnMut(&'d Shape, &'d str),
) -> bool {
    walk(list, around, Look::new(care, false, room), visit)
}

fn walk<'d>(list: &'d ShapeList, around: &[&'d RawAttrs], mut look: Look<'d, '_>, visit: &mut dyn FnMut(&'d Shape, &'d str)) -> bool {
    for attrs in around {
        look.go_round(0, attrs);
    }
    for (shape, depth) in list.walk() {
        if depth >= MAX_SHAPE_DEPTH || !look.spend(1) {
            return false;
        }
        look.come_out(depth);
        let inner = depth.saturating_add(1);
        look.go_round(inner, &shape.raw);
        if !look.shape(shape, &mut |id| visit(shape, id)) {
            return false;
        }
        if !shape.children.is_empty()
            && let Some(data) = shape.ext.get()
        {
            for (_, kept) in &data.vsdx.0 {
                look.go_round(inner, &kept.raw);
            }
        }
    }
    true
}

/// The attributes of the elements round the shapes of a page or master, the root of its part first, as [`each_named_id`] is given them.
pub fn around_shapes<T: Default + Clone + PartialEq>(ext: &Ext<T>) -> Vec<&RawAttrs> {
    ext.get().map(|data| data.vsdx.0.iter().map(|(_, kept)| &kept.raw).collect()).unwrap_or_default()
}

/// Gives `visit` each value that may name a relationship in what an element of a part keeps ([`Care::MayBe`]). → whether the walk came to its end within `room`.
pub(super) fn each_id_of<'d>(kept: &'d Kept, room: &mut u64, visit: &mut dyn FnMut(&'d str)) -> bool {
    let mut look = Look::new(Care::MayBe, true, room);
    look.attrs(&kept.raw, visit) && look.nodes(&kept.kept, visit)
}

/// Whether the `Id`s of pictures that were read count: only for a caller that must not miss a name, and only on a page or master that has a part, whose
/// row the `Id` then is. Elsewhere such an `Id` is of a part that the page is not in.
fn counts_read_pictures(care: Care, in_a_part: bool) -> bool {
    in_a_part && care == Care::MayBe
}

/// Whether the `Id` of what a shape shows names a relationship, by whether it is a picture and nothing else and whether that was read. All but a picture that was read has no other way to what it
/// shows.
fn counts(read_pictures: bool, is_picture: bool, was_read: bool) -> bool {
    read_pictures || !(is_picture && was_read)
}

/// The prefixes that a list of attributes declares, each with its namespace.
fn declarations(attrs: &RawAttrs) -> impl Iterator<Item = (&str, &str)> {
    attrs.iter().filter_map(|(name, uri)| Some((name.strip_prefix("xmlns:")?, uri)))
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/doc/src/parts/package/named_leads/look/kani_proofs.rs"]
mod kani_proofs;
