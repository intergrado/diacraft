//! Several views of one drawing in the window: the set of views, the one in front, and the commands that open, show and close them.
//!
//! The view in front keeps its state where the window always had it, in the fields of [`UiState`](crate::state::UiState) that [`ParkedView`] repeats (the page and the zoom of each page, the
//! drawing area, the page tab last scrolled to, what the last frame drew, the picture and the editing state). Every other view is parked in a `ParkedView`, and making a view
//! active swaps the two, so that nothing that reads the active view has to know there is more than one (`switch.rs`). The tool, the Format Painter and what the pages are read
//! with belong to the window and move to the view that comes to the front ([`crate::edit::EditState::hand_over`]). The drawing and its undo steps are every view's, and the five boxes of
//! View are each view's own (`boxes.rs`). A master of the drawing that is edited in a window of its own is one more view, of another document (`documents.rs`). The other drawings of the
//! window have views of their own (`state/drawings.rs`), whose ids come from the same count.

mod all_tabs;
mod boxes;
mod documents;
mod group_view;
mod menu;
mod names;
mod parked_view;
mod switch;
mod tab_drag;
mod tab_keys;
mod tab_menu;
mod tabs;
mod tiles;

pub(crate) use boxes::ViewBoxes;
pub(crate) use documents::{ViewDocument, master_title, title_as_read};
pub(crate) use group_view::{ShownGroup, fit_of, suffix_of_group};
pub(crate) use names::fit as cut_name;
pub(crate) use parked_view::ParkedView;
pub(crate) use switch::ring_step;
pub(crate) use tab_drag::TabDrag;
pub(crate) use tiles::Tiles;

use std::sync::Arc;

use diacraft_i18n::filled;
use egui::Rect;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::picture::{PictureSource, Pictures};
use crate::canvas::view::{Fit, View};
use crate::sheet::KeptTabs;
use crate::state::UiState;
use documents::DrawnFrom;

/// The most views one drawing has.
pub(crate) const MOST_VIEWS: usize = 8;

/// The most pixels the images of the views that are not shown hold together: 24 million, 96 MB. The view hidden longest loses its image first.
const HIDDEN_PIXELS: u64 = 24_000_000;

/// What a program's close of the drawing's only view says. A person's closes the drawing with it (`close_window_of_person`).
pub(crate) const ONLY_VIEW: &str = "This is the drawing's only window, and it stays open. window.closeDrawing closes the drawing with it.";

/// A view in the set.
struct Entry {
    id: ViewId,
    /// The number after the colon in its name: the windows of the pages are numbered from 1 with no gap, in the order in which they opened. 0 for a view of a group and for one of a master, which are
    /// named after these.
    number: u32,
    /// The group whose members it shows alone; `None` for a window of the page (`group_view.rs`).
    group: Option<ShownGroup>,
    /// The document that it shows: the drawing, or a master in its own window (`documents.rs`).
    document: ViewDocument,
    /// Its state while it is not in front; `None` for the view in front, whose state is the window's.
    parked: Option<Box<ParkedView>>,
    /// When it went to the back, by the window's count (`Drawings::next_stamp`): the one hidden longest loses its image first.
    hidden_at: u64,
}

/// The views of the drawing the window shows. There is always at least one, with no drawing open too.
pub(crate) struct DrawingViews {
    /// The views in the order they were opened.
    entries: Vec<Entry>,
    /// The ids from the back to the front: the last is the view in front.
    stack: Vec<ViewId>,
    /// Where the drawers of every view's pictures come from.
    source: Arc<PictureSource>,
    /// The view whose state is in the window's fields for a moment (`tiles/lend.rs`): the state of the view in front is kept in its entry meanwhile.
    lent: Option<ViewId>,
    /// The documents as the windows were last drawn from them, while a master is open (`documents/on_view.rs`).
    drawn_from: Vec<DrawnFrom>,
    /// The ShapeSheet windows of the documents that are not in front (`documents/sheets.rs`).
    sheets: Vec<(ViewDocument, KeptTabs)>,
}

/// Which view: counted from 1 in the run over all drawings of the window, and never given to a second view.
pub(crate) type ViewId = u32;

