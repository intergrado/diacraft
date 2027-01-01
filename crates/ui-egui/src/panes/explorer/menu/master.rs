//! The menu of a style's or a master's row: Show ShapeSheet, and for a master Edit Master, Rename and Delete Master too.

use diacraft_i18n::tl;
use egui::Ui;

use super::{Choice, MenuRow, SheetOf, sheet_row};
use crate::app::DiacraftApp;
use crate::panes::explorer::MasterAsk;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The rows of the menu of `of`. → what the menu does when every row of the tree is drawn.
    pub(super) fn style_or_master_menu(&mut self, ui: &mut Ui, t: &Tokens, of: SheetOf) -> Option<Choice> {
        let SheetOf::Master(id) = of else { return self.rows_at_left(ui, t, [sheet_row(of)]) };
        // Protect Document's Master shapes box grays every row that changes a master.
        let locked = self.masters_verdict();
        let can = |app: &DiacraftApp, command: &str| locked.clone().and_then(|()| app.command_enabled(command));
        let edit = MenuRow { id: "editmaster", words: tl!("Edit Master"), verdict: can(self, "master.edit"), checked: None };
        if self.menu_row(ui, t, edit, 12.0) {
            self.ui.panes.explorer.asked = Some(MasterAsk::Edit(id));
        }
        let rename = (Choice::Rename, "rename", tl!("Rename"), can(self, "window.explorerRename"));
        let chosen = self.rows_at_left(ui, t, [sheet_row(of), rename]);
        let delete = MenuRow { id: "deletemaster", words: tl!("Delete Master"), verdict: can(self, "master.delete"), checked: None };
        if self.menu_row(ui, t, delete, 12.0) {
            self.ui.panes.explorer.asked = Some(MasterAsk::Delete(id));
        }
        chosen
    }
}
