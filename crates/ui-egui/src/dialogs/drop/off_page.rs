//! The **Off-Page Reference** dialog (M12): a person's drop of an off-page reference asks which page it leads to. DiaCraft's own dialog; its fields are the parameters of
//! `shape.link_off_page`, and nothing more.
//!
//! **OK sends one command**, and its step is folded into the drop's ([`diacraft_engine::Session::join_newest_step`]), so that one Undo gives the page as it was before the drop; a program that edits
//! while the dialog is open leaves the two steps apart. A refusal stays in the dialog in the engine's words. **Cancel** and Escape keep the shape as it fell: no link, and no step more. A program
//! uses the command and never sees the dialog.

use std::sync::Arc;

use diacraft_engine::doc::{Document, Owner};
use diacraft_i18n::{n_, tl};
use egui::{Context, EventFilter, Id, Key, Modifiers, Response, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::dialogs::page_setup::next_page_id;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The tip of **Existing page** in a drawing with no other page.
const NO_OTHER_PAGE: &str = n_!("This drawing has no other page.");
/// What the second box is for.
const SAME_TEXT_TIP: &str = n_!("Turn this on when both references should always show the same text.");
/// How far a box stands to the right of its radio button.
const INDENT: f32 = 24.0;
/// The width of the name box and of the list of pages.
const BOX: f32 = 200.0;

/// The dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct OffPageDialog {
    page: u32,
    id: u32,
    /// The drawing as the drop left it: OK folds its own step into the drop's when nothing was done between the two.
    as_dropped: Option<Arc<Document>>,
    /// **Existing page** is chosen, not **New page**.
    existing: bool,
    /// The name of the new page.
    name: String,
    /// The page chosen under Existing page.
    chosen: Option<u32>,
    partner: bool,
    /// What the second box holds while the first is ticked.
    same_text: bool,
    links: bool,
    /// The engine's words for a refused OK.
    error: Option<String>,
}

/// A page offered under Existing page: its `ID` and its name.
type Offered = (u32, String);
/// What a test can find in the dialog: a name, where it is and whether it can be used.
type Seen = (String, egui::Rect, bool);

impl OffPageDialog {
    /// The parameters of the command OK sends.
    fn params(&self) -> Value {
        let (key, to) = match self.chosen {
            Some(page) if self.existing => ("to", json!(page)),
            _ => ("new_page", json!(self.name)),
        };
        let mut params =
            json!({"id": self.id, "page": self.page, "partner": self.partner, "same_text": self.partner && self.same_text, "links": self.links});
        if let Some(map) = params.as_object_mut() {
            map.insert(key.to_owned(), to);
        }
        params
    }

    /// What the drawing no longer offers is no longer chosen.
    fn keep_choice(&mut self, pages: &[Offered]) {
        if !pages.iter().any(|(id, _)| Some(*id) == self.chosen) {
            self.chosen = pages.first().map(|(id, _)| *id);
        }
        self.existing &= !pages.is_empty();
    }
}

impl DiacraftApp {
    /// Opens the dialog for the off-page reference `id` of `page` (the opener of `dialogs::drop::OWN`): a new page with the name the next page would have, the next page chosen for an existing
    /// one, the reference and the links ticked, the box that keeps the texts the same not ticked.
    pub(crate) fn open_off_page(&mut self, page: u32, id: u32) {
        let Some(doc) = self.session.document() else { return };
        let Some(pages) = offered(doc, page, id) else { return };
        let name = next_page_id(doc).map_or_else(|| "Page".to_owned(), |next| doc.default_page_name(next));
        let chosen = next_after(doc, page, &pages);
        let as_dropped = self.session.document_version().upgrade();
        self.ui.off_page_dialog =
            Some(OffPageDialog { page, id, as_dropped, existing: false, name, chosen, partner: true, same_text: false, links: true, error: None });
    }

    /// The dialog's state for the window state and tests: `null` when it is closed.
    pub(crate) fn off_page_dialog_state(&self) -> Value {
        let Some(d) = &self.ui.off_page_dialog else { return Value::Null };
        let pages = self.session.document().and_then(|doc| offered(doc, d.page, d.id)).unwrap_or_default();
        let chosen = pages.iter().find(|(id, _)| Some(*id) == d.chosen).map(|(_, name)| name);
        let names: Vec<&String> = pages.iter().map(|(_, name)| name).collect();
        json!({
            "id": d.id, "page": d.page, "connect": if d.existing { "existing" } else { "new" }, "name": d.name, "pages": names, "chosen": chosen,
            "partner": d.partner, "sameText": d.partner && d.same_text, "links": d.links, "error": d.error
        })
    }

