//! The person's settings that a command may change in the session and that a failed command puts back.

mod snap_reads;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;

use super::Session;
use super::languages::Editing;
use crate::data_refresh::Yes;
use crate::snap::settings::InForce;
use crate::snap::{SnapSettings, Strength};

/// The settings as a top-level command found them: the comment author, Apply Theme to New Shapes, the snap strengths, the maximum number of undos, the editing
/// languages and the data files said to be read. The proofing options and the dictionaries are not here: they are saved to the person's files, so a batch
/// refuses the commands that change them.
pub(super) struct PersonalSettings {
    comment_author: (String, String),
    apply_theme_to_new_shapes: bool,
    snap_strength: Strength,
    max_undos: usize,
    editing: Editing,
    trusted: Arc<HashMap<Box<str>, Yes>>,
}

impl Session {
    /// Takes the data files said to be read from `from`, a session this one takes the place of (a file opened in the window): a yes holds for the session, whatever drawing it has.
    /// A program's goes with the folders it was kept to.
    pub fn carry_trusted_files_from(&mut self, from: &Session) {
        self.data_files.put_back_trusted(from.data_files.trusted_files());
    }

    /// The strengths the snap pulls by (Snap & Glue, Advanced): the person's, not the drawing's, in every drawing the session has.
    pub fn snap_strength(&self) -> Strength {
        self.snap_strength
    }

    /// Gives the session its snap strengths: no undo step, and no drawing is changed. The revision moves when they differ, since what was read of a page for the
    /// snap is read by them.
    pub fn set_snap_strength(&mut self, strength: Strength) {
        if strength == self.snap_strength {
            return;
        }
        self.snap_strength = strength;
        self.revision = self.revision.saturating_add(1);
        // A command that is running goes on by them.
        if self.depth > 0 {
            InForce::change(strength);
        }
    }

    /// Runs `f`, a call of the engine's snap outside a command, by the session's strengths.
    pub fn by_snap_strength<T>(&self, f: impl FnOnce() -> T) -> T {
        let _strengths = InForce::enter(self.snap_strength);
        f()
    }

    /// The Snap & Glue settings the session snaps the drawing by: the document's, with the session's strengths. `None` with no document.
    pub fn snap_settings(&self) -> Option<SnapSettings> {
        self.document().map(|doc: &Document| self.by_snap_strength(|| SnapSettings::of(doc)))
    }

    /// A session of its own beside this one, on its budget and with the person's Apply Theme to New Shapes, for a drawing a command makes apart before it takes it over (a wizard, a
    /// template's variant).
    pub(crate) fn beside(&self) -> Session {
        let mut apart = Session::with_budget(self.budget().clone());
        apart.set_apply_theme_to_new_shapes(self.apply_theme_to_new_shapes);
        apart.set_snap_strength(self.snap_strength);
        apart.max_undos = self.max_undos;
        apart
    }

    /// The settings as they are, for a command that fails to put back.
    pub(super) fn personal_settings(&self) -> PersonalSettings {
        PersonalSettings {
            comment_author: self.comment_author.clone(),
            apply_theme_to_new_shapes: self.apply_theme_to_new_shapes,
            snap_strength: self.snap_strength,
            max_undos: self.max_undos,
            editing: self.editing.clone(),
            trusted: self.data_files.trusted_files(),
        }
    }

    /// Puts back settings taken by [`Session::personal_settings`].
    pub(super) fn put_back_personal_settings(&mut self, settings: PersonalSettings) {
        let PersonalSettings { comment_author, apply_theme_to_new_shapes, snap_strength, max_undos, editing, trusted } = settings;
        self.set_snap_strength(snap_strength);
        self.comment_author = comment_author;
        self.apply_theme_to_new_shapes = apply_theme_to_new_shapes;
        if self.max_undos != max_undos {
            self.max_undos = max_undos;
            self.apply_max_undos();
        }
        self.put_back_editing(editing);
        self.data_files.put_back_trusted(trusted);
    }
}
