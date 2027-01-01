//! Undo and redo by whole-document snapshots.
//!
//! A step is the document as it was before an edit, and the edit's name. A document is a handful of shared lists (pages, masters, styles, themes) of
//! `Arc`s, so a step costs one pointer for each list the edit did not write to, and for the one it did, the chunk pointers of that list, the chunk
//! and the nodes on the way to what changed: not a copy of the document, and not of a page's shapes or connects.
//!
//! A command that makes its step though there is nothing to change records an **empty step** ([`Session::edit_or_empty_step`]): an undo or a redo of it moves the step and leaves the drawing the
//! very document it is, so that a saved drawing stays saved.
//!
//! **The history is bounded by the bytes it holds as well as by steps** (`docs/commands/shapes.md`). Each step is **charged what it keeps that the
//! next version does not** (`odgfile::hold::unshared_bytes`, priced as the save gate prices what the history holds), and the oldest steps are let go
//! while the steps of a direction hold more than [`History::DEFAULT_BYTES`], whose doc gives the figure; the newest step is always kept. When steps
//! were let go for their bytes, **an undo past the ones that are left is refused in words** ([`History::undo_refusal`]): nothing is lost silently.

mod carry;
mod closed_window;
mod form;
mod join_step;
mod selected;
mod stencil_mark;
mod step_mark;
mod step_selection;
mod stepping;

pub use selected::Selected;
pub use step_mark::StepMark;

pub(crate) use closed_window::ClosedWindow;
pub(crate) use form::Form;
pub(in crate::session) use stencil_mark::surplus;

use std::sync::{Arc, Weak};

use diacraft_doc::Document;

use super::carried::Tally;
use super::{DocId, Session, held};
use crate::error::Result;

/// One step: the document before an edit, what the edit was called, what was selected before and just after it, and what the step keeps that the next version does not.
#[derive(Clone, Debug)]
struct Step {
    /// The step's number in its history ([`History::made`]). It goes with the step from one direction to the other.
    number: u64,
    label: Arc<str>,
    doc: Arc<Document>,
    /// The form the document has, which the drawing takes with it.
    form: Form,
    /// What the step is charged: what it keeps of the document, and its lists of what was selected.
    bytes: u64,
    /// What was selected before the step, for its Undo to select again.
    before: Option<Selected>,
    /// What was selected just after the step, for its Redo to select again.
    after: Option<Selected>,
    /// The title a Save As gave after this step's document was made: the document is called it when it is the drawing again.
    named: Option<Arc<str>>,
    /// The step holds no change of the document (`History::record_empty`): an undo or a redo of it leaves the drawing as it is.
    empty: bool,
    /// What was selected at its two ends is part of what it records (Go To Page: the page, and nothing; a step of a stencil: that it leaves the selection alone): a frontend's
    /// `note_selection` leaves it.
    fixed: bool,
    /// The stencil open for editing one step of whose own history this step stands for too (`stencil_mark.rs`): an undo or a redo of this one is one of that.
    stencil: Option<Arc<str>>,
    /// The master window that the step's Update closed (`closed_window.rs`). The step is charged for it.
    window: Option<Arc<ClosedWindow>>,
    /// How far Auto Size had carried the drawing of each page in `doc`, where the edit after it carried some (`history/carry.rs`).
    carried: Option<Tally>,
}

