//! The rows of choices of the Configure Layout dialog and the words of each. The layout styles share the gallery's rows of the context `ribbon`; a word with no
//! row there falls back to its plain row.

use diacraft_i18n::{n_, nc_};
use egui::{Rect, RichText, Ui};

use crate::window::i18n::ribbon_label;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The kinds and what each takes, in the order of the dialog's Style list.
pub(super) const KINDS: [(&str, &str); 5] = [
    ("flowchart", nc_!("ribbon", "Flowchart")),
    ("hierarchy", nc_!("ribbon", "Hierarchy")),
    ("compact_tree", nc_!("ribbon", "Compact Tree")),
    ("radial", nc_!("ribbon", "Radial")),
    ("circular", nc_!("ribbon", "Circular")),
];

pub(super) const FLOWS: [(&str, &str); 4] = [
    ("top_to_bottom", n_!("Top to bottom")),
    ("bottom_to_top", n_!("Bottom to top")),
    ("left_to_right", n_!("Left to right")),
    ("right_to_left", n_!("Right to left")),
];

pub(super) const OUTLINES: [(&str, &str); 8] = [
    ("down_right", n_!("Down, then right")),
    ("right_down", n_!("Right, then down")),
    ("right_up", n_!("Right, then up")),
    ("up_right", n_!("Up, then right")),
    ("up_left", n_!("Up, then left")),
    ("left_up", n_!("Left, then up")),
    ("left_down", n_!("Left, then down")),
    ("down_left", n_!("Down, then left")),
];

pub(super) const ALIGNS: [(&str, &str); 3] = [("start", n_!("Left or top")), ("center", n_!("Center or middle")), ("end", n_!("Right or bottom"))];

/// The styles of a connector, as the command names them.
pub(super) const ROUTES: [(&str, &str); 2] = [("right_angle", n_!("Right Angle")), ("straight", n_!("Straight"))];

/// The appearances of a connector, as the command names them.
pub(super) const APPEARANCES: [(&str, &str); 2] = [("straight", n_!("Straight")), ("curved", n_!("Curved"))];

/// A row of choices: each a button that is selected when `value` holds its name; a press sets it. Each is known by `<key>.<name>`.
pub(super) fn choices(
    ui: &mut Ui,
    key: &str,
    value: &mut String,
    list: &[(&str, &str)],
    enabled: bool,
    seen: &mut Vec<(String, Rect, bool)>,
    t: &Tokens,
) {
    ui.horizontal_wrapped(|ui| {
        for (name, words) in list {
            let chosen = value == name;
            let words = ribbon_label(words);
            let resp = ui.add_enabled(
                enabled,
                egui::Button::selectable(
                    chosen,
                    RichText::new(words).font(theme::font(size::LABEL)).color(if enabled { t.text } else { t.text_disabled }),
                ),
            );
            widgets::name_toggle(&resp, enabled, chosen, words);
            seen.push((format!("{key}.{name}"), resp.rect, enabled));
            if resp.clicked() && enabled {
                *value = (*name).to_owned();
            }
        }
    });
}
