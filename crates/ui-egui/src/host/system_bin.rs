//! The system's bin, as a host gives it to the window: what **Delete file** on a recent drawing's row does.
//!
//! `docs/commands/file.md`, "Delete file", gives the questions, the checks before each step, the safety copy and the words. The bin is the
//! host's ([`SystemBin`]), as the system clipboard is: the desktop app gives the window its platform's bin (`apps/diacraft/src/system_bin.rs`),
//! and a window given none, a test's or the browser's, refuses Delete file in words, so a test can never reach the person's bin.
//! The work runs on a thread of its own (`DiacraftApp::run_in_background`), as a bin on a network share may take its time, and its answer
//! is taken before a frame (`DiacraftApp::advance_bin`). Only a person says yes to a permanent delete, and no command runs Delete file.
//! There is no undo step: the bin is how a person takes the file back.

mod questions;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::{file_access, shown};
use diacraft_i18n::{filled, n_, text, tl, tn};
use egui::Context;

use crate::app::DiacraftApp;
use crate::files::file_open::name_of;

/// The longest a name or a folder is shown in the question and the words about the bin, in characters: a path can be any length, and a card is no place for all of it.
const SHOWN_NAME: usize = 64;
const SHOWN_FOLDER: usize = 160;
/// The longest the place of a safety copy is shown: the person has to find it, so it is given room.
const SHOWN_PLACE: usize = 300;

/// How long a move to the bin may go with no answer before the window says so, in the window's time (`clock.rs`).
pub(crate) const UNANSWERED_AFTER: Duration = Duration::from_secs(1);

/// The system's bin: where a file goes when a person deletes it, and whence they can take it back.
pub trait SystemBin: Send + Sync {
    /// The platform's name for its bin, as the question and the words about it say it ("Move plan.vsdx to the {name}?"): `Recycle Bin` on Windows, `Trash` on macOS and
    /// on Linux.
    fn name(&self) -> &str;

    /// Moves the file at `path` into the bin. **It never deletes the file itself**: when it cannot move it, the file is left where it is, and the answer is why, in words
    /// that follow "plan.vsdx was not deleted: " (no full stop at the end). A host that does not trust its bin keeps a copy of the file first, and calls `copied` with
    /// where the copy is **before** it moves anything; with no copy it moves nothing. It may take its time: the window calls it on a thread of its own.
    fn take(&self, path: &Path, copied: &dyn Fn(&Path)) -> Result<Taken, String>;

    /// Deletes a copy the host kept ([`Taken::NotShown`]), for good: the person has said yes. A host deletes nothing but its own copies, and answers why not in words
    /// that follow "The copy of plan.vsdx was not deleted: " (no full stop at the end).
    fn delete_copy(&self, _copy: &Path) -> Result<(), String> {
        Err(tl!("no copy is kept here").to_owned())
    }

    /// The copies the host still keeps: how many, and the folder that holds them; `None` when it keeps none. The window says so once, when it is given the bin.
    fn kept_copies(&self) -> Option<(usize, PathBuf)> {
        None
    }

    /// Why the bin cannot take the file at `path`, when the host can tell **before it moves anything**, as words that follow "It cannot be moved because " (no full stop);
    /// `None` when the bin takes it, or the host cannot tell. The window then asks a second question, and only its yes calls [`SystemBin::delete_permanently`]. It may take
    /// its time: the window calls it on a thread of its own, just before [`SystemBin::take`].
    fn cannot_take(&self, _path: &Path) -> Option<String> {
        None
    }

    /// Deletes the file at `path` permanently: the person has said yes to the second question. A host deletes only where [`SystemBin::cannot_take`] would still say that the
    /// bin cannot take it, and answers why not in the words of [`SystemBin::take`]. A host with no check of its own never deletes.
    fn delete_permanently(&self, _path: &Path) -> Result<(), String> {
        Err(tl!("it can only be moved to the bin here, not deleted permanently").to_owned())
    }
}