/// The undo and redo steps of a document.
///
/// Cloning is cheap enough to take before every command (a few thousand reference counts at the
/// limit), which is how a failed or panicking command is rolled back.
#[derive(Clone, Debug)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The form of the drawing now.
    form: Form,
    /// How many steps were ever made, which is the number of the one made last. It only grows: a step that is let go of gives its number to no other. A command that fails is
    /// put back with the history as it was, so the number of a step it made is given again.
    made: u64,
    limit: usize,
    byte_limit: u64,
    undo_bytes: u64,
    redo_bytes: u64,
    /// Whether steps were let go for the bytes they hold: the steps before the ones kept are gone for good.
    undo_cut: bool,
    redo_cut: bool,
    /// Whether undo steps were let go to keep **the drawing** within the memory a session may hold (the session's count, `session/held.rs`): the steps before the
    /// ones kept are gone for good. A drawing past what the session may hold keeps one step, or none.
    drawing_cut: bool,
    /// The documents of the steps that the history's **own** limits let go of (the steps and the bytes of a direction), kept until the session takes them ([`History::take_cut`]) so
    /// that it can take from its count of the memory it holds what they free, before they are dropped: a step that the history lets go of is not a recount of the drawing.
    cut: Vec<Arc<Document>>,
    /// The figure of Auto Size's carries from before the edit whose step comes next (`history/carry.rs`), when that edit changes it.
    pending: Option<Tally>,
}

impl History {
    /// Most undo steps (and most redo steps) kept: the oldest go first.
    pub const DEFAULT_LIMIT: usize = 1_000;

    /// Most bytes the undo steps hold (and the redo steps, each alone): 192 MiB.
    ///
    /// A count of steps says nothing of memory: an edit that rewrites 5,000 members of a group (a member moved past the group's edge, the group
    /// refitted) leaves a step of about 20 MB of address space, which the price puts at about 41 MB (four such steps were priced
    /// 164,608,634 bytes), and a move of 4,096 shapes about 16 MB, so 1,000 such steps are 16 to 41 GB.
    ///
    /// **The figure comes from the 3 GB** of address space a drawing is held to (`docs/diacraft-format.md` 6.4; the child tests run under
    /// `ulimit -v 3000000`, 2.86 GiB). Beside the history the process holds the **model**, up to 960 MiB at the open of a `.diacraft` (1,344 MiB with
    /// no pictures; an edit grows it, to the figure of an edit); a **save**, which holds the model a second time and what a read holds beside it (the
    /// writer's gate counts them against 2.9 GB, with the history's measured bytes among them); the **snap reads** and indexes of a page (a few tens
    /// of MiB at the most a page holds); and the **render** (a frame of the window, 64 MiB at 4k, and the paths and glyphs it keeps, a few hundred
    /// MiB). The history is two directions, each bounded alone: 2 x 192 MiB = 384 MiB. 960 (model) + 384 (history) + 960 (a save's second model) +
    /// 300 (render and snap) is 2.54 GiB, under the 2.86 GiB of the child tests (a drawing of more is held by the figure of an edit and the save's
    /// own peak check, which refuse in words), with about 0.3 GiB to spare for the allocator, the stacks and a save's package. A step of the worst
    /// edit the commands allow (5,000 shapes of 4 KB: 20 MB) leaves room for 9 steps in a direction.
    pub const DEFAULT_BYTES: u64 = 192 * 1024 * 1024;

    /// The fewest steps a history made with [`History::with_limits`] keeps, whatever limit it is given.
    pub const MIN_STEPS: usize = 8;

    /// A history that keeps `limit` steps and `bytes` bytes in each direction: the oldest steps go first, and the newest is kept whatever it holds.
    pub fn with_limits(limit: usize, bytes: u64) -> Self {
        History {
            undo: Vec::new(),
            redo: Vec::new(),
            form: Form::default(),
            made: 0,
            limit: limit.max(History::MIN_STEPS),
            byte_limit: bytes,
            undo_bytes: 0,
            redo_bytes: 0,
            undo_cut: false,
            redo_cut: false,
            drawing_cut: false,
            cut: Vec::new(),
            pending: None,
        }
    }

    /// Most steps kept in each direction.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// How many steps undo can take back.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// How many steps redo can put again.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// The bytes the undo steps hold, as they were charged.
    pub fn undo_bytes(&self) -> u64 {
        self.undo_bytes
    }

    /// The bytes the redo steps hold, as they were charged.
    pub fn redo_bytes(&self) -> u64 {
        self.redo_bytes
    }

