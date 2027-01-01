//! The window's copy and paste through a host's system clipboard (ours).
//!
//! `docs/commands/clipboard.md`, "Shapes on the system clipboard", gives the rules. A copy puts its item (`offer.rs`; no plain text with shapes or a
//! picture) on the system clipboard at the end of the frame that made it; a copy of selected label text is an item of its own
//! (`label_text.rs`). A host that cannot answer at once answers later, and the window is never held: a paste asks what the system clipboard holds,
//! and what the session does with the answer is its rule (`Session::receive_clipboard`); a drawing among pasted files is offered in a
//! card (`paste_offer.rs`). A cut copies first and takes the shapes off the page only once the host says the system clipboard took them, within
//! [`SAY_AFTER`]. The control channel copies, cuts and pastes the session's copy and reads nothing of the system clipboard. On a
//! desktop whose keys arrive raw, the window takes Ctrl+C, X and V itself.

mod ask;
mod asked;
mod board;
mod box_paste;
mod left_out;
mod pasting;
mod ready_copy;
mod send;
mod shift_paste;
mod told;
mod waiting;

pub(crate) use ask::Ask;
use asked::Asked;
pub(crate) use board::Board;
use left_out::what_was_left_out;
pub(crate) use ready_copy::ReadyCopy;
use shift_paste::{ShiftPaste, shift_paste};
use told::{joined_reasons, not_put, page_not_copied};

use std::sync::Arc;
use std::time::Duration;

use diacraft_clipboard::{Format, Written};
use diacraft_engine::doc::Shape;
use diacraft_engine::draw::ClipboardPicture;
use diacraft_engine::formatting::TextOffers;
use diacraft_i18n::{filled, reason, tl};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, ViewportCommand};
use serde_json::{Value, json};

use super::offer::shapes_format;
use super::{PendingOffer, PendingPut, Wake};
use crate::window::sentence::capitalised;
use crate::{app::DiacraftApp, commands::refusal::refusal_reason, commands::refusal::refusal_words};

/// The most pastes asked for while one read waits.
const MAX_ASKS: usize = 8;
/// How long the system clipboard has to answer before the window says it is waiting.
const SAY_AFTER: Duration = Duration::from_secs(3);
/// How often a window with an answer on its way looks for it, beside the wake the host gives.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// A copy a window is to put on the system clipboard.
pub(crate) struct SystemCopy {
    /// The labels' text, or the characters copied from a label.
    pub labels: String,
    /// The offers of a copy of selected label text, which make the item in place of the labels and the shapes (`label_text.rs`).
    pub label: Option<TextOffers>,
    /// Whether the shapes go too: not for a copy the control channel made.
    pub shapes: bool,
    /// The session's count of copies when it was made.
    pub serial: u64,
    /// The cut that waits for the system clipboard to take it.
    pub cut: Option<Cut>,
    /// The page whose pictures alone this copy puts there (Copy Page as Picture): with it the shapes, the labels and the text are none.
    pub page: Option<PageCopy>,
}

/// The page Copy Page as Picture puts on the system clipboard as pictures alone.
pub(crate) struct PageCopy {
    /// The page's id.
    pub page: u32,
    /// The pictures of the page as it was when the command ran: made when the clipboard asks for them.
    pub picture: ClipboardPicture,
    /// The page's name, as the status bar says it.
    pub name: String,
}

/// A cut waiting for the system clipboard to take its shapes.
pub(crate) struct Cut {
    pub page: u32,
    pub ids: Vec<u32>,
    /// The shapes it takes, as they were when it was asked.
    pub takes: Vec<Arc<Shape>>,
    /// The window's count of drawings (`UiState::generation`) when it was asked: the session a file is read into counts its own from the start.
    pub generation: u64,
    /// A reading of the window's clock when it was asked: past [`SAY_AFTER`] from it, it takes nothing off.
    pub asked: Duration,
}

/// A copy handed to the host, whose answer is still to come.
struct Putting {
    pending: Box<dyn PendingPut>,
    copy: Sent,
    /// A reading of the window's clock when the copy was handed over.
    since: Duration,
    said: bool,
}

