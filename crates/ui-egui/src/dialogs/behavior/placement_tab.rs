//! The Behavior dialog's Placement tab: how a layout places a shape and what
//! happens when it is dropped on others.

use diacraft_i18n::{n_, text, tl};
use egui::{RichText, Ui};

use super::rows::{heading, mixed_note, radio, radio_row, tick_box};
use super::{BehaviorDialog, Seen};
use crate::window::theme::{self, Tokens, size};

/// The placement behaviors: the word the engine takes, and its caption.
const BEHAVIORS: [(&str, &str); 3] = [
    ("auto", n_!("Let the application decide")),
    ("route_around", n_!("Lay out and route around")),
    ("none", n_!("Do not lay out and route around")),
];

/// What *Move other shapes away on drop* offers.
const PLOWS: [(&str, &str); 3] = [("as_page", n_!("Plow as page specifies")), ("never", n_!("Plow no shapes")), ("always", n_!("Plow every shape"))];

/// Draws the tab. The three groups wait while every shape it is for lets the application decide; a list the shapes differ on frees them.
pub(super) fn draw(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    ui.spacing_mut().item_spacing.y = 2.0;
    heading(ui, t, tl!("Placement behavior"));
    let fits = dialog.live("placement");
    // A connector has no placement behavior: its tab shows the first, greyed.
    let line = dialog.is_line() == Some(true);
    let no_shape = (!fits).then(|| tl!("A connector or a line has no placement behavior."));
    for (word, label) in BEHAVIORS {
        if line && !fits {
            radio_row(ui, t, text(label), word == "auto", no_shape, format!("behavior.choice.placement.{word}"), seen);
        } else {
            radio(ui, t, dialog, ("placement", word, text(label)), no_shape, seen);
        }
    }
    mixed_note(ui, t, dialog, "placement");
    let waits = no_shape
        .or_else(|| (dialog.chosen("placement").as_deref() == Some("auto")).then(|| tl!("Choose a placement behavior other than the first.")));
    heading(ui, t, tl!("Placement"));
    tick_box(ui, t, dialog, ("do_not_move", tl!("Do not move during placement")), waits, seen);
    tick_box(ui, t, dialog, ("allow_on_top", tl!("Allow other shapes to be placed on top")), waits, seen);
    heading(ui, t, tl!("Move shapes on drop"));
    ui.label(RichText::new(tl!("Move other shapes away on drop")).font(theme::font(size::LABEL)).color(t.text));
    for (word, label) in PLOWS {
        radio(ui, t, dialog, ("plow", word, text(label)), waits, seen);
    }
    mixed_note(ui, t, dialog, "plow");
    tick_box(ui, t, dialog, ("no_move_on_drop", tl!("Do not allow other shapes to move this shape away on drop")), waits, seen);
    heading(ui, t, tl!("Interaction with connectors"));
    tick_box(ui, t, dialog, ("route_through_x", tl!("Route through horizontally")), waits, seen);
    tick_box(ui, t, dialog, ("route_through_y", tl!("Route through vertically")), waits, seen);
    ui.add_space(4.0);
    let note = tl!("DiaCraft keeps the placement and drop settings in the drawing. Its layout and its drop do not act on them yet.");
    ui.add(egui::Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
}
