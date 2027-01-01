//! The question before a shape operation removes a picture: Union, Combine, Fragment, Intersect, Subtract, Join and Trim (`docs/commands/draw.md` "Pictures in an
//! operation"). A program says `drop_pictures` itself and is asked nothing. The card is that of [`crate::clipboard::BreakMaster`], with what was selected kept
//! beside the question.

use diacraft_engine::draw::{Op, pictures_dropped};
use diacraft_i18n::{filled, tl, tn};
use egui::Context;
use serde_json::json;

use super::command_of;
use crate::app::DiacraftApp;
use crate::clipboard::asked::Asked;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

/// An operation that waits for the person's answer.
#[derive(Clone, Debug)]
pub(crate) struct RemovePictures {
    asked: Asked,
    op: Op,
    /// How many pictures the operation removes.
    pictures: u64,
}

impl DiacraftApp {
    /// Whether `op` on the shapes `ids` of `page` waits for the person's answer: they are asked where the operation removes a picture. A program is not asked, and
    /// nor is a run that the engine refuses, which is refused in its words.
    pub(super) fn asks_about_pictures(&mut self, op: Op, page: u32, ids: &[u32]) -> bool {
        if !self.person_acts() {
            return false;
        }
        let pictures = self.session.document().map_or(0, |doc| pictures_dropped(doc, page, op, ids));
        if pictures == 0 || self.shape_op_verdict(op).is_err() {
            return false;
        }
        let pictures = u64::try_from(pictures).unwrap_or(u64::MAX);
        self.ui.remove_pictures = Some(RemovePictures { asked: self.asked_now(), op, pictures });
        true
    }

    /// The questions before a command takes more from shapes than its name says: the link to a master, and a picture.
    pub(crate) fn shape_questions(&mut self, ctx: &Context, t: Tokens) {
        self.break_master_card(ctx, t);
        self.remove_pictures_card(ctx, t);
    }

    /// The question before an operation removes a picture. **The words are DiaCraft's.** OK goes on and Enter is OK, Cancel and Escape change nothing; a drawing or
    /// a selection a program changed while the question was open is left as it is.
    fn remove_pictures_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(asking) = self.ui.remove_pictures.clone() else { return };
        let name = diacraft_i18n::context_text("ribbon", asking.op.name());
        // i18n: The heading of the question before a shape operation (Union, Subtract and so on) removes a picture from the drawing.
        let heading = tn!(asking.pictures, "Remove the picture?", "Remove the pictures?");
        // i18n: {op}: the name of the operation, for example Union. A picture is a photograph or a drawing shown in a shape.
        let detail = tn!(
            asking.pictures,
            "{op} uses only the outline of a picture. The picture itself is removed. You can undo this.",
            "{op} uses only the outlines of the pictures. The pictures themselves are removed. You can undo this."
        )
        .replace("{op}", name);
        let card = Card {
            id: "card_remove_pictures",
            heading: &heading,
            detail: &detail,
            buttons: &[(tl!("OK"), "removepictures.ok", true), (tl!("Cancel"), "removepictures.cancel", true)],
            cancel: 1,
            enter: true,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        self.ui.remove_pictures = None;
        if answer == 0 {
            if self.still_as_asked(&asking.asked) {
                // A refusal is said in the status bar by the command itself.
                let _ = self.execute(command_of(asking.op), &json!({"drop_pictures": true}));
            } else {
                // i18n: {op}: the name of the operation, for example Union.
                let words = filled(tl!("The drawing changed while the question was open: choose {op} again."), &[("op", name)]);
                self.set_notice(&words);
            }
        }
        ctx.request_repaint();
    }
}