/// What a move to the bin did.
#[derive(Debug, PartialEq, Eq)]
pub enum Taken {
    /// The file is in the bin, as far as the host can tell, and the host keeps no copy of it.
    InBin,
    /// The file left its folder and the bin does not show it; a copy of it is kept at `copy`.
    NotShown { copy: PathBuf },
}

/// What the window keeps of the system's bin.
#[derive(Default)]
pub(crate) struct Binning {
    host: Option<Arc<dyn SystemBin>>,
    /// The file the question is about, while it is on the screen, and the automation roots it was asked under, which its yes is kept to.
    asking: Option<(PathBuf, file_access::ScopeHandle)>,
    /// The second question, while it is on the screen: the bin cannot take the file, so delete it permanently?
    warning: Option<Warning>,
    /// The question about a copy, while it is on the screen: the bin does not show the file, so delete the copy too?
    copy: Option<CopyAsking>,
    /// Cancel takes the keyboard in the first frame of a question.
    fresh: bool,
    /// A file on its way to the bin, and the answer of the thread that moves it.
    moving: Option<Moving>,
    /// What the last move to the bin, or the last refusal, said, until the next one: the page the person deleted from shows it.
    said: Option<Outcome>,
}

/// A file the bin cannot take, and why.
struct Warning {
    path: PathBuf,
    why: String,
    /// Whether input a program handed the window has reached the question while it was on the screen.
    program_used: bool,
}

/// A copy of a file the bin does not show.
struct CopyAsking {
    /// Where the file was.
    path: PathBuf,
    copy: PathBuf,
    program_used: bool,
}

/// A file on its way to the bin, or being deleted.
struct Moving {
    path: PathBuf,
    rx: Receiver<Answer>,
    /// When the work began, by the window's clock.
    since: Duration,
    /// Whether it is a move to the bin, which is told when it does not answer.
    watched: bool,
    /// Whether that was told.
    told: bool,
    /// Where the safety copy is, once the host has said.
    copy: Option<PathBuf>,
}

/// What the thread that moves or deletes a file answers.
enum Answer {
    /// A safety copy is made, at this place; the move follows.
    Copied(PathBuf),
    /// It is in the bin.
    Moved,
    /// It left its folder and the bin does not show it; the copy is at this place.
    NotShown(PathBuf),
    /// The copy was deleted.
    CopyDeleted,
    /// The copy at this place was not deleted, and why.
    CopyNotDeleted(PathBuf, String),
    /// Nothing was done: the bin cannot take it, and why.
    CannotTake(String),
    /// It was deleted permanently.
    Deleted,
    /// Nothing was done, and why.
    Failed(String),
}

/// How a Delete file ended, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The file is in the bin: "plan.vsdx was moved to the Trash."
    Moved(String),
    /// Nothing was moved: "plan.vsdx was not deleted: {reason}."
    Refused(String),
    /// The file was deleted permanently: "plan.vsdx in {folder} was permanently deleted."
    Deleted(String),
    /// The file left its folder, the bin does not show it, and a copy of it is kept.
    Kept(String),
    /// The move has not ended: what can be said of it so far (where its safety copy is, and that the bin has not answered yet).
    Working(String),
}

impl Outcome {
    /// The words.
    pub fn words(&self) -> &str {
        match self {
            Outcome::Moved(words) | Outcome::Refused(words) | Outcome::Deleted(words) | Outcome::Kept(words) | Outcome::Working(words) => words,
        }
    }
}