/// What was handed over.
struct Sent {
    labels: String,
    /// Whether it holds the shapes of the session's copy, which a paste takes while it is on its way.
    shapes: bool,
    fragment: Option<Vec<u8>>,
    serial: u64,
    cut: Option<Cut>,
    /// The page of a Copy Page as Picture, with what the item's builder left out, in words.
    page: Option<PageSent>,
}

/// What a Copy Page as Picture handed over.
struct PageSent {
    name: String,
    notes: Vec<String>,
}

/// A read of the system clipboard on its way, and the pastes waiting for it.
struct Reading {
    pending: Box<dyn PendingOffer>,
    asks: Vec<Ask>,
    /// The session's count of copies and the window's generation of the drawing when it was asked: a change drops it.
    serials: (u64, u64),
    /// A reading of the window's clock when it was asked.
    since: Duration,
    said: bool,
}

impl DiacraftApp {
    /// Whether the command or the input being handled is a program's (the control channel's) and not the person's.
    pub(crate) fn automated(&self) -> bool {
        self.synthetic_frame || self.in_control_request
    }

    /// Whether a paste asks the system clipboard first: a window with a host, for the person.
    pub(crate) fn pastes_from_the_system(&self) -> bool {
        self.system_clipboard.is_some() && !self.automated()
    }

    /// Notes the copy just made, to be put on the system clipboard at the end of the frame.
    pub(crate) fn queue_system_copy(&mut self, labels: String) {
        let shapes = self.system_clipboard.is_some() && !self.automated();
        if shapes || !labels.is_empty() {
            self.ui.system_copy = Some(SystemCopy { labels, label: None, shapes, serial: self.session.copy_serial(), cut: None, page: None });
        }
    }

    /// Notes the copy a person's cut just made, to be put on the system clipboard at the end of the frame; `cut` waits for it to be taken.
    pub(crate) fn queue_system_cut(&mut self, labels: String, cut: Cut) {
        self.ui.system_copy = Some(SystemCopy { labels, label: None, shapes: true, serial: self.session.copy_serial(), cut: Some(cut), page: None });
    }

    /// Notes a copy of selected label text, whose offers the system clipboard is given at the end of the frame; offers with no text write nothing. What the
    /// session's own copy put there before is no longer what the clipboard holds.
    pub(crate) fn queue_label_copy(&mut self, offers: TextOffers) {
        if offers.text.is_empty() {
            return;
        }
        self.session.clipboard_handed_over();
        let (labels, serial) = (offers.text.clone(), self.session.copy_serial());
        self.ui.system_copy = Some(SystemCopy { labels, label: Some(offers), shapes: false, serial, cut: None, page: None });
    }

    /// Says why a cut, if one waited, takes nothing off the page.
    fn keep_the_shapes(&mut self, cut: Option<Cut>, why: &str) {
        if cut.is_some() {
            self.set_notice(&tl!("The shapes were not cut and stay on the page: {why}").replace("{why}", &reason(why)));
        }
    }

    /// Takes off the page the shapes of a cut the system clipboard now has, if nothing has overtaken it; whether it did.
    fn cut_what_was_taken(&mut self, ctx: &egui::Context, cut: Cut, serial: u64) -> bool {
        let done = match self.cut_now(&cut, serial) {
            Ok(()) => true,
            Err(why) => {
                self.keep_the_shapes(Some(cut), &why);
                false
            }
        };
        ctx.request_repaint();
        done
    }

    /// Says what of a copy's pictures the system clipboard left off, when it did: each picture format it did not take, with the reason it was left off.
    fn say_what_was_left_out(&mut self, written: &Written) {
        if let Some(text) = what_was_left_out(written) {
            self.set_notice(&text);
        }
    }

    fn cut_now(&mut self, cut: &Cut, serial: u64) -> Result<(), String> {
        if self.clock.now().saturating_sub(cut.asked) >= SAY_AFTER {
            return Err(tl!("the system clipboard did not take them in time").to_owned());
        }
        if cut.generation != self.ui.generation {
            return Err(tl!("another drawing is open").to_owned());
        }
        if serial != self.session.copy_serial() {
            return Err(tl!("a newer copy took their place").to_owned());
        }
        if self.ui.edit.editing_text() || self.ui.edit.dragging() {
            return Err(tl!("the drawing was being edited when the system clipboard took them").to_owned());
        }
        let now = self.session.cut_takes(cut.page, &cut.ids).map_err(|e| refusal_words(&e))?;
        if now != cut.takes {
            return Err(tl!("they changed while the system clipboard took them").to_owned());
        }
        let params = json!({"ids": cut.ids, "page": cut.page, "keep_clipboard": true});
        let answer = self.execute("edit.cut", &params).map_err(|e| refusal_words(&e))?;
        // Only what the engine says went leaves the selection: a shape its locks kept stays selected, and the one it says to select after is selected, as on the
        // other routes.
        self.ui.edit.after_removal(cut.page, &answer, &cut.ids);
        Ok(())
    }