    /// Gives the history other limits (a frontend with less memory lowers them, and the person's setting may keep as few as none): the steps held are kept, and the oldest
    /// let go if they are past the new ones.
    pub fn set_limits(&mut self, steps: usize, bytes: u64) {
        self.limit = steps;
        self.byte_limit = bytes;
        self.trim();
    }

    /// Keeps at most `steps` undo and redo steps, leaving the memory limit as it is: the oldest steps past the new number go at once.
    pub fn set_step_limit(&mut self, steps: usize) {
        self.limit = steps;
        self.trim();
    }

    /// The name of the step undo would take back.
    pub fn next_undo_label(&self) -> Option<&str> {
        self.undo.last().map(|s| &*s.label)
    }

    /// The name of the step redo would put again.
    pub fn next_redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| &*s.label)
    }

    /// The names of the steps undo would take back, the next one first. No document is copied.
    pub fn undo_labels(&self) -> impl Iterator<Item = &str> {
        self.undo.iter().rev().map(|s| &*s.label)
    }

    /// The names of the steps redo would put again, the next one first. No document is copied.
    pub fn redo_labels(&self) -> impl Iterator<Item = &str> {
        self.redo.iter().rev().map(|s| &*s.label)
    }

    /// Why there is nothing to undo, in words: no step was ever made, or the older steps were let go to keep the history, or the drawing, within its memory.
    pub fn undo_refusal(&self) -> String {
        if self.drawing_cut {
            // i18n: A step is one step of the undo history: what one Undo takes back.
            crate::said!("the older steps were let go to keep the drawing within its memory, and nothing before them can be undone").to_owned()
        } else if self.undo_cut {
            format!(
                // i18n: A step is one step of the undo history: what one Undo takes back.
                crate::said!("the older steps were let go to keep the history within {size}, and nothing before them can be undone"),
                size = size_words(self.byte_limit)
            )
        } else {
            "nothing to undo".to_owned()
        }
    }

    /// Why there is nothing to redo, in words (see [`History::undo_refusal`]).
    pub(crate) fn redo_refusal(&self) -> String {
        if self.redo_cut {
            format!(
                // i18n: A step is one step of the undo history: what one Undo takes back.
                crate::said!("the farther steps were let go to keep the history within {size}, and nothing beyond them can be redone"),
                size = size_words(self.byte_limit)
            )
        } else {
            "nothing to redo".to_owned()
        }
    }

    /// What was selected before the step undo would take back, if the step keeps it.
    pub(crate) fn next_undo_selected(&self) -> Option<&Selected> {
        self.undo.last().and_then(|s| s.before.as_ref())
    }

    /// What was selected just after the step redo would put again, if the step keeps it.
    pub(crate) fn next_redo_selected(&self) -> Option<&Selected> {
        self.redo.last().and_then(|s| s.after.as_ref())
    }

    /// The number of the newest undo step: `None` when there is none.
    pub fn newest(&self) -> Option<u64> {
        self.undo.last().map(|step| step.number)
    }

    /// The document undo would go back to.
    pub(crate) fn next_undo_document(&self) -> Option<&Arc<Document>> {
        self.undo.last().map(|s| &s.doc)
    }

    /// The document redo would go on to.
    pub(crate) fn next_redo_document(&self) -> Option<&Arc<Document>> {
        self.redo.last().map(|s| &s.doc)
    }

    /// Save As called the document `title`, and is no step: each document the steps hold is called that when it is the drawing again. A title set by a later edit is a step of its own, and
    /// its undo gives this one back.
    pub(crate) fn name_documents(&mut self, title: &Arc<str>) {
        for step in self.undo.iter_mut().chain(&mut self.redo) {
            step.named = Some(Arc::clone(title));
        }
    }

    /// Holds `now` in each step that held `was`: the same drawing, with the time of a save on it. It is no step, and changes what no step holds.
    pub(crate) fn put_in_place(&mut self, was: &Weak<Document>, now: &Arc<Document>) {
        for step in self.undo.iter_mut().chain(&mut self.redo) {
            if std::ptr::eq(was.as_ptr(), Arc::as_ptr(&step.doc)) {
                step.doc = Arc::clone(now);
            }
        }
    }

    /// The form of the drawing now.
    pub(crate) fn form(&self) -> Form {
        self.form
    }

    /// The drawing has the form `form` from now on: a save across gives it the form of the file written. The steps keep theirs.
    pub(crate) fn take_form(&mut self, form: Form) {
        self.form = form;
    }

    /// Records an edit named `label` that started from `before`, and left a step that holds `bytes`. A new edit ends the redo steps.
    pub(crate) fn record(&mut self, label: Arc<str>, before: Arc<Document>, bytes: u64) {
        self.record_selected(label, before, bytes, None);
    }

    /// [`History::record`] for a step that keeps what was selected before it, which the step is charged for beside `bytes`.
    pub(crate) fn record_selected(&mut self, label: Arc<str>, before: Arc<Document>, bytes: u64, selected: Option<Selected>) {
        let bytes = bytes.saturating_add(lists_bytes(selected.as_ref(), None));
        self.push(Step {
            number: 0,
            label,
            doc: before,
            form: self.form,
            bytes,
            before: selected,
            after: None,
            named: None,
            empty: false,
            fixed: false,
            stencil: None,
            window: None,
            carried: None,
        });
    }

    /// Records a step named `label` that holds no change of the drawing `now`. It keeps a copy of its own, which shares every list with `now`: two steps that held one document would have it
    /// counted as freed when the first of them goes.
    pub(crate) fn record_empty(&mut self, label: Arc<str>, now: &Arc<Document>) {
        self.push(self.empty_step(label, now));
    }

    /// The step of [`History::record_empty`], to put in.
    fn empty_step(&self, label: Arc<str>, now: &Arc<Document>) -> Step {
        let doc = Arc::new(Document::clone(now));
        let (before, after, named, stencil, window) = (None, None, None, None, None);
        Step { number: 0, label, doc, form: self.form, bytes: 0, before, after, named, empty: true, fixed: false, stencil, window, carried: None }
    }

    /// The step of an undo group that started from `before` and left `now` holding `bytes`: an empty step when the group left the drawing the document it was.
    pub(crate) fn record_group(&mut self, label: Arc<str>, before: Arc<Document>, now: &Arc<Document>, bytes: u64) {
        if Arc::ptr_eq(&before, now) {
            self.record_empty(label, now);
        } else {
            self.record(label, before, bytes);
        }
    }

    /// Puts a new step in, with the next number. The redo steps end, and the oldest steps past the limits go.
    fn push(&mut self, step: Step) {
        self.made = self.made.saturating_add(1);
        self.undo_bytes = self.undo_bytes.saturating_add(step.bytes);
        self.undo.push(Step { number: self.made, carried: if step.empty { None } else { self.pending.take() }, ..step });
        self.redo.clear();
        self.redo_bytes = 0;
        self.redo_cut = false;
        self.trim();
    }

    /// Takes back the newest undo step: `current` becomes a redo step that holds `redo_bytes`, and the name and the document
    /// to go back to are returned. `None`, with nothing changed, when there is no step.
    pub(crate) fn undo(&mut self, current: Arc<Document>, redo_bytes: u64) -> Option<(Arc<str>, Arc<Document>)> {
        let step = self.undo.pop()?;
        self.undo_bytes = self.undo_bytes.saturating_sub(step.bytes);
        let (label, doc, step) = self.turned(step, current, redo_bytes);
        self.redo_bytes = self.redo_bytes.saturating_add(step.bytes);
        self.redo.push(step);
        self.trim();
        Some((label, doc))
    }

    /// Folds the newest undo step into the one under it, when the newest step's document is `before_newest`: the step under keeps its name and its document and takes the bytes, and the
    /// document let go of goes to `cut`, which the session counts. `false`, with nothing changed, when the document is another, there is one step only, or one of the two stands for a step
    /// of a stencil, which is a step of its own.
    pub(crate) fn join_newest(&mut self, before_newest: &Arc<Document>) -> bool {
        let [.., under, newest] = self.undo.as_slice() else { return false };
        if !Arc::ptr_eq(&newest.doc, before_newest) || under.stencil.is_some() || newest.stencil.is_some() {
            return false;
        }
        let Some(newest) = self.undo.pop() else { return false };
        let Some(under) = self.undo.last_mut() else { return false };
        under.bytes = under.bytes.saturating_add(newest.bytes);
        under.after = newest.after.or_else(|| under.after.take());
        under.named = newest.named.or_else(|| under.named.take());
        under.empty &= newest.empty;
        under.carried = under.carried.take().or(newest.carried);
        under.window = newest.window.or_else(|| under.window.take());
        self.cut.push(newest.doc);
        true
    }

    /// Puts again the newest redo step: the mirror of [`History::undo`].
    pub(crate) fn redo(&mut self, current: Arc<Document>, undo_bytes: u64) -> Option<(Arc<str>, Arc<Document>)> {
        let step = self.redo.pop()?;
        self.redo_bytes = self.redo_bytes.saturating_sub(step.bytes);
        let (label, doc, step) = self.turned(step, current, undo_bytes);
        self.undo_bytes = self.undo_bytes.saturating_add(step.bytes);
        self.undo.push(step);
        self.trim();
        Some((label, doc))
    }

    /// The step `step` taken from one direction, for the other: it holds `current`, the document left, whose part that no other holds is `bytes`, and the form that one has. Its number and what
    /// was selected before and after it go with it, so that an Undo after the Redo finds them again. A step that changes nothing goes as it is, and the document to go to is `current`. → the
    /// step's name, the document to go to and the step for the other direction.
    fn turned(&mut self, step: Step, current: Arc<Document>, bytes: u64) -> (Arc<str>, Arc<Document>, Step) {
        if !changes_drawing(&step) {
            return (Arc::clone(&step.label), current, step);
        }
        let kept = step.window.as_ref().map_or(0, |window| window.bytes);
        let bytes = bytes.saturating_add(lists_bytes(step.before.as_ref(), step.after.as_ref())).saturating_add(kept);
        let doc = titled(step.doc, step.named.as_ref());
        let form = std::mem::replace(&mut self.form, step.form);
        (Arc::clone(&step.label), doc, Step { doc: current, form, bytes, named: None, ..step })
    }

    /// Lets go of the redo steps and gives their documents, for the session to take from its count what they free ([`Session::drop_redo_steps`]).
    pub(crate) fn drop_redo(&mut self) -> Vec<Arc<Document>> {
        self.redo_bytes = 0;
        self.redo_cut = false;
        self.redo.drain(..).map(|step| step.doc).collect()
    }

    /// Lets go of the oldest `n` undo steps (fewer if there are not so many), whatever they hold: what the session's count of the memory it holds decided before an edit was made
    /// (`session/held.rs`: the steps the limit of steps forces, and those that make room for the edit). Says nothing of it; [`History::mark_drawing_cut`] does when it was for memory.
    pub(crate) fn drop_oldest_undo(&mut self, n: usize) {
        let n = n.min(self.undo.len());
        let gone: u64 = self.undo.drain(..n).fold(0, |sum, step| sum.saturating_add(step.bytes));
        self.undo_bytes = self.undo_bytes.saturating_sub(gone);
    }

    /// Lets go of every step of both directions, to make room for the drawing: an undo then says so.
    pub(crate) fn let_go_of_all(&mut self) {
        self.drawing_cut |= !self.undo.is_empty();
        (self.undo, self.redo, self.cut) = (Vec::new(), Vec::new(), Vec::new());
        (self.undo_bytes, self.redo_bytes) = (0, 0);
    }

    /// Notes that undo steps were let go of to keep the drawing within its memory: an undo that finds none says so ([`History::undo_refusal`]).
    pub(crate) fn mark_drawing_cut(&mut self) {
        self.drawing_cut = true;
    }

    /// The documents of the steps the history's own limits let go of since the last call, oldest first: the session takes from its count what they free, and then drops them. (A
    /// history that nobody asks holds them; the session asks after every call that can cut.)
    pub(crate) fn take_cut(&mut self) -> Vec<Arc<Document>> {
        std::mem::take(&mut self.cut)
    }

    /// The documents the undo steps hold, oldest first: each is the document as it was before the edit that came next, and the newest is the one before the
    /// edit that made the document now. What an `.odg` save counts of the memory the history holds beside the drawing (`odgfile/hold.rs`).
    pub(crate) fn undo_documents(&self) -> impl Iterator<Item = &Arc<Document>> {
        self.undo.iter().map(|step| &step.doc)
    }

    /// The documents the redo steps hold, in the order they are kept: the last is the one an undo went back from, nearest to the document now, and the
    /// first the farthest from it.
    pub(crate) fn redo_documents(&self) -> impl Iterator<Item = &Arc<Document>> {
        self.redo.iter().map(|step| &step.doc)
    }

    /// The bytes the steps of both directions hold, as they were charged: what a count of the memory the session holds adds for its history.
    pub fn total_bytes(&self) -> u64 {
        self.undo_bytes.saturating_add(self.redo_bytes)
    }

    /// Lets the oldest steps go while there are more than the limit, and while the steps of a direction hold more than the bytes allowed (the newest stays). The documents of the
    /// steps that go are kept in `cut` until [`History::take_cut`].
    fn trim(&mut self) {
        let (limit, byte_limit) = (self.limit, self.byte_limit);
        for (steps, held, cut) in
            [(&mut self.undo, &mut self.undo_bytes, &mut self.undo_cut), (&mut self.redo, &mut self.redo_bytes, &mut self.redo_cut)]
        {
            let over = steps.len().saturating_sub(limit);
            if over > 0 {
                let mut gone = 0u64;
                for step in steps.drain(..over) {
                    gone = gone.saturating_add(step.bytes);
                    self.cut.push(step.doc);
                }
                *held = held.saturating_sub(gone);
            }
            shed(steps, held, cut, byte_limit, &mut self.cut);
        }
    }
}

