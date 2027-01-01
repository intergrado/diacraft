//! The insertion bar of a list (to -6): where a Member or a Separator being dragged would go, and where a
//! dragged lane will land. That a classifier's shows is a project rule.
//!
//! **The window holds no rule of where a shape joins**: while a tile (`tiles.rs`) or shapes
//! on the page (`gesture.rs`) are dragged, it asks the engine (`draw::container::list_place`) where a shape of those categories with its
//! middle there would go, and draws the bar of the answer over the shapes. The bar is a hint: the drop and the release send `shape.drop` and
//! `shape.move` as always and the engine decides, so the bar agrees with the drop. The answers are kept with the
//! landing they were asked for (`TileLanding`, `Landing`), and what is dragged is read once for a drag (`Dragged`). Only a shape of
//! `ITEM_CATEGORIES` is asked about, at most `MAX_ASKED` of the shapes moved, found among the first
//! [`MAX_DRAGGED`](diacraft_engine::draw::container::MAX_DRAGGED): a move of thousands of members does not read the page thousands of times.
//! Lanes dragged are read once with them (`draw::container::lane_drag`), and so are the structures a dragged lane tile can go into
//! (`draw::container::swimlane::lane_targets`); a place of the pointer then asks the engine nothing.

use std::cell::Cell;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::container::swimlane::{LaneTargets, lane_targets};
use diacraft_engine::draw::container::{LaneDrag, ListDrag, ListPlace, lane_drag, list_drag, list_place};
use egui::{Painter, Stroke};

use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::geom::P;
use crate::stencils::MasterInfo;
use crate::window::theme::Tokens;

/// The most moved shapes asked about at one place of the pointer.
const MAX_ASKED: usize = 16;
/// The bar's width, in points.
const WIDTH: f32 = 2.0;

thread_local! {
    static QUERIES: Cell<u64> = const { Cell::new(0) };
}

/// The categories of the shapes that can be an item of a list DiaCraft lays out as a classifier's: a classifier's own, an entity's and an alternative fragment's.
const ITEM_CATEGORIES: [&str; 4] = ["Member", "Separator", "DbListItem", "Interaction operand"];

/// What a move's drag asks about, read once for the drag and again only when the drawing changes.
#[derive(Clone, Debug)]
pub(in crate::edit) struct Dragged {
    /// The drawing's generation and revision it was read at, and whether the drag copies.
    key: (u64, u64, bool),
    /// The shapes that may join (those that name `Member` or `Separator`, at most [`MAX_ASKED`]), and what refuses the move.
    drag: Arc<ListDrag>,
    /// The lists of the lanes that move. None for a copy-drag, which joins no list.
    lanes: Arc<LaneDrag>,
    /// The shapes that move: never a target, and left out of the places. None for a copy-drag, whose originals stay.
    moving: Arc<[u32]>,
}

impl Dragged {
    pub(in crate::edit) fn is_for(&self, key: (u64, u64, bool)) -> bool {
        self.key == key
    }
}

impl DiacraftApp {
    /// The drawing, where the lists of `page` take shapes: none in the window of a group, whose shapes meet nothing of the page.
    fn document_with_lists(&self, page: u32) -> Option<&Document> {
        self.session.document().filter(|_| self.group_on_view(page).is_none())
    }

    /// Where a master that names these categories, dropped with its middle at `at` on `page` seen at `zoom` screen points to a paper inch, would join.
    pub(in crate::edit) fn tile_place(&self, page: u32, at: P, categories: &[String], zoom: f64) -> Option<ListPlace> {
        ask(self.document_with_lists(page)?, page, at, categories, &[], zoom)
    }

    /// The structures of `page` that take the tile of `master` as a lane, read once with the tile's shape.
    pub(in crate::edit) fn tile_lanes(&self, page: u32, master: &MasterInfo) -> Option<Arc<LaneTargets>> {
        self.document_with_lists(page)?;
        let lanes = self.ask_of_master(master, |doc, made| lane_targets(doc, page, made))?;
        count_query();
        Some(Arc::new(lanes))
    }

