//! The status bar's notice: what the window tells a person in words, in the room the language takes (`status_bar.rs`).
//!
//! The status bar's specification says nothing of notices, so the rule is ours (`docs/control-protocol.md`): a notice goes
//! [`LIFETIME`] after the window first shows it, by the window's clock, or when the next command that changes something succeeds
//! (`ends_a_notice`); a query or a failed command leaves it, and so does the change to the page that a step went to, which is part of that
//! step. The time runs from the first frame whose status bar draws the notice, so one set
//! before the window is up, or while the File view covers the bar, is shown for its whole time, and the window asks for one frame when it ends
//! and none before. A notice of work under way (an export, a print, a comparison, a dictionary being read, a command that waits for a stencil's file) has no lifetime: it stays while
//! its own work runs, unless the work's own answer has taken its place. The words after an update (`help/update.rs`) have no lifetime either, and ask for no frame:
//! a person reads the start screen first. They go when their link is followed, when another notice comes, or with the next command that changes something.
//!
//! A text that is a reason of the list of translations is shown in the display language; a program is still answered in English.
//!
//! The words of a connector that BPMN refuses stay while the pointer of a drag is on the shape, and go after their time like any notice once they are the answer to a release, a click or a
//! key. A screen reader is told both.

use std::time::Duration;

use diacraft_engine::{EngineError, shown};
use diacraft_i18n::reason;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::sentence::capitalised;

/// How long a notice stays once the window has shown it: eight seconds, time to read a sentence of the status bar's width.
pub const LIFETIME: Duration = Duration::from_secs(8);

/// Longest notice, in characters of its escaped text.
const MAX_NOTICE_CHARS: usize = 399;

/// How the reason of a command that waits for a stencil's file ends, once the command's name is off it.
const WAITING_END: &str = " is not loaded yet.";

/// The notice in the status bar.
#[derive(Debug)]
pub(crate) struct Notice {
    /// Escaped and cut short.
    text: String,
    kind: Kind,
    /// When the window first drew it, by the window's clock: its time runs from there.
    shown_at: Option<Duration>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// About the window, or about something done.
    Window,
    /// About the drawing open (it was saved): a new or opened drawing takes it away as well.
    Drawing,
    /// Work under way: it stays while that work runs.
    Work(Work),
    /// A command waits for a stencil's file (`stencil_host.rs`): it stays while the command waits.
    Loading,
    /// Why the shape under the dragged end of a connector may not be joined: it stays while the pointer is there.
    Held,
    /// Why BPMN refused a connector at a release, a click or a key: its time is a window notice's.
    Refusal,
    /// The words after an update, with their link: no time, and they go with the next thing done.
    Update,
}

/// The work under way a notice tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    Export,
    Print,
    Compare,
    /// The reading of the files of a refresh.
    Refresh,
    /// The reading of a dictionary file.
    Dictionary,
    /// A close that waits for the file of an export or a report, or for a print.
    Close,
}

impl Kind {
    /// Whether a notice of this kind stays while what it tells of goes on, and so has no time of its own.
    fn stays(self) -> bool {
        matches!(self, Kind::Work(_) | Kind::Loading | Kind::Held)
    }

    /// Whether a notice of this kind goes when its time is up.
    fn has_time(self) -> bool {
        matches!(self, Kind::Window | Kind::Drawing | Kind::Refusal)
    }
}

