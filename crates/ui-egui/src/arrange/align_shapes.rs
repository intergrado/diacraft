//! Align Shapes in the window: the dialog that F8 and the search box open.
//!
//! The window is thin: OK sends one `shape.align_shapes` for the shapes selected on the page on view, with both directions and the box **Create guide and glue shapes to it**, in one undo step,
//! **Align Shapes**. With None in both directions OK closes and sends nothing. Each direction has one button pressed at a time, and both begin with None. The dialog is greyed with fewer than two
//! shapes selected, in the words the Align menu has; guides selected beside the shapes are left out.

use std::sync::Arc;

use egui::{Context, CornerRadius, Galley, Id, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Value, json};

use diacraft_i18n::{context_text, n_, nc_, reason, tl, tn};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The buttons of **Vertical alignment**. `Center` is the middle of the boxes.
const VERTICAL: [Button; 4] = [("top", n_!("Top")), ("middle", n_!("Center")), ("bottom", n_!("Bottom")), ("none", nc_!("dialog.align", "None"))];

/// The buttons of **Horizontal alignment**.
const HORIZONTAL: [Button; 4] = [("left", n_!("Left")), ("center", n_!("Center")), ("right", n_!("Right")), ("none", nc_!("dialog.align", "None"))];

/// The name of the command in refusals.
const ID: &str = "window.alignShapes";

/// The Align Shapes dialog while it is open.
pub(crate) struct AlignShapesDialog {
    /// The word of the button pressed for **Vertical alignment**.
    vertical: &'static str,
    /// The word of the button pressed for **Horizontal alignment**.
    horizontal: &'static str,
    /// The box **Create guide and glue shapes to it**.
    guide: bool,
    error: Option<String>,
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
}

/// A button of a direction: the word `vertical` or `horizontal` takes, and its name.
type Button = (&'static str, &'static str);

impl DiacraftApp {
    /// What the Align Shapes dialog has chosen (`None`: it is closed): the two words and the box. For the window state, tests and agents.
    pub(crate) fn align_shapes_state(&self) -> Option<Value> {
        self.ui.align_shapes.as_ref().map(|d| json!({"vertical": d.vertical, "horizontal": d.horizontal, "guide": d.guide}))
    }

