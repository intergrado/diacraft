//! A walk of the shapes of a page and of those inside them, in the drawing order, for the connectors among them.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Lookup, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, SheetRef};

use crate::draw::lift::Affine;
use crate::draw::read::{Pose, Reader, route_marker};

/// A walk of the shapes of a page, each before the shapes inside it: the drawing order, the lowest first. It looks up no cell but for a pose that is asked for.
pub(super) struct Walk<'a> {
    doc: &'a Document,
    page: u32,
    /// The shapes still to walk, each with what is inside it, when the walk is not of the whole page.
    roots: Vec<ShapeRef>,
    levels: Vec<Level<'a>>,
    /// Where the shape just met is.
    path: Vec<u32>,
    /// How many shapes were met.
    met: usize,
    /// The shapes of each master met that hold the route marker, by their `ID`s.
    marked: HashMap<u32, HashSet<u32>>,
}

/// A list of shapes the walk is in: a page's, or a group's members.
struct Level<'a> {
    list: &'a ShapeList,
    /// The place of the next shape to meet, and the one the walk of the list stops at.
    next: usize,
    end: usize,
    /// The master whose shapes the shapes of the list stand for.
    master: Option<u32>,
    /// The map from the frame of the list to the page, once it was asked for.
    to_page: Option<Affine>,
}

impl<'a> Walk<'a> {
    /// The walk of every shape of page `page`; `None` for a page that is not there.
    pub(super) fn of_page(doc: &'a Document, page: u32) -> Option<Walk<'a>> {
        let list = &doc.page(page)?.shapes;
        let level = Level { list, next: 0, end: list.len(), master: None, to_page: None };
        Some(Walk { levels: vec![level], ..Walk::of_shapes(doc, page, Vec::new()) })
    }

    /// The walk of the shapes at `roots` of page `page` and of what is inside them.
    pub(super) fn of_shapes(doc: &'a Document, page: u32, roots: Vec<ShapeRef>) -> Walk<'a> {
        Walk { doc, page, roots, levels: Vec::new(), path: Vec::new(), met: 0, marked: HashMap::new() }
    }

    /// The next shape; `None` at the end of the walk. A deleted-member marker is no shape and is passed over.
    pub(super) fn advance(&mut self) -> Option<&'a Shape> {
        loop {
            let depth = self.levels.len();
            let Some(level) = self.levels.last_mut() else {
                let root = self.roots.pop()?;
                self.enter(root);
                continue;
            };
            let (list, at, end, master) = (level.list, level.next, level.end, level.master);
            let Some(shape) = list.get(at).filter(|_| at < end) else {
                self.levels.pop();
                continue;
            };
            level.next = at.saturating_add(1);
            self.path.truncate(depth.saturating_sub(1));
            self.path.push(u32::try_from(at).ok()?);
            if shape.del {
                continue;
            }
            self.met = self.met.saturating_add(1);
            if !shape.children.is_empty() && depth < MAX_SHAPE_DEPTH {
                let list = &shape.children;
                self.levels.push(Level { list, next: 0, end: list.len(), master: shape.master.or(master), to_page: None });
            }
            return Some(shape);
        }
    }

    /// Goes to the shape at `root`, which is met next; a shape that is not there is passed over.
    fn enter(&mut self, root: ShapeRef) {
        let Some(page) = self.doc.page(self.page) else { return };
        let (mut list, mut master) = (&page.shapes, None);
        let mut levels = Vec::with_capacity(root.path.len());
        for (k, step) in root.path.iter().enumerate() {
            let Some((at, shape)) = usize::try_from(*step).ok().and_then(|at| Some((at, list.get(at)?))) else { return };
            // The lists on the way hold nothing more to meet.
            let end = if k.saturating_add(1) == root.path.len() { at.saturating_add(1) } else { at };
            levels.push(Level { list, next: at, end, master, to_page: None });
            master = shape.master.or(master);
            list = &shape.children;
        }
        self.levels = levels;
        self.path = root.path;
    }

    /// Where the shape just met is.
    pub(super) fn at(&self) -> ShapeRef {
        ShapeRef { owner: Owner::Page(self.page), path: self.path.clone() }
    }

    /// The place of the shape just met in the drawing order of the walk: higher is nearer the top.
    pub(super) fn place(&self) -> usize {
        self.met
    }

    /// Whether `shape`, the one just met, may be a connector DiaCraft made: it holds user-defined cells of its own, or stands for a shape of a master that holds the route marker. The marker
    /// itself is then looked up ([`Reader::is_routed`]).
    pub(super) fn may_be_routed(&mut self, shape: &Shape) -> bool {
        if shape.sheet.sections.iter().any(|section| section.name.as_str() == "User") {
            return true;
        }
        let holder = self.path.len().checked_sub(1).and_then(|k| self.levels.get(k)).and_then(|level| level.master);
        let (master, of) = match (shape.master, shape.master_shape, holder) {
            (Some(master), _, _) => (master, None),
            (None, Some(of), Some(master)) => (master, Some(of)),
            _ => return false,
        };
        let doc = self.doc;
        let marked = self.marked.entry(master).or_insert_with(|| marked_shapes(doc, master));
        // An instance stands for the one shape of its master.
        let of = of.or_else(|| doc.master(master).and_then(|m| m.shapes.iter().find(|s| !s.del)).map(|s| s.id));
        of.is_some_and(|id| marked.contains(&id))
    }

    /// The pose that takes the frame of the shape just met to the page: its own for a shape of the page's list, and its own through the groups it is in for a member.
    pub(super) fn pose(&mut self, reader: &Reader<'_>) -> Pose {
        let own = reader.pose(&SheetRef::Shape(self.at()));
        if self.path.len() < 2 {
            return own;
        }
        let mut map = Affine::translation(0.0, 0.0);
        for k in 1..self.path.len() {
            let (Some(level), Some(path)) = (self.levels.get_mut(k), self.path.get(..k)) else { break };
            map = *level.to_page.get_or_insert_with(|| {
                let group = ShapeRef { owner: Owner::Page(self.page), path: path.to_vec() };
                Affine::of_pose(&reader.pose(&SheetRef::Shape(group))).then(&map)
            });
        }
        Affine::of_pose(&own).then(&map).pose()
    }
}

/// The `ID`s of the shapes of master `master` that hold the route marker themselves.
fn marked_shapes(doc: &Document, master: u32) -> HashSet<u32> {
    let mut marked = HashSet::new();
    let Some(master) = doc.master(master) else { return marked };
    let marker = route_marker();
    let mut lists: Vec<(&ShapeList, usize)> = vec![(&master.shapes, 1)];
    while let Some((list, depth)) = lists.pop() {
        for shape in list.iter().filter(|shape| !shape.del) {
            if matches!(shape.sheet.lookup(&marker), Lookup::Found(_)) {
                marked.insert(shape.id);
            }
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                lists.push((&shape.children, depth.saturating_add(1)));
            }
        }
    }
    marked
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/jumps/walk/tests.rs"]
mod tests;
