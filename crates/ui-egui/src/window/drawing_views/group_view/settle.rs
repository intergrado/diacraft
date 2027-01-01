//! What becomes of the windows of groups after a command: one whose group is gone closes, and one that was led to another page gives way to the window of the page.

use diacraft_engine::doc::Owner;

use super::ViewId;
use crate::app::DiacraftApp;
use crate::window::drawing_views::{MOST_VIEWS, ParkedView, ViewBoxes, too_many};

impl DiacraftApp {
    /// Runs once a command has ended, whatever it did: the windows of the drawing's groups follow it. Nothing is done with no such window open.
    pub(crate) fn settle_group_windows(&mut self) {
        if self.ui.drawing_views.of_groups().next().is_none() || self.ui.drawing_views.lent.is_some() {
            return;
        }
        let doc = self.session.drawing_document();
        let gone: Vec<ViewId> =
            self.ui.drawing_views.of_groups().filter(|(_, group)| !doc.is_some_and(|doc| group.is_there(doc))).map(|(id, _)| id).collect();
        for id in gone {
            self.close_window_of_gone_group(id);
        }
        self.go_on_in_the_window_of_the_page();
    }

    /// Closes the window `id`, whose group is gone or is no group any more: with no question, for nothing is lost. The window that was in front before comes to the front, and the drawing's only
    /// window shows its page.
    fn close_window_of_gone_group(&mut self, id: ViewId) {
        let views = &self.ui.drawing_views;
        if views.count() < 2 {
            self.in_view(id, |app| app.show_the_page_here(id));
            return;
        }
        if id == views.active()
            && let Some(next) = views.behind()
        {
            self.make_active(next);
        }
        self.ui.drawing_views.remove(id);
        if self.drawings.tiles.is_on() {
            self.give_areas();
        }
    }

    /// The window `id`, whose state is in the window's fields, is a window of the page from now on, fitted to it.
    fn show_the_page_here(&mut self, id: ViewId) {
        let page = self.ui.drawing_views.group_of(id).map(|group| group.page());
        // Before it is a window of the page: it may be the only one, which takes what was set meanwhile.
        let boxes = self.boxes_of_a_window_of_the_page(ViewBoxes::of(&self.ui));
        self.ui.drawing_views.set_group(id, None);
        self.show_boxes(boxes);
        if let Some(page) = page {
            self.ui.views.remove(&page);
        }
        self.ui.pictures.show_group(None);
        // What the pointer and the snap read was of the group.
        self.edit_reset();
        if self.ui.drawing_views.shows_the_active_document()
            && let Some(page) = self.current_page()
        {
            self.ensure_scene(page);
        }
    }

    /// A command showed another page in the window of a group, which shows none but its own: the window of the page comes to the front and shows it, with what was selected there.
    fn go_on_in_the_window_of_the_page(&mut self) {
        let Some(group) = self.ui.drawing_views.shown_group() else { return };
        let Some(page) = self.ui.page.filter(|page| *page != group.page()) else { return };
        let there = self.ui.edit.selection_page() == Some(page);
        let selected = if there { self.ui.edit.selection().to_vec() } else { Vec::new() };
        self.ui.page = Some(group.page());
        if !self.show_the_window_of_the_page() {
            return;
        }
        self.ui.page = Some(page);
        if there {
            self.select(&selected);
        } else {
            self.ensure_scene(page);
        }
    }

    /// Brings the window of the page that was in front last to the front, when the one in front shows a group: a new one where there is none. → whether a window of the page is in front now.
    pub(crate) fn show_the_window_of_the_page(&mut self) -> bool {
        let Some(group) = self.ui.drawing_views.shown_group() else { return true };
        let page = group.page();
        let of_the_page = self.ui.drawing_views.of_the_page().or_else(|| self.add_window_of_the_page());
        let Some(view) = of_the_page else {
            self.set_notice(&diacraft_i18n::reason(&too_many()));
            return false;
        };
        self.make_active(view);
        if self.ui.page != Some(page) {
            self.ui.page = Some(page);
            self.ensure_scene(page);
        }
        if self.drawings.tiles.is_on() {
            self.give_areas();
        }
        true
    }

    /// The shapes `ids` of the page are to be shown: when they are beside the group in front, or the group itself is one of them, and none is in it, the window of the page comes to the front.
    pub(crate) fn show_where_they_are(&mut self, ids: &[u32]) {
        let Some(group) = self.ui.drawing_views.shown_group().filter(|_| self.ui.drawing_views.lent.is_none()) else { return };
        let there = self.session.document().is_some_and(|doc| ids.iter().any(|id| doc.find_shape(Owner::Page(group.page()), *id).is_some()));
        if there && self.of_those_in_the_group(ids).is_empty() {
            self.show_the_window_of_the_page();
        }
    }

    /// The shapes of `ids` that the window shows: those in the group on view, at any depth, and all of them in a window of the page.
    pub(crate) fn of_those_in_the_group(&self, ids: &[u32]) -> Vec<u32> {
        let (Some(group), Some(doc)) = (self.ui.drawing_views.shown_group(), self.session.document()) else { return ids.to_vec() };
        let path = |id: u32| doc.find_shape(Owner::Page(group.page()), id).map(|at| at.path);
        let Some(round) = path(group.id()) else { return Vec::new() };
        ids.iter().copied().filter(|id| path(*id).is_some_and(|at| at.len() > round.len() && at.starts_with(&round))).collect()
    }

    /// A window of the page that the group in front is on, at the back. → its id, `None` when the drawing has the most windows.
    pub(crate) fn add_window_of_the_page(&mut self) -> Option<ViewId> {
        if self.ui.drawing_views.count() >= MOST_VIEWS {
            return None;
        }
        let boxes = self.boxes_of_a_window_of_the_page(ViewBoxes::of(&self.ui));
        let views = &self.ui.drawing_views;
        let mut parked = ParkedView::opened_like(&self.ui, &views.source());
        parked.set_boxes(boxes);
        // The zoom of a group's window is the group's: the page is fitted anew.
        if let Some(group) = views.shown_group() {
            parked.views.remove(&group.page());
        }
        self.ui.drawing_views.add(parked, || self.drawings.next_view())
    }
}
