//! What a point of the page takes of the scene's shapes: a shape by its paths and its words, a group by its members too, a lane by the fill it shows; and the place on
//! a connector's path that is nearest to it.

use std::rc::Rc;

use diacraft_engine::doc::{Owner, ShapeRef, SheetRef};

use super::below::{Below, gather, walk};
use super::curve::nearest_on_polyline;
use super::item::words_at;
use super::lanes::Backing;
use super::reach::MAX_CLICK_VISITS;
use super::read::read_pose;
use super::{Item, Kind, Scene, nearest_on_path};
use crate::edit::geom::{P, bounds_of};

impl Scene {
    /// The front-most member of group `group` at `p` (one level down), with `tol` inches of reach round a line: by its geometry, and where no member's geometry is there, by its text block.
    pub fn hit_child(&self, group: u32, p: P, tol: f64) -> Option<&Item> {
        self.met_among(|| self.children_of(group).rev(), p, tol, |member| self.selectable(member.id))
    }

    /// The front-most shape at `p`, with `tol` inches of reach round a line. **By its geometry first, and only where no shape's geometry is at `p` by its text block**: the topmost shape
    /// whose geometry is there is met exactly as it always was, and a click that is on no geometry meets the topmost shape that has a text block there (the name that sits under a shape,
    /// outside its frame). A shape's own text block, which the geometry of an ordinary shape covers, is never in the way of the shapes behind it.
    pub fn hit(&self, p: P, tol: f64) -> Option<&Item> {
        self.hit_where(p, tol, |_| true)
    }

    /// The front-most shape at `p` that `takes` and the layers allow a click to pick, by [`Scene::hit`]'s order: geometry first, then text blocks.
    pub(crate) fn hit_where(&self, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&Item> {
        self.met(p, tol, |item| self.selectable(item.id) && takes(item))
    }

    /// The front-most shape at `p` that `takes`, by [`Scene::hit`]'s order, whatever the layers say of it.
    pub(crate) fn met(&self, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&Item> {
        self.click_visits.set(MAX_CLICK_VISITS);
        self.read_near(p, tol);
        self.met_among(|| self.items.iter().rev(), p, tol, takes)
    }

    /// The first of the items `items` makes (front to back) that `takes` and whose geometry is at `p`, else the first that `takes` and has a text block at `p`.
    pub(crate) fn met_among<'a, I: Iterator<Item = &'a Item>>(
        &self,
        items: impl Fn() -> I,
        p: P,
        tol: f64,
        takes: impl Fn(&Item) -> bool,
    ) -> Option<&'a Item> {
        items().find(|item| takes(item) && self.takes(item, p, tol)).or_else(|| items().find(|item| takes(item) && self.takes_words(item, p, tol)))
    }

    /// The front-most shape that `takes` and the layers allow at `p` as a drop on a shape and the glue of a connector end go: inside its outline, filled or not ([`Item::covers`]), else in a
    /// text block.
    pub(crate) fn covering_where(&self, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&Item> {
        self.read_near(p, tol);
        let all = || self.items.iter().rev().filter(|item| self.selectable(item.id) && takes(item));
        all().find(|item| item.covers(p, tol)).or_else(|| all().find(|item| item.hit_text(p, tol)))
    }

    /// Whether `p` meets the shape `item` by its geometry or by its words: what a press on one shape that is already known asks.
    pub(crate) fn meets(&self, item: &Item, p: P, tol: f64) -> bool {
        self.takes(item, p, tol) || self.takes_words(item, p, tol)
    }

    /// Whether `p` meets the shape `item` by its geometry, its members' or the fill a lane shows: nothing is read for a shape whose box is not there.
    fn takes(&self, item: &Item, p: P, tol: f64) -> bool {
        let near = self.may_reach(item, p, tol);
        let backing = if near { self.backing(item) } else { Backing::None };
        let below = if near { self.below(item) } else { None };
        item.hit_backed(p, tol, backing, below.as_deref().map_or(&[][..], |below| &below.paths))
    }

    /// Whether `p` meets the shape `item` by a block of words: of a group of the page, its own and those of its members that their own shapes would be met at.
    fn takes_words(&self, item: &Item, p: P, tol: f64) -> bool {
        item.hit_text(p, tol)
            && (item.parent.is_some() || self.below(item).is_none_or(|below| item.hit_own_text(p, tol) || words_at(&below.blocks, p, tol)))
    }

    /// What the members of the group `item` give it, made once for a scene; `None` for a shape that is no group.
    pub(super) fn below(&self, item: &Item) -> Option<Rc<Below>> {
        // A group of one dimension has members too: they are read for it alone, and a plain connector has none to read.
        if !item.is_group {
            return None;
        }
        let known = self.belows.borrow().get(&item.id).map(Rc::clone);
        if let Some(found) = known {
            return Some(found);
        }
        let mut below = self.read_below(item);
        // A group whose members were not all read is met in its box too, but for one of one dimension, which is no box.
        if item.kind == Kind::Group {
            below = below.close(&item.corners);
        }
        below.extent = bounds_of(below.paths.iter().flat_map(|reach| reach.points.iter()));
        let found = Rc::new(below);
        self.belows.borrow_mut().insert(item.id, Rc::clone(&found));
        Some(found)
    }

    fn read_below(&self, item: &Item) -> Below {
        let Some(at) = self.home_of(item.id) else { return Below::default() };
        if let Some(group) = self.group_at(at) {
            return gather(&group.members, &group.inner, item.id, &|id| self.selectable(id));
        }
        // A group whose members are not offered: they are read for it alone.
        let (Some(top), Ok(place)) = (self.items.tops().get(at), u32::try_from(at)) else { return Below::default() };
        let path = self.among.path_to(place);
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(self.page), path: path.clone() });
        self.reading(|reading| {
            let poses = self.among.below(read_pose(reading.res, reading.worked, &sheet));
            walk(reading, &top.shape, &path, &poses, &|id| self.selectable(id))
        })
    }

    /// The place on the path of `item` nearest `p`, within `reach` inches of it: for a connector DiaCraft routed, on its route without its line jumps; for every other item, and
    /// where there is no such route, [`nearest_on_path`].
    pub(crate) fn nearest_on_path(&self, item: &Item, p: P, reach: f64) -> Option<P> {
        match self.route_of(item) {
            Some(route) => nearest_on_polyline(&route, p, reach),
            None => nearest_on_path(item, p, reach),
        }
    }

    /// The corners of the route of `item`, on the page in inches, when it is a connector DiaCraft routed whose rows are a path of legs.
    fn route_of(&self, item: &Item) -> Option<Rc<[P]>> {
        if item.kind != Kind::Connector {
            return None;
        }
        let known = self.routes.borrow().get(&item.id).cloned();
        known.unwrap_or_else(|| {
            crate::work::count(|work| work.connector_routes_read += 1);
            let route = diacraft_engine::draw::written_route(&self.doc, self.page, item.id);
            let route: Option<Rc<[P]>> = route.map(|points| points.into_iter().map(|p| (p.0 / self.per_inch, p.1 / self.per_inch)).collect());
            self.routes.borrow_mut().insert(item.id, route.clone());
            route
        })
    }
}
