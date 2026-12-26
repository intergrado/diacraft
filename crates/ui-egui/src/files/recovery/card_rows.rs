//! The card Recover drawings, its rows and what its presses do: the copies that a crash left, then the versions of the drawings closed without saving
//! (gives the card and its rows).

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::prefs::recent::{TimeZone, Timestamp, when_text};
use diacraft_i18n::{filled, tl};
use egui::{Context, Id, RichText};

use super::kept_questions::Question;
use super::store::{CopyKind, KEPT_FOR, Record};
use super::{discard_copy, open_copy};
use crate::app::DiacraftApp;
use crate::window::i18n::month_name;
use crate::window::theme::{self, Tokens, size};

/// What a press in the list asks for.
#[derive(Clone, Copy)]
enum Press {
    /// Open the copy of this row.
    Open(usize),
    /// Discard the copy of this row.
    Discard(usize),
    DiscardAll,
}

impl DiacraftApp {
    /// The card of the copies, and over it the question before kept versions are taken away, which also follows the box of the Options dialog.
    pub(crate) fn recovery_dialog(&mut self, ctx: &Context, t: Tokens) {
        self.recovery_card(ctx, t);
        self.kept_question_dialog(ctx, t);
    }

    fn recovery_card(&mut self, ctx: &Context, t: Tokens) {
        // A drawing that was just opened may have a dialog of its own (Refresh Data): it is answered first, and the card shows again after it.
        if !self.recovery.offers_open || self.ui.refresh.is_open() {
            return;
        }
        if self.recovery.place.is_none() {
            return;
        }
        let idle = self.recovery.worker.is_none() && self.recovery.pages.is_idle();
        let (now, zone) = (self.recent().now(), self.time_zone());
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(280.0, 480.0);
        let mut selected = None;
        let mut later = false;
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("recovery_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(tl!("Recover drawings")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            crate::card_scroll(380.0).show(ui, |ui| {
                selected = card_rows(ui, &t, &self.recovery.records, idle, (now, &zone), &mut seen);
            });
            if let Some(error) = &self.recovery.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "recovery", None);
                // i18n: the button that closes the card of recovered drawings and keeps the copies for another time.
                let button = ui.add(egui::Button::new(words(tl!("Later"), &t)).min_size(egui::vec2(84.0, 26.0)));
                seen.push(("recovery.later".to_owned(), button.rect, true));
                later = button.clicked();
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if later || modal.should_close() {
            self.recovery.offers_open = false;
            return;
        }
        let selected = match selected {
            Some(Press::Open(index)) => Some((index, false)),
            Some(Press::Discard(index)) => Some((index, true)),
            Some(Press::DiscardAll) => {
                self.recovery.question = Some(Question::DiscardAll);
                None
            }
            None => None,
        };
        if let Some((index, discard)) = selected
            && let Some(record) = self.recovery.records.get(index).cloned()
        {
            self.press_row(ctx, record, discard);
        }
    }

    /// Open or, with `discard`, Discard was pressed on the row of `record`.
    fn press_row(&mut self, ctx: &Context, record: Record, discard: bool) {
        self.recovery.error = None;
        if !discard && record.is_of_another_kind() {
            self.recovery.error = Some(tl!("This copy was made by a newer DiaCraft. Open it there.").to_owned());
            return;
        }
        if let Some(store) = self.recovery.page() {
            self.ask_page(&*store, record, discard);
            ctx.request_repaint();
            return;
        }
        let Some(root) = self.recovery.root() else { return };
        // The thread works under the automation roots of the press: a program's reaches only the copies inside them.
        let scope = ScopeHandle::capture();
        self.recovery_work(ctx, move || scope.run(|| if discard { discard_copy(&root, record) } else { open_copy(&root, record) }));
    }
}

