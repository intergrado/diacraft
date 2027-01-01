//! What a command does in the window of a group: the commands that work on shapes run inside the group, those of a page go to the window of the page,
//! and those that lay a page out or build on one are refused in words. A program's engine command works on the page and the shapes it names, whichever window is in front.

use diacraft_engine::{Result, find_command, runs_inside};
use diacraft_i18n::tl;
use serde_json::{Value, json};

use crate::app::DiacraftApp;

/// The command that runs another inside a group.
const IN_GROUP: &str = "shape.in_group";

/// The families of the engine's commands that lay a page out or build on one, by how their ids begin.
const LAYING_OUT: &[&str] = &["calendar.", "gantt.", "garden.", "orgchart.", "page.design_", "panel.", "swimlane.", "timeline."];

/// The other commands, the engine's and the window's, that lay a page out or build on one.
const LAYS_OUT: &[&str] = &[
    "arrange.avoidPageBreaks",
    "arrange.moveOffPageBreaks",
    "arrange.rotate_diagram",
    "data_graphic.legend",
    "page.avoid_page_breaks",
    "page.relayout",
    "process.create_subprocess",
    "process.move_to_subprocess",
    "shape.link_off_page",
    "shape.move_off_page_breaks",
    "shape.rotate_diagram",
    "shape.transfer_page",
    "window.orgChartDo",
    "window.relayout",
    "window.relayoutOptions",
    "window.swimlaneDo",
];

/// The boxes of View that a window of a group does not have, for it shows no guides and no page breaks.
const NOT_ITS_BOXES: &[&str] = &["view.guides", "view.pageBreaks"];

/// The commands that lay out the shapes selected, and with none selected the whole page.
const LAYS_OUT_ALONE: &[&str] = &["window.autoAlign", "window.autoAlignAndSpace", "window.autoSpace"];

/// The window's commands that show a page or change one.
const OF_A_PAGE: &[&str] = &["page.select", "window.insertPage", "window.pageSetup", "window.reorderPages"];

/// The commands that give a link to the shapes named by a key, and to the page itself where none is named: each with that key.
const LINKS: &[(&str, &str)] = &[("edit.paste_hyperlink", "ids"), ("hyperlink.set", "id")];

impl DiacraftApp {
    /// Runs the engine's command `id`: as it is, and from the window of a group, where it works on shapes, inside that group.
    pub(crate) fn execute_in_engine(&mut self, id: &str, params: &Value) -> Result<Value> {
        match self.in_group_call(id, params) {
            Some((inside, wrapped)) => self.session.execute(inside, &wrapped),
            None => self.session.execute(id, params),
        }
    }

    /// The command and parameters that run `id` inside the group of the window in front: none where the command runs as it is.
    pub(crate) fn in_group_call(&self, id: &str, params: &Value) -> Option<(&'static str, Value)> {
        let group = self.ui.drawing_views.shown_group().filter(|group| !self.is_of_a_program(id) && runs_inside(id, params, group.page()))?;
        Some((IN_GROUP, json!({"group": group.id(), "page": group.page(), "command": id, "params": params})))
    }

    /// Why the command `id` is refused in the window of a group: it lays a page out, or builds on one, or turns a box of View that such a window does not have.
    pub(crate) fn refused_in_a_group(&self, id: &str) -> Option<String> {
        self.ui.drawing_views.shown_group().filter(|_| !self.is_of_a_program(id))?;
        let is_edit = || find_command(id).is_none_or(|spec| spec.journal);
        let lays_out = LAYS_OUT.contains(&id)
            || NOT_ITS_BOXES.contains(&id)
            || (LAYS_OUT_ALONE.contains(&id) && self.ui.edit.selection().is_empty())
            || (LAYING_OUT.iter().any(|family| id.starts_with(family)) && is_edit());
        // i18n: Said in a window that shows one group of shapes alone, when a person chooses a command that lays out a whole page.
        lays_out.then(|| tl!("This window shows a group. Do this in the drawing's window.").to_owned())
    }

    /// The command `id` shows a page or changes one: from the window of a group it goes on in the window of the page.
    pub(crate) fn follow_to_the_page(&mut self, id: &str, params: &Value) {
        if self.ui.drawing_views.shown_group().is_none() || self.is_of_a_program(id) {
            return;
        }
        let is_page_edit = || id.starts_with("page.") && find_command(id).is_some_and(|spec| spec.journal);
        let links_the_page = || LINKS.iter().any(|(command, shapes)| *command == id && params.get(shapes).is_none_or(Value::is_null));
        if OF_A_PAGE.contains(&id) || is_page_edit() || links_the_page() {
            self.show_the_window_of_the_page();
        }
    }

    /// Whether `id` is the engine's command that a program sent: not what a person does, nor what a command of the window runs.
    fn is_of_a_program(&self, id: &str) -> bool {
        self.in_control_request && self.ui.exec_depth <= 1 && find_command(id).is_some()
    }
}
