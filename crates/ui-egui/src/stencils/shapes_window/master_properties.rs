//! The dialog **New Master** / **Master Properties** (and -10): one dialog with two titles. OK runs `master.new` with what was
//! filled in, or `master.properties` with what changed, and runs nothing where nothing changed. A master that goes away takes the dialog with it. It opens by the rows
//! of a master's menu and by `window.masterProperties`.

mod draft;

pub(crate) use draft::MasterDialog;

use std::sync::Arc;

use diacraft_engine::Result;
use diacraft_engine::doc::{Master, Value as CellValue};
use diacraft_i18n::{tc, tl};
use draft::Fields;
use egui::{Context, Id, Rect, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use super::master_actions::DOCUMENT;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::commands::{bad, flag, optional_text};
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The width of the list of icon sizes, in points.
const LIST_WIDTH: f32 = 180.0;

/// What a frame of the dialog drew: names, where, and whether each can be used.
type Seen = Vec<(String, Rect, bool)>;

impl DiacraftApp {
    /// The dialog for the window state and tests: `null` when it is closed, else what it shows.
    pub(crate) fn master_dialog_state(&self) -> Value {
        let Some(d) = &self.ui.stencils.master_dialog else { return Value::Null };
        json!({
            "stencil": d.stencil, "master": d.master, "name": d.now.name, "prompt": d.now.prompt, "keywords": d.now.keywords,
            "icon_size": d.now.icon_size, "align_name": d.now.align, "match_by_name": d.now.match_by_name, "error": d.error,
        })
    }

    /// `window.masterProperties`: New Master on `stencil`, Master Properties of its `master`, or with `close` the dialog closed.
    pub(crate) fn master_properties_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.masterProperties";
        if flag(ID, p, "close")?.unwrap_or(false) {
            self.ui.stencils.master_dialog = None;
            return Ok(());
        }
        let Some(stencil) = optional_text(ID, p, "stencil")?.map(str::to_owned) else { return Err(bad(ID, "missing `stencil`")) };
        let master = match p.get("master") {
            None | Some(Value::Null) => None,
            Some(Value::String(master)) => Some(master.clone()),
            Some(Value::Number(id)) if id.is_u64() => Some(id.to_string()),
            Some(_) => return Err(bad(ID, "`master` must be the id or the name of a master")),
        };
        self.open_master_dialog(&stencil, master.as_deref())
    }

    /// Opens the dialog, where the masters of `stencil` can be changed.
    fn open_master_dialog(&mut self, stencil: &str, master: Option<&str>) -> Result<()> {
        if let Some(why) = self.why_not_changeable(stencil) {
            return Err(why);
        }
        let dialog = match master {
            None => MasterDialog::new(stencil, None, Fields::default()),
            Some(key) => {
                // The engine says in its own words that no master of the stencil has that id or name.
                self.session.execute("master.uses", &json!({"stencil": stencil, "masters": [key]}))?;
                let Some((id, held)) = self.master_held(stencil, key) else { return Ok(()) };
                MasterDialog::new(stencil, Some(id), held)
            }
        };
        self.ui.stencils.master_dialog = Some(dialog);
        Ok(())
    }

    /// The id and the fields of the master `key` (its id or its name) of `stencil`, the drawing's own or one open for editing.
    pub(super) fn master_held(&self, stencil: &str, key: &str) -> Option<(String, Fields)> {
        let master: Arc<Master> = if stencil == DOCUMENT {
            let doc = self.session.drawing_document()?;
            let key = key.trim();
            let by_id = key.parse::<u32>().ok().and_then(|id| doc.masters.iter().find(|m| m.id == id));
            let found = by_id.or_else(|| {
                doc.masters.iter().find(|m| {
                    m.name.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(key))
                        || m.name_u.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(key))
                })
            })?;
            Arc::clone(found)
        } else {
            let held = self.session.stencils().get(stencil)?;
            held.master(held.find(key)?).ok()?
        };
        Some((master.id.to_string(), fields_of(&master)))
    }

    /// Draws the dialog while it is open.
    pub(crate) fn master_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.stencils.master_dialog.take() else { return };
        if dialog.master.as_deref().is_some_and(|key| self.master_held(&dialog.stencil, key).is_none()) {
            return;
        }
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(260.0, 400.0);
        let content_h = (screen.height() - 200.0).clamp(140.0, 440.0);
        let mut seen = Seen::new();
        let (mut ok, mut cancel) = (false, false);
        let new = dialog.master.is_none();
        // The two titles are two dialogs to the help: each names itself where it is made.
        let window = if new { crate::modal(ctx, Id::unique("new_master_dialog")) } else { crate::modal(ctx, Id::unique("master_properties_dialog")) };
        let modal = window.backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            let title = if new { tl!("New Master") } else { tl!("Master Properties") };
            crate::window::widgets::dialog_title(ui, &t, title);
            ui.add_space(8.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            crate::card_scroll(content_h).id_salt("master_content").auto_shrink([false, true]).show(ui, |ui| {
                ui.set_width(ui.available_width());
                name_and_prompt(ui, &t, &mut dialog, &mut seen);
                icon_and_place(ui, &t, &mut dialog, &mut seen);
                text_field(ui, &t, tl!("Keywords"), &mut dialog.now.keywords, "master.keywords", &mut seen);
                behavior(ui, &t, &mut dialog, &mut seen);
            });
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if new {
                    crate::window::widgets::dialog_help(ui, "new_master", None);
                } else {
                    crate::window::widgets::dialog_help(ui, "master_properties", None);
                }
                for (label, key, is_ok) in [(tl!("OK"), "master.ok", true), (tl!("Cancel"), "master.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        // Asked after the dialog is drawn: a box that ends its typing on Enter gives the keyboard up as it is drawn, and OK follows the typing.
        ok |= crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
        if cancel {
            return;
        }
        self.ui.stencils.master_dialog = Some(dialog);
        if ok {
            self.apply_master_dialog();
        }
    }

    /// OK: the command of the dialog with what was filled in or changed, and the dialog closes; nothing changed, nothing is run. A refusal stays in the dialog.
    fn apply_master_dialog(&mut self) {
        let Some(dialog) = &self.ui.stencils.master_dialog else { return };
        let mut params = dialog.changed();
        let (stencil, master) = (dialog.stencil.clone(), dialog.master.clone());
        let made = master.is_none();
        if !made && params.is_empty() {
            self.ui.stencils.master_dialog = None;
            return;
        }
        if let Some(master) = master {
            params.insert("master".to_owned(), json!(master));
        }
        params.insert("stencil".to_owned(), json!(stencil));
        let command = if made { "master.new" } else { "master.properties" };
        match self.execute(command, &Value::Object(params)) {
            Ok(answer) => {
                self.ui.stencils.master_dialog = None;
                if made && let Some(id) = answer.get("id").and_then(Value::as_u64) {
                    self.select_masters(&stencil, &[id.to_string()]);
                }
            }
            Err(e) => {
                if let Some(d) = self.ui.stencils.master_dialog.as_mut() {
                    d.error = Some(refusal_words(&e));
                }
            }
        }
    }
}

/// What the dialog shows of `master`. A number the file does not say is 0.
fn fields_of(master: &Master) -> Fields {
    let said = |name: &str| master.raw.get(name).unwrap_or_default().to_owned();
    let number = |name: &str| master.raw.get(name).and_then(|n| n.parse().ok()).unwrap_or(0);
    let keywords = master.sheet.cell("ShapeKeywords").and_then(|cell| cell.value.as_ref()).map(CellValue::text);
    Fields {
        name: master.name.as_deref().or(master.name_u.as_deref()).unwrap_or_default().to_owned(),
        prompt: said("Prompt"),
        keywords: keywords.unwrap_or_default().to_owned(),
        icon_size: number("IconSize"),
        align: number("AlignName"),
        match_by_name: master.raw.get("MatchByName").is_some_and(|text| matches!(text.trim(), "1" | "true")),
    }
}

/// Name and Prompt, each a box under its name; the name's box has the keyboard as the dialog opens.
fn name_and_prompt(ui: &mut Ui, t: &Tokens, dialog: &mut MasterDialog, seen: &mut Seen) {
    let fresh = std::mem::take(&mut dialog.fresh);
    let name = text_field(ui, t, tl!("Name"), &mut dialog.now.name, "master.name", seen);
    if fresh {
        name.request_focus();
    }
    text_field(ui, t, tc!("dialog.master", "Prompt"), &mut dialog.now.prompt, "master.prompt", seen);
}

fn text_field(ui: &mut Ui, t: &Tokens, label: &str, value: &mut String, name: &str, seen: &mut Seen) -> egui::Response {
    let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text_dim));
    let edit = egui::TextEdit::singleline(value).id(Id::unique(name)).font(theme::font(size::LABEL)).desired_width(f32::INFINITY);
    let response = ui.add(edit).labelled_by(caption.id);
    seen.push((name.to_owned(), response.rect, true));
    ui.add_space(6.0);
    response
}