    /// The fragment of the session's copy to put on the system clipboard, and why a cut cannot go with it.
    fn fragment_to_put(&mut self, cut: bool) -> (Option<Vec<u8>>, Option<String>) {
        match self.session.clipboard_fragment() {
            Ok(Some(made)) => {
                let stays =
                    made.not_carried.as_ref().map(|why| tl!("they cannot leave this DiaCraft: {why}").replace("{why}", &reason(&why.to_string())));
                if let Some(why) = &made.not_carried
                    && !cut
                {
                    self.set_notice(&tl!("The shapes stay in this DiaCraft: {why}").replace("{why}", &reason(&why.to_string())));
                }
                if let Some(why) = &made.pictures_alone {
                    self.set_notice(&capitalised(&reason(why)));
                }
                (Some(made.fragment), stays)
            }
            Ok(None) => (None, Some(tl!("there is nothing to put there").to_owned())),
            Err(why) => {
                if !cut {
                    self.set_notice(&not_put(&refusal_reason(&why)));
                }
                (None, Some(refusal_reason(&why)))
            }
        }
    }

    /// Runs the clipboard keys of a window whose keys arrive raw, before anything else reads them: a clipboard that holds shapes and no text
    /// would raise no paste of egui's own. Copy and cut, and every key in a text box, are asked of egui as its own events, so that Wayland's
    /// claim is made on that key's input; a paste on the drawing is the window's, and a repeat of a held key does nothing.
    pub(crate) fn run_raw_clipboard_keys(&mut self, ctx: &egui::Context) {
        if !self.board.raw_keys || self.synthetic_frame {
            return;
        }
        let os = ctx.os();
        let in_the_text = self.open_text_has_the_keys(ctx);
        let mut asked = Vec::new();
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                let Event::Key { key, pressed, repeat, modifiers, .. } = event else { return true };
                let plain = in_the_text && shift_paste(*key, *modifiers, os) == Some(ShiftPaste::PlainWords);
                let Some(what) = clipboard_key(*key, *modifiers, os).or(plain.then_some(Asked::PastePlain)) else { return true };
                if *pressed && !*repeat {
                    asked.push(what);
                }
                false
            });
        });
        for what in asked {
            match what {
                Asked::Copy => ctx.send_viewport_cmd(ViewportCommand::RequestCopy),
                Asked::Cut => ctx.send_viewport_cmd(ViewportCommand::RequestCut),
                Asked::Paste if self.drawing_takes_the_clipboard(ctx) => {
                    if self.command_enabled("clipboard.paste").is_ok()
                        && let Err(e) = self.execute("clipboard.paste", &Value::Null)
                    {
                        self.say_failure(&e);
                    }
                }
                Asked::Paste => {
                    self.board.plain_paste = None;
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
                }
                Asked::PastePlain => {
                    self.board.plain_paste = Some(self.frames);
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaste);
                }
            }
            ctx.request_repaint();
        }
    }

    /// Takes a paste the page raised since the last frame, for this frame's clipboard events: a person's paste on the drawing, which the frame
    /// pastes as it pastes egui's own paste event. Then V with Shift is read (`shift_paste.rs`).
    pub(crate) fn take_page_paste(&mut self, ctx: &egui::Context) {
        let raised = self.system_clipboard.as_mut().is_some_and(|host| host.take_page_paste());
        self.board.page_paste = raised && !self.automated();
        self.read_shift_paste(ctx);
    }

    /// What the status bar says once a Copy Page as Picture has gone to the system clipboard: the page, then what of it the item or the clipboard left out.
    fn say_page_picture(&mut self, page: &PageSent, written: &Written) {
        if written.offered.is_empty() {
            let why = what_was_left_out(written).or_else(|| page.notes.first().cloned()).unwrap_or_else(|| tl!("nothing of it was taken").to_owned());
            self.set_notice(&page_not_copied(&page.name, &why));
            return;
        }
        let mut said = tl!("Copied page {page} as a picture").replace("{page}", &page.name);
        for more in page.notes.iter().cloned().chain(what_was_left_out(written)) {
            said.push_str(". ");
            said.push_str(&capitalised(&reason(&more)));
        }
        self.set_notice(&said);
    }

    fn put_ended(&mut self, ctx: &egui::Context, sent: Sent, answer: Result<Written, String>) {
        match answer {
            Ok(written) => {
                for (format, why) in &written.left_out {
                    log::warn!("{format:?} was left off the clipboard: {why}");
                }
                if let Some(page) = &sent.page {
                    self.say_page_picture(page, &written);
                    return;
                }
                let Some(fragment) = &sent.fragment else {
                    self.keep_the_shapes(sent.cut, tl!("they are not on the system clipboard"));
                    return;
                };
                let shapes: Option<Format> = shapes_format();
                if shapes.is_some_and(|format| written.offered.contains(&format)) {
                    if let Err(why) = self.session.clipboard_published(fragment) {
                        self.say_failure(&why);
                    }
                    let kept = sent.cut.is_some_and(|cut| !self.cut_what_was_taken(ctx, cut, sent.serial));
                    // A cut that kept its shapes said so; that stands.
                    if !kept {
                        self.say_what_was_left_out(&written);
                    }
                } else {
                    let why = written.left_out.first().map_or_else(|| tl!("it was not offered").to_owned(), |(_, why)| why.to_string());
                    if sent.cut.is_some() {
                        self.keep_the_shapes(sent.cut, &why);
                    } else {
                        self.set_notice(&not_put(&why));
                    }
                }
            }
            Err(why) => {
                // A newer copy was made meanwhile: nothing of this one is wanted.
                if sent.serial != self.session.copy_serial() {
                    log::debug!("an older copy did not reach the system clipboard: {why}");
                    self.keep_the_shapes(sent.cut, tl!("a newer copy took their place"));
                    return;
                }
                if let Some(page) = &sent.page {
                    let form = tl!("The picture of page {page} was not copied: the system clipboard did not take it: {why}");
                    self.set_notice(&filled(form, &[("page", &page.name), ("why", &reason(&why))]));
                    return;
                }
                if sent.cut.is_some() {
                    self.keep_the_shapes(sent.cut, &tl!("the system clipboard did not take them: {why}").replace("{why}", &reason(&why)));
                } else if sent.fragment.is_some() {
                    self.set_notice(&tl!("The shapes could not be put on the system clipboard: {why}").replace("{why}", &reason(&why)));
                } else {
                    log::debug!("the labels go through egui's clipboard: {why}");
                }
                if !sent.labels.is_empty() {
                    ctx.copy_text(sent.labels);
                }
            }
        }
    }

    /// The frame's look at the system clipboard: the answers that have come, and a copy a text field made, which a copy still on its way must not cover.
    pub(crate) fn advance_system_clipboard(&mut self, ctx: &egui::Context) {
        if self.board.ctx.is_none() {
            self.board.ctx = Some(ctx.clone());
        }
        let text_copied =
            ctx.output(|o| o.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(_) | egui::OutputCommand::CopyImage(_))));
        if text_copied {
            self.forget_waiting_copy(tl!("a newer copy took their place"));
        }
        if text_copied && let Some(mut old) = self.board.putting.take() {
            old.pending.cancel();
            self.keep_the_shapes(old.copy.cut, tl!("a newer copy took their place"));
        }
        if let Some(mut putting) = self.board.putting.take() {
            match putting.pending.poll() {
                Some(answer) => self.put_ended(ctx, putting.copy, answer),
                None => {
                    if !putting.said && self.clock.now().saturating_sub(putting.since) >= SAY_AFTER {
                        putting.said = true;
                        match putting.copy.cut.take() {
                            // The copy goes on; the cut does not wait for it any longer.
                            Some(cut) => self.keep_the_shapes(Some(cut), tl!("the system clipboard has not taken them yet")),
                            None => self.set_notice(tl!("The system clipboard has not taken the copy yet")),
                        }
                    }
                    self.board.putting = Some(putting);
                }
            }
        }
        if let Some(mut reading) = self.board.reading.take() {
            if reading.serials != (self.session.copy_serial(), self.ui.generation) {
                log::debug!("a paste waiting for the system clipboard was dropped: a newer copy or another drawing");
            } else if let Some(offer) = reading.pending.poll() {
                self.read_ended(offer, reading.asks);
            } else {
                if !reading.said && self.clock.now().saturating_sub(reading.since) >= SAY_AFTER {
                    reading.said = true;
                    self.set_notice(tl!("Waiting for the system clipboard"));
                }
                self.board.reading = Some(reading);
            }
        }
        self.advance_paste_special();
        self.advance_paste_hyperlink(ctx);
        if self.board.putting.is_some() || self.board.reading.is_some() || self.paste_special_waiting() || self.paste_hyperlink_waiting() {
            ctx.request_repaint_after(LOOK_EVERY);
        }
        // A page's paste the frame did not take (a question, a text box or the File view had the keys) is gone with it: it never pastes in a later frame.
        self.board.page_paste = false;
        let takes = self.drawing_takes_the_clipboard(ctx) && !self.automated();
        if let Some(host) = self.system_clipboard.as_mut() {
            host.drawing_takes_clipboard(takes);
        }
    }

    /// What a host's answer wakes: a frame of the window, once it has drawn one.
    pub(crate) fn clipboard_wake(&self) -> Wake {
        match &self.board.ctx {
            Some(ctx) => wake(ctx),
            None => Box::new(|| {}),
        }
    }

    /// A paste of the person's, through the system clipboard: whether it waits for the clipboard's answer, or the session's copy is to be pasted now.
    pub(crate) fn paste_through_the_system(&mut self, ask: Ask) -> bool {
        // A newer paste takes the place of one that waits for a stencil's file.
        self.forget_paste_wait();
        // A copy of shapes on its way, or waiting for the handwriting face, is the newest there is: it is what a paste gives. Anything else on its way (a label's characters, a page's picture, a diagram's
        // text) is not the session's copy, and is read from the system clipboard once it is there.
        if self.board.putting.as_ref().is_some_and(|putting| putting.copy.shapes) || self.ui.handwriting.waits.holds_shapes() {
            return false;
        }
        if let Some(reading) = &mut self.board.reading {
            if reading.asks.len() < MAX_ASKS {
                reading.asks.push(ask);
            }
            return true;
        }
        let trust = self.session.holds_published_copy();
        let serials = (self.session.copy_serial(), self.ui.generation);
        let wake = self.clipboard_wake();
        let Some(host) = self.system_clipboard.as_mut() else { return false };
        let Some(pending) = host.read_shapes(trust, wake) else { return false };
        self.board.reading = Some(Reading { pending, asks: vec![ask], serials, since: self.clock.now(), said: false });
        true
    }
}