impl Session {
    /// [`Session::edit_if`] for a command that makes its one step whatever it finds (`shape.update_alignment_box`): when the edit leaves the drawing as it was, an empty step is recorded, and the
    /// drawing is no more unsaved than it was. Inside an undo group it is no edit: the group records its step when no edit was made in it.
    pub(crate) fn edit_or_empty_step<T>(&mut self, label: &str, f: impl FnOnce(&mut Document) -> Result<(T, bool)>) -> Result<T> {
        let before = self.state.as_ref().map(|state| Arc::clone(&state.doc));
        let value = self.edit_if(label, f)?;
        if before.is_some_and(|before| self.state.as_ref().is_some_and(|state| Arc::ptr_eq(&before, &state.doc))) {
            self.record_empty_step(label);
        }
        Ok(value)
    }

    /// Records an empty step: the redo steps end and the oldest steps past the limit go, as for any step.
    fn record_empty_step(&mut self, label: &str) {
        if let Some(group) = self.group.as_mut() {
            group.empty = true;
            return;
        }
        let document = self.active_document().clone();
        if self.record_unchanged_step(&document, |history, doc| history.record_empty(Arc::from(label), doc)) {
            self.revision = self.revision.saturating_add(1);
        }
    }

    /// Records with `record` a step in the history of the document `id`, active or parked, that holds no change of it: the oldest steps make room for it as for any step, and what they free is
    /// taken from the count. → whether the document was open to record it for.
    pub(in crate::session) fn record_unchanged_step(&mut self, id: &DocId, record: impl FnOnce(&mut History, &Arc<Document>)) -> bool {
        let Some(state) = self.side.state_mut(id, &mut self.state) else { return false };
        let read = state.kept_read();
        state.note_read(read.is_some());
        let mut kept: Vec<&Arc<Document>> = vec![&state.doc, &state.clean];
        kept.extend(read.as_ref());
        let command: Vec<&Arc<Document>> =
            self.shadow.as_ref().and_then(|s| s.state_of(id)).into_iter().flat_map(|s| s.history.redo_documents()).collect();
        let (held, drop_undo) = held::after_group(state.held, &state.history, &kept, &command);
        state.held = held;
        state.history.drop_oldest_undo(drop_undo);
        record(&mut state.history, &state.doc);
        let cut = state.history.take_cut();
        Session::credit_history_cut(state, None, &self.shadow, cut, true);
        self.settle_stencil_marks();
        self.publish_held();
        true
    }

