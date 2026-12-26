//! What the editing code told the tests' support: the text block the open text box was drawn in, as the window told it in each frame (what
//! `DiacraftApp::edited_text_area` reads), and the shapes `Item::hit` was asked about, so that a test can hold a hit test to a count; and
//! what the tests ask of the editing state without reaching private state.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use diacraft_engine::doc::Document;
use diacraft_engine::draw::pen::Tool as PenTool;
use egui::{Galley, Rect};

use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::scene::{Item, Items, Kind, Members, Scene};

/// Each text block drawn, with the layout of the text the box drew in it: a test may hold more than one window, and a window's box reads its
/// own by the layout it keeps. An entry goes once its layout is gone, or when its layout is drawn again.
static DRAWN: Mutex<Vec<(Weak<Galley>, Rect)>> = Mutex::new(Vec::new());

thread_local! {
    static HIT_ASKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PHASE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl DiacraftApp {
    /// The guide selected on the page on view, when exactly one is.
    pub fn selected_guide_id(&self) -> Option<u32> {
        self.ui.edit.guide()
    }

    /// Whether a drag with the pointer is on (a move, a resize, a join, a rubber band, or a tile from the Shapes window).
    pub fn edit_dragging(&self) -> bool {
        self.ui.edit.dragging()
    }

    /// Whether the pointer's scene is still being read ahead, a share in each frame.
    pub fn scene_reading(&self) -> bool {
        self.is_reading_scene() && !self.is_modal_open()
    }

    /// How many members of groups the pointer's scene holds.
    pub fn scene_members_held(&self) -> usize {
        self.ui.edit.scene().map_or(0, |scene| scene.members.len())
    }

    /// The drawing tool used last, which the Drawing Tools button shows (`None` before one has been).
    pub fn last_drawing_tool(&self) -> Option<PenTool> {
        self.ui.edit.last_pen
    }
}

impl Item {
    /// Whether the whole shape lies inside the box `lo` to `hi`.
    pub fn inside(&self, lo: P, hi: P) -> bool {
        box_inside(self.bounds, (lo, hi))
    }
}

impl Scene {
    /// The scene the window makes of the page after `before`, with nothing read ahead.
    pub fn begun(before: Option<&Scene>, doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::begin(before, doc, page, revision)
    }

    /// Reads ahead for `time`, `p` under the pointer. → whether nothing is left.
    pub fn read_for(&mut self, p: P, time: std::time::Duration) -> bool {
        let started = std::time::Instant::now();
        self.read_ahead(p, &mut |_| started.elapsed() < time)
    }

    /// The front-most shape that is not a connector at `p`: what a connector can be glued to (a layer whose Glue box is clear lets none glue to its shapes). Its outline first, filled
    /// or not, then its text blocks.
    pub fn hit_target(&self, p: P, tol: f64) -> Option<&Item> {
        self.covering_where(p, tol, |item| item.kind != Kind::Connector && !self.standing(item.id).no_glue)
    }

    /// The `ID`s of the shapes wholly inside the box `lo` to `hi`, in the page's order.
    pub fn inside(&self, lo: P, hi: P) -> Vec<u32> {
        self.items.iter().filter(|item| self.selectable(item.id) && item.inside(lo, hi)).map(|item| item.id).collect()
    }
}

impl std::ops::Index<usize> for Items {
    type Output = Item;

    /// The shape at place `at` among those read.
    #[expect(clippy::expect_used, reason = "a test that asks for a shape that was not read fails there")]
    fn index(&self, at: usize) -> &Item {
        self.iter().nth(at).expect("as many shapes were read")
    }
}

impl std::ops::Index<usize> for Members {
    type Output = Item;

    /// The member at place `at` among those read.
    #[expect(clippy::expect_used, reason = "a test that asks for a shape that was not read fails there")]
    fn index(&self, at: usize) -> &Item {
        self.iter().nth(at).expect("as many members were read")
    }
}

impl PartialEq for Items {
    fn eq(&self, other: &Items) -> bool {
        self.iter().eq(other.iter())
    }
}

impl PartialEq for Members {
    fn eq(&self, other: &Members) -> bool {
        self.iter().eq(other.iter())
    }
}

impl<'a> IntoIterator for &'a Members {
    type Item = &'a Item;
    type IntoIter = Box<dyn DoubleEndedIterator<Item = &'a Item> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

/// Whether the box `inner` lies wholly inside the box `outer`.
pub fn box_inside(inner: (P, P), outer: (P, P)) -> bool {
    inner.0.0 >= outer.0.0 && inner.0.1 >= outer.0.1 && inner.1.0 <= outer.1.0 && inner.1.1 <= outer.1.1
}

/// Keeps `block`, the shape's text block the open box drew `galley` in.
pub(crate) fn text_block_drawn(galley: &Arc<Galley>, block: Rect) {
    let this = Arc::downgrade(galley);
    let mut drawn = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    drawn.retain(|(laid_out, _)| laid_out.strong_count() > 0 && !Weak::ptr_eq(laid_out, &this));
    drawn.push((this, block));
}

/// The text block `galley` was last drawn in.
pub(crate) fn text_block_of(galley: &Arc<Galley>) -> Option<Rect> {
    let this = Arc::downgrade(galley);
    let drawn = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    drawn.iter().find(|(laid_out, _)| Weak::ptr_eq(laid_out, &this)).map(|(_, block)| *block)
}

/// Counts a reading of the lines between a flowchart's phases.
pub(crate) fn phases_described() {
    PHASE_READS.with(|c| c.set(c.get().saturating_add(1)));
}

/// How many times the lines between a flowchart's phases were read, on this thread.
pub fn phase_reads() -> usize {
    PHASE_READS.with(std::cell::Cell::get)
}

/// Starts [`phase_reads`] again.
pub fn reset_phase_reads() {
    PHASE_READS.with(|c| c.set(0));
}

/// Counts a shape `Item::hit` was asked about.
pub(crate) fn hit_asked() {
    HIT_ASKS.with(|c| c.set(c.get() + 1));
}

/// Sets the count back to zero.
#[cfg(test)]
pub(crate) fn reset_hit_asks() {
    HIT_ASKS.with(|c| c.set(0));
}

/// How many shapes `Item::hit` was asked about.
#[cfg(test)]
pub(crate) fn hit_asks() -> usize {
    HIT_ASKS.with(std::cell::Cell::get)
}