/// What `key` with `modifiers` asks of the clipboard on `os`: the keys egui-winit makes its clipboard events of. On a Mac, Control+Command+C,
/// Control+Command+X and Control+Command+V are the Mac's keys to copy and apply formatting to the selection, so there the command key counts only
/// with Control up.
fn clipboard_key(key: Key, modifiers: Modifiers, os: OperatingSystem) -> Option<Asked> {
    let command = modifiers.command && !modifiers.shift && !modifiers.alt && !(os == OperatingSystem::Mac && modifiers.ctrl);
    let windows = os == OperatingSystem::Windows;
    match key {
        Key::Copy => Some(Asked::Copy),
        Key::Cut => Some(Asked::Cut),
        Key::Paste => Some(Asked::Paste),
        Key::C if command => Some(Asked::Copy),
        Key::X if command => Some(Asked::Cut),
        Key::V if command => Some(Asked::Paste),
        Key::Insert if windows && modifiers.ctrl && !modifiers.alt && !modifiers.shift => Some(Asked::Copy),
        Key::Insert if windows && modifiers.shift && !modifiers.ctrl && !modifiers.alt => Some(Asked::Paste),
        Key::Delete if windows && modifiers.shift && !modifiers.ctrl && !modifiers.alt => Some(Asked::Cut),
        _ => None,
    }
}

fn wake(ctx: &egui::Context) -> Wake {
    let ctx = ctx.clone();
    Box::new(move || ctx.request_repaint())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/system_clipboard/window/tests.rs"]
mod tests;
