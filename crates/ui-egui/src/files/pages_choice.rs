//! The choice of pages that the cards of Save as Web Page and Export Process Model share: every page, the page on view, or From and To by the numbers the tabs show.
//!
//! A card keeps the choice as a [`PagesToPublish`] and the two numbers as text until OK, when [`DiacraftApp::pages_chosen`] makes of the three the pages asked for ([`Which`]) or
//! the words the card says. The cards differ only in their words and in whether the page on view can be chosen ([`PagesLook`]).

use std::ops::RangeInclusive;

use diacraft_i18n::{context_text, filled, n_, nc_, tc, text, tl};
use egui::RichText;

use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters a page number box takes: a drawing has far fewer pages than a million.
const NUMBER_CHARS: usize = 6;

/// Which pages a card writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PagesToPublish {
    /// Every page that is not a background.
    All,
    /// The page on view.
    Current,
    /// The pages From and To name, by the numbers the tabs show.
    Range,
}

/// Which pages the engine is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    All,
    One(u32),
    Ids(Vec<u32>),
}

/// What a card holds of the choice while it is open, lent to [`pages_group`].
pub(crate) struct PagesFields<'a> {
    pub(crate) pages: &'a mut PagesToPublish,
    pub(crate) from: &'a mut String,
    pub(crate) to: &'a mut String,
    /// How many pages From and To can name.
    pub(crate) count: usize,
}

/// What differs between the cards in how they show the choice.
pub(crate) struct PagesLook {
    /// The first part of the names the controls have in `ui.elements`.
    pub(crate) prefix: &'static str,
    /// The words over the choices.
    pub(crate) heading: &'static str,
    /// The words of the choice of every page.
    pub(crate) all: &'static str,
    /// The names a screen reader gives the From box and the To box.
    pub(crate) boxes: [&'static str; 2],
    /// Why the page on view cannot be chosen, which greys Current page; `None` when it can.
    pub(crate) current_off: Option<&'static str>,
}

/// What a card names for the tests and the help: each control's name, where it is and whether it can be used.
pub(crate) type Seen = Vec<(String, egui::Rect, bool)>;

impl DiacraftApp {
    /// The `ID`s of the pages that are not backgrounds, in the order the tabs number them.
    pub(crate) fn numbered_foreground_ids(&self) -> Vec<u32> {
        self.session().document().map(|doc| doc.numbered_pages().filter(|p| !p.background).map(|p| p.id).collect()).unwrap_or_default()
    }

    /// The pages a card's choice asks for, or the words the card says when there are none to name.
    pub(crate) fn pages_chosen(&mut self, pages: PagesToPublish, from: &str, to: &str) -> Result<Which, String> {
        match pages {
            PagesToPublish::All => Ok(Which::All),
            PagesToPublish::Current => self.current_page().map(Which::One).ok_or_else(|| "There is no page on view.".to_owned()),
            PagesToPublish::Range => {
                let ids = self.numbered_foreground_ids();
                let range = range_of(from, to, ids.len())?;
                Ok(Which::Ids(ids.get(range.start().saturating_sub(1)..*range.end()).map(<[u32]>::to_vec).unwrap_or_default()))
            }
        }
    }
}

/// The choice of pages: every page, the page on view, and From and To with their numbers, which choose their radio button as they are typed in. `true` when the person chose or typed.
pub(crate) fn pages_group(ui: &mut egui::Ui, look: &PagesLook, fields: PagesFields<'_>, t: &Tokens, seen: &mut Seen) -> bool {
    let PagesFields { pages, from, to, count } = fields;
    let mut chosen = false;
    ui.label(RichText::new(text(look.heading)).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
    ui.spacing_mut().item_spacing.y = 3.0;
    for (choice, key, caption, off) in
        [(PagesToPublish::All, "all", look.all, None), (PagesToPublish::Current, "current", n_!("Current page"), look.current_off)]
    {
        let radio = ui.add_enabled(off.is_none(), egui::RadioButton::new(*pages == choice, words(t, text(caption))));
        seen.push((format!("{}.pages.{key}", look.prefix), radio.rect, off.is_none()));
        if let Some(why) = off {
            say_why_off(ui, &radio, text(why), t);
        }
        if radio.clicked() {
            *pages = choice;
            chosen = true;
        }
    }
    ui.horizontal(|ui| {
        let on = count > 0;
        let range = ui.add_enabled(on, egui::RadioButton::new(*pages == PagesToPublish::Range, words(t, tc!("pages.range", "From"))));
        seen.push((format!("{}.pages.range", look.prefix), range.rect, on));
        if range.clicked() {
            *pages = PagesToPublish::Range;
            chosen = true;
        }
        for (number, key, name, caption) in [(from, "from", look.boxes[0], None), (to, "to", look.boxes[1], Some(nc_!("pages.range", "To")))] {
            if let Some(caption) = caption {
                ui.label(words(t, context_text("pages.range", caption)));
            }
            // Typing in a page box, or the keyboard coming to it, chooses the range.
            let element = format!("{}.{key}", look.prefix);
            if number_box(ui, number, (element.as_str(), text(name)), on, seen) {
                *pages = PagesToPublish::Range;
                chosen = true;
            }
        }
    });
    chosen
}

/// The reason a control of a card is greyed: a screen reader reads it as the control's description, and it stands under the control for the rest.
pub(crate) fn say_why_off(ui: &mut egui::Ui, control: &egui::Response, why: &str, t: &Tokens) {
    ui.ctx().accesskit_node_builder(control.id, |node| node.set_description(why));
    ui.label(RichText::new(why).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// A word of a card, in the card's text colour.
pub(crate) fn words(t: &Tokens, text: &str) -> RichText {
    RichText::new(text.to_owned()).font(theme::font(size::LABEL)).color(t.text)
}

/// The pages From and To name, as a range of numbers from 1 to `count` (the pages the tabs number, backgrounds apart): whole numbers, From not after To. The refusal is the words the card says.
pub(crate) fn range_of(from: &str, to: &str, count: usize) -> Result<RangeInclusive<usize>, String> {
    let refuse = || filled(tl!("Type page numbers from 1 to {count}, with From not after To."), &[("count", &count.to_string())]);
    let number = |text: &str| {
        let text = text.trim();
        (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse::<usize>().ok()).flatten()
    };
    match (number(from), number(to)) {
        (Some(from), Some(to)) if (1..=to).contains(&from) && to <= count => Ok(from..=to),
        _ => Err(refuse()),
    }
}

/// A box for a page number, `names` its name in `ui.elements` and the one a screen reader reads. `true` when the person typed in it or the keyboard came to it, which chooses the range.
pub(crate) fn number_box(ui: &mut egui::Ui, number: &mut String, names: (&str, &'static str), enabled: bool, seen: &mut Seen) -> bool {
    let (key, read) = names;
    let edit =
        ui.add_enabled(enabled, egui::TextEdit::singleline(number).desired_width(44.0).char_limit(NUMBER_CHARS).font(theme::font(size::LABEL)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, read));
    seen.push((key.to_owned(), edit.rect, enabled));
    edit.changed() || edit.gained_focus()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/pages_choice/tests.rs"]
mod tests;
