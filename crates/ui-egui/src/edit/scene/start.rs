//! Making the scene of a page: what every scene knows from the start, what it keeps of the scene before it, and the scene that is read at once.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_engine::doc::{Document, Owner, Page, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::draw::layers::page_standing;
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::draw::worked::{WORKED_STEPS, WorkedBudget};

use super::curves::Curves;
use super::items::{Items, Top, TopRead, is_drawn};
use super::members::Members;
use super::near::Near;
use super::polylines::Polylines;
use super::stamp::Stamp;
use super::{EndsGlue, Item, MAX_BLOCK_VISITS, MAX_CONNECTS, MAX_ITEMS, Reads, Scene, Shared, demand};

/// `FromPart` of the `Connect` row of a connector's begin and end, the `ToPart` of the whole of a shape and that of its first connection point.
const FROM_BEGIN: u32 = 9;
const FROM_END: u32 = 12;
const TO_WHOLE: u32 = 3;
const TO_PART_BASE: u32 = 100;

/// The scene built before, and where each of the page's top-level shapes was in it.
struct Before<'a> {
    scene: &'a Scene,
    places: Vec<Option<usize>>,
}

impl Scene {
    /// The shapes of page `page` of `doc`, read at `revision`: the top-level ones, and the members of groups in the page's order while [`MAX_MEMBERS`](super::MAX_MEMBERS) of them have room.
    /// `None` for a page the document does not have.
    pub fn build(doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::build_within(doc, page, revision, WORKED_STEPS)
    }

    /// [`Scene::build`] after `previous`, the scene last built of the drawing, if there is one: **a top-level shape the document still holds as the scene before read it, with
    /// the members it holds, is copied from that scene and its cells are not read again** (`carry.rs` says when that is what a read gives). A scene built after a change reads the shapes
    /// the change wrote and the shapes that ask for a cell that holds a formula and no saved value, and what it gives is what [`Scene::build`] gives.
    pub fn build_after(previous: Option<&Scene>, doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::build_with(doc, (page, revision), false, WORKED_STEPS, previous)
    }

    /// [`Scene::build`] with `steps` for the cells that hold a formula and no saved value to be worked out in, in all (a test gives few): when they run out the cells left are read
    /// as saved, which is no value.
    pub fn build_within(doc: &Document, page: u32, revision: u64, steps: u64) -> Option<Scene> {
        Scene::build_with(doc, (page, revision), false, steps, None)
    }

    /// [`Scene::build`] with **the members of every group read, whatever its `SelectMode` says**: a pointer is not offered a member of a group set to group only, but a
    /// tile that draws the group draws them (`stencils.rs`).
    pub(crate) fn build_all(doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::build_with(doc, (page, revision), true, WORKED_STEPS, None)
    }

    /// The scene of page `page` of `doc` at `revision` **with nothing read but what the scene before it, `previous`, read and still holds**: each shape is read when it is asked for, or ahead of
    /// that ([`Scene::read_ahead`]). What it gives of a shape is what [`Scene::build`] gives.
    pub(crate) fn begin(previous: Option<&Scene>, doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        let (mut scene, before) = Scene::known(doc, (page, revision), false, WORKED_STEPS, previous)?;
        if let Some(before) = before {
            for (at, was) in before.places.iter().enumerate().filter_map(|(at, was)| Some((at, (*was)?))) {
                scene.keep_item(at, before.scene, was);
                scene.keep_members(at, before.scene, was);
            }
        }
        Some(scene)
    }

    /// [`Scene::begin`] with nothing before it, for the figure of one shape: every group offers its members, as [`Scene::build_all`] has it.
    pub(crate) fn begin_all(doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Some(Scene::known(doc, (page, revision), true, WORKED_STEPS, None)?.0)
    }

    fn build_with(doc: &Document, (page, revision): (u32, u64), all_members: bool, steps: u64, previous: Option<&Scene>) -> Option<Scene> {
        let (mut scene, before) = Scene::known(doc, (page, revision), all_members, steps, previous)?;
        let was = |at: usize| before.as_ref().and_then(|before| Some((before.scene, (*before.places.get(at)?)?)));
        let (doc, shared, budget) = (scene.doc.clone(), Rc::clone(&scene.shared), scene.worked.clone());
        demand::with_reading(&doc, &shared, &budget, scene.view(), |reading| {
            for at in 0..scene.items.tops().len() {
                if let Some((old, was)) = was(at) {
                    scene.keep_item(at, old, was);
                }
                scene.read_item_at(reading, at);
                if !scene.has_room_for_members_of(at) {
                    continue;
                }
                if let Some((old, was)) = was(at) {
                    scene.keep_members(at, old, was);
                }
                scene.read_members_at(reading, at);
            }
        });
        scene.reads.read = (scene.items.len() + scene.members.len()).saturating_sub(scene.reads.kept);
        scene.whole = true;
        Some(scene)
    }