impl DiacraftApp {
    /// Gives the window the system's bin ([`SystemBin`]). With none, Delete file refuses in words. Safety copies left over are told in one line of the status bar, after
    /// what the start already says.
    pub fn with_system_bin(mut self, bin: Arc<dyn SystemBin>) -> DiacraftApp {
        if let Some((count, folder)) = bin.kept_copies() {
            let place = place_of(&folder);
            let line = if count == 1 {
                tl!("1 safety copy of a deleted drawing is in {place}.").replace("{place}", &place)
            } else {
                let many = u64::try_from(count).unwrap_or(u64::MAX);
                tn!(many, "{n} safety copy of deleted drawings is in {place}.", "{n} safety copies of deleted drawings are in {place}.")
                    .replace("{place}", &place)
            };
            let said = self.notice().map_or_else(|| line.clone(), |said| format!("{said}; {line}"));
            self.set_notice(&said);
        }
        self.binning.host = Some(bin);
        self
    }

    /// Whether the window was given a bin.
    pub(crate) fn has_system_bin(&self) -> bool {
        self.binning.host.is_some()
    }

    /// The name of the bin the words say: the host's, or the platform's when there is no host, in the window's language.
    pub fn bin_name(&self) -> String {
        let name = match &self.binning.host {
            Some(host) => host.name(),
            None => platform_bin_name(),
        };
        text(name).to_owned()
    }

    /// Whether the question "Move plan.vsdx to the Trash?" is on the screen.
    pub fn bin_question_open(&self) -> bool {
        self.binning.asking.is_some()
    }

    /// Whether the second question, "delete it permanently?", is on the screen.
    pub fn bin_warning_open(&self) -> bool {
        self.binning.warning.is_some()
    }

    /// Whether the question about a copy, "delete it permanently?", is on the screen.
    pub fn bin_copy_question_open(&self) -> bool {
        self.binning.copy.is_some()
    }

    /// What the last Delete file said, until the next one.
    pub fn bin_outcome(&self) -> Option<&Outcome> {
        self.binning.said.as_ref()
    }

    /// "there is no Trash to move it to".
    fn no_bin_words(&self) -> String {
        // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
        tl!("there is no {bin} to move it to").replace("{bin}", &self.bin_name())
    }

    /// Lets go of what the last Delete file said (the page that showed it was left, or its message dismissed).
    pub(crate) fn forget_bin_outcome(&mut self) {
        self.binning.said = None;
    }

    /// Why `path` cannot go to the bin now, as words that follow "was not deleted: ", or `None` when it can. A program's reaches only a file inside a write root.
    fn bin_refusal(&self, path: &Path) -> Option<String> {
        if self.binning.host.is_none() {
            return Some(self.no_bin_words());
        }
        if self.binning.moving.is_some() {
            // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
            return Some(tl!("another file is on its way to the {bin}; try again when it is there").replace("{bin}", &self.bin_name()));
        }
        // A drawing the window holds, in whichever tab, is not deleted under it (ours), whichever document is in front of it.
        if self.drawing_of_file(path).is_some() {
            return Some(tl!("it is the drawing open in this window").to_owned());
        }
        file_access::allow_entry(path, file_access::Access::Write).map_or_else(|refusal| Some(refusal.to_string()), |_| not_movable(path))
    }

    /// Refuses to move `path` to the bin, in words, and moves nothing.
    fn refuse_to_bin(&mut self, path: &Path, reason: &str) {
        let words = filled(tl!("{name} was not deleted: {reason}."), &[("name", &name_of(path)), ("reason", &diacraft_i18n::reason(reason))]);
        self.set_notice(&words);
        self.binning.said = Some(Outcome::Refused(words));
    }

    /// Delete file: asks whether to move the file at `path` to the bin, or refuses in words when it cannot go there. → whether the question is on the screen.
    pub fn ask_to_bin(&mut self, path: &Path) -> bool {
        if let Some(reason) = self.bin_refusal(path) {
            self.refuse_to_bin(path, &reason);
            return false;
        }
        self.binning.said = None;
        // A later question left standing is dropped, which deletes nothing.
        self.binning.warning = None;
        self.binning.copy = None;
        self.binning.asking = Some((path.to_path_buf(), file_access::ScopeHandle::capture()));
        self.binning.fresh = true;
        true
    }

