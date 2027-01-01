//! The rows of a stencil title's menu that are about its file (-4, -7 and -9):
//! **Edit Stencil**, **Save** and **Save As**, and what each does. A row is live or greyed by what the engine says of the stencil, and the engine refuses whatever the window
//! draws. A greyed Edit Stencil says why.

use diacraft_engine::shipped_stencil_words;
use diacraft_i18n::{reason, tc, tl};
use egui::{Context, Ui};
use serde_json::json;

use super::{Marks, TitleChoice, row};
use crate::app::DiacraftApp;
use crate::files::save::Then;
use crate::help::ScreenTips as _;
use crate::stencils::{Kind, StencilInfo};
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// Draws Edit Stencil, Save and Save As for `stencil`. → what the person chose.
    pub(super) fn editing_rows(&mut self, ui: &mut Ui, t: &Tokens, stencil: &StencilInfo) -> Option<TitleChoice> {
        // The commands need a drawing, and Quick Shapes and the search results are no stencils.
        let real = stencil.kind == Kind::Normal && self.session.document().is_some();
        let why = self.why_not_edit(stencil);
        let enabled = real && why.is_none();
        let marks = Marks { checked: Some(stencil.editable), told: why.is_some(), ..Marks::default() };
        let edit = row(ui, t, tl!("Edit Stencil"), enabled, marks);
        self.note("shapes.titleMenu.edit", edit.rect, enabled);
        if let Some(why) = why {
            edit.clone().menu_tip(why);
        }
        let mut chosen = (enabled && edit.clicked()).then_some(TitleChoice::Edit(!stencil.editable));
        for (label, name, enabled, choice) in [
            // i18n: the command that saves a stencil, a verb.
            (tc!("shapes.menu", "Save"), "shapes.titleMenu.save", real && stencil.editable, TitleChoice::Save),
            (tl!("Save As..."), "shapes.titleMenu.saveAs", real, TitleChoice::SaveAs),
        ] {
            let resp = row(ui, t, label, enabled, Marks::default());
            self.note(name, resp.rect, enabled);
            if enabled && resp.clicked() {
                chosen = Some(choice);
            }
        }
        chosen
    }

    /// Why Edit Stencil is greyed on `stencil`, in the person's language: a stencil of DiaCraft cannot be edited, and a stencil with no file has nothing to go back to.
    fn why_not_edit(&self, stencil: &StencilInfo) -> Option<String> {
        if let Some(words) = shipped_stencil_words(&stencil.id) {
            return Some(reason(&words).into_owned());
        }
        let no_file = stencil.editable && self.session.editable_stencils().any(|held| held.id == stencil.id && held.file.is_none());
        no_file.then(|| tl!("Save it first or close it.").to_owned())
    }

    /// Edit Stencil, on or off: off asks first when there are changes to save.
    pub(in crate::stencils::shapes_window) fn choose_editing(&mut self, ctx: &Context, id: &str, on: bool) {
        if !on {
            self.ask_then(ctx, Then::EndEditing(id.to_owned()));
        } else if let Err(e) = self.execute("stencil.edit", &json!({ "stencil": id, "on": true })) {
            self.say_failure(&e);
        }
    }

    /// Save: to the stencil's file, or to one the Save dialog gives.
    pub(in crate::stencils::shapes_window) fn choose_save(&mut self, ctx: &Context, id: &str) {
        if self.session.editable_stencils().any(|held| held.id == id && held.file.is_some()) {
            self.save_stencil_in_place(ctx, id, false);
        } else {
            self.save_stencil_as(ctx, id);
        }
    }

    /// Save As: of a stencil open for editing to another file, and of any other one a copy.
    pub(in crate::stencils::shapes_window) fn choose_save_as(&mut self, ctx: &Context, stencil: &StencilInfo) {
        if stencil.editable {
            self.save_stencil_as(ctx, &stencil.id);
        } else {
            self.save_copy_of_stencil_as(ctx, &stencil.id, &stencil.name);
        }
    }
}
