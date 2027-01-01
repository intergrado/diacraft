//! The set of the open drawings: who is in front, who is parked, and the numbers the window gives, each of them once in a run.

use std::path::Path;

use diacraft_engine::Session;
use egui::{Pos2, Rect};

use super::close::CloseOthers;
use super::id::{Counter, DrawingId};
use super::order::Order;
use super::parked_drawing::ParkedDrawing;
use crate::canvas::picture::Pictures;
use crate::edit::keyboard::keyboard_menu::MenuAgain;
use crate::window::drawing_views::{TabDrag, Tiles, ViewId};

use crate::files::recovery::DrawingCopy;

/// The open drawings of the window. There is always at least one, with no document open too.
pub(crate) struct Drawings {
    order: Order,
    ids: Counter,
    /// Every drawing but the one whose state is in the window's fields.
    parked: Vec<(DrawingId, ParkedDrawing)>,
    /// The parked drawing that is in the window's fields for a moment (`DiacraftApp::in_drawing`): the one in front is parked in its place meanwhile.
    visited: Option<DrawingId>,
    /// The number in the name of the drawing in the window's fields: `Drawing1`, `Drawing2`...
    pub(super) number: u32,
    /// The highest number of a name given.
    numbered: u32,
    /// The generation given last (`UiState::generation`). The first drawing has 0.
    generation: u64,
    /// The id of a view given last. The first view has 1.
    view: ViewId,
    /// How many times a view or a drawing went to the back.
    stamp: u64,
    /// The copy that a drawing could not take, once the person was told: whose it is, and that session's count of copies.
    refused_copy: Option<(DrawingId, u64)>,
    /// The window whose tab the row brought into view last.
    scrolled_to: Option<ViewId>,
    /// Where the row of tabs was drawn in the last frame.
    row_rect: Option<Rect>,
    /// A press on a tab that may move its drawing.
    pub(crate) tab_drag: Option<TabDrag>,
    /// The menu of a tab that a second right click, or the keyboard, asked for.
    pub(crate) tab_menu: Option<MenuAgain>,
    /// The drawings that Close Others has yet to close.
    pub(crate) close_others: Option<CloseOthers>,
    /// How the windows of the drawings stand together, when they do (View, Window, Arrange All).
    pub(crate) tiles: Tiles,
}

impl Drawings {
    /// The set of a window that starts with one drawing, numbered 1 when a document is open in it.
    pub(crate) fn new(open: bool) -> Drawings {
        let number = u32::from(open);
        let (mut order, mut ids) = (Order::default(), Counter::default());
        if let Some(first) = ids.next_id() {
            order.add(first);
        }
        Drawings {
            order,
            ids,
            parked: Vec::new(),
            visited: None,
            number,
            numbered: number,
            generation: 0,
            view: 1,
            stamp: 0,
            refused_copy: None,
            scrolled_to: None,
            row_rect: None,
            tab_drag: None,
            tab_menu: None,
            close_others: None,
            tiles: Tiles::default(),
        }
    }

    /// The drawing in front. It stays that while another is in the window's fields for a moment.
    pub(crate) fn front(&self) -> Option<DrawingId> {
        self.order.front()
    }

    /// The drawing whose state is in the window's fields.
    pub(crate) fn held(&self) -> Option<DrawingId> {
        self.visited.or_else(|| self.front())
    }

    /// The number of the drawing whose state is in the window's fields, as the window's state names it.
    pub(crate) fn held_number(&self) -> Option<u32> {
        self.held().map(|id| id.0.get())
    }

    /// The open drawing that the window's state lists under `number`, or `None` when no drawing has it.
    pub(crate) fn open_with(&self, number: u64) -> Option<DrawingId> {
        self.order.ids().iter().copied().find(|id| u64::from(id.0.get()) == number)
    }

    /// The numbers of the open drawings, in the order of the row, as the window's state lists them.
    pub(crate) fn open_numbers(&self) -> impl Iterator<Item = u32> {
        self.order.ids().iter().map(|id| id.0.get())
    }

    /// The number in the name of the drawing in the window's fields.
    pub(crate) fn number(&self) -> u32 {
        self.number
    }

    /// The drawings in the order of the row.
    pub(super) fn order(&self) -> &Order {
        &self.order
    }

    pub(super) fn order_mut(&mut self) -> &mut Order {
        &mut self.order
    }

    /// The open drawings in the order of the row.
    pub(crate) fn row(&self) -> &[DrawingId] {
        self.order.ids()
    }

    /// The state of the drawing `id`, when it is not in the window's fields.
    pub(crate) fn parked(&self, id: DrawingId) -> Option<&ParkedDrawing> {
        let place = self.place_of(id)?;
        self.parked.iter().find(|(at, _)| *at == place).map(|(_, parked)| parked)
    }

    /// [`Drawings::parked`], to change what is kept of the drawing.
    pub(crate) fn parked_mut(&mut self, id: DrawingId) -> Option<&mut ParkedDrawing> {
        let place = self.place_of(id)?;
        self.parked.iter_mut().find(|(at, _)| *at == place).map(|(_, parked)| parked)
    }

    /// Whose place holds the state of the drawing `id`: `None` when it is in the window's fields.
    fn place_of(&self, id: DrawingId) -> Option<DrawingId> {
        // While a drawing is in the window's fields for a moment, its place holds the one in front.
        match self.visited {
            Some(visited) if visited == id => None,
            Some(visited) if self.front() == Some(id) => Some(visited),
            _ => Some(id),
        }
    }

    /// The sessions of all drawings but the one in the window's fields.
    pub(super) fn other_sessions(&self) -> impl Iterator<Item = &Session> {
        self.parked.iter().map(|(_, parked)| &parked.session)
    }