    /// Moves the file at `path` to the bin, once the person (or a program driving the window) has answered the question, on a thread of its own: the answer comes before a
    /// later frame. The window checks again first: what was there when the question was asked may not be now. A bin that says it cannot take the file is not asked to, and
    /// the second question follows. → whether the work started; when it did not, what was said is the refusal.
    pub(crate) fn move_to_bin(&mut self, ctx: &Context, path: &Path) -> bool {
        self.check_and_work(ctx, path, true, |host, target, say| match host.cannot_take(target) {
            Some(why) => Answer::CannotTake(why),
            None => match host.take(target, &|copy| say(Answer::Copied(copy.to_path_buf()))) {
                Ok(Taken::InBin) => Answer::Moved,
                Ok(Taken::NotShown { copy }) => Answer::NotShown(copy),
                Err(reason) => Answer::Failed(reason),
            },
        })
    }

    /// Deletes the file at `path` permanently, on a thread of its own: **only for the person's yes to the second question** (`bin_warning`). The window checks again first,
    /// and the host checks again whether the bin really cannot take it.
    fn delete_for_good(&mut self, ctx: &Context, path: &Path) -> bool {
        self.check_and_work(ctx, path, false, |host, target, _| host.delete_permanently(target).map_or_else(Answer::Failed, |()| Answer::Deleted))
    }

    /// Deletes the copy of the file that was at `path`, on a thread of its own: **only for the person's yes** (`bin_copy_question`). The file is gone, so nothing is
    /// asked of its path.
    fn delete_the_copy(&mut self, ctx: &Context, path: &Path, copy: PathBuf) {
        let reason = match (&self.binning.host, &self.binning.moving) {
            (None, _) => tl!("there is no bin").to_owned(),
            // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
            (_, Some(_)) => tl!("another file is on its way to the {bin}").replace("{bin}", &self.bin_name()),
            (Some(_), None) => {
                let kept = copy.clone();
                let started = self.work(ctx, path, false, move |host, _, _| match host.delete_copy(&copy) {
                    Ok(()) => Answer::CopyDeleted,
                    Err(reason) => Answer::CopyNotDeleted(copy, reason),
                });
                match started {
                    Ok(()) => return,
                    Err(reason) => return self.say_copy_stays(path, &kept, &reason),
                }
            }
        };
        self.say_copy_stays(path, &copy, &reason);
    }

    /// The copy of the file that was at `path` was not deleted, and why: it stays where it is.
    fn say_copy_stays(&mut self, path: &Path, copy: &Path, reason: &str) {
        let reason = shown(&diacraft_i18n::reason(reason.trim_end_matches('.')), SHOWN_FOLDER);
        let form = tl!("The copy of {name} was not deleted: {reason}. It is in {place}.");
        let words = filled(form, &[("name", &name_of(path)), ("reason", &reason), ("place", &place_of(copy))]);
        self.set_notice(&words);
        self.binning.said = Some(Outcome::Refused(words));
    }

    /// Runs `work` with the host's bin for the file at `path`, after the window's own checks; `watched` for a move, which is told when it does not answer.
    fn check_and_work(
        &mut self,
        ctx: &Context,
        path: &Path,
        watched: bool,
        work: impl FnOnce(&dyn SystemBin, &Path, &dyn Fn(Answer)) -> Answer + Send + 'static,
    ) -> bool {
        if let Some(reason) = self.bin_refusal(path) {
            self.refuse_to_bin(path, &reason);
            return false;
        }
        match self.work(ctx, path, watched, work) {
            Ok(()) => true,
            Err(reason) => {
                self.refuse_to_bin(path, &reason);
                false
            }
        }
    }

