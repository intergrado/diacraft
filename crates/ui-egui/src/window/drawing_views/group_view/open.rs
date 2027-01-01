//! Opening the window of a group (`window.openGroup`): by the row Open of a group's menu, by a double click on a group whose cell calls `OPENGROUPWIN()`, by an item of a shape's own menu
//! that calls it, and by a program.

use std::sync::Arc;

use diacraft_engine::{EngineError, Result};
use diacraft_i18n::{filled, tc};
use serde_json::{Map, Value, json};

use super::shown_group::is_group;
use super::{ShownGroup, ViewId};
use crate::app::DiacraftApp;
use crate::canvas::picture::{PictureSource, Pictures};
use crate::commands::params::optional_whole;
use crate::state::UiState;
use crate::window::drawing_views::documents::ONE_WINDOW;
use crate::window::drawing_views::{MOST_VIEWS, ParkedView, too_many};

const ID: &str = "window.openGroup";

impl DiacraftApp {
    /// The group that is opened when none is named: the one shape selected on the page on view. The `Err` says in words why there is none.
    pub(crate) fn group_to_open(&self) -> std::result::Result<(u32, u32), String> {
        let (Some(doc), Some(page)) = (self.session.document(), self.page_on_view()) else { return Err("no document open".to_owned()) };
        if self.ui.drawing_views.shows_a_master() {
            return Err(ONE_WINDOW.to_owned());
        }
        let selected = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection() } else { &[] };
        match selected {
            [id] if is_group(doc, page, *id) => Ok((page, *id)),
            _ => Err("select one group".to_owned()),
        }
    }

    /// What the row Open says: Open and the name of the group selected.
    pub(crate) fn open_group_label(&self) -> Option<String> {
        let (page, id) = self.group_to_open().ok()?;
        let name = self.name_of_group(ShownGroup::new(page, id, Default::default()));
        // i18n: A row of a group's menu: it opens the group in a window of its own. {name}: the group's name.
        Some(filled(tc!("group window", "Open {name}"), &[("name", &name)]))
    }

    /// `window.openGroup`: the window of the group named, or of the one selected, comes to the front, opened first where there is none. → the id of the window.
    pub(crate) fn open_group_command(&mut self, params: &Map<String, Value>) -> Result<Value> {
        let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
        let (page, id) = match optional_whole(ID, params, "id")? {
            None => self.group_to_open().map_err(|reason| EngineError::Disabled { cmd: ID.to_owned(), reason })?,
            Some(id) => {
                let page = optional_whole(ID, params, "page")?.or_else(|| self.page_on_view());
                page.map(|page| (page, id)).ok_or_else(|| bad("no document open".to_owned()))?
            }
        };
        if self.ui.drawing_views.shows_a_master() {
            return Err(EngineError::Disabled { cmd: ID.to_owned(), reason: ONE_WINDOW.to_owned() });
        }
        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
        if doc.page(page).is_none() {
            return Err(bad(format!("there is no page {page}")));
        }
        if !is_group(doc, page, id) {
            return Err(bad(format!("shape {id} of page {page} is not a group")));
        }
        let view = self.open_group(page, id).map_err(|reason| EngineError::Disabled { cmd: ID.to_owned(), reason })?;
        Ok(json!({ "view": view }))
    }

    /// Brings the window of the group `id` of `page` to the front, and says in the status bar why it could not be opened.
    pub(crate) fn open_group_of_person(&mut self, page: u32, id: u32) {
        if let Err(error) = self.execute(ID, &json!({"id": id, "page": page})) {
            self.say_failure(&error);
        }
    }

    /// The window of the group, in front and fitted: the one that is there already, or a new one.
    fn open_group(&mut self, page: u32, id: u32) -> std::result::Result<ViewId, String> {
        if let Some(words) = self.browser_is_saving() {
            return Err(words);
        }
        let views = &self.ui.drawing_views;
        let open = views.of_groups().find(|(_, group)| (group.page(), group.id()) == (page, id)).map(|(view, _)| view);
        if let Some(view) = open {
            self.make_active(view);
            self.gave_way_to_a_group();
            return Ok(view);
        }
        if views.count() >= MOST_VIEWS {
            return Err(too_many());
        }
        let parked = ParkedView::of_group(&self.ui, views.source(), (page, id));
        let size = self.page_settings_now(page).unwrap_or_default().size;
        let view = self.ui.drawing_views.add(parked, || self.drawings.next_view()).ok_or_else(too_many)?;
        self.ui.drawing_views.set_group(view, Some(ShownGroup::new(page, id, ((0.0, 0.0), size))));
        self.make_active(view);
        self.fit_to_the_group();
        self.gave_way_to_a_group();
        Ok(view)
    }

    /// The windows that stand together have their places again, as after every command that brings a window.
    fn gave_way_to_a_group(&mut self) {
        if self.drawings.tiles.is_on() {
            self.give_areas();
        }
    }

    /// Fits the window to the group it shows, as the members are now: what the fit of a page is to a window of the page. → whether the window shows a group.
    pub(crate) fn fit_to_the_group(&mut self) -> bool {
        let Some(group) = self.ui.drawing_views.shown_group() else { return false };
        self.ensure_scene(group.page());
        // A group with no member to see has nothing to be fitted to: the box it was fitted to last stays.
        let around = self.ui.edit.scene().filter(|scene| scene.group() == Some(group.id())).and_then(|scene| scene.extent());
        let group = around.map_or(group, |around| group.fitted_to(around));
        let views = &mut self.ui.drawing_views;
        let held = views.held();
        views.set_group(held, Some(group));
        true
    }
}

impl ParkedView {
    /// The state of a window of the group `(page, id)`, opened from the one in front: its page, no view of it yet, nothing selected, and pictures of its own.
    fn of_group(ui: &UiState, source: Arc<PictureSource>, (page, id): (u32, u32)) -> ParkedView {
        let mut parked = ParkedView::opened_like(ui, &source);
        parked.page = Some(page);
        parked.views.remove(&page);
        parked.pictures = Pictures::from_source(source);
        parked.pictures.show_group(Some(id));
        parked
    }
}
