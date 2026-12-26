//! Opening a recovery copy that was read: the drawing it holds comes in a tab of its own, and the stencil it holds among the stencils of the drawing in front.

use std::fs::File;
use std::path::PathBuf;

use diacraft_engine::recovery::Recovered;
use diacraft_i18n::{tl, tn};
use serde_json::json;

use super::store::Record;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::launch::start_session;

impl DiacraftApp {
    /// The copy `record` was read: what it holds is opened, unsaved and with no file, and the copy leaves the list. The card stays for the copies that are left, and one that Later closed
    /// meanwhile stays closed. A copy of the desktop's folder comes with its `lease`, and one of a page's store is held by the page.
    pub(super) fn open_recovered(&mut self, record: Record, lease: Option<File>, recovered: Recovered) {
        // The card is a dialog, and no drawing comes to the front while one is up.
        let card = std::mem::take(&mut self.recovery.offers_open);
        // The file says what the copy is, and not its details, which may be damaged.
        let opened = if recovered.is_stencil() {
            self.open_recovered_stencil(record, lease, recovered)
        } else {
            self.open_recovered_drawing(record, lease, recovered)
        };
        if let Err(why) = opened {
            if !card {
                self.set_notice(&why);
            }
            self.recovery.error = Some(why);
        }
        self.recovery.offers_open = card && self.recovery_available();
    }

    /// The copy is an open drawing or stencil now: listed, it would offer an Open and a Discard that its own lease refuses.
    fn unlist(&mut self, record: &Record) {
        self.recovery.records.retain(|item| item.drawing != record.drawing);
    }

    fn open_recovered_drawing(&mut self, record: Record, lease: Option<File>, recovered: Recovered) -> Result<(), String> {
        self.show_recovered(recovered)?;
        let name = record.info.as_ref().map_or(tl!("Drawing"), |info| info.title.as_str());
        self.recent_menu.named_recovered(name);
        let words = words_of_recovered(record.info.as_ref().map_or(&[], |info| info.masters.as_slice()));
        self.unlist(&record);
        let version = self.session.drawing_recovery_version();
        match lease {
            Some(lease) => self.recovery.copy.take_opened(record, lease, version),
            None => self.recovery.copy.take_opened_in_page(&record, version),
        }
        self.set_notice(&words);
        Ok(())
    }

    /// Lists the stencil of a copy with those of the drawing in front, open for editing, and shows it in the Shapes window. Nothing is asked about the drawing, which stays as it is; where none is
    /// open, a new blank one is made first.
    fn open_recovered_stencil(&mut self, record: Record, lease: Option<File>, recovered: Recovered) -> Result<(), String> {
        if self.session.document().is_none() {
            self.new_in_a_tab(&json!({})).map_err(|why| refusal_words(&why))?;
        }
        let recovered = match &record.info {
            Some(info) => recovered.titled(&info.title),
            None => recovered,
        };
        let id = self.session.accept_recovered_stencil(recovered).map_err(|why| refusal_words(&why))?;
        self.noted_stencil_open(&json!({}), &json!({"id": id}));
        self.unlist(&record);
        if let Some(place) = record.info.as_ref().and_then(|info| info.original.as_deref()) {
            self.recovery.stencils.stood_at(&id, PathBuf::from(place));
        }
        // A page writes no copies of stencils: one that its store held all the same stays there, and is offered again.
        if let Some(lease) = lease {
            let version = self.session.stencil_recovery_version(&id);
            self.recovery.stencils.of(&id).take_opened(record, lease, version);
        }
        self.set_notice(tl!("Recovered stencil. Use Save As to give it a file."));
        Ok(())
    }

    /// Where the stencil `id` stood before the program ended, for one that was opened from a recovery copy and has no file yet.
    pub(crate) fn place_before_recovery(&self, id: &str) -> Option<PathBuf> {
        self.recovery.stencils.place(id).map(std::path::Path::to_path_buf)
    }

    /// Shows the drawing of a copy beside the drawings that are open, or in the place of the start's drawing that nobody touched. The `Err` says in words why it cannot be.
    fn show_recovered(&mut self, recovered: Recovered) -> Result<(), String> {
        if self.gives_way() {
            self.session.accept_recovery(recovered).map_err(|why| refusal_words(&why))?;
        } else {
            // The stencils that are open beside it are those of a new drawing: a copy names none.
            let mut session = start_session();
            session.accept_recovery(recovered).map_err(|why| refusal_words(&why))?;
            self.add_drawing(session)?;
        }
        self.began_opened_drawing(&json!({}), None);
        Ok(())
    }
}

/// What the status bar says of a drawing that was opened from a copy, which has put the changes of master windows into `masters`.
fn words_of_recovered(masters: &[String]) -> String {
    if masters.is_empty() {
        return tl!("Recovered drawing. Use Save As to give it a file.").to_owned();
    }
    let count = u64::try_from(masters.len()).unwrap_or(u64::MAX);
    // i18n: {n}: a number of master windows. {names}: the names of masters, with commas between them. The Document Stencil is the stencil of the drawing's own masters.
    tn!(
        count,
        "Recovered drawing. The changes of {n} master window are in the Document Stencil, as {names}.",
        "Recovered drawing. The changes of {n} master windows are in the Document Stencil, as {names}."
    )
    .replace("{names}", &masters.join(", "))
}