    /// Lets go of the redo steps of the open document. It is for a frontend that takes back a step it made itself because the whole of it netted nothing (a slider dragged back to
    /// where its drag began): `edit.undo`, a person's way, keeps the step to redo, and this is not a command, so it is not journaled. Nothing else changes.
    pub fn drop_redo_steps(&mut self) {
        let Some(state) = self.state.as_mut() else { return };
        let cut = state.history.drop_redo();
        Session::credit_history_cut(state, None, &self.shadow, cut, false);
        // A cache of the session may still hold parts of what went (the reader index remembers a page), which the release above leaves in the count: it says that it may
        // be over what is held, and is made again whole when it passes the figure.
        state.held.drifted = true;
        self.settle_stencil_marks();
        self.publish_held();
    }
}

impl Default for History {
    fn default() -> Self {
        History::with_limits(History::DEFAULT_LIMIT, History::DEFAULT_BYTES)
    }
}

/// Whether an undo or a redo of `step` changes the document. A change of the page on view does not, nor does a step that only stands for one of a stencil's.
fn changes_drawing(step: &Step) -> bool {
    !step.empty
}

/// `doc` called `title`, and `doc` itself when it is called that already or no title is given.
fn titled(doc: Arc<Document>, title: Option<&Arc<str>>) -> Arc<Document> {
    match title {
        Some(title) if doc.title != *title => {
            let mut copy = Document::clone(&doc);
            copy.title = Arc::clone(title);
            Arc::new(copy)
        }
        _ => doc,
    }
}