impl DrawingViews {
    /// One view, the window's first, in front, with pictures drawn on worker threads in the machine's faces until the window is given another source.
    pub(crate) fn new() -> DrawingViews {
        DrawingViews::with_first(1, Arc::new(PictureSource::system()))
    }

    /// One view, in front, with the id `id`, whose pictures' drawers come from `source`.
    pub(crate) fn with_first(id: ViewId, source: Arc<PictureSource>) -> DrawingViews {
        let first = Entry { id, number: 1, group: None, document: ViewDocument::Drawing, parked: None, hidden_at: 0 };
        DrawingViews { entries: vec![first], stack: vec![id], source, lent: None, drawn_from: Vec::new(), sheets: Vec::new() }
    }

    /// Where the drawers of every view's pictures come from.
    pub(crate) fn source(&self) -> Arc<PictureSource> {
        Arc::clone(&self.source)
    }

    /// Gives the views the source their pictures' drawers come from.
    pub(crate) fn set_source(&mut self, source: Arc<PictureSource>) {
        self.source = source;
    }

    /// How many windows of the drawing there are, those of its groups among them. The windows of masters are counted apart.
    pub(crate) fn count(&self) -> usize {
        self.entries.iter().filter(|entry| !entry.document.is_master()).count()
    }

    /// Whether the drawing has several views of its pages, so that each is named with a number. A view of a group is named after the group, and one of a master after the master.
    pub(crate) fn several(&self) -> bool {
        self.entries.iter().filter(|entry| is_of_the_pages(entry)).count() > 1
    }

    /// The view whose state is in the window's fields: the one in front, or one lent to them to be painted.
    pub(crate) fn held(&self) -> ViewId {
        self.lent.unwrap_or_else(|| self.active())
    }

    /// The view in front.
    pub(crate) fn active(&self) -> ViewId {
        self.stack.last().copied().unwrap_or(1)
    }

