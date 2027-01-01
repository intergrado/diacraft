//! A session beside others, as a window that shows a drawing in each of its tabs holds them: the one that waits rests, the one that comes to the front takes over the copy and the
//! person's settings of the one that was there, one gives its rule sets to another, and one that is made to read a stencil gives its model back.

use diacraft_doc::{RuleSet, lang};
use serde_json::Value;

use super::Session;
use super::clipboard::{ClipboardOffer, Received};
use crate::cmd::import_sets;
use crate::error::{Result, failed};
use crate::file::OpenFile;

/// The command that Import Rules From is, whose words and name a refusal takes.
const IMPORT_RULES: &str = "process.import_rules";

impl Session {
    /// Lets go of what the session makes again when it is asked for: the readers of the cells, the routing scenes and the page index, those of the documents that are not active included, and
    /// the reads of the snap. No document, history, revision or journal is changed, and every later command answers as it would have. The next edit makes what it needs, once.
    ///
    /// A second rest finds nothing to let go of. Inside an undo group it does nothing: the edits of the group are using what is kept.
    pub fn rest(&mut self) {
        if self.group.is_some() {
            return;
        }
        self.let_go_of_caches();
        self.reads.clear();
        self.publish_held();
    }

    /// Makes the copy of `from` this session's, by the shapes format, as a paste of shapes from another drawing takes them. The drawing is not
    /// changed, and neither is `from`. A cut that waits for the system clipboard stays with `from`: the shapes are carried, and the cut ends where it was made.
    ///
    /// `false` when there is nothing to take: nothing was copied in `from`, it is the copy this session has already, this session's is the newer one, or no drawing is open here to
    /// keep it. A copy that the format does not carry is refused in the words of [`CopiedShapes::not_carried`](super::CopiedShapes::not_carried), and this session keeps the copy it had.
    ///
    /// Whether the system clipboard holds the copy ([`Session::holds_published_copy`]) is what `from` knew of it, for the same copy: it was the last to write there.
    pub fn take_copy_from(&mut self, from: &Session) -> Result<bool> {
        let taken = self.take_newer_copy(from);
        self.mark_as_known_to(from);
        taken
    }

    /// Whether this session's copy was made or read after the copy of `other`: of two sessions a window pastes the newer copy. Any copy is newer than none.
    pub fn has_newer_copy_than(&self, other: &Session) -> bool {
        is_newer(self.copy_number(), other.copy_number())
    }

    fn take_newer_copy(&mut self, from: &Session) -> Result<bool> {
        let Some(theirs) = from.copy_number() else { return Ok(false) };
        if self.document().is_none() || !is_newer(Some(theirs), self.copy_number()) {
            return Ok(false);
        }
        let Some(copied) = from.clipboard_fragment()? else { return Ok(false) };
        if let Some(why) = copied.not_carried {
            return Err(failed("edit.copy", why));
        }
        let received = self.receive_clipboard(ClipboardOffer::Shapes(&copied.fragment))?;
        // It is as old as it is where it was made, so that neither session takes it from the other again.
        self.number_copy(theirs);
        Ok(received == Received::Replaced)
    }

    /// A session for reading one stencil file beside this one, on the same memory budget, which this one then takes with [`Session::reopen_stencil_file`]. **The id it gives the stencil is kept
    /// from this session**: no other stencil here is given it while the file is read, so that the model is taken as it is.
    pub fn for_a_stencil_beside(&mut self) -> Session {
        let mut beside = Session::with_budget(self.budget.clone());
        self.stencils.give_next_id_to(&mut beside.stencils);
        beside
    }

    /// Keeps the bundled stencil `id` that `from` has open or read, **the same model, not read again**, without opening it: what a window does with a stencil it had read in a session of its
    /// own, as [`Session::load_bundled`] keeps one it reads itself. → whether this session holds it now.
    pub fn keep_bundled_from(&mut self, from: &Session, id: &str) -> bool {
        self.stencils.share_aside(&from.stencils, id)
    }

    /// Takes the person's settings of `from`: the author of new comments, Apply Theme to New Shapes, the snap strengths, the editing languages, and the data files said to be read, a program's with the folders
    /// it was kept to. No drawing is changed.
    ///
    /// It leaves what is the drawing's own or is kept elsewhere: the document and its files, the open stencils, My Shapes, and the proofing options and dictionaries.
    pub fn take_person_settings_from(&mut self, from: &Session) {
        self.put_back_personal_settings(from.personal_settings());
        // The preferred language is one for the process, and the session that was in front last may have had another than this one's, which is `from`'s already.
        lang::set_preferred_language(self.preferred_language().cloned());
    }

    /// Whether the drawing, whichever document is active, is a stencil: its file holds one, or it is a new one that has no file yet.
    pub fn drawing_is_stencil(&self) -> bool {
        self.drawing_state().is_some_and(|state| state.untitled_stencil || state.source.as_ref().is_some_and(OpenFile::is_stencil))
    }

    /// A clone of all the rule sets of the drawing, whichever document is active, as it stands now: what Import Rules From takes from it. The `Err` says in words why there are none
    /// to take.
    pub fn rule_sets_offered(&self) -> Result<Vec<RuleSet>> {
        let doc = self.drawing_document().ok_or_else(|| failed(IMPORT_RULES, "no document open"))?;
        if doc.holds_unread_rules() {
            return Err(failed(IMPORT_RULES, "The rules of that drawing cannot be read."));
        }
        if doc.validation.rule_sets.is_empty() {
            // i18n: A rule set is a named group of rules that a diagram is checked against.
            return Err(failed(IMPORT_RULES, "that drawing holds no rule set"));
        }
        Ok(doc.validation.rule_sets.iter().map(|set| (**set).clone()).collect())
    }

    /// Puts `sets` into the drawing as one undo step, Import Rules: a set whose universal name the drawing holds replaces it. → what `process.import_rules` answers, which runs this too.
    /// Nothing changes when a set does not fit.
    pub fn import_rule_sets(&mut self, sets: Vec<RuleSet>) -> Result<Value> {
        self.document_or(IMPORT_RULES)?;
        if self.depth > 0 {
            return import_sets(self, sets);
        }
        self.run_guarded(IMPORT_RULES, |s| import_sets(s, sets))
    }
}

/// Whether the copy with the number `one` was made or read after the one with the number `other`. Any copy is newer than none.
fn is_newer(one: Option<u64>, other: Option<u64>) -> bool {
    one > other
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/beside/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/engine/src/session/beside/kani_proofs.rs"]
mod kani_proofs;
