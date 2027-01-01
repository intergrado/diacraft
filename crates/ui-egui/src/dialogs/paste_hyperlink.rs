//! Paste as Hyperlink: Home › Clipboard › Paste › Paste as Hyperlink.
//!
//! DiaCraft shapes on the system clipboard that name the file they were copied from give a link to that file; with none, a list of
//! files copied in the file manager gives a link to the first of them, and with none plain text that is one web, FTP, mail or file address gives a
//! link to it. The link goes on each shape selected, or on the page on view when none is, and no shape is made. It is `edit.paste_hyperlink`, one undo
//! step, and anything else is refused in words with nothing pasted. No file is opened or looked at. The item is quiet with no drawing, with a
//! text box open, for a program's call and with no host that lists the clipboard's formats, and an open Paste menu waits for that list.
//! The list and the read are the host's, on its own thread, polled each frame (`advance_paste_hyperlink`), so the window never blocks.
//! `docs/commands/clipboard.md`, "Paste as Hyperlink", gives the rules.

use diacraft_engine::EngineError;
use diacraft_engine::draw::links::address_in;
use diacraft_engine::external::Content;
use diacraft_engine::native_fragment;
use diacraft_i18n::{filled, n_, reason, tl};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::host::system_clipboard::{Listed, OneRead, PasteFormat, PendingAnswer, ShapesOffer};

const COMMAND: &str = "window.pasteAsHyperlink";

/// What is said when the clipboard holds no DiaCraft shapes, no file and no address.
pub const NOTHING: &str = n_!("Nothing was pasted: the clipboard holds no file, no address and no DiaCraft shapes to link to");

/// What is said when the clipboard's text is not one address.
pub(crate) const NOT_AN_ADDRESS: &str = n_!("Nothing was pasted: the clipboard's text is not one web, FTP, mail or file address");

/// What is said when the shapes on the clipboard name no file (DiaCraft's own words).
pub(crate) const NO_FILE: &str = n_!(
    "Nothing was pasted: the shapes on the clipboard name no drawing file to link to (they were copied from a drawing never saved, or in a browser)"
);

/// What is said when the clipboard changed while it was read.
pub const CHANGED: &str = n_!("Nothing was pasted: the system clipboard changed while it was read");

/// A Paste as Hyperlink on its way: the list of the clipboard's formats, then the read of the one that gives the link.
pub(crate) struct LinkReading {
    phase: Phase,
    /// The page on view when it was asked, and the shapes that were selected on it.
    on: On,
    /// The window's generation of the drawing when it was asked: another drawing drops it.
    generation: u64,
}

enum Phase {
    Listing(Box<dyn PendingAnswer<Result<Listed, String>>>),
    /// The read of one format, by the format it reads.
    Reading(PasteFormat, Box<dyn PendingAnswer<OneRead>>),
}

/// The list of the clipboard's formats the open menu asked for, which says whether its Paste is quiet.
pub(crate) struct LinkProbe {
    pending: Option<Box<dyn PendingAnswer<Result<Listed, String>>>>,
    /// The formats it listed, once listed; why it could not be listed.
    listed: Option<Result<Listed, String>>,
    generation: u64,
    /// The pass of the window that last drew the item: one that is not drawn drops it.
    kept: u64,
}

/// A page, and the shapes of it that get the link: none for the page itself.
type On = (u32, Vec<u32>);

