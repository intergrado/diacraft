//! Putting a copy on the system clipboard: the item of it, and the wait for the handwriting face its pictures draw words in (`face_waits.rs`).

use diacraft_i18n::tl;

use super::{PageCopy, PageSent, Putting, ReadyCopy, Sent, SystemCopy, joined_reasons, page_not_copied, wake};
use crate::app::DiacraftApp;
use crate::host::system_clipboard::Put;
use crate::host::system_clipboard::label_text::text_item;
use crate::host::system_clipboard::offer::{Platform, copy_item, page_picture_item};
use crate::window::fonts::words_need_handwriting;

impl DiacraftApp {
    /// Puts a copy on the system clipboard: on the host's, else its text (the labels', or the characters copied from one) through egui. **One of the two, never
    /// both**: egui's text would take the clipboard from the item. A copy whose pictures draw words in a handwriting face the window has not got waits for it.
    pub(crate) fn send_system_copy(&mut self, ctx: &egui::Context, copy: SystemCopy) {
        // A newer copy takes the place of one that waits or is on its way, which is given up if it has not begun.
        self.forget_waiting_copy(tl!("a newer copy took their place"));
        if let Some(mut old) = self.board.putting.take() {
            old.pending.cancel();
            self.keep_the_shapes(old.copy.cut, tl!("a newer copy took their place"));
        }
        let waits = self.copy_needs_handwriting(&copy) && self.fetch_handwriting(ctx);
        let Some(ready) = self.ready_copy(ctx, copy) else { return };
        if waits {
            self.ui.handwriting.waits.hold_copy(ready);
            ctx.request_repaint();
            return;
        }
        self.put_on_the_host(ctx, ready.item, ready.sent);
    }

    /// Whether the pictures of `copy` draw words in a face the window has not got: those of a page, or of the shapes copied from the page on view.
    fn copy_needs_handwriting(&mut self, copy: &SystemCopy) -> bool {
        if self.system_clipboard.is_none() || !self.handwriting_is_missing() {
            return false;
        }
        let page = match &copy.page {
            Some(page) => Some(page.page),
            None => self.current_page().filter(|_| copy.shapes && copy.label.is_none()),
        };
        page.zip(self.session.document()).is_some_and(|(page, doc)| words_need_handwriting(doc, &[page]))
    }

    /// A copy that waited for the face goes to the system clipboard. A newer copy would have taken its place before.
    pub(crate) fn copy_asked(&mut self, ctx: &egui::Context, ready: ReadyCopy) {
        let ReadyCopy { item, mut sent, generation } = ready;
        // Another drawing's count of copies says nothing about this one.
        if generation != self.ui.generation {
            sent.serial = self.session.copy_serial();
        }
        // The system clipboard's time to take a cut's shapes runs from now.
        if let Some(cut) = &mut sent.cut {
            cut.asked = self.clock.now();
        }
        self.put_on_the_host(ctx, item, sent);
    }

    /// The person gave up the copy that waits: the system clipboard is not written.
    pub(crate) fn cancel_waiting_copy(&mut self) {
        self.forget_waiting_copy(tl!("the copy was canceled"));
    }

    /// Drops the copy that waits, saying why a cut of it takes nothing off the page.
    pub(super) fn forget_waiting_copy(&mut self, why: &str) {
        if let Some(copy) = self.ui.handwriting.waits.take_copy() {
            self.keep_the_shapes(copy.sent.cut, why);
        }
    }

    /// Makes the item of `copy`. `None` when nothing goes to the system clipboard, which has then been said.
    fn ready_copy(&mut self, ctx: &egui::Context, copy: SystemCopy) -> Option<ReadyCopy> {
        if let Some(page) = copy.page {
            return self.ready_page_picture(page, copy.serial);
        }
        let mut cut = copy.cut;
        if self.system_clipboard.is_none() {
            self.keep_the_shapes(cut, tl!("there is no system clipboard"));
            if !copy.labels.is_empty() {
                ctx.copy_text(copy.labels);
            }
            return None;
        }
        let (fragment, stays) = if copy.shapes { self.fragment_to_put(cut.is_some()) } else { (None, None) };
        // The pictures are of the copy the fragment is of: made when the clipboard asks for them.
        let picture = if copy.shapes { self.picture_of_the_copy(ctx) } else { None };
        if let Some(why) = &stays {
            self.keep_the_shapes(cut.take(), why);
        }
        if let Some(fragment) = &fragment
            && let Err(why) = self.session.clipboard_offered(fragment)
        {
            self.say_failure(&why);
        }
        let platform = self.board.copy_platform.unwrap_or_else(Platform::current);
        let (item, notes) = match &copy.label {
            Some(offers) => text_item(offers, platform, self.in_browser()),
            None => copy_item(fragment.as_deref(), &copy.labels, picture.as_ref(), platform),
        };
        if !notes.is_empty() {
            self.set_notice(&joined_reasons(&notes));
        }
        if item.is_empty() {
            self.keep_the_shapes(cut, tl!("they could not be put on the system clipboard"));
            return None;
        }
        let sent = Sent { labels: copy.labels, shapes: copy.shapes, fragment, serial: copy.serial, cut, page: None };
        Some(ReadyCopy { item, sent, generation: self.ui.generation })
    }

    /// Puts an item on the host's system clipboard: how it began is how it goes on (a put that is still under way is polled by the frame).
    fn put_on_the_host(&mut self, ctx: &egui::Context, item: diacraft_clipboard::Item, sent: Sent) {
        let Some(host) = self.system_clipboard.as_mut() else { return };
        match host.put(item, wake(ctx)) {
            Put::Done(written) => self.put_ended(ctx, sent, Ok(written)),
            Put::Failed(why) => self.put_ended(ctx, sent, Err(why)),
            Put::Running(pending) => self.board.putting = Some(Putting { pending, copy: sent, since: self.clock.now(), said: false }),
        }
    }

    /// Copy Page as Picture: the pictures of the page alone go on the system clipboard, in the item of
    /// [`page_picture_item`], with no shapes, no labels and no text. The shapes of the session's copy are not on the clipboard now: a paste reads what is there.
    fn ready_page_picture(&mut self, page: PageCopy, serial: u64) -> Option<ReadyCopy> {
        if self.system_clipboard.is_none() {
            self.set_notice(&tl!("The picture of page {page} was not copied: there is no system clipboard").replace("{page}", &page.name));
            return None;
        }
        let platform = self.board.copy_platform.unwrap_or_else(Platform::current);
        let (item, notes) = page_picture_item(&page.picture, platform);
        if item.is_empty() {
            let why = if notes.is_empty() { tl!("nothing of it could be offered").to_owned() } else { joined_reasons(&notes) };
            self.set_notice(&page_not_copied(&page.name, &why));
            return None;
        }
        let sent = Sent { labels: String::new(), shapes: false, fragment: None, serial, cut: None, page: Some(PageSent { name: page.name, notes }) };
        Some(ReadyCopy { item, sent, generation: self.ui.generation })
    }
}
