//! The question before a pattern that shapes have is deleted or cut: Delete and Cut in the menu of a pattern of Drawing Explorer. One that no shape has goes at once. The shapes
//! are not changed: their fill and line are solid and their line end is none until the drawing has a pattern of that name again.

use diacraft_engine::{Result, shown};
use diacraft_i18n::{filled, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::stencils::PatternUse;
use crate::window::theme::Tokens;

/// The most characters of a pattern's name in the question.
const NAME_SHOWN: usize = 40;

/// A pattern that is asked about.
#[derive(Clone, Debug)]
pub(crate) struct DeletePattern {
    id: u32,
    name: String,
    kind: PatternUse,
    /// How many shapes have it.
    shapes: u64,
    /// Whether it is cut, and so put on the clipboard too.
    cut: bool,
}

impl DiacraftApp {
    /// `window.deletePattern`: deletes the pattern `id` of the drawing, or cuts it, and asks first where shapes have it.
    pub(crate) fn ask_delete_pattern(&mut self, id: u32, cut: bool) -> Result<()> {
        let uses = self.execute("pattern.uses", &json!({ "pattern": id }))?;
        let shapes = uses.get("shapes").and_then(Value::as_u64).unwrap_or(0);
        if shapes == 0 {
            return self.take_out_pattern(id, cut);
        }
        let text = |key: &str| uses.get(key).and_then(Value::as_str).unwrap_or_default();
        let kind = PatternUse::from_word(text("kind")).unwrap_or(PatternUse::Fill);
        self.ui.delete_pattern = Some(DeletePattern { id, name: shown(text("name"), NAME_SHOWN), kind, shapes, cut });
        Ok(())
    }

    fn take_out_pattern(&mut self, id: u32, cut: bool) -> Result<()> {
        let done = if cut { self.cut_pattern(id) } else { self.execute("pattern.delete", &json!({ "pattern": id })) };
        done.map(|_| ())
    }

    pub(crate) fn delete_pattern_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(DeletePattern { id, name, kind, shapes, cut }) = self.ui.delete_pattern.clone() else { return };
        let words = if cut {
            tn!(
                shapes,
                "The pattern \"{name}\" is used by {n} shape in this drawing. Cut it?",
                "The pattern \"{name}\" is used by {n} shapes in this drawing. Cut it?"
            )
        } else {
            tn!(
                shapes,
                "The pattern \"{name}\" is used by {n} shape in this drawing. Delete it?",
                "The pattern \"{name}\" is used by {n} shapes in this drawing. Delete it?"
            )
        };
        let detail = match kind {
            PatternUse::Fill => tl!("Each shape stays and is drawn with a solid fill."),
            PatternUse::Line => tl!("Each shape stays and is drawn with a solid line."),
            PatternUse::End => tl!("Each line stays and is drawn without this line end."),
        };
        let heading = filled(&words, &[("name", &name)]);
        let card = Card {
            id: "card_delete_pattern",
            heading: &heading,
            detail,
            buttons: &[(tl!("OK"), "deletepattern.ok", true), (tl!("Cancel"), "deletepattern.cancel", true)],
            cancel: 1,
            enter: true,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        self.ui.delete_pattern = None;
        if answer == 0
            && let Err(e) = self.take_out_pattern(id, cut)
        {
            self.say_failure(&e);
        }
        ctx.request_repaint();
    }
}