    /// Opens the Align Shapes dialog with None in both directions and the box clear; one that is open stays as it is.
    pub(crate) fn open_align_shapes(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.align_shapes.is_some() {
            return Ok(());
        }
        self.align_verdict().map_err(|msg| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg })?;
        self.ui.align_shapes = Some(AlignShapesDialog { vertical: "none", horizontal: "none", guide: false, error: None });
        Ok(())
    }

    pub(crate) fn close_align_shapes(&mut self) {
        self.ui.align_shapes = None;
    }

    /// OK of the dialog: one `shape.align_shapes`, or nothing with None in both directions.
    fn apply_align_shapes(&mut self) {
        let Some(d) = self.ui.align_shapes.as_ref() else { return };
        let (vertical, horizontal, guide) = (d.vertical, d.horizontal, d.guide);
        if vertical == "none" && horizontal == "none" {
            self.close_align_shapes();
            return;
        }
        let sent = self.selection_target(ID).and_then(|(page, ids)| {
            let params = json!({"ids": ids, "vertical": vertical, "horizontal": horizontal, "guide": guide, "page": page});
            self.send_align_shapes(page, &ids, &params)
        });
        match sent {
            Ok(said) => {
                self.close_align_shapes();
                if let Some(said) = said {
                    self.set_notice(&said);
                }
            }
            Err(e) => {
                if let Some(d) = self.ui.align_shapes.as_mut() {
                    d.error = Some(refusal_words(&e));
                }
            }
        }
    }

    /// Sends `params` to `shape.align_shapes` and gives what the status bar is to say: what the engine says of the shapes a move lock held, and how many a guide could not hold.
    fn send_align_shapes(&mut self, page: u32, ids: &[u32], params: &Value) -> diacraft_engine::Result<Option<String>> {
        // A label being typed is sent first, as Align sends it.
        self.commit_pending_text();
        let before = self.session.revision();
        let answer = self.execute("shape.align_shapes", params)?;
        if self.session.revision() != before {
            self.keep_preview(page, ids);
        }
        let mut words: Vec<String> = answer["says"].as_str().map(|says| reason(says).into_owned()).into_iter().collect();
        let loose = answer["loose"].as_array().map_or(0, Vec::len);
        if loose > 0 {
            words.push(loose_words(loose));
        }
        Ok((!words.is_empty()).then(|| words.join(" ")))
    }

    /// The dialog over the window.
    pub(crate) fn align_shapes_dialogs(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.align_shapes.take() else { return };
        let mut pressed = Pressed::default();
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("align_shapes_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(360.0);
            crate::window::widgets::dialog_title(ui, &t, tl!("Align Shapes"));
            ui.add_space(8.0);
            group(ui, tl!("Vertical alignment"), "vertical", &VERTICAL, &mut d.vertical, &mut seen, &t);
            ui.add_space(8.0);
            group(ui, tl!("Horizontal alignment"), "horizontal", &HORIZONTAL, &mut d.horizontal, &mut seen, &t);
            ui.add_space(8.0);
            let text = RichText::new(tl!("Create guide and glue shapes to it")).font(theme::font(size::LABEL)).color(t.text);
            let check = ui.add(egui::Checkbox::new(&mut d.guide, text));
            seen.push(("alignshapes.guide".to_owned(), check.rect, true));
            ui.add_space(6.0);
            if let Some(error) = &d.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("alignshapes.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                widgets::dialog_help(ui, "align_shapes", None);
                for (label, key, ok) in [(tl!("OK"), "alignshapes.ok", true), (tl!("Cancel"), "alignshapes.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        pressed.cancel |= widgets::take_escape(ctx, self.ui.menu_was_open);
        pressed.ok |= widgets::take_default_enter(ctx, self.ui.menu_was_open);
        self.ui.align_shapes = Some(d);
        if pressed.cancel {
            self.close_align_shapes();
        } else if pressed.ok {
            self.apply_align_shapes();
        }
    }
}

/// What the status bar says of the `n` shapes that no guide holds.
fn loose_words(n: usize) -> String {
    let count = u64::try_from(n).unwrap_or(u64::MAX);
    tn!(
        count,
        "{n} shape is not glued to the guide: a line, a shape in a group, a turned shape whose outline is off the guide and one a move lock kept off its guide cannot be.",
        "{n} shapes are not glued to the guide: a line, a shape in a group, a turned shape whose outline is off the guide and one a move lock kept off its guide cannot be."
    )
}

/// The height the names of a direction's buttons need at `width`: the tallest of them, since a name may wrap in a language with longer words.
fn names_height(painter: &Painter, list: &[Button; 4], width: f32, t: &Tokens) -> f32 {
    list.iter().map(|button| name_galley(painter, button.1, width, t.text).size().y).fold(0.0, f32::max)
}

/// A name laid out in `width`, in `colour`.
fn name_galley(painter: &Painter, name: &str, width: f32, colour: egui::Color32) -> Arc<Galley> {
    painter.layout(context_text("dialog.align", name).to_owned(), theme::font(size::LABEL), colour, width)
}

/// One direction: a title and four buttons in a row, each a picture above its name, of which one is pressed. A button is known by `alignshapes.<direction>.<word>`.
fn group(ui: &mut Ui, title: &str, key: &str, list: &[Button; 4], how: &mut &'static str, seen: &mut Vec<(String, Rect, bool)>, t: &Tokens) {
    ui.label(RichText::new(title).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - gap * 3.0) / 4.0).max(40.0);
    let height = 6.0 + 24.0 + 4.0 + names_height(ui.painter(), list, width - 6.0, t) + 6.0;
    ui.horizontal(|ui| {
        for &(word, name) in list {
            let on = *how == word;
            let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let visuals = ui.style().interact_selectable(&resp, on);
            ui.painter().rect(rect, CornerRadius::same(3), visuals.bg_fill, visuals.bg_stroke, StrokeKind::Inside);
            let picture = Rect::from_min_size(Pos2::new(rect.center().x - 16.0, rect.min.y + 6.0), vec2(32.0, 24.0));
            glyph(ui.painter(), picture, word, key == "vertical", t);
            let colour = if on { visuals.fg_stroke.color } else { t.text };
            let galley = name_galley(ui.painter(), name, width - 6.0, colour);
            ui.painter().galley(Pos2::new(rect.center().x - galley.size().x / 2.0, picture.bottom() + 4.0), galley, colour);
            widgets::name_toggle(&resp, true, on, context_text("dialog.align", name));
            seen.push((format!("alignshapes.{key}.{word}"), rect, true));
            if resp.clicked() {
                *how = word;
            }
        }
    });
}

/// A small picture of what a button makes: a line and two bars that end on it or stand centred on it, or for None two bars with no line. A vertical direction has upright bars and a level line.
fn glyph(painter: &Painter, rect: Rect, word: &str, vertical: bool, t: &Tokens) {
    // Along the direction of the alignment, from the start of the picture: the two bars' lengths are fixed, and where each begins is the word's.
    let span = if vertical { rect.height() } else { rect.width() };
    let (long, short) = (span * 0.85, span * 0.5);
    let (first, second, line) = match word {
        "left" | "top" => (2.0, 2.0, Some(1.0)),
        "right" | "bottom" => (span - long - 2.0, span - short - 2.0, Some(span - 1.0)),
        "center" | "middle" => ((span - long) / 2.0, (span - short) / 2.0, Some(span / 2.0)),
        _ => (1.0, span - short - 1.0, None),
    };
    for (from, length, across) in [(first, long, 3.0_f32), (second, short, 14.0)] {
        let r = if vertical {
            Rect::from_min_size(Pos2::new(rect.min.x + across + 4.0, rect.min.y + from), vec2(7.0, length))
        } else {
            Rect::from_min_size(Pos2::new(rect.min.x + from, rect.min.y + across), vec2(length, 7.0))
        };
        painter.rect(r, CornerRadius::same(1), t.icon_fill, Stroke::new(1.0, t.icon_ink), StrokeKind::Inside);
    }
    if let Some(at) = line {
        let ends = if vertical {
            [Pos2::new(rect.min.x, rect.min.y + at), Pos2::new(rect.max.x, rect.min.y + at)]
        } else {
            [Pos2::new(rect.min.x + at, rect.min.y), Pos2::new(rect.min.x + at, rect.max.y)]
        };
        painter.line_segment(ends, Stroke::new(1.0, t.accent));
    }
}