    /// Runs `work` with the host's bin on a thread of its own: what it says on the way, and what it answers at its end, come before later frames, which the thread asks
    /// for. `watched`: a move, which is told when it does not answer (`UNANSWERED_AFTER`).
    fn work(
        &mut self,
        ctx: &Context,
        path: &Path,
        watched: bool,
        work: impl FnOnce(&dyn SystemBin, &Path, &dyn Fn(Answer)) -> Answer + Send + 'static,
    ) -> Result<(), String> {
        let Some(host) = self.binning.host.clone() else { return Err(self.no_bin_words()) };
        let (tx, rx) = channel();
        let target = path.to_path_buf();
        let wake = ctx.clone();
        self.run_in_background("diacraft-bin", move || {
            let say = |answer: Answer| {
                // The window may have closed and dropped its end: nothing is left to tell.
                let _ = tx.send(answer);
                wake.request_repaint();
            };
            let last = work(host.as_ref(), &target, &say);
            say(last);
        })
        .map_err(|e| tl!("the work could not be started ({why})").replace("{why}", &shown(&e.to_string(), SHOWN_FOLDER)))?;
        self.binning.said = None;
        self.binning.moving = Some(Moving { path: path.to_path_buf(), rx, since: self.clock.now(), watched, told: false, copy: None });
        ctx.request_repaint();
        Ok(())
    }

    /// Takes what the thread that moves or deletes a file has said, once it has. Runs before every frame.
    pub(crate) fn advance_bin(&mut self, ctx: &Context) {
        let Some(mut moving) = self.binning.moving.take() else { return };
        loop {
            match moving.rx.try_recv() {
                // Not the end: the move follows. The page of the list says it too, since the File view covers the status bar, unless the warning below
                // holds the place.
                Ok(Answer::Copied(copy)) => {
                    // Once the warning that the bin has not answered is shown, it keeps the place, said again with where the copy is.
                    let words = if moving.told {
                        self.unanswered_words(&moving, Some(&copy))
                    } else {
                        filled(tl!("A safety copy of {name} is in {place}."), &[("name", &name_of(&moving.path)), ("place", &place_of(&copy))])
                    };
                    self.set_notice(&words);
                    self.binning.said = Some(Outcome::Working(words));
                    moving.copy = Some(copy);
                }
                Ok(answer) => return self.bin_answered(ctx, &moving.path, answer),
                Err(TryRecvError::Empty) => {
                    self.tell_unanswered(&mut moving);
                    self.binning.moving = Some(moving);
                    // The thread asks for a frame when it answers; this one looks at the clock again.
                    ctx.request_repaint_after(Duration::from_millis(100));
                    return;
                }
                Err(TryRecvError::Disconnected) => {
                    // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
                    let answer = Answer::Failed(tl!("the {bin} gave no answer").replace("{bin}", &self.bin_name()));
                    return self.bin_answered(ctx, &moving.path, answer);
                }
            }
        }
    }

    /// Says, once, that a move has gone `UNANSWERED_AFTER` with no answer, and where the safety copy is.
    fn tell_unanswered(&mut self, moving: &mut Moving) {
        if !moving.watched || moving.told || self.clock.now().saturating_sub(moving.since) < UNANSWERED_AFTER {
            return;
        }
        moving.told = true;
        let words = self.unanswered_words(moving, moving.copy.as_deref());
        self.set_notice(&words);
        self.binning.said = Some(Outcome::Working(words));
    }

    /// The words of the warning that the bin has not answered, with where the safety copy is once the host has told it.
    fn unanswered_words(&self, moving: &Moving, copy: Option<&Path>) -> String {
        // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
        let form = tl!("The {bin} has not answered about {name} yet.");
        let waiting = filled(form, &[("bin", &self.bin_name()), ("name", &name_of(&moving.path))]);
        match copy {
            Some(copy) => {
                let form = tl!("{waiting} A safety copy is kept in {place}.");
                filled(form, &[("waiting", &waiting), ("place", &place_of(copy))])
            }
            None => waiting,
        }
    }