    /// The ids in the order the views were opened, those of the masters' windows last.
    pub(crate) fn ids(&self) -> impl Iterator<Item = ViewId> + '_ {
        self.entries.iter().map(|e| e.id)
    }

    /// Whether a view has this id.
    pub(crate) fn contains(&self, id: ViewId) -> bool {
        self.entries.iter().any(|e| e.id == id)
    }

    /// The view whose boxes the file keeps: the window of the page with the lowest number after the colon. `None` while only windows of groups and of masters are open.
    pub(crate) fn first(&self) -> Option<ViewId> {
        self.entries.iter().filter(|e| is_of_the_pages(e)).min_by_key(|e| e.number).map(|e| e.id)
    }

    /// The boxes of the view `id`: those in the window's fields `ui` for the view that is in them, and the ones kept for another.
    pub(crate) fn boxes_of(&self, id: ViewId, ui: &UiState) -> ViewBoxes {
        if id == self.held() {
            return ViewBoxes::of(ui);
        }
        // While a view is lent to the fields, its place holds the state of the view in front.
        let place = match self.lent {
            Some(lent) if id == self.active() => lent,
            _ => id,
        };
        let kept = self.entries.iter().find(|e| e.id == place).and_then(|e| e.parked.as_ref());
        kept.map_or_else(|| ViewBoxes::of(ui), |parked| parked.boxes())
    }

    /// The number a view has after the colon of its name.
    pub(crate) fn number(&self, id: ViewId) -> Option<u32> {
        self.entries.iter().find(|e| e.id == id).map(|e| e.number)
    }

    /// When the view went to the back, by the window's count: 0 for one that was never in front.
    fn hidden_at(&self, id: ViewId) -> u64 {
        self.entries.iter().find(|e| e.id == id).map_or(0, |e| e.hidden_at)
    }

    /// Takes the state kept in the place of the view `id`.
    fn take_parked(&mut self, id: ViewId) -> Option<Box<ParkedView>> {
        self.entries.iter_mut().find(|e| e.id == id)?.parked.take()
    }

    /// Keeps a state in the place of the view `id`, which holds none.
    fn put_parked(&mut self, id: ViewId, parked: Box<ParkedView>) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.parked = Some(parked);
        }
    }

    /// What follows the name of the view with the number `number`: the colon and the number, or nothing while the drawing has one view.
    pub(crate) fn suffix(&self, number: u32) -> String {
        names::suffix(number, self.several())
    }

    /// Adds a view whose state is `parked`, at the back, with the next number and the id that `next_id` gives. → its id, or `None` when the drawing has the most views.
    fn add(&mut self, parked: ParkedView, next_id: impl FnOnce() -> Option<ViewId>) -> Option<ViewId> {
        if self.count() >= MOST_VIEWS {
            return None;
        }
        let taken: Vec<u32> = self.entries.iter().map(|e| e.number).collect();
        let number = names::lowest_free_number(&taken)?;
        let id = next_id()?;
        // The windows of masters stand after it.
        let place = self.entries.iter().position(|entry| entry.document.is_master()).unwrap_or(self.entries.len());
        let entry = Entry { id, number, group: None, document: ViewDocument::Drawing, parked: Some(Box::new(parked)), hidden_at: 0 };
        self.entries.insert(place, entry);
        self.stack.insert(0, id);
        Some(id)
    }

    /// Takes the view out of the set, and closes the gap it leaves in the numbers of the windows of the pages. The id of a view never changes. → the entry.
    fn remove(&mut self, id: ViewId) -> Option<Entry> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        self.stack.retain(|s| *s != id);
        let entry = self.entries.remove(at);
        let mut pages: Vec<&mut Entry> = self.entries.iter_mut().filter(|e| is_of_the_pages(e)).collect();
        pages.sort_unstable_by_key(|e| e.number);
        for (number, page) in (1..).zip(pages) {
            page.number = number;
        }
        Some(entry)
    }

    /// The view of the same document that was in front before the one in front, if there is one: the view that comes to the front when the active one closes.
    fn behind(&self) -> Option<ViewId> {
        let shown = self.document_of(self.active());
        self.stack.iter().rev().skip(1).copied().find(|id| self.document_of(*id) == shown)
    }

    /// The pictures of the views that are not in front, each with when it went to the back.
    pub(crate) fn hidden_pictures(&mut self) -> impl Iterator<Item = (u64, &mut Pictures)> {
        self.entries.iter_mut().filter_map(|e| e.parked.as_mut().map(|parked| (e.hidden_at, &mut parked.pictures)))
    }

    /// Moves the middle of the views of `document` that are not in front by `(dx, dy)` paper inches on `page`, whose drawing Auto Size carried as sheets came or went at its left or its
    /// bottom. The box that a view of a group is fitted to goes with its members.
    pub(crate) fn carry_views_of(&mut self, (document, page): (ViewDocument, u32), (dx, dy): (f64, f64)) {
        for entry in self.entries.iter_mut().filter(|entry| entry.document == document) {
            if let Some(group) = entry.group.as_mut().filter(|group| group.page() == page) {
                *group = group.carried((dx, dy));
            }
            let Some(parked) = entry.parked.as_mut() else { continue };
            if let Some(view) = parked.views.get_mut(&page) {
                view.center = (view.center.0 + dx, view.center.1 + dy);
            }
        }
    }

    /// The view of `page` that a view not in front keeps, to be changed in place.
    pub(crate) fn parked_view_mut(&mut self, id: ViewId, page: u32) -> Option<&mut View> {
        self.entries.iter_mut().find(|e| e.id == id)?.parked.as_mut()?.views.get_mut(&page)
    }

    /// Closes every view but the one in front, which is the only one of the drawing that replaces the old one, and numbers it 1 again.
    pub(crate) fn close_all_but_active(&mut self) {
        let active = self.active();
        self.entries.retain(|e| e.id == active);
        self.stack.retain(|s| *s == active);
        if let Some(entry) = self.entries.first_mut() {
            (entry.number, entry.group, entry.document) = (1, None, ViewDocument::Drawing);
        }
    }
}