/// The card's rows, each with its name, the file it came from, or that it is a stencil, and when, then Open and Discard, which can be pressed while the worker is `idle`. The copies of a crash come
/// first, and then the kept versions under their own head with Discard All. → the press.
fn card_rows(
    ui: &mut egui::Ui,
    t: &Tokens,
    records: &[Record],
    idle: bool,
    (now, zone): (Timestamp, &TimeZone),
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<Press> {
    let mut pressed = None;
    let mut headed = false;
    for (index, record) in records.iter().enumerate() {
        if record.closed.is_some() && !headed {
            headed = true;
            ui.add_space(4.0);
            ui.label(RichText::new(tl!("Closed without saving")).font(theme::font_strong(size::LABEL)).color(t.text));
            ui.separator();
        }
        ui.push_id(index, |ui| {
            row_words(ui, t, record, (now, zone));
            ui.horizontal(|ui| {
                let can_open = idle && record.bytes <= diacraft_engine::recovery::MAX_BYTES;
                let open = ui.add_enabled(can_open, egui::Button::new(words(tl!("Open"), t)));
                seen.push((format!("recovery.open.{index}"), open.rect, can_open));
                if open.clicked() {
                    pressed = Some(Press::Open(index));
                }
                let discard = ui.add_enabled(idle, egui::Button::new(words(tl!("Discard"), t)));
                seen.push((format!("recovery.discard.{index}"), discard.rect, idle));
                if discard.clicked() {
                    pressed = Some(Press::Discard(index));
                }
            });
        });
        ui.separator();
    }
    if headed {
        let all = ui.add_enabled(idle, egui::Button::new(words(tl!("Discard All"), t)));
        seen.push(("recovery.discardAll".to_owned(), all.rect, idle));
        if all.clicked() {
            pressed = Some(Press::DiscardAll);
        }
    }
    pressed
}

/// The words of a row above its buttons.
fn row_words(ui: &mut egui::Ui, t: &Tokens, record: &Record, (now, zone): (Timestamp, &TimeZone)) {
    let Some(info) = &record.info else {
        ui.add(egui::Label::new(words(tl!("Recovery details unreadable"), t)));
        return;
    };
    ui.add(egui::Label::new(RichText::new(&info.title).font(theme::font_strong(size::LABEL)).color(t.text)).wrap());
    let is_stencil = info.kind == CopyKind::Stencil;
    let of = if is_stencil { tl!("Stencil") } else { info.original.as_deref().unwrap_or(tl!("Never saved")) };
    let line = match record.closed {
        Some(closed) => format!("{of}\n{}", closed_words(closed, now, zone)),
        None => format!("{of} — {}", saved_words(&info.saved, now, zone)),
    };
    let line = ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    if let Some(place) = info.original.as_deref().filter(|_| is_stencil) {
        line.on_hover_text(place);
    }
    if info.unconfirmed {
        ui.add(egui::Label::new(words(tl!("Saved, but not confirmed on the disk"), t)).wrap());
    }
}

/// Words of the card in its font and the theme's colour of text.
fn words(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

/// When a copy was written, as the list of recent drawings tells a time (`when_text`): the time of day for today, Yesterday, or the date, in the
/// window's time zone. Details whose time cannot be read show it as written, cut short.
fn saved_words(saved: &str, now: Timestamp, zone: &TimeZone) -> String {
    match saved.parse::<Timestamp>() {
        Ok(at) => when_text(at, now, zone),
        Err(_) => diacraft_engine::shown(saved, 40),
    }
}

/// "Closed today at 14:05, kept until 30 December": when a drawing was closed, and the day its version goes.
fn closed_words(closed: Timestamp, now: Timestamp, zone: &TimeZone) -> String {
    let (then, today) = (zone.to_datetime(closed), zone.to_datetime(now));
    let day = |at: Timestamp| {
        let at = zone.to_datetime(at);
        // i18n: A day of a month, as "30 December". {month} is the name of the month.
        filled(tl!("{day} {month}"), &[("day", &at.day().to_string()), ("month", month_name(at.month()))])
    };
    let until = day(closed.checked_add(KEPT_FOR).unwrap_or(closed));
    let time = format!("{:02}:{:02}", then.hour(), then.minute());
    if then.date() == today.date() {
        // i18n: {time}: a time of day, 14:05. {date}: a day and a month, 30 December.
        tl!("Closed today at {time}, kept until {date}").replace("{time}", &time).replace("{date}", &until)
    } else if today.date().yesterday().ok() == Some(then.date()) {
        // i18n: {time}: a time of day, 14:05. {date}: a day and a month, 30 December.
        tl!("Closed yesterday at {time}, kept until {date}").replace("{time}", &time).replace("{date}", &until)
    } else {
        // i18n: {closed}: the day the drawing was closed, 23 December. {date}: the day its version goes.
        tl!("Closed on {closed}, kept until {date}").replace("{closed}", &day(closed)).replace("{date}", &until)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/card_rows/tests.rs"]
mod tests;