    /// Draws the dialog. It goes away with its shape, and with the page the shape is on.
    pub(crate) fn off_page_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.off_page_dialog.take() else { return };
        let Some(pages) = self.session.document().and_then(|doc| offered(doc, dialog.page, dialog.id)) else { return };
        dialog.keep_choice(&pages);
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(280.0, 400.0);
        let (mut ok, mut cancel) = (crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open), false);
        let mut seen: Vec<Seen> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("off_page_reference_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(tl!("Off-Page Reference")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            destination(ui, &t, &mut dialog, &pages, &mut seen);
            ui.add_space(8.0);
            boxes(ui, &mut dialog, &mut seen);
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("offpage.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            buttons(ui, &mut ok, &mut cancel, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        cancel |= crate::window::widgets::take_escape(ctx, self.ui.menu_was_open);
        self.ui.off_page_dialog = Some(dialog);
        if cancel {
            self.ui.off_page_dialog = None;
        } else if ok {
            self.apply_off_page();
        }
    }

    /// OK: one command, folded into the drop's step when nothing was done between the two. A refusal stays in the dialog.
    fn apply_off_page(&mut self) {
        let Some(dialog) = self.ui.off_page_dialog.clone() else { return };
        match self.execute("shape.link_off_page", &dialog.params()) {
            Ok(_) => {
                if let Some(as_dropped) = &dialog.as_dropped {
                    self.session.join_newest_step(as_dropped);
                }
                self.ui.off_page_dialog = None;
            }
            Err(e) => {
                if let Some(open) = self.ui.off_page_dialog.as_mut() {
                    open.error = Some(refusal_words(&e));
                }
            }
        }
    }
}

/// The pages the shape `id` of `page` may lead to: each that is neither its own nor a background, in their order. `None` when the shape is gone.
fn offered(doc: &Document, page: u32, id: u32) -> Option<Vec<Offered>> {
    doc.find_shape(Owner::Page(page), id)?;
    Some(doc.pages.iter().filter(|p| !p.background && p.id != page).map(|p| (p.id, p.name.to_string())).collect())
}

/// The page chosen at first under Existing page: the next one after `page` that is offered, else the first that is.
fn next_after(doc: &Document, page: u32, pages: &[Offered]) -> Option<u32> {
    let next = doc.pages.iter().skip_while(|p| p.id != page).skip(1).find(|p| !p.background).map(|p| p.id);
    next.or_else(|| pages.first().map(|(id, _)| *id))
}

/// **Connect to:** the two radio buttons, with the name box under New page and the list of pages under Existing page.
fn destination(ui: &mut Ui, t: &Tokens, d: &mut OffPageDialog, pages: &[Offered], seen: &mut Vec<Seen>) {
    ui.label(RichText::new(tl!("Connect to:")).font(theme::font(size::LABEL)).color(t.text));
    let new = ui.radio(!d.existing, RichText::new(tl!("New page")).font(theme::font(size::LABEL)));
    seen.push(("offpage.new".to_owned(), new.rect, true));
    name_box(ui, t, d, seen);
    let button = egui::RadioButton::new(d.existing, RichText::new(tl!("Existing page")).font(theme::font(size::LABEL)));
    let existing = ui.add_enabled(!pages.is_empty(), button).disabled_screen_tip(diacraft_i18n::text(NO_OTHER_PAGE));
    seen.push(("offpage.existing".to_owned(), existing.rect, !pages.is_empty()));
    page_list(ui, d, pages, seen);
    if new.clicked() {
        d.existing = false;
    }
    if existing.clicked() {
        d.existing = true;
    }
    arrows(ui, d, &new, &existing);
}

