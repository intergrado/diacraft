//! Which shapes are never a pair of overlapping shapes, whatever area they share.

use std::collections::{HashMap, HashSet};

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc};
use diacraft_doc::formula_glue::pin_point;
use diacraft_doc::{Document, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::container::Holders;
use crate::draw::find_named;
use crate::draw::page::subprocess::glued_events;
use crate::draw::read::Reader;
use crate::draw::ties::{LIST_MEMBERS, Ties};

/// The shapes of a page that are never a pair.
///
/// **The lanes of a cross-functional flowchart or a pool lie under its phases**, and neither holds the other. So the parts of one of them, its two lists and their lanes and phases, are never a pair,
/// and nor are a part and a shape that stands in a lane or a phase of it: a file may tie the shape to its lane alone.
#[derive(Debug, Default)]
pub(super) struct Apart {
    /// Each container or list with the shapes it holds, nested ones too, each shape with its callouts, and each shape that is tied to another by its own place.
    pairs: HashSet<(u32, u32)>,
    /// Each part of a flowchart or a pool that has both lists, to its list of lanes.
    parts: HashMap<u32, u32>,
    /// Each of those parts and each shape that one of them holds, with that list of lanes.
    held: HashSet<(u32, u32)>,
}

impl Apart {
    /// Reads the ties of the shapes `candidates` of the page.
    pub(super) fn read(doc: &Document, page: u32, candidates: &[(u32, ShapeRef)]) -> Apart {
        // A page that is more than a read of its containers takes has no flowchart here, and its other ties are read all the same.
        let mut apart = Apart::of_flowcharts(doc, page, candidates).unwrap_or_default();
        let mut ev = Evaluation::new(doc, Budget::default());
        let (members, callouts) = (Expression::parse("CONTAINERMEMBERS()"), Expression::parse("CALLOUTS()"));
        for (id, at) in candidates {
            let sheet = SheetRef::Shape(at.clone());
            let of = apart.parts.get(id).copied();
            for member in shapes_of(doc, &mut ev, &sheet, &members) {
                apart.pairs.insert(pair(*id, member));
                apart.held.extend(of.map(|lanes| (member, lanes)));
            }
            apart.pairs.extend(shapes_of(doc, &mut ev, &sheet, &callouts).into_iter().map(|callout| pair(*id, callout)));
            if ev.exhausted() {
                break;
            }
        }
        apart.add_ties(doc, page, candidates);
        apart
    }

    /// Adds the ties that a drawing holds by a shape's own place: an event and the activity it is attached to, by its pin or its text handle, and a shape whose pin is glued to a
    /// connection point of another, which it then follows, as an off-page mark on a border does. A tie to a member of a group ties the group. The tie says so, and not where the shapes stand.
    fn add_ties(&mut self, doc: &Document, page: u32, candidates: &[(u32, ShapeRef)]) {
        // A page with more events than are read has none of them tied here, and its pins are read all the same.
        let mut tied: Vec<(u32, u32)> = glued_events(doc, page).unwrap_or_default().into_iter().collect();
        tied.extend(candidates.iter().filter_map(|(id, at)| Some((*id, pin_point(doc.shape(at)?)?.0))));
        if tied.is_empty() {
            return;
        }
        let Ok(places) = find_named(doc, page, &tied.iter().map(|(_, to)| *to).collect()) else { return };
        let top = |id: u32| {
            let at = places.get(&id)?;
            let place = ShapeRef::top(at.owner, *at.path.first()?);
            doc.shape(&place).map(|shape| shape.id)
        };
        self.pairs.extend(tied.into_iter().filter_map(|(from, to)| Some(pair(from, top(to)?))));
    }

    /// The parts of the flowcharts and the pools of the page that have a list of phases beside their list of lanes, and nothing else yet.
    fn of_flowcharts(doc: &Document, page: u32, candidates: &[(u32, ShapeRef)]) -> Result<Apart, Problem> {
        let mut apart = Apart::default();
        let reader = Reader::new(doc);
        let mut read = None;
        for (id, at) in candidates {
            // A page without a list is not read for its containers.
            if apart.parts.contains_key(id) || !Ties::of_sheet(&reader, &SheetRef::Shape(at.clone())).has_code(LIST_MEMBERS) {
                continue;
            }
            let holders = match read.take() {
                Some(holders) => holders,
                None => Holders::read(doc, page)?,
            };
            if let Some((lanes, phases)) = holders.lanes_and_phases(*id)? {
                for list in [lanes, phases] {
                    apart.add_part(list, lanes);
                    for part in holders.list_members_of(list)? {
                        apart.add_part(part, lanes);
                    }
                }
            }
            read = Some(holders);
        }
        Ok(apart)
    }

    fn add_part(&mut self, part: u32, lanes: u32) {
        self.parts.insert(part, lanes);
        self.held.insert((part, lanes));
    }

    /// Whether the two shapes are never a pair.
    pub(super) fn has(&self, a: u32, b: u32) -> bool {
        let is_part_beside = |part: u32, other: u32| self.parts.get(&part).is_some_and(|lanes| self.held.contains(&(other, *lanes)));
        self.pairs.contains(&pair(a, b)) || is_part_beside(a, b) || is_part_beside(b, a)
    }
}

/// A pair of ids in one order.
fn pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// The `ID`s of the shapes of the set that `expression` gives, asked of `sheet`: none when it gives no set.
fn shapes_of(doc: &Document, ev: &mut Evaluation<'_>, sheet: &SheetRef, expression: &Expression) -> Vec<u32> {
    let Calc::Set(set) = ev.evaluate(sheet, expression) else { return Vec::new() };
    set.iter().filter_map(|other| if let SheetRef::Shape(at) = other { doc.shape(at).map(|shape| shape.id) } else { None }).collect()
}
