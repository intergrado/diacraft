//! What a double click on a shape does in the window, as the shape's `EventDblClick` says (`diacraft_engine::draw::double_click`).

use diacraft_engine::draw::double_click::{DoubleClick, NO_HELP_FILES, on_double_click};
use diacraft_i18n::{filled, tl};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::edit::geom::P;

impl DiacraftApp {
    /// Does what the double click at `p` on shape `id` of page `page` comes to: the text box or the window of a group opens, a link is followed, the ShapeSheet or a page is shown,
    /// or the status bar says why nothing opens.
    pub(in crate::edit) fn do_double_click(&mut self, page: u32, id: u32, p: P, reach: f64) {
        match self.session.document().map_or(DoubleClick::EditText, |doc| on_double_click(doc, page, id)) {
            DoubleClick::EditText => self.edit_or_follow(page, id, p, reach),
            DoubleClick::FollowLink => self.follow_off_page(page, id),
            DoubleClick::GroupWindow => self.open_group_of_person(page, id),
            DoubleClick::Nothing => {}
            DoubleClick::ShutGroup => {
                if let Some(member) = self.reference_under(page, id, p, reach) {
                    self.follow_off_page(page, member);
                }
            }
            DoubleClick::OpenSheet => {
                if let Err(e) = self.execute("window.shapesheet", &json!({"of": "shape", "id": id, "page": page})) {
                    self.say_failure(&e);
                }
            }
            DoubleClick::Help => self.set_notice(NO_HELP_FILES),
            DoubleClick::Page { name, new_window } => self.go_to_page_named(&name, new_window),
        }
    }

    /// Shows the page of this drawing named `name`, in a new window of the drawing when `new_window`. A name no page has goes nowhere and the status bar says so.
    fn go_to_page_named(&mut self, name: &str, new_window: bool) {
        let found = self.session.document().and_then(|doc| doc.numbered_pages().find(|page| &*page.name == name).map(|page| page.id));
        let Some(page) = found else {
            let words = filled(tl!("No page of this drawing is named {name}, so nothing was opened."), &[("name", name)]);
            self.set_notice(&words);
            return;
        };
        if new_window && let Err(e) = self.execute("window.newView", &json!({})) {
            self.say_failure(&e);
        }
        if let Err(e) = self.execute("page.select", &json!({"id": page})) {
            self.say_failure(&e);
        }
    }
}