impl DiacraftApp {
    /// The name the window `id` shows, of whichever drawing: the drawing's name, the folder that tells it apart from another of its name, and with several views a colon
    /// and the view's number, with the star of a drawing that has changes that are not saved (`plan.vsdx:2`). `None` for a view that is not there.
    pub(crate) fn view_title(&self, id: ViewId) -> Option<String> {
        self.view_title_parts(id).map(|(name, suffix)| format!("{name}{suffix}"))
    }

    /// The name of the window `id` in two parts: the drawing's name with the star of a drawing that has changes that are not saved, and the folder and number after it
    /// (nothing for a name that needs neither). A name that is too long for its room is cut in the first part and never through the second.
    pub(crate) fn view_title_parts(&self, id: ViewId) -> Option<(String, String)> {
        let window = self.window_names().into_iter().find(|window| window.tab.view == id)?;
        let star = if window.unsaved { "*" } else { "" };
        Some((format!("{star}{}", window.name), window.suffix))
    }

    /// The view of `page` that the window `id` keeps, in front or not, to be changed in place.
    pub(crate) fn saved_page_view(&mut self, id: ViewId, page: u32) -> Option<&mut View> {
        if id == self.ui.drawing_views.active() { self.ui.views.get_mut(&page) } else { self.ui.drawing_views.parked_view_mut(id, page) }
    }

    /// The name of the view in front for the program window's title: the title of the view, or the drawing's name as it has been with one view.
    pub(crate) fn active_view_title(&self) -> String {
        self.view_title(self.ui.drawing_views.active()).unwrap_or_else(|| self.display_name())
    }

    /// The window's `views` for `window.state`: the arrangement, the view in front and each view with its name, page, zoom and, if it is shown, its place.
    pub(crate) fn views_state(&self) -> Value {
        let views = &self.ui.drawing_views;
        let active = views.active();
        let drawing = self.drawings.held_number();
        let list: Vec<Value> = views
            .entries
            .iter()
            .map(|entry| {
                let tile = self.tile_area(entry.id);
                let shown = entry.id == active || tile.is_some();
                let boxes = views.boxes_of(entry.id, &self.ui);
                let (page, zoom, rect) = match &entry.parked {
                    Some(parked) => (parked.page, self.parked_zoom(entry, parked, tile.or_else(|| self.drawing_area_with(boxes.rulers))), tile),
                    None => (self.ui.page, self.shown_view().map(|(view, _)| view.zoom), self.ui.canvas_rect),
                };
                json!({
                    "view": entry.id,
                    "drawing": drawing,
                    "title": self.view_title(entry.id),
                    "number": entry.number,
                    "document": if entry.group.is_some() { "group".to_owned() } else { entry.document.to_string() },
                    "group": self.group_state(entry.group),
                    "page": page,
                    "zoomPercent": zoom.map(|z| (z * 1000.0).round() / 10.0),
                    "shown": shown,
                    "rect": rect.map(|r| json!([r.min.x, r.min.y, r.width(), r.height()])),
                    "grid": boxes.grid,
                    "rulers": boxes.rulers,
                    "guides": boxes.guides,
                    "connectionPoints": boxes.connection_points,
                    "pageBreaks": boxes.page_breaks,
                })
            })
            .collect();
        json!({"arrangement": self.arrangement(), "active": active, "list": list})
    }

    /// The zoom a view that is not in front shows its page at, as the frame after this one draws it: its own view of the page, or, for a view made by Fit, the page fitted to the
    /// drawing area `area` (`shown_view` does the same for the view in front): that of its tile, and else the area as it is now, which every view of the tabs has.
    fn parked_zoom(&self, entry: &Entry, parked: &ParkedView, area: Option<Rect>) -> Option<f64> {
        let page = parked.page?;
        let size = self.page_read_of(entry.document, page)?.settings.size;
        let view = match parked.views.get(&page).copied() {
            Some(view) if view.fit == Fit::None => view,
            kept => group_view::view_in(entry.group, area?, size, kept),
        };
        Some(view.zoom)
    }