    /// The scene of a page before a shape is read: where each top-level shape is, what the page's rows and layers say of them; and the scene before it with where each shape was there, if what
    /// that one read can still hold.
    fn known<'a>(
        doc: &Document,
        (page, revision): (u32, u64),
        all_members: bool,
        steps: u64,
        previous: Option<&'a Scene>,
    ) -> Option<(Scene, Option<Before<'a>>)> {
        let part = doc.page(page)?;
        let per_inch = units_per_inch(doc, page);
        let stamp = Stamp::of(doc, page, per_inch, all_members);
        let shapes = part.shapes.iter().take(MAX_ITEMS);
        let before = previous.filter(|scene| scene.stamp.fits(&stamp)).map(|scene| Before { scene, places: scene.items.places_of(shapes) });
        let tops = tops_of(doc, part, per_inch, before.as_ref());
        let mut index = HashMap::with_capacity(tops.len());
        for (at, top) in tops.iter().enumerate().filter(|(_, top)| is_drawn(&top.shape)) {
            index.entry(top.shape.id).or_insert(at);
        }
        let shared = Shared {
            visits: Cell::new(MAX_BLOCK_VISITS),
            polylines: Polylines::new(),
            curves: Curves::of(all_members),
            asked: Cell::new(0),
            members: Cell::new(0),
            points: Cell::new(0),
        };
        let scene = Scene {
            page,
            revision,
            per_inch,
            members: Members::new(tops.iter().map(|_| Rc::default()).collect()),
            items: Items::new(tops),
            unread: part.shapes.len().saturating_sub(MAX_ITEMS),
            doc: doc.clone(),
            index,
            homes: OnceCell::new(),
            glue: glue_of(part),
            points: RefCell::new(HashMap::new()),
            belows: RefCell::new(HashMap::new()),
            backings: RefCell::new(HashMap::new()),
            // A page whose layers are all plain costs nothing; a table of too many rows is read as having no standing (the engine's commands say so in words).
            standing: page_standing(doc, page).unwrap_or_default(),
            // A page too big to walk is read as protecting none: the engine's commands refuse it in words.
            protected: diacraft_engine::draw::protect::unselectable(doc, page).unwrap_or_default(),
            // The cells with a formula and no saved value are worked out with steps of this scene's own: its shapes, and the connection points it reads later.
            worked: WorkedBudget::new(steps),
            reads: Reads::default(),
            stamp,
            shared: Rc::new(shared),
            whole: false,
        };
        Some((scene, before))
    }

    /// Keeps what `old` read of the shape that was at place `was` there and is at `at` here, if a read would give the same. The glue of a connector is the page's `Connect` rows, which are
    /// this scene's own.
    fn keep_item(&mut self, at: usize, old: &Scene, was: usize) {
        let Some((cell, read)) = old.items.tops().get(was).and_then(|top| Some((&top.read, top.read.get()?))) else { return };
        if !read.took.stands_with(&self.shared) {
            return;
        }
        let glue = self.glue_at(at);
        let kept = match &read.item {
            Some(item) if item.glue != glue => Rc::new(OnceCell::from(TopRead { item: Some(Item { glue, ..item.clone() }), took: read.took })),
            _ => Rc::clone(cell),
        };
        self.shared.keep(&read.took);
        self.reads.kept += usize::from(read.item.is_some());
        if let Some(top) = self.items.tops_mut().get_mut(at) {
            top.read = kept;
        }
    }

    /// Keeps the members `old` read of the shape that was at place `was` there and is at `at` here, if a read would give the same.
    fn keep_members(&mut self, at: usize, old: &Scene, was: usize) {
        let Some((cell, group)) = old.members.groups().get(was).and_then(|cell| Some((cell, cell.get()?))) else { return };
        if !group.took.stands_with(&self.shared) {
            return;
        }
        self.shared.keep(&group.took);
        self.reads.kept += group.members.len();
        if let Some(own) = self.members.groups_mut().get_mut(at) {
            *own = Rc::clone(cell);
        }
    }
}

/// The top-level shapes of `part` the scene knows, none read: where each is, as the scene before has it for the shapes it knew.
fn tops_of(doc: &Document, part: &Page, per_inch: f64, before: Option<&Before<'_>>) -> Vec<Top> {
    let res = Resolver::new(doc);
    let near = |at: usize, shape: &Arc<Shape>| {
        if let Some(known) = before.and_then(|before| before.scene.items.tops().get((*before.places.get(at)?)?)) {
            return known.near;
        }
        let path = u32::try_from(at).into_iter().collect();
        Near::of(&res, shape, &SheetRef::Shape(ShapeRef { owner: Owner::Page(part.id), path }), per_inch)
    };
    let shapes = part.shapes.iter().take(MAX_ITEMS).enumerate();
    shapes.map(|(at, shape)| Top { shape: Arc::clone(shape), near: near(at, shape), read: Rc::default() }).collect()
}

/// The shape each end of the page's connectors is glued to and its connection point, `None` for the whole of the shape, begin first, by the connector's `ID`.
fn glue_of(part: &Page) -> HashMap<u32, EndsGlue> {
    let mut glue: HashMap<u32, EndsGlue> = HashMap::new();
    for connect in part.connects.iter().take(MAX_CONNECTS) {
        let which = match connect.from_part {
            Some(FROM_BEGIN) => 0,
            Some(FROM_END) => 1,
            _ => continue,
        };
        let point = connect.to_part.and_then(|to| to.checked_sub(TO_PART_BASE));
        if point.is_none() && connect.to_part != Some(TO_WHOLE) {
            continue;
        }
        if let Some(slot) = glue.entry(connect.from_sheet).or_default().get_mut(which) {
            *slot = Some((connect.to_sheet, point));
        }
    }
    glue
}