impl DiacraftApp {
    /// The notice in the status bar, already escaped.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_ref().map(|n| n.text.as_str())
    }

    /// Makes `text` the notice, escaped and cut short: it can hold a panic message or a client's text, and neither may put control characters in front of a
    /// person or a screen reader. Its time starts again when it is next drawn.
    pub(crate) fn set_notice(&mut self, text: &str) {
        self.put_notice(text, Kind::Window);
    }

    /// Says why a command failed, without its name: a connector that BPMN refuses is told to a screen reader as well. A command that waits for its
    /// stencil's file is not refused: the status bar says "Loading ..." for as long as it does.
    pub(crate) fn say_failure(&mut self, error: &EngineError) {
        crate::test_support::notice::failure_said(error);
        if matches!(error, EngineError::NotLoaded { .. })
            && let Some(loading) = self.loading_words_of_waiting()
        {
            self.set_loading_notice(&loading);
            return;
        }
        let kind = if matches!(error, EngineError::FlowForbidden { .. }) { Kind::Refusal } else { Kind::Window };
        self.put_notice(&refusal_words(error), kind);
    }

    /// Why a connector may not go where it was about to, in the engine's words.
    pub(crate) fn set_refusal_notice(&mut self, words: &str) {
        self.put_notice(words, Kind::Refusal);
    }

    /// As `set_refusal_notice`, while the pointer of a drag is on the shape.
    pub(crate) fn set_held_notice(&mut self, words: &str) {
        self.put_notice(words, Kind::Held);
    }

    /// The pointer of the drag left the shape: its words go, if they are what the status bar says.
    pub(crate) fn clear_held_notice(&mut self) {
        if self.notice.as_ref().is_some_and(|n| n.kind == Kind::Held) {
            self.notice = None;
        }
    }

    /// The words of a refused connector, where they are what the status bar says.
    pub(crate) fn refusal_words(&self) -> Option<&str> {
        self.notice.as_ref().filter(|n| matches!(n.kind, Kind::Held | Kind::Refusal)).map(|n| n.text.as_str())
    }

    /// Runs the command `id` for a press that takes no answer: a refusal is said in the status bar.
    pub(crate) fn execute_or_say(&mut self, id: &str, params: &Value) {
        if let Err(e) = self.execute(id, params) {
            self.say_failure(&e);
        }
    }

    /// As `set_notice`, for the words after an update, which have no time of their own.
    pub(crate) fn set_update_notice(&mut self, text: &str) {
        self.put_notice(text, Kind::Update);
    }

    /// As `set_notice`, for a notice that is about the drawing, and goes when another drawing replaces it.
    pub(crate) fn set_drawing_notice(&mut self, text: &str) {
        self.put_notice(text, Kind::Drawing);
    }

    /// As `set_notice`, for a notice of `work` under way: it stays while that work runs, and goes when it ends.
    pub(crate) fn set_work_notice(&mut self, work: Work, text: &str) {
        self.put_notice(text, Kind::Work(work));
    }

    /// As `set_notice`, for the words of a command that waits for a stencil's file ("Loading Arrow Shapes…"): they stay while it waits, and go when it has run or has been dropped.
    pub(crate) fn set_loading_notice(&mut self, text: &str) {
        self.put_notice(text, Kind::Loading);
    }

    /// The words of a command that waits for a stencil's file go away, if they are what the status bar says.
    pub(crate) fn clear_loading_notice(&mut self) {
        if self.notice.as_ref().is_some_and(|n| n.kind == Kind::Loading) {
            self.notice = None;
        }
    }

    fn put_notice(&mut self, text: &str, kind: Kind) {
        // A command that answered `not_loaded` waits for its stencil, and the status bar says "Loading ..." for as long as it does: the refusal a caller reports for it is that.
        if let Some(loading) = self.loading_words_of_waiting().filter(|_| self.says_it_waits(text)) {
            self.notice = Some(Notice { text: shown(&loading, MAX_NOTICE_CHARS), kind: Kind::Loading, shown_at: None });
            return;
        }
        // A reason that comes here as the engine or a command wrote it is said in the display language; words of the window's own have no row in the list and stay.
        self.notice = Some(Notice { text: shown(&reason(text), MAX_NOTICE_CHARS), kind, shown_at: None });
    }

    /// Whether `text` is, or ends with, the reason of a command that waits for a stencil's file: as a program is answered, or as a person reads it, in English or in the display
    /// language.
    fn says_it_waits(&self, text: &str) -> bool {
        let waits = |title: String| {
            let english = format!("{title}{WAITING_END}");
            let said = reason(&english);
            text.ends_with(&*said) || text.ends_with(&capitalised(&said))
        };
        text.contains("(not_loaded)") || text.ends_with(WAITING_END) || self.titles_waited_for().into_iter().any(waits)
    }

    /// Takes the notice away if it was about the drawing that is gone (it said the drawing was saved), and leaves one about the window.
    pub(crate) fn clear_drawing_notice(&mut self) {
        self.ui.held_follow = None;
        if self.notice.as_ref().is_some_and(|n| n.kind == Kind::Drawing) {
            self.notice = None;
        }
    }

    /// The command `id` succeeded: if it is something done ([`ends_a_notice`]), the notice it follows goes, unless it is of something still under way.
    pub(crate) fn notice_after_command(&mut self, id: &str) {
        if self.notice.as_ref().is_some_and(|n| !n.kind.stays()) && ends_a_notice(id) {
            self.notice = None;
        }
    }

    /// Whether `work` is under way: what a notice of it stays for.
    fn work_under_way(&self, work: Work) -> bool {
        match work {
            Work::Export => self.exporting_now(),
            Work::Print => self.printing_now(),
            Work::Compare => self.comparison_running(),
            Work::Refresh => self.refreshing_now(),
            Work::Dictionary => self.adding_dictionary(),
            Work::Close => self.is_waiting_to_close(),
        }
    }

    /// Before a frame is drawn: the notice goes if its time is up, or if it told of work that has ended.
    pub(crate) fn expire_notice(&mut self) {
        // The clock is read only where a time is to be compared (a ticking test clock moves at each reading).
        let gone = match &self.notice {
            None => false,
            Some(n) => match n.kind {
                Kind::Work(work) => !self.work_under_way(work),
                Kind::Loading => !self.ui.stencil_files.is_waiting(),
                Kind::Held => self.forbidden_sign().is_none(),
                Kind::Update => false,
                Kind::Window | Kind::Drawing | Kind::Refusal => n.shown_at.is_some_and(|at| self.clock.now() >= ends_at(at)),
            },
        };
        if gone {
            self.notice = None;
        }
    }

    /// The status bar drew the notice: its time starts now, if it has not started yet.
    pub(crate) fn notice_shown(&mut self) {
        if self.notice.as_ref().is_some_and(|n| n.shown_at.is_none()) {
            let now = self.clock.now();
            if let Some(notice) = self.notice.as_mut() {
                notice.shown_at = Some(now);
            }
        }
    }

    /// After a frame is drawn: what waited for a card to close is the notice, and a frame is asked for at the moment the notice's time is up, so that it goes with no input, and none sooner. A notice set
    /// after the status bar was drawn in this frame is shown by the next frame, asked for at once (once: that frame draws it and starts its time). While
    /// the File view covers the status bar, or Presentation Mode takes it away, nothing is asked for, and the notice's time has not started.
    pub(crate) fn time_notice(&mut self, ctx: &egui::Context) {
        self.release_follow_note();
        let Some(notice) = self.notice.as_ref().filter(|n| n.kind.has_time()) else { return };
        match notice.shown_at {
            Some(at) => ctx.request_repaint_after(ends_at(at).saturating_sub(self.clock.now())),
            None if self.ui.backstage.is_none() && !self.presenting() => ctx.request_repaint(),
            None => {}
        }
    }
}

/// Whether a successful run of the command `id` is something done, which takes a notice away: every engine command that changes something, and every
/// window command. A query (an engine command that is not journaled, such as `document.inspect`) is not: a program that polls must not take away what a
/// person was told.
pub(crate) fn ends_a_notice(id: &str) -> bool {
    match diacraft_engine::find_command(id) {
        Some(spec) => spec.journal,
        None => crate::commands::find_ui_command(id).is_some(),
    }
}

/// When a notice shown at `shown_at` goes: [`LIFETIME`] later, held at the end of time rather than wrapping.
pub(crate) fn ends_at(shown_at: Duration) -> Duration {
    shown_at.saturating_add(LIFETIME)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/notice/tests.rs"]
mod tests;
