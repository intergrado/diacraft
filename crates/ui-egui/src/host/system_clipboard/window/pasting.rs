//! What a paste does with what the system clipboard held: what the session makes of it, and the paste of its own copy or of another program's content.

use std::sync::Arc;

use diacraft_engine::{ClipboardOffer, Received};
use diacraft_i18n::{reason, tl};
use serde_json::{Value, json};

use super::super::ShapesOffer;
use super::Ask;
use crate::answer::ids_of;
use crate::app::DiacraftApp;
use crate::window::sentence::capitalised;

impl DiacraftApp {
    /// What the session makes of what the system clipboard held (`Session::receive_clipboard`).
    fn received(&mut self, offer: &ShapesOffer) -> diacraft_engine::Result<Received> {
        let offer = match offer {
            ShapesOffer::Own => ClipboardOffer::Own,
            ShapesOffer::Shapes(bytes) => ClipboardOffer::Shapes(bytes),
            ShapesOffer::Other => ClipboardOffer::Other,
            ShapesOffer::Empty => ClipboardOffer::Empty,
            ShapesOffer::Unreadable(why) => ClipboardOffer::Unreadable(why),
            ShapesOffer::Unavailable => ClipboardOffer::Unavailable,
            ShapesOffer::External(content) => ClipboardOffer::External(content),
            ShapesOffer::Refused(why) => ClipboardOffer::Refused(why),
            // The window keeps a diagram that waits (`waiting.rs`): the session is told of it once it is read.
            ShapesOffer::Waits { .. } => ClipboardOffer::Other,
        };
        self.session.receive_clipboard(offer)
    }

    /// Pastes `offer`, what one read of the system clipboard found, where `ask` says (Paste Special): the shapes by `edit.paste`, another program's content by
    /// `edit.paste_external`, each one undo step with what it made selected. An error says why nothing was pasted.
    pub(crate) fn paste_offer_at(&mut self, offer: &ShapesOffer, ask: Ask) -> diacraft_engine::Result<()> {
        self.forget_paste_wait();
        if let ShapesOffer::Waits { kind, bytes, stencils } = offer {
            self.wait_for_paste(Some(*kind), Arc::clone(bytes), stencils, vec![ask], 0);
            return Ok(());
        }
        let received = self.received(offer);
        if self.shapes_wait(offer, &received, &[ask]) {
            return Ok(());
        }
        match received? {
            Received::Local | Received::Replaced => self.paste_the_sessions_copy(ask),
            Received::External => {
                self.paste_the_external_content(ask)?;
                if let ShapesOffer::External(content) = offer {
                    self.offer_the_drawing(content);
                }
                Ok(())
            }
            Received::Stale => Err(diacraft_engine::EngineError::Failed {
                cmd: "edit.paste".to_owned(),
                msg: "the system clipboard holds nothing DiaCraft can paste".to_owned(),
            }),
        }
    }

    pub(super) fn read_ended(&mut self, offer: ShapesOffer, asks: Vec<Ask>) {
        if let ShapesOffer::Waits { kind, bytes, stencils } = &offer {
            self.wait_for_paste(Some(*kind), Arc::clone(bytes), stencils, asks, 0);
            return;
        }
        let received = self.received(&offer);
        if self.shapes_wait(&offer, &received, &asks) {
            return;
        }
        match received {
            Ok(Received::Local | Received::Replaced) => {
                for ask in asks {
                    if let Err(e) = self.paste_the_sessions_copy(ask) {
                        self.say_failure(&e);
                        break;
                    }
                }
            }
            Ok(Received::External) => {
                for ask in asks {
                    if let Err(e) = self.paste_the_external_content(ask) {
                        self.say_failure(&e);
                        break;
                    }
                }
                if let ShapesOffer::External(content) = &offer {
                    self.offer_the_drawing(content);
                }
            }
            Ok(Received::Stale) => self.set_notice(tl!("The system clipboard holds nothing DiaCraft can paste")),
            Err(e) => self.say_failure(&e),
        }
    }

    /// `edit.paste_external` of what the session received where `ask` says; the shapes made are selected and what was left out is said.
    fn paste_the_external_content(&mut self, ask: Ask) -> diacraft_engine::Result<()> {
        let answer = self.execute("edit.paste_external", &ask.params())?;
        let shapes = ids_of(&answer, "ids");
        self.use_up_click(&shapes);
        self.select_if_shown(ask.page, &shapes);
        let notes: Vec<_> = answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(reason).collect();
        if !notes.is_empty() {
            self.set_notice(&capitalised(&notes.join("; ")));
        }
        Ok(())
    }

    /// `edit.paste` of the session's copy where `ask` says, with the shapes selected on that page, for a paste with no place (a paste with the originals selected steps from them);
    /// the shapes pasted are selected.
    pub(crate) fn paste_the_sessions_copy(&mut self, ask: Ask) -> diacraft_engine::Result<()> {
        let mut params = ask.params();
        let selection = self.ui.edit.selection();
        if self.ui.edit.selection_page() == Some(ask.page)
            && !selection.is_empty()
            && let Some(map) = params.as_object_mut()
        {
            map.insert("selected".to_owned(), json!(selection));
        }
        let answer = self.execute("edit.paste", &params)?;
        let shapes = ids_of(&answer, "ids");
        self.use_up_click(&shapes);
        self.select_if_shown(ask.page, &shapes);
        Ok(())
    }

    /// Selects `shapes` of `page` in the view in front, **only if that view shows the page**: a paste that waited for the system clipboard goes to the page it was asked for, and
    /// the view in front may have gone to another page or another view meanwhile.
    fn select_if_shown(&mut self, page: u32, shapes: &[u32]) {
        if self.current_page() == Some(page) {
            self.select(shapes);
        }
    }
}