    /// The sessions of all drawings but the one in the window's fields, to change a setting of the person's.
    pub(crate) fn other_sessions_mut(&mut self) -> impl Iterator<Item = &mut Session> {
        self.parked.iter_mut().map(|(_, parked)| &mut parked.session)
    }

    /// Takes the state out of the place of `id`.
    pub(super) fn take(&mut self, id: DrawingId) -> Option<ParkedDrawing> {
        let at = self.parked.iter().position(|(place, _)| *place == id)?;
        Some(self.parked.swap_remove(at).1)
    }

    /// Puts a state in the place of `id`, which is empty.
    pub(super) fn park(&mut self, id: DrawingId, parked: ParkedDrawing) {
        self.parked.push((id, parked));
    }

    pub(super) fn visited(&self) -> Option<DrawingId> {
        self.visited
    }

    pub(super) fn set_visited(&mut self, id: Option<DrawingId>) {
        self.visited = id;
    }

    /// The number of a new drawing, or `None` once every number has been given.
    pub(super) fn next_id(&mut self) -> Option<DrawingId> {
        self.ids.next_id()
    }

    /// The generation of a drawing that takes the place of another or is opened beside it: no two drawings of a run have the same, so what was kept for one
    /// is never found for another.
    pub(crate) fn next_generation(&mut self) -> u64 {
        // 64 bits hold more drawings than a run can open.
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    /// The id of a new view, of whichever drawing, or `None` once every id has been given.
    pub(crate) fn next_view(&mut self) -> Option<ViewId> {
        self.view = self.view.checked_add(1)?;
        Some(self.view)
    }

    /// The number in the name of the next unnamed drawing.
    pub(super) fn next_number(&mut self) -> u32 {
        self.numbered = self.numbered.saturating_add(1);
        self.numbered
    }

    /// The drawing in the window's fields is a new unnamed one: it is the next in the count that names it ("Drawing2").
    pub(crate) fn number_another(&mut self) {
        self.number = self.next_number();
    }

    /// The drawing that was opened last, in the window's fields, is named after its file and shows no number: the next unnamed one takes it.
    pub(crate) fn give_number_back(&mut self) {
        if self.number == self.numbered {
            self.numbered = self.numbered.saturating_sub(1);
            self.number = 0;
        }
    }

    /// The count of a view or a drawing that goes to the back now: the lowest count is hidden longest.
    pub(crate) fn next_stamp(&mut self) -> u64 {
        self.stamp = self.stamp.saturating_add(1);
        self.stamp
    }

    /// Whether the person was not told yet that the copy `serial` of `from` could not be taken. It is said once for each copy, and not at every switch.
    pub(super) fn is_new_refusal(&mut self, from: DrawingId, serial: u64) -> bool {
        self.refused_copy.replace((from, serial)) != Some((from, serial))
    }

    /// The pictures of every view of the drawings behind, each with when it was hidden. The drawing in front is not among them while its state is parked for a moment.
    pub(crate) fn hidden_pictures(&mut self) -> impl Iterator<Item = (u64, &mut Pictures)> {
        let visited = self.visited;
        self.parked.iter_mut().filter(move |(id, _)| Some(*id) != visited).flat_map(|(_, parked)| parked.hidden_pictures())
    }

    /// Whether the row has yet to bring the tab of the window `view` into view, which it does once.
    pub(crate) fn scroll_to(&mut self, view: ViewId) -> bool {
        self.scrolled_to.replace(view) != Some(view)
    }

    /// Says where the row of tabs was drawn, or that it was not.
    pub(crate) fn set_row_rect(&mut self, rect: Option<Rect>) {
        self.row_rect = rect;
    }

    /// Where the row of tabs was drawn; `None` when it was not.
    pub(crate) fn row_rect(&self) -> Option<Rect> {
        self.row_rect
    }

    /// Whether `point` is on the row of tabs.
    pub(crate) fn row_holds(&self, point: Pos2) -> bool {
        self.row_rect.is_some_and(|rect| rect.contains(point))
    }

    /// Whether a parked drawing has changes that are not saved: its own, or those of a master window or a stencil of it.
    pub(crate) fn has_unsaved_behind(&self) -> bool {
        self.parked.iter().any(|(_, parked)| parked.unsaved_work().any())
    }

    /// Whether a close of the drawing `id` has something to ask about it. `false` for the drawing in the window's fields, and for one that is not open.
    pub(super) fn asks_behind(&self, id: DrawingId) -> bool {
        self.parked(id).is_some_and(|parked| parked.unsaved_work().next_question().is_some())
    }

    /// Whether a parked drawing is the file at `path`.
    pub(super) fn uses_drawing_file(&self, path: &Path) -> bool {
        self.parked.iter().any(|(_, parked)| parked.session.drawing_path() == Some(path))
    }

    /// Whether a parked drawing has the stencil file at `path` open.
    pub(super) fn uses_stencil_file(&self, path: &Path) -> bool {
        self.parked.iter().any(|(_, parked)| parked.ui.stencils.files.iter().any(|(_, file, _)| file == path))
    }

    /// Whether more than one drawing is open.
    pub(crate) fn are_several(&self) -> bool {
        self.order.len() > 1
    }

    /// Forgets the Don't Save answers given about the parked drawings.
    pub(crate) fn forget_close_answers(&mut self) {
        for (_, parked) in &mut self.parked {
            parked.forget_close_answers();
        }
    }

    /// The recovery copies of the parked drawings and of their stencils.
    pub(crate) fn recovery_copies(&mut self) -> impl Iterator<Item = &mut DrawingCopy> {
        self.parked.iter_mut().flat_map(|(_, parked)| parked.recovery_copies())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/set/tests.rs"]
mod tests;