/// The box under New page, greyed while Existing page is chosen.
fn name_box(ui: &mut Ui, t: &Tokens, d: &mut OffPageDialog, seen: &mut Vec<Seen>) {
    let usable = !d.existing;
    ui.add_enabled_ui(usable, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(INDENT);
            let caption = ui.label(RichText::new(tl!("Name")).font(theme::font(size::LABEL)).color(t.text));
            let edit = egui::TextEdit::singleline(&mut d.name).desired_width(BOX).char_limit(200).font(theme::font(size::LABEL));
            let edit = ui.add(edit).labelled_by(caption.id);
            seen.push(("offpage.name".to_owned(), edit.rect, usable));
        });
    });
}

/// The list under Existing page, greyed while New page is chosen.
fn page_list(ui: &mut Ui, d: &mut OffPageDialog, pages: &[Offered], seen: &mut Vec<Seen>) {
    let usable = d.existing && !pages.is_empty();
    let now = pages.iter().find(|(id, _)| Some(*id) == d.chosen).map_or("", |(_, name)| name.as_str());
    ui.add_enabled_ui(usable, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(INDENT);
            let combo = egui::ComboBox::from_id_salt("off_page_list").selected_text(RichText::new(now).font(theme::font(size::LABEL))).width(BOX);
            let out = combo.show_ui(ui, |ui| {
                for (k, (id, name)) in pages.iter().enumerate() {
                    let item = ui.selectable_label(d.chosen == Some(*id), name.as_str());
                    seen.push((format!("offpage.page.item.{k}"), item.rect, true));
                    if item.clicked() {
                        d.chosen = Some(*id);
                    }
                }
            });
            out.response.widget_info(|| egui::WidgetInfo {
                current_text_value: Some(now.to_owned()),
                ..egui::WidgetInfo::labeled(egui::Role::ComboBox, usable, tl!("Page"))
            });
            seen.push(("offpage.page".to_owned(), out.response.rect, usable));
        });
    });
}

/// The arrows change the choice while one of the two radio buttons has the keyboard, in place of moving the keyboard through the dialog.
fn arrows(ui: &Ui, d: &mut OffPageDialog, new: &Response, existing: &Response) {
    let Some(radio) = [new, existing].into_iter().find(|r| r.has_focus()) else { return };
    let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
    ui.memory_mut(|m| m.set_focus_lock_filter(radio.id, keep));
    let pressed = |keys: [Key; 2]| ui.input_mut(|i| keys.into_iter().any(|key| i.consume_key(Modifiers::NONE, key)));
    if existing.enabled() && pressed([Key::ArrowDown, Key::ArrowRight]) {
        d.existing = true;
        existing.request_focus();
    } else if pressed([Key::ArrowUp, Key::ArrowLeft]) {
        d.existing = false;
        new.request_focus();
    }
}

/// The three check boxes. With the first cleared the second is off and greyed, and the third says what it does alone; with the first ticked again the second holds what it held.
fn boxes(ui: &mut Ui, d: &mut OffPageDialog, seen: &mut Vec<Seen>) {
    let partner = ui.checkbox(&mut d.partner, RichText::new(tl!("Put an off-page reference on that page")).font(theme::font(size::LABEL)));
    seen.push(("offpage.partner".to_owned(), partner.rect, true));
    let mut same = d.partner && d.same_text;
    let keep = egui::Checkbox::new(&mut same, RichText::new(tl!("Keep the text of both shapes the same")).font(theme::font(size::LABEL)));
    let keep = ui.add_enabled(d.partner, keep).screen_tip(diacraft_i18n::text(SAME_TEXT_TIP)).disabled_screen_tip(diacraft_i18n::text(SAME_TEXT_TIP));
    seen.push(("offpage.sameText".to_owned(), keep.rect, d.partner));
    if keep.changed() {
        d.same_text = same;
    }
    let third = if d.partner { tl!("Link the two shapes") } else { tl!("Link this shape to the page") };
    let links = ui.checkbox(&mut d.links, RichText::new(third).font(theme::font(size::LABEL)));
    seen.push(("offpage.links".to_owned(), links.rect, true));
}

/// Help, OK and Cancel.
fn buttons(ui: &mut Ui, ok: &mut bool, cancel: &mut bool, seen: &mut Vec<Seen>) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "off_page_reference", None);
        for (label, key, is_ok) in [(tl!("OK"), "offpage.ok", true), (tl!("Cancel"), "offpage.cancel", false)] {
            let button = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), button.rect, true));
            if button.clicked() {
                if is_ok { *ok = true } else { *cancel = true }
            }
        }
    });
}
