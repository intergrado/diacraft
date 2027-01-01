//! The Behavior dialog's Behavior tab: Interaction style, Selection highlighting, Resize behavior, Connector splitting,
//! Miscellaneous and Group behavior.

use diacraft_i18n::{n_, reason, text, tl};
use egui::{RichText, Ui};
use serde_json::{Value, json};

use super::rows::{differ_note, heading, mixed_note, radio, radio_row, tick_box};
use super::{BehaviorDialog, Seen, may_be, value_of};
use crate::window::theme::{self, Tokens, size};

const SELECTION_HIGHLIGHTING: [Tick; 3] =
    [("show_handles", n_!("Show shape handles")), ("show_control_handles", n_!("Show control handles")), ("show_box", n_!("Show alignment box"))];

const RESIZE_BEHAVIOR: [Pick; 3] =
    [("group", n_!("Use group's setting")), ("reposition", n_!("Reposition only")), ("scale", n_!("Scale with group"))];
const CONNECTOR_SPLITTING: [Tick; 2] = [("can_be_split", n_!("Connector can be split by shapes")), ("splits", n_!("Shape can split connectors"))];
const MISCELLANEOUS: [Tick; 2] = [("non_printing", n_!("Non-printing shape")), ("joins_groups", n_!("Add shape to groups on drop"))];
const SELECTION: [Pick; 3] = [("group_only", n_!("Group only")), ("group_first", n_!("Group first")), ("members_first", n_!("Members first"))];
const GROUP_DATA: [Pick; 3] = [("hide", n_!("Hide")), ("behind", n_!("Behind member shapes")), ("front", n_!("In front of member shapes"))];

const GROUP_TICKS: [Tick; 3] = [
    ("edit_group_text", n_!("Edit text of group")),
    ("snap_to_members", n_!("Snap to member shapes")),
    ("takes_drops", n_!("Accept dropped shapes")),
];

/// A box that ticks: its key and its caption.
type Tick = (&'static str, &'static str);

/// A choice of a list: its word and its caption.
type Pick = (&'static str, &'static str);

impl BehaviorDialog {
    /// The way the two radios mark: what the person chose, else what all the shapes selected agree on.
    pub(super) fn interaction_shown(&self) -> Option<String> {
        if let Some(word) = self.draft.get("interaction").and_then(Value::as_str) {
            return Some(word.to_owned());
        }
        let mut words = self.shapes.iter().filter_map(|shape| value_of(shape, "interaction").and_then(Value::as_str));
        let first = words.next()?;
        words.all(|word| word == first).then(|| first.to_owned())
    }

    /// Why a radio is grayed, while no shape selected may be handled its way: what the engine says of the first that keeps its own, in the window's language.
    fn interaction_tip(&self) -> String {
        let why = self.shapes.iter().find_map(|shape| value_of(shape, "interaction_why").and_then(Value::as_str));
        why.map_or_else(|| tl!("A guide is neither a line nor a box.").to_owned(), |words| reason(words).into_owned())
    }
}

/// Draws the tab.
pub(super) fn draw(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    ui.spacing_mut().item_spacing.y = 2.0;
    heading(ui, t, tl!("Interaction style"));
    interaction(ui, t, dialog, seen);
    heading(ui, t, tl!("Selection highlighting"));
    ticks(ui, t, dialog, &SELECTION_HIGHLIGHTING, seen);
    heading(ui, t, tl!("Resize behavior"));
    choices(ui, t, dialog, "in_group", &RESIZE_BEHAVIOR, seen);
    heading(ui, t, tl!("Connector splitting"));
    ticks(ui, t, dialog, &CONNECTOR_SPLITTING, seen);
    heading(ui, t, tl!("Miscellaneous"));
    ticks(ui, t, dialog, &MISCELLANEOUS, seen);
    heading(ui, t, tl!("Group behavior"));
    ui.label(RichText::new(tl!("Selection")).font(theme::font(size::LABEL)).color(t.text));
    choices(ui, t, dialog, "select", &SELECTION, seen);
    ui.label(RichText::new(tl!("Group data")).font(theme::font(size::LABEL)).color(t.text));
    choices(ui, t, dialog, "own_content", &GROUP_DATA, seen);
    ticks(ui, t, dialog, &GROUP_TICKS, seen);
}

/// The two radios of the Interaction style.
fn interaction(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, seen: &mut Seen) {
    let shown = dialog.interaction_shown();
    for (word, key, label) in [("line", "behavior.line", tl!("Line (1-dimensional)")), ("box", "behavior.shape", tl!("Box (2-dimensional)"))] {
        let why = (!dialog.shapes.iter().any(|shape| may_be(shape, word))).then(|| dialog.interaction_tip());
        if radio_row(ui, t, label, shown.as_deref() == Some(word), why.as_deref(), key.to_owned(), seen)
            && let Some(slot) = dialog.draft_slot("interaction")
        {
            *slot = json!(word);
        }
    }
    if dialog.live("interaction") && shown.is_none() {
        differ_note(ui, t);
    }
}

fn ticks(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, boxes: &[Tick], seen: &mut Seen) {
    for (key, label) in boxes {
        let why = (!dialog.live(key)).then(|| box_tip(key));
        tick_box(ui, t, dialog, (key, text(label)), why, seen);
    }
}

fn choices(ui: &mut Ui, t: &Tokens, dialog: &mut BehaviorDialog, key: &'static str, list: &[Pick], seen: &mut Seen) {
    let why = (!dialog.live(key)).then(|| list_tip(key));
    for (word, label) in list {
        radio(ui, t, dialog, (key, word, text(label)), why, seen);
    }
    mixed_note(ui, t, dialog, key);
}

/// What a box that fits none of the shapes selected says, by key.
fn box_tip(key: &str) -> &'static str {
    match key {
        "in_group" | "splits" => tl!("This box is for a two-dimensional shape, and none of the shapes selected is one."),
        "can_be_split" => tl!("This box is for a connector or a line, and none of the shapes selected is one."),
        "edit_group_text" | "snap_to_members" | "takes_drops" => tl!("This box is for a group, and none of the shapes selected is one."),
        _ => tl!("This box is for a shape that is no guide, and none of the shapes selected is one."),
    }
}

/// What a list of choices that fits none of the shapes selected says, by key.
fn list_tip(key: &str) -> &'static str {
    match key {
        "in_group" => tl!("This list is for a two-dimensional shape, and none of the shapes selected is one."),
        _ => tl!("This list is for a group, and none of the shapes selected is one."),
    }
}
