//! The rows of a master's menu and of the gallery's that change a stencil: New
//! Master..., Delete Master, Rename Master and Edit Master with its submenu. A row is live or greyed by what the engine says of the stencil, and a greyed one says why.

use diacraft_i18n::{tc, tl};
use egui::{Response, Ui};

use super::{Change, Changed, MENU_WIDTH, Marks, MasterChoice, row};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::Tokens;

/// A row that changes a stencil, as it was drawn.
pub(super) struct ChangeRow {
    pub response: Response,
    /// Whether it is live, and not greyed.
    pub live: bool,
    pub chosen: bool,
}

impl DiacraftApp {
    /// The menu of the empty part of the gallery of a stencil that can change: Paste and New Master... (ours).
    pub(in crate::stencils::shapes_window) fn gallery_menu(&mut self, ui: &mut Ui, t: &Tokens, stencil: &str) -> Option<MasterChoice> {
        ui.set_width(MENU_WIDTH);
        let of: Changed<'_> = (stencil, false);
        let paste = (tc!("ribbon", "Paste"), "shapes.galleryMenu.paste", "master.paste");
        let pasted = self.change_row(ui, t, paste, of, Marks::default()).chosen.then_some(MasterChoice::Paste);
        let new = (tl!("New Master..."), "shapes.galleryMenu.newMaster", "master.new");
        pasted.or(self.change_row(ui, t, new, of, Marks::default()).chosen.then_some(MasterChoice::New))
    }

    /// New Master..., Delete Master, Rename Master and Edit Master with its submenu.
    pub(super) fn master_rows(&mut self, ui: &mut Ui, t: &Tokens, of: Changed<'_>) -> Option<MasterChoice> {
        let mut chosen = None;
        for (change, choice) in [
            ((tl!("New Master..."), "shapes.tileMenu.newMaster", "master.new"), MasterChoice::New),
            ((tl!("Delete Master"), "shapes.tileMenu.deleteMaster", "master.delete"), MasterChoice::Delete),
            ((tl!("Rename Master"), "shapes.tileMenu.renameMaster", "master.rename"), MasterChoice::Rename),
        ] {
            chosen = self.change_row(ui, t, change, of, Marks::default()).chosen.then_some(choice).or(chosen);
        }
        let edit = (tl!("Edit Master"), "shapes.tileMenu.editMaster", "master.edit");
        let edit = self.change_row(ui, t, edit, of, Marks { opens: true, ..Marks::default() });
        if edit.live {
            let inner = egui::containers::menu::SubMenu::new().show(ui, &edit.response, |ui| self.edit_master_rows(ui, t, of));
            chosen = inner.and_then(|i| i.inner).or(chosen);
        }
        chosen
    }

    /// The rows of Edit Master: the master's window, its properties and its icon.
    fn edit_master_rows(&mut self, ui: &mut Ui, t: &Tokens, of: Changed<'_>) -> Option<MasterChoice> {
        ui.set_width(MENU_WIDTH);
        let mut chosen = None;
        for (change, choice) in [
            ((tl!("Edit Master Shape"), "shapes.editMenu.shape", "master.edit"), MasterChoice::EditShape),
            ((tl!("Master Properties..."), "shapes.editMenu.properties", "master.properties"), MasterChoice::Properties),
            ((tl!("Edit Icon Image..."), "shapes.editMenu.icon", "window.iconEditor"), MasterChoice::EditIcon),
        ] {
            chosen = self.change_row(ui, t, change, of, Marks::default()).chosen.then_some(choice).or(chosen);
        }
        chosen
    }

    /// A row that changes the stencil: live, or greyed with why.
    pub(super) fn change_row(&mut self, ui: &mut Ui, t: &Tokens, (label, name, command): Change<'_>, of: Changed<'_>, marks: Marks) -> ChangeRow {
        let verdict = self.change_verdict(of.0, of.1, command);
        let live = verdict.is_ok();
        // A row with no reason says that it is not available yet, as every row DiaCraft lacks does.
        let response = row(ui, t, label, live, Marks { told: matches!(verdict, Err(Some(_))), ..marks });
        self.note(name, response.rect, live);
        if let Err(Some(why)) = verdict {
            response.clone().menu_tip(format!("{label} ({why})"));
        }
        let chosen = live && response.clicked();
        ChangeRow { response, live, chosen }
    }
}
