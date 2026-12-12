//! Insert > ScreenTip changes a shape's Comment cell; the canvas shows that text only while the pointer rests.

use std::time::Duration;

use diacraft_engine::draw::screen_tip::MAX_BYTES;
use diacraft_engine::{EngineError, Result};
use egui::{Context, Id, Key, Modifiers, PopupAnchor, Response, RichText, TextEdit, Tooltip, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::{Cx, HIT_REACH};
use crate::theme::{self, Tokens, size};

pub(crate) struct ScreenTipDialog {
    generation: u64,
    page: u32,
    id: u32,
    initial: String,
    text: String,
    truncated: bool,
    focus: bool,
    error: Option<String>,
}

#[derive(PartialEq)]
struct Probe {
    drawing: u64,
    revision: u64,
    page: u32,
    point: (f64, f64),
    reach: f64,
}

pub(crate) struct ScreenTipHover {
    probe: Probe,
    since: Duration,
    // None until the engine is asked; Some("") is a place with no visible tip.
    text: Option<String>,
}

impl DiacraftApp {
    pub(crate) fn screen_tip_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("shape.set_screen_tip")?;
        self.one_shape_selected().map(|_| ()).ok_or_else(|| "select one shape to edit its ScreenTip".to_owned())
    }

    pub(crate) fn open_screen_tip(&mut self) -> Result<()> {
        if self.ui.insert.screen_tip.is_some() {
            return Ok(());
        }
        let (page, id) = self
            .one_shape_selected()
            .ok_or_else(|| EngineError::BadParams { cmd: "window.screenTip".to_owned(), msg: "select one shape to edit its ScreenTip".to_owned() })?;
        self.commit_pending_text();
        let reply = self.execute("shape.screen_tip", &json!({"page": page, "id": id}))?;
        let text = reply["text"].as_str().unwrap_or_default().to_owned();
        self.ui.insert.screen_tip = Some(ScreenTipDialog {
            generation: self.ui.generation,
            page,
            id,
            initial: text.clone(),
            text,
            truncated: reply["truncated"].as_bool().unwrap_or(false),
            focus: true,
            error: None,
        });
        Ok(())
    }

    pub(crate) fn close_screen_tip(&mut self) {
        self.ui.insert.screen_tip = None;
    }

    pub(crate) fn screen_tip_state(&self) -> Value {
        self.ui.insert.screen_tip.as_ref().map_or(
            Value::Null,
            |dialog| json!({"page": dialog.page, "id": dialog.id, "text": dialog.text, "truncated": dialog.truncated, "error": dialog.error}),
        )
    }

    pub(crate) fn screen_tip_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.insert.screen_tip.take() else { return };
        if dialog.generation != self.ui.generation || self.current_page() != Some(dialog.page) {
            return;
        }

        let mut ok = false;
        let mut cancel = false;
        let mut seen = Vec::new();
        let width = (ctx.content_rect().width() - 60.0).clamp(200.0, 420.0);
        let modal = egui::Modal::new(Id::unique("screen_tip_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let caption = ui.label(RichText::new("ScreenTip").font(theme::font(size::TAB + 1.0)).color(t.text));
            let edit = ui
                .add(TextEdit::multiline(&mut dialog.text).desired_rows(3).desired_width(width).char_limit(MAX_BYTES).font(theme::font(size::LABEL)))
                .labelled_by(caption.id);
            seen.push(("screentip.text", edit.rect, true));
            if dialog.focus {
                edit.request_focus();
                dialog.focus = false;
            }
            if edit.changed() {
                dialog.error = None;
            }
            let fits = dialog.text.len() <= MAX_BYTES;
            if !fits {
                ui.label(RichText::new(format!("A ScreenTip is at most {MAX_BYTES} bytes.")).color(t.notice_text));
            } else if let Some(error) = &dialog.error {
                ui.label(RichText::new(error).color(t.notice_text));
            } else if dialog.truncated {
                ui.label(
                    RichText::new("The saved tip is longer than this box can show. It is kept unless you change the text here.").color(t.text_dim),
                );
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let button = |words| egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
                let save = ui.add_enabled(fits, button("OK"));
                let close = ui.add(button("Cancel"));
                seen.push(("screentip.ok", save.rect, fits));
                seen.push(("screentip.cancel", close.rect, true));
                ok = save.clicked();
                cancel = close.clicked();
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if cancel || ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            return;
        }
        if ok {
            // Confirming an unchanged draft leaves the original cell, including an oversized or inherited one, alone.
            if dialog.text == dialog.initial {
                return;
            }
            match self.execute("shape.set_screen_tip", &json!({"page": dialog.page, "id": dialog.id, "text": dialog.text})) {
                Ok(_) => return,
                Err(error) => dialog.error = Some(diacraft_engine::shown(&error.to_string(), 300)),
            }
        }
        self.ui.insert.screen_tip = Some(dialog);
    }

    pub(crate) fn hover_screen_tip(&mut self, response: &Response, cx: &Cx, magnifying: bool) {
        let context = &response.ctx;
        let pointing = !magnifying
            && !self.modal_besides_splash()
            && self.splash_kind().is_none()
            && !self.ui.edit.editing_text()
            && !egui::Popup::is_any_open(context)
            && !context.input(|input| input.pointer.any_down());
        let Some(at) = response.hover_pos().filter(|_| pointing) else {
            self.ui.insert.screen_tip_hover = None;
            return;
        };
        let probe = Probe {
            drawing: self.ui.generation,
            revision: self.session().revision(),
            page: cx.page,
            point: cx.page_at(at),
            reach: cx.reach(HIT_REACH),
        };
        let now = self.clock.now();
        if self.ui.insert.screen_tip_hover.as_ref().is_none_or(|hover| hover.probe != probe) {
            self.ui.insert.screen_tip_hover = Some(ScreenTipHover { probe, since: now, text: None });
        }
        let Some(hover) = self.ui.insert.screen_tip_hover.as_ref() else { return };
        let delay = Duration::try_from_secs_f32(context.global_style().interaction.tooltip_delay).unwrap_or_default();
        let left = delay.saturating_sub(now.saturating_sub(hover.since));
        if !left.is_zero() {
            context.request_repaint_after(left);
            return;
        }

        if hover.text.is_none() {
            // The very same geometry hit as a click. Look it up only once when the pointer has come to rest, not in every frame.
            let (point, reach) = (hover.probe.point, hover.probe.reach);
            self.ensure_scene(cx.page);
            let id = self.ui.edit.scene().and_then(|scene| scene.hit(point, reach)).map(|item| item.id);
            let text = id
                .and_then(|id| self.execute("shape.screen_tip", &json!({"page": cx.page, "id": id})).ok())
                .map(|reply| reply["text"].as_str().unwrap_or_default().to_owned())
                .unwrap_or_default();
            if let Some(hover) = &mut self.ui.insert.screen_tip_hover {
                hover.text = Some(text);
            }
        }
        let text = self.ui.insert.screen_tip_hover.as_ref().and_then(|hover| hover.text.as_deref());
        if let Some(text) = text.filter(|text| !text.trim().is_empty())
            && let Some(shown) = Tooltip::always_open(context.clone(), response.layer_id, response.id.with("shape_screen_tip"), PopupAnchor::Pointer)
                .show(|ui| ui.label(text))
        {
            self.note("screentip.hover", shown.response.rect, true);
        }
    }
}