impl DiacraftApp {
    /// Whether Paste as Hyperlink can run now, and if not why: a drawing, no text box, a person's call, a system clipboard whose formats can be listed, and,
    /// while the Paste menu lists them, a clipboard that holds DiaCraft shapes, a list of files or text.
    pub(crate) fn paste_hyperlink_enabled(&self) -> Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        if self.ui.edit.editing_text() {
            // i18n: A key is a key of the keyboard.
            return Err("a text box is open: its text is pasted by its own key".to_owned());
        }
        if self.automated() {
            return Err(
                // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
                "a program's call does not read the system clipboard: edit.paste_hyperlink makes a link to the address it is given".to_owned(),
            );
        }
        if !self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats()) {
            return Err("there is no system clipboard here whose formats can be listed".to_owned());
        }
        match self.board.link_probe.as_ref().filter(|probe| probe.generation == self.ui.generation).map(|probe| &probe.listed) {
            Some(None) => Err("reading what the clipboard holds".to_owned()),
            Some(Some(Ok(listed))) if first_source(&listed.formats).is_none() => {
                Err("the clipboard holds no file, no address and no DiaCraft shapes to link to".to_owned())
            }
            // Not listed (the menu is closed), listed with something to read, or a list that failed: the command reads and says what it found.
            None | Some(Some(Ok(_) | Err(_))) => Ok(()),
        }
    }

    /// The verdict of the open text's Paste while the menu lists the clipboard's formats: `None` where the window cannot list them before the
    /// paste key (no host, a browser, or a program's frame), where the row's own rule stands.
    pub(crate) fn text_paste_verdict(&self) -> Option<Result<(), String>> {
        if self.automated() || !self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats()) {
            return None;
        }
        let probe = self.board.link_probe.as_ref().filter(|probe| probe.generation == self.ui.generation);
        Some(match probe.and_then(|probe| probe.listed.as_ref()) {
            None => Err("reading what the clipboard holds".to_owned()),
            Some(Ok(listed)) if listed.formats.contains(&PasteFormat::Text) => Ok(()),
            Some(Ok(_)) => Err("the clipboard holds no text".to_owned()),
            // A list that failed leaves the paste to the key, which reads the clipboard when it is pressed.
            Some(Err(_)) => Ok(()),
        })
    }

    /// The open Paste menu draws the item in this pass: its list of the clipboard's formats is kept, and started when there is none.
    pub(crate) fn keep_link_probe(&mut self, ctx: &egui::Context) {
        self.keep_clipboard_probe(ctx, self.paste_hyperlink_lists());
    }

    /// The menu of the open text draws its Paste row in this pass: its list of the clipboard's formats is kept, and started when there is none.
    pub(crate) fn keep_text_paste_probe(&mut self, ctx: &egui::Context) {
        let lists = !self.automated() && self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats());
        self.keep_clipboard_probe(ctx, lists);
    }

    /// Keeps the list of the clipboard's formats while a menu asks for it, and starts one when `start` says the host can list them.
    fn keep_clipboard_probe(&mut self, ctx: &egui::Context, start: bool) {
        let pass = ctx.cumulative_pass_nr();
        let generation = self.ui.generation;
        if let Some(probe) = self.board.link_probe.as_mut().filter(|probe| probe.generation == generation) {
            probe.kept = pass;
            return;
        }
        let wake = self.clipboard_wake();
        let pending = if start { self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)) } else { None };
        // A host that cannot list leaves the item quiet by its own rule: nothing is kept.
        self.board.link_probe = pending.map(|pending| LinkProbe { pending: Some(pending), listed: None, generation, kept: pass });
    }

    /// Whether the item would be listed for: everything [`Self::paste_hyperlink_enabled`] asks but what the clipboard holds.
    fn paste_hyperlink_lists(&self) -> bool {
        self.session().document().is_some()
            && !self.ui.edit.editing_text()
            && !self.automated()
            && self.system_clipboard.as_ref().is_some_and(|host| host.lists_formats())
    }

    /// Starts Paste as Hyperlink: the clipboard's formats are listed, then the one that gives the link is read (`advance_paste_hyperlink`). The link goes on the
    /// shapes selected now, else on the page on view.
    pub(crate) fn paste_as_hyperlink(&mut self) -> diacraft_engine::Result<()> {
        if self.board.link.is_some() {
            return Err(failed("a Paste as Hyperlink is still reading the system clipboard"));
        }
        let page = self.current_page().ok_or_else(|| failed("no document open"))?;
        let on = self.shapes_selected().unwrap_or((page, Vec::new()));
        let wake = self.clipboard_wake();
        let pending =
            self.system_clipboard.as_mut().and_then(|host| host.list_formats(wake)).ok_or_else(|| failed("the system clipboard cannot be listed"))?;
        self.board.link = Some(LinkReading { phase: Phase::Listing(pending), on, generation: self.ui.generation });
        Ok(())
    }

    /// Whether an answer of the host is awaited: the Paste menu's list, or a Paste as Hyperlink on its way.
    pub(crate) fn paste_hyperlink_waiting(&self) -> bool {
        self.board.link.is_some() || self.board.link_probe.as_ref().is_some_and(|probe| probe.pending.is_some())
    }

    /// The frame's look at the answers of the host: the Paste menu's list, dropped once the menu is no longer drawn, and a Paste as Hyperlink on its way.
    pub(crate) fn advance_paste_hyperlink(&mut self, ctx: &egui::Context) {
        let generation = self.ui.generation;
        let pass = ctx.cumulative_pass_nr();
        if self.board.link_probe.as_ref().is_some_and(|probe| probe.generation != generation || probe.kept < pass) {
            self.board.link_probe = None;
        }
        if let Some(probe) = self.board.link_probe.as_mut()
            && let Some(answer) = probe.pending.as_mut().and_then(|pending| pending.poll())
        {
            probe.pending = None;
            probe.listed = Some(answer);
        }
        let Some(reading) = self.board.link.take() else { return };
        if reading.generation != generation {
            log::debug!("a Paste as Hyperlink was dropped: another drawing");
            return;
        }
        let LinkReading { phase, on, .. } = reading;
        match phase {
            Phase::Listing(mut pending) => match pending.poll() {
                None => self.board.link = Some(LinkReading { phase: Phase::Listing(pending), on, generation }),
                Some(Err(why)) => {
                    self.set_notice(&filled(tl!("Nothing was pasted: the system clipboard could not be read: {why}"), &[("why", &reason(&why))]));
                }
                Some(Ok(listed)) => {
                    let Some(format) = first_source(&listed.formats) else {
                        self.set_notice(diacraft_i18n::text(NOTHING));
                        return;
                    };
                    let wake = self.clipboard_wake();
                    match self.system_clipboard.as_mut().and_then(|host| host.read_format(format, Some(listed.snapshot), wake)) {
                        Some(pending) => self.board.link = Some(LinkReading { phase: Phase::Reading(format, pending), on, generation }),
                        None => self.set_notice(tl!("Nothing was pasted: the system clipboard cannot be read")),
                    }
                }
            },
            Phase::Reading(format, mut pending) => match pending.poll() {
                None => self.board.link = Some(LinkReading { phase: Phase::Reading(format, pending), on, generation }),
                Some(OneRead::Changed) => self.set_notice(diacraft_i18n::text(CHANGED)),
                Some(OneRead::Read(offer)) => {
                    let made = link_of(format, &offer).and_then(|address| self.paste_link(&address, &on).map_err(|e| refusal_words(&e)));
                    if let Err(words) = made {
                        self.set_notice(&words);
                    }
                }
            },
        }
    }

    /// `edit.paste_hyperlink` of `address` on the shapes of `on`, which stay selected, or on the page itself. A page shows no mark of its links, so the status bar says where they are.
    fn paste_link(&mut self, address: &str, (page, ids): &On) -> diacraft_engine::Result<()> {
        let ids = if ids.is_empty() { Value::Null } else { json!(ids) };
        let answer = self.execute("edit.paste_hyperlink", &json!({"address": address, "page": page, "ids": ids}))?;
        if answer.get("on").and_then(Value::as_str) == Some("page") {
            self.set_notice(tl!("The link was added to the page. Right-click an empty part of the page to see its links."));
        }
        Ok(())
    }
}