    /// Whether the command `id` of the views can run now, and if not why.
    pub(crate) fn view_command_enabled(&self, id: &str) -> Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        let count = self.ui.drawing_views.count();
        let of_a_master = self.ui.drawing_views.shows_a_master();
        match id {
            "window.newView" if of_a_master => Err(documents::ONE_WINDOW.to_owned()),
            "window.newView" if count >= MOST_VIEWS => Err(too_many()),
            // These go over the windows of every drawing.
            "window.nextView" | "window.previousView" if count < 2 && self.all_tabs().len() < 2 => Err("the drawing has one window".to_owned()),
            "window.closeView" if of_a_master => Err(documents::CLOSED_BY_ITS_OWN.to_owned()),
            "window.closeView" if count < 2 => Err(ONLY_VIEW.to_owned()),
            _ => Ok(()),
        }
    }

    /// Gives the pictures of every view the drawers `source` makes: the view in front now, and the views opened later.
    pub(crate) fn set_picture_source(&mut self, source: PictureSource) {
        let source = Arc::new(source);
        self.ui.pictures = Pictures::from_source(Arc::clone(&source));
        self.ui.drawing_views.set_source(source);
    }

    /// Lets go of the images of the views that are not shown, of every drawing of the window, until together they hold at most [`HIDDEN_PIXELS`] pixels: the view hidden longest loses
    /// its image first.
    pub(crate) fn trim_hidden_images(&mut self) {
        let mut hidden: Vec<(u64, &mut Pictures)> = self.ui.drawing_views.hidden_pictures().chain(self.drawings.hidden_pictures()).collect();
        let held: Vec<(u64, u64)> = hidden.iter().map(|(at, pictures)| (*at, pictures.image_pixels())).collect();
        for place in images_to_drop(&held, HIDDEN_PIXELS) {
            if let Some((_, pictures)) = hidden.get_mut(place) {
                pictures.drop_image();
            }
        }
    }

    /// Another drawing replaced the one the window showed: every view but the one in front is closed. The masters of the stencils that stayed open have a window each, as new ones.
    pub(crate) fn close_other_views(&mut self) {
        self.follow_documents();
        self.ui.drawing_views.close_all_but_active();
        self.ui.pictures.show_group(None);
        self.follow_documents();
    }
}

impl Default for DrawingViews {
    fn default() -> DrawingViews {
        DrawingViews::new()
    }
}

/// Whether the window shows the pages of the drawing, and neither a group alone nor a master.
fn is_of_the_pages(entry: &Entry) -> bool {
    entry.group.is_none() && !entry.document.is_master()
}

/// Which of the images of the views that are not shown to let go of, so that the rest hold at most `budget` pixels together: `hidden` is, for each view, when it went to the back
/// (a count that grows) and the pixels its image holds. The image of the view hidden longest goes first, and then the next, until the rest fit. → the places in `hidden` of the images
/// to let go, oldest first.
fn images_to_drop(hidden: &[(u64, u64)], budget: u64) -> Vec<usize> {
    // 128 bits hold the sum of any number of 64-bit counts the window can have (at most `MOST_VIEWS` views of each drawing), so the sum never wraps and never saturates.
    let mut total = hidden.iter().fold(0_u128, |sum, (_, pixels)| sum.saturating_add(u128::from(*pixels)));
    let mut oldest_first: Vec<usize> = (0..hidden.len()).collect();
    oldest_first.sort_by_key(|place| hidden.get(*place).map_or(0, |(at, _)| *at));
    let mut dropped = Vec::new();
    for place in oldest_first {
        if total <= u128::from(budget) {
            break;
        }
        total = total.saturating_sub(u128::from(hidden.get(place).map_or(0, |(_, pixels)| *pixels)));
        dropped.push(place);
    }
    dropped
}

/// What the commands say when they refuse.
pub(crate) fn too_many() -> String {
    let words = diacraft_engine::said!("{most} windows of this drawing are open, and that is the most: close one first.");
    filled(words, &[("most", &MOST_VIEWS.to_string())])
}

/// What `window.showView` and `window.closeView` say of a view that is not there.
pub(crate) fn no_such_view(id: u64) -> String {
    format!("No window {id} is open: the window's state lists them under views.")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/drawing_views/tests.rs"]
mod tests;
