//! The words File > New shows of a template, in the window's language: the engine's English, and its row where the window's catalog has one.

use diacraft_engine::template;
use diacraft_i18n::{catalogs, current};

use super::Card;

/// The code of the language the window shows, as `file.new` takes it.
pub(crate) fn language_code() -> &'static str {
    catalogs().info(current()).code
}

/// The name of the card's template.
pub(super) fn name(card: &Card) -> &str {
    template::shown_name(current(), &card.id, &card.name)
}

/// The text of the card's template.
pub(super) fn description(card: &Card) -> &str {
    template::shown_name(current(), &card.id, &card.description)
}

/// The name of a kind of the card's template.
pub(super) fn variant<'a>(card: &Card, name: &'a str) -> &'a str {
    template::shown_name(current(), &card.id, name)
}

/// The category `category`.
pub(super) fn category(category: &str) -> &str {
    template::shown_category(current(), category)
}
