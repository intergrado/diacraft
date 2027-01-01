//! The shapes of a drawing that draw the box of their title themselves.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Master, Owner, Shape, ShapeList, ShapeRef, Value};

use super::super::{STRUCTURE, word_of};
use super::head::Tall;
use crate::stencil::container::{HEADING_ROW, STYLE_ROW, STYLES, Side};
use crate::stencil::known_master;

/// The masters, each with what says how high the box of its title is. All have it at the top.
static MASTERS: [(&str, Tall); 14] = [
    ("crows-foot.entity", Tall::Row),
    ("crows-foot.entity-with-attributes", Tall::Row),
    ("uml-database.entity", Tall::Row),
    ("idef1x.entity", Tall::Inches("0.393700787")),
    ("uml-component.component", Tall::Words),
    ("uml-deployment.component", Tall::Words),
    ("uml-deployment.component-instance", Tall::Words),
    ("uml-deployment.node", Tall::Words),
    ("uml-deployment.node-instance", Tall::Words),
    ("uml-class.package", Tall::Words),
    ("uml-component.package", Tall::Words),
    ("uml-deployment.package", Tall::Words),
    ("uml-usecase.subject", Tall::Words),
    ("uml-state.composite-state", Tall::Words),
];

/// The masters of a drawing that draw the box of their title, by their `ID`, with every shape of a page made from one, and the containers of the gallery on the pages, which have no master, with the side
/// of the title.
pub(super) struct OwnHeads {
    pub(super) masters: HashMap<u32, Tall>,
    pub(super) made: Vec<(ShapeRef, u32)>,
    pub(super) loose: Vec<(ShapeRef, Side)>,
}

impl OwnHeads {
    /// Those of `doc`. The shapes of a master that is part of another master are left out with it: that other one would have to change too.
    pub(super) fn of(doc: &Document) -> OwnHeads {
        let tall = |master: &Master| {
            let (_, spec) = known_master(master)?;
            MASTERS.iter().find(|(id, _)| *id == spec.id).map(|(_, tall)| (master.id, *tall))
        };
        let mut found = OwnHeads { masters: doc.masters.iter().filter_map(|master| tall(master)).collect(), made: Vec::new(), loose: Vec::new() };
        if !found.masters.is_empty() {
            let parts: HashSet<u32> = doc.masters.iter().flat_map(|master| master.shapes.walk()).filter_map(|(shape, _)| shape.master).collect();
            found.masters.retain(|id, _| !parts.contains(id));
        }
        for page in doc.pages.iter() {
            found.gather(&page.shapes, &mut ShapeRef { owner: Owner::Page(page.id), path: Vec::new() });
        }
        found
    }

    pub(super) fn is_empty(&self) -> bool {
        self.masters.is_empty() && self.loose.is_empty()
    }

    /// Leaves out each master that `is_fit` does not say of its shape and of all that is made from it.
    pub(super) fn retain(&mut self, doc: &Document, is_fit: impl Fn(&Shape, &Shape) -> bool) {
        let tops: HashMap<u32, &Shape> =
            doc.masters.iter().filter_map(|master| Some((master.id, &**master.shapes.get(0).filter(|_| master.shapes.len() == 1)?))).collect();
        let fits = |shape: Option<&Shape>, id: &u32| tops.get(id).zip(shape).is_some_and(|(top, shape)| is_fit(shape, top));
        let unfit: HashSet<u32> = self.made.iter().filter(|(at, id)| !fits(doc.shape(at).map(|shape| &**shape), id)).map(|(_, id)| *id).collect();
        self.masters.retain(|id, _| !unfit.contains(id) && fits(tops.get(id).copied(), id));
        self.made.retain(|(_, id)| self.masters.contains_key(id));
    }

    /// Adds the shapes of `list` and of its groups.
    fn gather(&mut self, list: &ShapeList, at: &mut ShapeRef) {
        if at.path.len() >= MAX_SHAPE_DEPTH {
            return;
        }
        for (place, shape) in (0u32..).zip(list.iter()) {
            at.path.push(place);
            match shape.master.filter(|id| self.masters.contains_key(id)) {
                Some(id) => self.made.push((at.clone(), id)),
                None => match gallery_side(shape) {
                    Some(side) => self.loose.push((at.clone(), side)),
                    None => self.gather(&shape.children, at),
                },
            }
            at.path.pop();
        }
    }
}

/// The side of the title of a container of the gallery, `None` for any other shape. A design has a member for its title and is none of these.
fn gallery_side(shape: &Shape) -> Option<Side> {
    if shape.master.is_some() || shape.del {
        return None;
    }
    let style = word_of(&shape.sheet, STYLE_ROW)?.trim();
    if !STYLES.iter().any(|gallery| gallery.id == style) || word_of(&shape.sheet, STRUCTURE) != Some("Container") {
        return None;
    }
    let side = word_of(&shape.sheet, HEADING_ROW).and_then(|held| Value::from_text(held).number());
    Some(Side::from_number(side.unwrap_or(0.0)))
}
