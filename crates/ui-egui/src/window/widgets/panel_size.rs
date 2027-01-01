//! The size a person gave a docked panel. egui keeps the size a panel was drawn with, so a panel that a small window made thinner would stay so: the window keeps the size that was given, and
//! gives it to the panel before each frame of it.

use egui::accesskit::Action;
use egui::{PanelState, Pos2, Rect, Ui, Vec2};

/// Gives the panel `panel`, which is shown next in `ui`, the thickness `wanted`, as far as its range allows.
pub(crate) fn give_panel_size(ui: &Ui, panel: &str, wanted: Option<f32>) {
    let Some(wanted) = wanted else { return };
    let outer_rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(wanted));
    ui.ctx().data_mut(|data| data.insert_persisted(ui.scope_id().with(panel), PanelState { outer_rect }));
}

/// Whether a person sizes the panel `panel`, which was just shown in `ui`, in this frame: with the pointer or a finger on its handle, or through assistive technology.
pub(crate) fn panel_is_sized(ui: &Ui, panel: &str) -> bool {
    // The id egui gives the handle: of the panel in the part of the window it is shown in.
    let handle = ui.scope_id().with(panel).with("__resize");
    let dragged = ui.ctx().read_response(handle).is_some_and(|handle| handle.dragged() || handle.drag_stopped());
    dragged
        || ui.input(|i| {
            [Action::Increment, Action::Decrement, Action::SetValue].into_iter().any(|action| i.has_accesskit_action_request(handle, action))
        })
}