/// Icon size, a list, and Align master name, one of three.
fn icon_and_place(ui: &mut Ui, t: &Tokens, dialog: &mut MasterDialog, seen: &mut Seen) {
    let sizes = [tl!("Normal (32 x 32)"), tl!("Tall (32 x 64)"), tl!("Wide (64 x 32)"), tl!("Double (64 x 64)")];
    let label = ui.label(RichText::new(tl!("Icon size")).font(theme::font(size::LABEL)).color(t.text_dim));
    let shown = sizes.iter().zip(1..).find(|(_, n)| *n == dialog.now.icon_size).map_or(sizes[0], |(words, _)| *words);
    let list = egui::ComboBox::from_id_salt("master_icon_size").selected_text(shown).width(LIST_WIDTH).show_ui(ui, |ui| {
        for (words, n) in sizes.iter().zip(1u32..) {
            let row = ui.selectable_value(&mut dialog.now.icon_size, n, *words);
            seen.push((format!("master.iconSize.{n}"), row.rect, true));
        }
    });
    let list = list.response.labelled_by(label.id);
    seen.push(("master.iconSize".to_owned(), list.rect, true));
    ui.add_space(6.0);
    ui.label(RichText::new(tl!("Align master name")).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.horizontal_wrapped(|ui| {
        for (words, n) in [(tl!("Left"), 1u32), (tl!("Center"), 2), (tl!("Right"), 3)] {
            let radio = ui.radio_value(&mut dialog.now.align, n, words);
            seen.push((format!("master.align.{n}"), radio.rect, true));
        }
    });
    ui.add_space(6.0);
}

/// The box that matches by name, and the live preview, which is always on.
fn behavior(ui: &mut Ui, t: &Tokens, dialog: &mut MasterDialog, seen: &mut Seen) {
    ui.label(RichText::new(tl!("Behavior")).font(theme::font(size::LABEL)).color(t.text_dim));
    let matching = ui.checkbox(&mut dialog.now.match_by_name, tl!("Match master by name on drop"));
    seen.push(("master.matchByName".to_owned(), matching.rect, true));
    let mut ticked = true;
    let preview = ui.add_enabled(false, egui::Checkbox::new(&mut ticked, tl!("Show live preview in Shapes Window")));
    seen.push(("master.livePreview".to_owned(), preview.rect, false));
    preview.disabled_menu_tip(tl!("DiaCraft always shows the shape itself, so this stays on."));
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/master_properties/tests.rs"]
mod tests;
