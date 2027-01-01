//! A save that worked and is not safe yet: what the status bar says where the system did not confirm that the file is on the disk, once for each folder in a run of the program, and whether the
//! browser still has to take the file.

use std::path::{Path, PathBuf};

use diacraft_i18n::{filled, tl};
use serde_json::Value;

use crate::app::DiacraftApp;

/// The most folders remembered as said; past it the oldest is forgotten, and said again.
const TOLD_MOST: usize = 64;

/// The folders that the window has said do not confirm a save.
#[derive(Default)]
pub(crate) struct Told(Vec<PathBuf>);

impl Told {
    /// Whether `folder` is said for the first time. It counts as said from now on.
    fn is_new(&mut self, folder: &Path) -> bool {
        let new = !self.0.iter().any(|told| told == folder);
        if new {
            if self.0.len() >= TOLD_MOST {
                self.0.remove(0);
            }
            self.0.push(folder.to_path_buf());
        }
        new
    }
}

impl DiacraftApp {
    /// Whether the last save of the drawing in the window's fields is a file in the page's memory alone: the browser has not answered yet, or could not take it. A stencil's file is not the
    /// drawing's.
    pub(crate) fn save_is_not_handed_over(&self) -> bool {
        (self.save_delivery_pending() && self.stencil_delivery_pending().is_none()) || self.saving.delivery_failed
    }

    /// What the status bar says first of a save of the drawing `name` that worked, `done` being its answer: "Saved <name>.", and the first time for the folder of a
    /// file that the system did not confirm, that it did not.
    pub(super) fn save_head(&mut self, done: &Value, name: &str) -> String {
        let head = filled(tl!("Saved {name}."), &[("name", name)]);
        let folder = self.session.drawing_path().and_then(Path::parent).map(Path::to_path_buf);
        if !is_unconfirmed(done) || !folder.is_some_and(|folder| self.saving.told.is_new(&folder)) {
            return head;
        }
        let unsure = if self.keeps_recovery_copies() {
            tl!("This folder does not confirm that the file is on the disk, so DiaCraft keeps a recovery copy.")
        } else {
            tl!("This folder does not confirm that the file is on the disk.")
        };
        format!("{head} {unsure}")
    }
}

/// Whether the answer of a save says that the system did not confirm the file is on the disk.
pub(crate) fn is_unconfirmed(done: &Value) -> bool {
    done.get("flushed") == Some(&Value::Bool(false))
}
