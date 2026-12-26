//! What the Shape Data window does with several shapes selected: the mark of a row that they do not agree on, and the shape that Define Shape Data opens on.

use diacraft_i18n::{filled, tl, tn};
use egui::{Id, RichText, Sense, Ui, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::plural_count;
use crate::window::theme::{self, Tokens, size};

/// The room of a row that the mark takes, in points: the mark and the space before it.
pub(super) const MARK_ROOM: f32 = 18.0;

impl DiacraftApp {
    /// The mark behind the field of a row that other selected shapes hold with another value. Its words are its tip, and are said of `editor` too, so that a screen
    /// reader hears them at the field, after `prompted`, the field's own tip, when the field has a prompt.
    pub(super) fn differs_mark(&mut self, ui: &mut Ui, t: &Tokens, name: &str, editor: Id, prompted: Option<&str>) {
        let words = tl!("Other selected shapes hold other values here.");
        let (rect, mark) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, t.accent);
        mark.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
        let said = prompted.map_or_else(|| words.to_owned(), |tip| format!("{tip}\n{words}"));
        ui.ctx().accesskit_node_builder(editor, |node| node.set_description(said));
        self.note(format!("{name}.differs"), rect, true);
        mark.screen_tip(words);
    }

    /// With guides selected beside the shapes: how many there are of each, said above the rows of the shapes.
    pub(super) fn mixed_line(&mut self, ui: &mut Ui, t: &Tokens) {
        let Some((shapes, guides)) = self.selected_mixed_here() else { return };
        let shapes = tn!(plural_count(shapes), "{n} shape", "{n} shapes");
        let guides = tn!(plural_count(guides), "{n} guide", "{n} guides");
        let words = filled(tl!("{shapes} and {guides} are selected."), &[("shapes", &shapes), ("guides", &guides)]);
        ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        ui.add_space(6.0);
    }

    /// The shape Define Shape Data works on: the one selected, or of several the one whose rows the window lists, else the first selected. → its page and `ID`.
    pub(crate) fn define_data_target(&mut self) -> Option<(u32, u32)> {
        let (page, ids) = self.shapes_selected()?;
        let first = *ids.first()?;
        match ids.len() {
            1 => Some((page, first)),
            _ => Some((page, self.data_listing(page, &ids).id.unwrap_or(first))),
        }
    }
}
