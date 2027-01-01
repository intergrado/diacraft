//! A window that shows the members of one group alone.
//!
//! **It is one more view of the drawing's page, seen through the group.** There is one drawing and one undo history, so what changes in one window has changed in the other, and no file holds
//! anything of it. The view's entry names the group ([`ShownGroup`]), and a few places ask for it: the pointer's scene and the snap read the group's members in the place of the page's
//! top-level shapes, the pictures draw them alone, the fit takes the box round them for the page, and the commands that work on shapes run inside the group (`shape.in_group`), so that what
//! they make becomes a member. With no such window open each of these does what it does for a page.

mod commands;
mod open;
mod settle;
mod shown_group;

pub(crate) use shown_group::ShownGroup;

use diacraft_engine::draw::inside::{InUse, Inside};
use diacraft_i18n::tc;
use egui::Rect;
use serde_json::{Value, json};

use super::names::lowest_free_number;
use super::{DrawingViews, ViewId};
use crate::app::DiacraftApp;
use crate::canvas::view::{Fit, View};

impl DrawingViews {
    /// The group that the window whose state is in the window's fields shows alone, `None` for a window of the page.
    pub(crate) fn shown_group(&self) -> Option<ShownGroup> {
        self.group_of(self.held())
    }

    /// The group that the window `id` shows alone.
    pub(crate) fn group_of(&self, id: ViewId) -> Option<ShownGroup> {
        self.entries.iter().find(|entry| entry.id == id)?.group
    }

    /// Has the window `id` show `group` alone, or the page. A window of a group has no number, and one that becomes a window of the page takes the lowest that is free.
    fn set_group(&mut self, id: ViewId, group: Option<ShownGroup>) {
        let taken: Vec<u32> = self.entries.iter().filter(|entry| entry.id != id).map(|entry| entry.number).collect();
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.group = group;
            entry.number = match group {
                Some(_) => 0,
                None if entry.number > 0 => entry.number,
                None => lowest_free_number(&taken).unwrap_or(1),
            };
        }
    }

    /// The windows that show a group alone, each with its group.
    fn of_groups(&self) -> impl Iterator<Item = (ViewId, ShownGroup)> + '_ {
        self.entries.iter().filter_map(|entry| Some((entry.id, entry.group?)))
    }

    /// The window of the page that was in front last.
    fn of_the_page(&self) -> Option<ViewId> {
        self.stack.iter().rev().copied().find(|id| self.group_of(*id).is_none() && !self.document_of(*id).is_master())
    }
}

impl DiacraftApp {
    /// The group of `page` that the window in the window's fields shows alone, by its `ID`; `None` in a window of the page.
    pub(crate) fn group_on_view(&self, page: u32) -> Option<u32> {
        self.ui.drawing_views.shown_group().filter(|group| group.page() == page).map(|group| group.id())
    }

    /// Whether the window shows a group of another page than `page`, which an Undo there does not take it to.
    pub(crate) fn shows_a_group_off(&self, page: u32) -> bool {
        self.ui.drawing_views.shown_group().is_some_and(|group| group.page() != page)
    }

    /// For as long as what this gives lives, the engine's questions about `page` on this thread are asked among the members of the group on view; `None` in a window of the page.
    pub(crate) fn inside_the_group(&self, page: u32) -> Option<InUse> {
        self.group_on_view(page).map(|group| Inside { page, group }.enter())
    }

    /// The view that shows the whole of what the window shows of `page`, whose size is `size`, in the drawing area `area`: the page, or the members of its group.
    pub(crate) fn whole_view(&self, page: u32, area: Rect, size: (f64, f64)) -> View {
        fit_of(self.ui.drawing_views.shown_group().filter(|group| group.page() == page), area, size, false)
    }

    /// The view of `page`, whose size is `size`, as the window held shows it in the drawing area `area`: the one it keeps, or that of its fit worked out again (`view_in`).
    pub(crate) fn view_of(&self, page: u32, area: Rect, size: (f64, f64)) -> View {
        let group = self.ui.drawing_views.shown_group().filter(|group| group.page() == page);
        view_in(group, area, size, self.ui.views.get(&page).copied())
    }

    /// The name of the group `shown`, as titles and menus say it.
    pub(crate) fn name_of_group(&self, shown: ShownGroup) -> String {
        shown.title(self.session.drawing_document())
    }

    /// What `window.state` says of the group a window shows: its `ID`, its page and its name.
    pub(super) fn group_state(&self, group: Option<ShownGroup>) -> Value {
        group.map_or(Value::Null, |group| json!({"id": group.id(), "page": group.page(), "name": self.name_of_group(group)}))
    }
}

/// The view that shows the whole of what a window shows in the drawing area `area`: the page of `size` inches, or the box round the members of `group`. With `width`, its width
/// alone is fitted (Page Width).
pub(crate) fn fit_of(group: Option<ShownGroup>, area: Rect, size: (f64, f64), width: bool) -> View {
    match (group, width) {
        (Some(group), false) => group.fit(area),
        (Some(group), true) => group.fit_width(area),
        (None, false) => View::fit_page(area, size),
        (None, true) => View::fit_width(area, size),
    }
}

/// The view that a window shows in the drawing area `area`, of a page of `size` inches or of the box round the members of `group`, when it keeps the view `kept`: a view that the
/// person placed, as it is; one in a fit mode, worked out again for the area (Page Width keeps the height scrolled to); and with none, Fit to Window.
pub(crate) fn view_in(group: Option<ShownGroup>, area: Rect, size: (f64, f64), kept: Option<View>) -> View {
    match kept {
        Some(view) if view.fit == Fit::None => view,
        Some(view) => fit_of(group, area, size, matches!(view.fit, Fit::Width(_))).scrolled_as(&view),
        None => fit_of(group, area, size, false),
    }
}

/// What follows the drawing's name in the name of a window that shows the group called `name`: a colon, the name and the sign that it is a group.
pub(crate) fn suffix_of_group(name: &str) -> String {
    // i18n: The sign after a group's name in the title of a window that shows the group alone, as in "plan.vsdx:Group.3 <GROUP>": the word for a group of shapes, in capitals. The brackets stay.
    format!(":{name} {}", tc!("window title", "<GROUP>"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/group_view/tests.rs"]
mod tests;
