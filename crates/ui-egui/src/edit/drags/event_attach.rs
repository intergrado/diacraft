//! An event that a drag, a drop or a menu attaches to an activity: where the window asks the engine for the place, what the status bar says, and the two items of the event's
//! right-click menu.

use diacraft_engine::draw::attached::{AttachPlace, attach_place, attached_activity, is_event};
use diacraft_i18n::tl;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::selection_words::shape_text;
use crate::edit::geom::P;
use crate::edit::{Cx, inch};

/// The most events of one move that are asked whether they were let go: each asks the engine to read the page.
const MAX_ASKED: usize = 16;

impl DiacraftApp {
    /// Where the event whose middle a drag has at `middle`, in paper inches, would be attached: only with the glue switch on (the switch rules this glue too), within the distance of a connector end's glue.
    pub(in crate::edit) fn event_place(&self, cx: &Cx, middle: P) -> Option<AttachPlace> {
        self.snap_settings_now().filter(|settings| settings.glue)?;
        self.place_near(cx, middle)
    }

    /// The `attach` that `shape.drop` takes for `place`.
    pub(in crate::edit) fn attach_param(place: AttachPlace) -> Value {
        json!({"to": place.activity, "edge": place.edge.word(), "along": inch(place.along)})
    }

    /// Says that an event is now attached to the activity `activity` of `page`, by its words or as a task.
    pub(in crate::edit) fn say_attached(&mut self, page: u32, activity: u32) {
        let name = self.session.document().and_then(|doc| shape_text(doc, page, activity));
        let words = match name {
            // i18n: The status bar after an event was attached to an activity of a BPMN page. {name}: the text of the activity.
            Some(name) => tl!("Attached to {name}.").replace("{name}", &name),
            // i18n: The status bar after an event was attached to an activity that has no text.
            None => tl!("Attached to the task.").to_owned(),
        };
        self.set_notice(&words);
    }

    /// The events among `ids` of `page` that are attached to an activity, of the first [`MAX_ASKED`] shapes.
    pub(in crate::edit) fn attached_among(&self, page: u32, ids: &[u32]) -> Vec<u32> {
        let Some(doc) = self.session.document() else { return Vec::new() };
        ids.iter().copied().take(MAX_ASKED).filter(|id| attached_activity(doc, page, *id).is_some()).collect()
    }

    /// Says that an event is no longer attached when one of `were`, the events attached before an edit, is attached to nothing now.
    pub(in crate::edit) fn say_if_let_go(&mut self, page: u32, were: &[u32]) {
        let is_gone = self.session.document().is_some_and(|doc| were.iter().any(|id| attached_activity(doc, page, *id).is_none()));
        if is_gone {
            // i18n: The status bar after an edit took an event off the activity it was attached to.
            self.set_notice(tl!("No longer attached."));
        }
    }

    /// The two items of the right-click menu of the shape `id` of `page`: whether it can be attached where it lies, and whether it can be taken off. `None` for a shape that is no event.
    pub(crate) fn event_menu(&mut self, page: u32, id: u32) -> Option<(bool, bool)> {
        let doc = self.session.document()?;
        if !is_event(doc, page, id) {
            return None;
        }
        let is_attached = attached_activity(doc, page, id).is_some();
        let lies_on = !is_attached && self.menu_place(page, id).is_some();
        Some((lies_on, is_attached))
    }

    /// Attach to Activity: attaches the event `id` of `page` to the activity whose outline its middle lies on.
    pub(crate) fn attach_by_menu(&mut self, page: u32, id: u32) {
        let Some(place) = self.menu_place(page, id) else { return };
        let params = json!({"id": id, "container": place.activity, "edge": place.edge.word(), "along": inch(place.along), "page": page});
        if self.run_edit("container.attach_edge", &params).is_some() {
            self.keep_preview(page, &[id]);
            self.say_attached(page, place.activity);
        }
    }

    /// Detach from Activity: takes the event `id` of `page` off its activity. It stays where it is.
    pub(crate) fn detach_by_menu(&mut self, page: u32, id: u32) {
        let were = self.attached_among(page, &[id]);
        if self.run_edit("bpmn.detach_event", &json!({"id": id, "page": page})).is_some() {
            self.say_if_let_go(page, &were);
        }
    }

    /// Where the event `id` as it stands would be attached, at the glue distance of the page on view: what a person who cannot drag asks by the menu, whatever the glue switch says.
    fn menu_place(&mut self, page: u32, id: u32) -> Option<AttachPlace> {
        let cx = self.cx_of(page)?;
        self.ensure_scene(page);
        let middle = self.ui.edit.scene.as_ref()?.get(id)?.centre();
        self.place_near(&cx, middle)
    }

    fn place_near(&self, cx: &Cx, middle: P) -> Option<AttachPlace> {
        let points = self.snap_settings_now()?.strength.points;
        // An activity of the page is not in the window of a group.
        let doc = self.session.document().filter(|_| self.group_on_view(cx.page).is_none())?;
        attach_place(doc, cx.page, middle, cx.reach(f32::from(points)))
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drags/event_attach/seams.rs"]
pub mod seams;
