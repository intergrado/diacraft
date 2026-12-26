//! Browse to Other Document of Link to Existing: the file the person chooses is added as a link's address to the shapes selected.

use diacraft_i18n::tc;
use serde_json::json;

use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer, Chooser};
use crate::files::file_dialog::FileDialog;

/// The shapes a file is chosen for, and the chooser while it is up.
pub(crate) struct Browsing {
    generation: u64,
    page: u32,
    ids: Vec<u32>,
    chooser: Option<Chooser>,
}

impl DiacraftApp {
    /// Why the file dialog cannot be shown now: the browser version has no path to give.
    pub(super) fn browse_verdict(&self) -> Result<(), String> {
        if self.can_pick_link_file() { Ok(()) } else { Err(tc!("ribbon", "Only the desktop version can choose a file.").to_owned()) }
    }

    /// Asks for the file: the next frame shows the dialog.
    pub(super) fn ask_browse(&mut self) {
        let Some((page, ids)) = self.subprocess_selection() else { return };
        // A connector or a line has no sub-process page, and Link to Existing passes it over.
        let ids = self.subprocess_shapes(page, &ids);
        if !ids.is_empty() {
            self.ui.subprocess.browsing = Some(Browsing { generation: self.ui.generation, page, ids, chooser: None });
        }
    }

    /// Starts the chooser that was asked for, and takes its answer when it has come. Runs before every frame.
    pub(crate) fn advance_subprocess_browse(&mut self, ctx: &egui::Context) {
        let Some(mut browsing) = self.ui.subprocess.browsing.take() else { return };
        if browsing.chooser.is_none() {
            let Some(picker) = self.ui.insert.link_picker.clone() else { return };
            match self.start_chooser(ctx, FileDialog::LinkFile, "diacraft-subprocess-file-dialog", move || picker()) {
                Ok(started) => browsing.chooser = Some(started),
                Err(words) => return self.set_notice(&words),
            }
        }
        let answer = chooser::answered(&mut browsing.chooser, ctx);
        let Some(answer) = answer else {
            self.ui.subprocess.browsing = Some(browsing);
            return;
        };
        ctx.request_repaint();
        match answer {
            Answer::Chosen(path) if browsing.generation == self.ui.generation => self.add_file_link(&browsing, &path),
            Answer::Chosen(_) | Answer::Nothing => {}
            Answer::Failed => self.set_notice(chooser_closed()),
        }
    }

    fn add_file_link(&mut self, browsing: &Browsing, path: &std::path::Path) {
        let Some(address) = path.to_str() else {
            return self.set_notice(tc!("ribbon", "The name of the file is not text, and a link cannot hold it."));
        };
        let params = json!({"ids": browsing.ids, "page": browsing.page, "links": [{"address": address}]});
        match self.execute("hyperlink.add", &params) {
            Ok(answer) => {
                if let Some(words) = crate::insert::links::skipped_words(&answer) {
                    self.set_notice(&words);
                }
            }
            Err(e) => self.say_failure(&e),
        }
    }

    /// The shapes Link to Existing works on, of those selected: each outermost group once, and no connector.
    pub(crate) fn subprocess_shapes(&mut self, page: u32, ids: &[u32]) -> Vec<u32> {
        if !self.ensure_scene(page) {
            return Vec::new();
        }
        let Some(scene) = self.ui.edit.scene() else { return Vec::new() };
        let mut seen = std::collections::HashSet::new();
        ids.iter()
            .filter_map(|&id| scene.get(scene.root_of(id)?))
            .filter(|item| item.kind != crate::edit::scene::Kind::Connector && seen.insert(item.id))
            .map(|item| item.id)
            .collect()
    }
}
