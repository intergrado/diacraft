//! The card that says what waits for the handwriting face, over the foot of the window: each with a Cancel button, and, once the face cannot be had,
//! with Try Again and Use Stand-in Typeface as well. It is no modal: the window keeps taking keys and the pointer.

use diacraft_i18n::{filled, tl};
use egui::{Align2, Context, CornerRadius, Frame, Id, Margin, Order, Stroke, Ui, vec2};

use crate::app::DiacraftApp;
use crate::window::fonts::face_waits::Wait;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// How far the card's foot is from the window's, in points: clear of the status bar.
const ABOVE_FOOT: f32 = 48.0;

/// The most width its words take.
const WORDS_WIDTH: f32 = 440.0;

/// What a person did on the card.
#[derive(Clone, Copy)]
enum Pressed {
    Cancel,
    Again,
    StandIn,
}

impl DiacraftApp {
    /// Draws the card while something waits, and does what was pressed on it.
    pub(crate) fn face_wait_card(&mut self, ctx: &Context, t: Tokens) {
        let kinds: Vec<Wait> = self.ui.handwriting.waits.kinds().collect();
        if kinds.is_empty() {
            return;
        }
        let failed = self.ui.handwriting.failed();
        let foot = ctx.content_rect().center_bottom() - vec2(0.0, ABOVE_FOOT);
        let mut pressed = None;
        egui::Area::new(Id::unique("face_wait")).order(Order::Foreground).pivot(Align2::CENTER_BOTTOM).fixed_pos(foot).show(ctx, |ui| {
            Frame::new()
                .fill(t.ribbon_fill)
                .stroke(Stroke::new(1.0, t.notice_text))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_max_width(WORDS_WIDTH);
                    for kind in kinds {
                        if let Some(what) = self.face_wait_row(ui, &t, kind, failed) {
                            pressed = Some((kind, what));
                        }
                    }
                });
        });
        match pressed {
            Some((kind, Pressed::Cancel)) => self.cancel_face_wait(kind),
            Some((kind, Pressed::StandIn)) => self.release_face_wait(ctx, kind),
            Some((_, Pressed::Again)) => {
                self.fetch_handwriting(ctx);
            }
            None => {}
        }
    }

    /// One thing that waits: its words and its buttons. → what was pressed.
    fn face_wait_row(&mut self, ui: &mut Ui, t: &Tokens, kind: Wait, failed: bool) -> Option<Pressed> {
        let words = self.face_wait_words(kind, failed);
        let label = ui.add(egui::Label::new(egui::RichText::new(&words).font(theme::font(size::TAB)).color(t.text)).wrap());
        label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
        let key = match kind {
            Wait::Export => "export",
            Wait::Pdf => "pdf",
            Wait::Copy => "copy",
        };
        let failures: [(&str, &str, Pressed); 2] =
            [("again", tl!("Try Again"), Pressed::Again), ("standin", tl!("Use Stand-in Typeface"), Pressed::StandIn)];
        let buttons = failures.into_iter().filter(|_| failed).chain([("cancel", tl!("Cancel"), Pressed::Cancel)]);
        let mut pressed = None;
        ui.horizontal(|ui| {
            for (name, caption, what) in buttons {
                let button = ui.button(egui::RichText::new(caption).font(theme::font(size::LABEL)));
                widgets::name_button(&button, true, caption);
                self.note(format!("facewait.{key}.{name}"), button.rect, true);
                if button.clicked() {
                    pressed = Some(what);
                }
            }
        });
        pressed
    }

    /// What the card says of `kind`: that it waits, or that it was not done and what can be done now.
    fn face_wait_words(&self, kind: Wait, failed: bool) -> String {
        let name = self.ui.handwriting.waits.name(kind).unwrap_or_default();
        let form = match (kind, failed) {
            (Wait::Export, false) => tl!("Waiting for the handwriting typeface to export {name}..."),
            (Wait::Pdf, false) => tl!("Waiting for the handwriting typeface to save {name}..."),
            (Wait::Copy, false) => tl!("Waiting for the handwriting typeface to copy the picture..."),
            (Wait::Export, true) => {
                tl!("The handwriting typeface could not be loaded, so {name} was not exported. Try again, or export it with the stand-in typeface.")
            }
            (Wait::Pdf, true) => {
                tl!("The handwriting typeface could not be loaded, so {name} was not saved. Try again, or save it with the stand-in typeface.")
            }
            (Wait::Copy, true) => {
                tl!("The handwriting typeface could not be loaded, so the picture was not copied. Try again, or copy it with the stand-in typeface.")
            }
        };
        filled(form, &[("name", name)])
    }
}