fn failed(msg: impl Into<String>) -> EngineError {
    EngineError::Failed { cmd: COMMAND.to_owned(), msg: msg.into() }
}

/// The format Paste as Hyperlink reads of those the clipboard holds, if one may give a link: DiaCraft's shapes when they are there, as a plain Paste takes them first, else the first of a list of files, else the plain text. The files come
/// before the text because a file manager puts their names beside them as text.
fn first_source(held: &[PasteFormat]) -> Option<PasteFormat> {
    let sources = [(PasteFormat::Shapes, PasteFormat::Shapes), (PasteFormat::Files, PasteFormat::FirstFile), (PasteFormat::Text, PasteFormat::Text)];
    sources.into_iter().find(|(source, _)| held.contains(source)).map(|(_, read)| read)
}

/// The address of the link that the read of `format` gives, or why it gives none, as a sentence.
fn link_of(format: PasteFormat, offer: &ShapesOffer) -> Result<String, String> {
    match offer {
        ShapesOffer::Shapes(bytes) => match native_fragment::source_of(bytes) {
            Ok(Some(path)) => Ok(path),
            Ok(None) => Err(diacraft_i18n::text(NO_FILE).to_owned()),
            Err(why) => Err(filled(tl!("Nothing was pasted: {why}"), &[("why", &reason(&why.to_string()))])),
        },
        ShapesOffer::External(content) => match &content.content {
            // The path of a file is an address as it is, with its blanks and signs.
            Content::Text(path) if format == PasteFormat::FirstFile => Ok(path.to_string()),
            Content::Text(text) => address_in(text).map(str::to_owned).ok_or_else(|| diacraft_i18n::text(NOT_AN_ADDRESS).to_owned()),
            Content::Picture(_) | Content::Shapes(_) | Content::Files(_) => Err(diacraft_i18n::text(NOTHING).to_owned()),
        },
        ShapesOffer::Refused(why) => Err(filled(tl!("Nothing was pasted: {why}"), &[("why", &reason(why))])),
        ShapesOffer::Unreadable(why) => {
            Err(filled(tl!("Nothing was pasted: the system clipboard could not be read: {why}"), &[("why", &reason(why))]))
        }
        ShapesOffer::Unavailable => Err(tl!("Nothing was pasted: the system clipboard cannot be reached").to_owned()),
        ShapesOffer::Own | ShapesOffer::Other | ShapesOffer::Empty | ShapesOffer::Waits { .. } => Err(diacraft_i18n::text(NOTHING).to_owned()),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/paste_hyperlink/tests.rs"]
mod tests;