    /// What the move of `ids` on `page` asks about; with `copy` (a Ctrl-drag) the originals stay and are targets, and no shape is left out.
    pub(in crate::edit) fn dragged_shapes(&self, page: u32, ids: &[u32], copy: bool) -> Dragged {
        let key = (self.ui.generation, self.session.revision(), copy);
        let moved: Vec<u32> = if copy { ids.to_vec() } else { self.moving_of(ids) };
        let moving: Arc<[u32]> = if copy { Arc::from(Vec::new()) } else { Arc::from(moved.clone()) };
        // A page the engine cannot read in the work one command may take gives no bar: the release answers for itself.
        let mut drag = self.session.document().and_then(|doc| list_drag(doc, page, &moved, copy).ok()).unwrap_or_default();
        drag.movers.retain(|m| may_join(&m.categories));
        drag.movers.truncate(MAX_ASKED);
        let lanes = if copy { LaneDrag::default() } else { self.lanes_dragged(page, &moved) };
        Dragged { key, drag: Arc::new(drag), lanes: Arc::new(lanes), moving }
    }

    /// The lists of lanes that a move of `moved` on `page` drags from. A page the engine cannot read in the work one command may take gives no bar.
    fn lanes_dragged(&self, page: u32, moved: &[u32]) -> LaneDrag {
        let lanes = self.session.document().and_then(|doc| lane_drag(doc, page, moved).ok()).unwrap_or_default();
        if !lanes.is_empty() {
            count_query();
        }
        lanes
    }

    /// Where the shapes of a move that has gone `delta`, seen at `zoom` screen points to a paper inch, would join, and where its lanes will land.
    pub(in crate::edit) fn move_places(&self, page: u32, dragged: &Dragged, delta: P, zoom: f64) -> Vec<ListPlace> {
        let Some(doc) = self.document_with_lists(page) else { return Vec::new() };
        if dragged.drag.refused_at(delta, zoom) {
            return Vec::new();
        }
        let mut places =
            one_for_each_list(dragged.drag.movers.iter().filter_map(|m| ask(doc, page, m.goes(delta)?, &m.categories, &dragged.moving, zoom)));
        places.extend(dragged.lanes.places_at(delta));
        places
    }
}

/// Counts one read of the page for a bar, which the seams tell a test.
fn count_query() {
    QUERIES.with(|q| q.set(q.get().saturating_add(1)));
}

/// Whether a shape that names these categories can be an item of such a list.
fn may_join(categories: &[String]) -> bool {
    categories.iter().any(|c| ITEM_CATEGORIES.iter().any(|item| c.eq_ignore_ascii_case(item)))
}

/// Where a shape of these categories whose middle is at `centre` would join, seen at `zoom` (the band below a list is a length of the screen), as the engine says. `None` for a shape that can join none, and for a page the engine cannot read in the
/// work one command may take: the drop or the release answers for itself.
fn ask(doc: &Document, page: u32, centre: P, categories: &[String], moving: &[u32], zoom: f64) -> Option<ListPlace> {
    if !may_join(categories) {
        return None;
    }
    count_query();
    let words: Vec<&str> = categories.iter().map(String::as_str).collect();
    list_place(doc, page, centre, &words, moving, zoom).ok().flatten()
}

/// One answer for each list, the earliest place: the shapes that join a list go there together, where the first of them goes.
fn one_for_each_list(found: impl IntoIterator<Item = ListPlace>) -> Vec<ListPlace> {
    let mut places: Vec<ListPlace> = Vec::new();
    for found in found {
        match places.iter_mut().find(|p| p.list == found.list) {
            Some(kept) if found.at < kept.at => *kept = found,
            Some(_) => {}
            None => places.push(found),
        }
    }
    places
}

/// Draws the bars of `places` over the shapes.
pub(in crate::edit) fn paint_places(painter: &Painter, t: &Tokens, cx: &Cx, places: &[ListPlace]) {
    for place in places {
        let (a, b) = (cx.screen_at(place.bar.0), cx.screen_at(place.bar.1));
        if [a, b].iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
            painter.line_segment([a, b], Stroke::new(WIDTH, t.accent));
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drawing/list_place/seams.rs"]
pub mod seams;