/// A size in words: whole MiB, or bytes below one.
fn size_words(bytes: u64) -> String {
    let mib = bytes / (1024 * 1024);
    if mib > 0 { format!("{mib} MiB") } else { format!("{bytes} bytes") }
}

/// What the lists of what was selected `before` and `after` a step cost it: nothing for a step that keeps none.
fn lists_bytes(before: Option<&Selected>, after: Option<&Selected>) -> u64 {
    before.map_or(0, Selected::bytes).saturating_add(after.map_or(0, Selected::bytes))
}

/// Lets the oldest of `steps` go while what they hold (`held`) is past `allowed`; the newest stays. Says in `cut` that steps went for their bytes, and gives their documents to `out`.
fn shed(steps: &mut Vec<Step>, held: &mut u64, cut: &mut bool, allowed: u64, out: &mut Vec<Arc<Document>>) {
    let mut dropped = 0;
    let mut left = *held;
    while left > allowed && dropped + 1 < steps.len() {
        left = left.saturating_sub(steps.get(dropped).map_or(0, |s| s.bytes));
        dropped += 1;
    }
    if dropped > 0 {
        out.extend(steps.drain(..dropped).map(|step| step.doc));
        *held = left;
        *cut = true;
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/history/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/session/history/probes.rs"]
mod probes;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/engine/src/session/history/fixtures.rs"]
mod fixtures;