    /// What the work on the file at `path` ended with.
    fn bin_answered(&mut self, ctx: &Context, path: &Path, answer: Answer) {
        match answer {
            Answer::Copied(_) => {}
            Answer::Moved => {
                // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
                let form = tl!("{name} was moved to the {bin}.");
                let words = filled(form, &[("name", &name_of(path)), ("bin", &self.bin_name())]);
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Moved(words));
                self.binned(path);
            }
            Answer::NotShown(copy) => {
                // The row goes first: what it says of a list that cannot be written must not take the place of where the copy is.
                self.binned(path);
                // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
                let form = tl!("The {bin} did not take {name}. A copy is kept in {place}.");
                let words = filled(form, &[("bin", &self.bin_name()), ("name", &name_of(path)), ("place", &place_of(&copy))]);
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Kept(words));
                self.binning.copy = Some(CopyAsking { path: path.to_path_buf(), copy, program_used: false });
                self.binning.fresh = true;
            }
            Answer::CannotTake(why) => {
                let why = shown(&diacraft_i18n::reason(why.trim_end_matches('.')), SHOWN_FOLDER + SHOWN_NAME);
                self.binning.warning = Some(Warning { path: path.to_path_buf(), why, program_used: false });
                self.binning.fresh = true;
            }
            Answer::Deleted => {
                let form = tl!("{name} in {folder} was permanently deleted.");
                let words = filled(form, &[("name", &name_of(path)), ("folder", &folder_of(path))]);
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Deleted(words));
                self.binned(path);
            }
            Answer::CopyDeleted => {
                let words = tl!("The copy of {name} was permanently deleted.").replace("{name}", &name_of(path));
                self.set_notice(&words);
                self.binning.said = Some(Outcome::Deleted(words));
            }
            Answer::CopyNotDeleted(copy, reason) => self.say_copy_stays(path, &copy, &reason),
            Answer::Failed(reason) => {
                let reason = shown(reason.trim_end_matches('.'), SHOWN_FOLDER + SHOWN_NAME);
                self.refuse_to_bin(path, &reason);
            }
        }
        ctx.request_repaint();
    }

    /// A file is in the bin, or deleted: what the window keeps of it goes (its recent row and its favourite).
    fn binned(&mut self, path: &Path) {
        self.forget_binned(path);
    }
}

/// The platform's name for the bin of the system the window was built for: what the words say when the host gave the window no bin.
pub fn platform_bin_name() -> &'static str {
    if cfg!(target_os = "windows") { n_!("Recycle Bin") } else { n_!("Trash") }
}

/// Where a copy is, as the words show it.
fn place_of(copy: &Path) -> String {
    shown(&copy.to_string_lossy(), SHOWN_PLACE)
}

/// The folder the file is in, as the words show it.
fn folder_of(path: &Path) -> String {
    path.parent().map_or_else(String::new, |folder| shown(&folder.to_string_lossy(), SHOWN_FOLDER))
}

/// Whether `a` and `b` name one file as the list compares paths: as text, ignoring case on Windows and macOS, whose file systems ignore it, and minding it
/// elsewhere. No link is followed.
pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(any(target_os = "windows", target_os = "macos")) {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    } else {
        a == b
    }
}

/// Why the file at `path` cannot go to the bin, as words that follow "was not deleted: ", or `None` when it can: it must be there, and be a file (or a link, which is
/// what moves; what it leads to stays). A folder is never moved: a recent drawing's row is a file, and a folder that took its name is not what the person chose.
pub fn not_movable(path: &Path) -> Option<String> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(tl!("it is no longer in {folder}").replace("{folder}", &folder_of(path))),
        Err(e) => Some(tl!("it could not be reached ({why})").replace("{why}", &shown(&e.to_string(), SHOWN_FOLDER))),
        Ok(meta) if meta.is_dir() => Some(tl!("a folder has that name now, and a folder is not moved").to_owned()),
        Ok(meta) if meta.is_file() || meta.file_type().is_symlink() => None,
        Ok(_) => Some(tl!("what has that name now is not a file").to_owned()),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/system_bin/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/system_bin/seams.rs"]
mod seams;
