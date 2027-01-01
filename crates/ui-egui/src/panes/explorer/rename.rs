//! The box that takes the place of a row's words while its name is typed: Enter, Tab or a click elsewhere writes it, Escape leaves it, and a
//! name that is refused stays in the box.

use diacraft_i18n::tl;
use egui::text::CCursorRange;
use egui::{Context, EventFilter, Id, Key, Rect, TextEdit, Ui};
use serde_json::{Value, json};

use super::tree::{Line, Node, Tree, full_name};
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};

/// The most characters the box takes: the most a name holds.
const NAME_CHARS: usize = 255;

/// The keys the box keeps while it holds the keyboard: the arrows move its caret and Escape is its own (without this egui takes the focus from the box as the frame begins, and
/// the drawing's keys take the Escape). Tab leaves it.
const KEYS: EventFilter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true };

/// The name box of a row.
pub(super) struct Naming {
    pub node: Node,
    /// What is typed; none until the box is first drawn, which starts it with the row's name.
    text: Option<String>,
    was: String,
    /// The last pass in which the box held the keyboard. None until it first does, and again after a refusal: it then asks for the keyboard and selects all.
    held: Option<u64>,
    /// The name the last write was refused for, and why.
    refused: Option<(String, String)>,
}

/// How a frame leaves the box.
enum Ending {
    Open,
    Entered,
    /// The keyboard went elsewhere: Tab, or a click.
    Left,
    Escaped,
}

impl Naming {
    pub fn new(node: Node) -> Naming {
        Naming { node, text: None, was: String::new(), held: None, refused: None }
    }
}

impl DiacraftApp {
    /// Opens the name box in the row of `node` (F2, a menu's Rename) by `window.explorerRename`, as a program opens one. A folder has none.
    pub(super) fn open_name_box(&mut self, node: Node) -> diacraft_engine::Result<Value> {
        let params = match node {
            Node::Page(id) => json!({ "of": "page", "id": id }),
            Node::Shape { page, id } | Node::LayerShape { page, id, .. } => json!({ "of": "shape", "page": page, "id": id }),
            Node::Layer { page, ix } => json!({ "of": "layer", "page": page, "id": ix }),
            Node::Style(id) => json!({ "of": "style", "id": id }),
            Node::Master(id) => json!({ "of": "master", "id": id }),
            Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => return Ok(Value::Null),
        };
        let done = self.execute("window.explorerRename", &params)?;
        // The command opens the box on the row of the Shapes folder: the box goes to the row that was asked for.
        if let Some(naming) = self.ui.panes.explorer.naming.as_mut() {
            naming.node = node;
        }
        Ok(done)
    }

    /// Draws the box over the words of the row `line` when it is the row being named, and writes the name when the box is left.
    pub(super) fn explorer_name_box(&mut self, ui: &mut Ui, t: &Tokens, tree: &Tree, line: &Line, area: Rect) {
        let Some(mut naming) = self.ui.panes.explorer.naming.take() else { return };
        if naming.node != line.node {
            self.ui.panes.explorer.naming = Some(naming);
            return;
        }
        if naming.text.is_none() {
            let Some(name) = self.session().document().and_then(|doc| full_name(tree, doc, line)) else {
                self.set_notice(tl!("This row has no name to change."));
                return;
            };
            naming.was.clone_from(&name);
            naming.text = Some(name);
        }
        // The click that had the name refused may have run a command since, which takes a notice away: the reason stands with the box.
        if naming.held.is_none()
            && let Some((_, why)) = &naming.refused
        {
            self.set_notice(why);
        }
        let ending = name_field(ui, t, &mut naming, area);
        self.note("explorer.name", area, true);
        self.explorer_hold_keys(ui.ctx());
        match ending {
            Ending::Open => self.ui.panes.explorer.naming = Some(naming),
            Ending::Entered => self.explorer_write_name(ui.ctx(), naming, true),
            Ending::Left => self.explorer_write_name(ui.ctx(), naming, false),
            Ending::Escaped => {}
        }
    }

    /// The drawing goes to the back: the name typed for a row is written as a click away writes it. One that is refused stays in its box, which is there when the drawing comes back.
    pub(crate) fn finish_explorer_name(&mut self, ctx: &Context) {
        if let Some(naming) = self.ui.panes.explorer.naming.take() {
            ctx.memory_mut(|m| m.surrender_focus(box_id()));
            self.explorer_write_name(ctx, naming, false);
        }
    }

    /// Writes the name typed for a row, unless it is empty or the row's own. A refusal puts the box back with what was typed, and says why.
    fn explorer_write_name(&mut self, ctx: &Context, mut naming: Naming, entered: bool) {
        let typed = naming.text.as_deref().unwrap_or_default().trim().to_owned();
        // A click or a Tab that leaves a refused box closes it: the same name is not sent again.
        let refused_before = !entered && naming.refused.as_ref().is_some_and(|(name, _)| *name == typed);
        if typed.is_empty() || typed == naming.was || refused_before {
            return;
        }
        let Some((command, params)) = command_for(naming.node, &typed) else { return };
        if let Err(e) = self.execute(command, &params) {
            let why = refusal_words(&e);
            self.set_notice(&why);
            naming.refused = Some((typed, why));
            naming.held = None;
            self.ui.panes.explorer.naming = Some(naming);
            ctx.request_repaint();
        }
    }
}

/// The box itself, over `area`. → whether it stays open, or how it was left.
fn name_field(ui: &mut Ui, t: &Tokens, naming: &mut Naming, area: Rect) -> Ending {
    let Some(text) = naming.text.as_mut() else { return Ending::Open };
    let (field, ctx) = (box_id(), ui.ctx().clone());
    let pass = ctx.cumulative_pass_nr();
    // The box asks for the keyboard when it did not have it in the pass before: when it opens, after a refusal, and when its row comes back into view. A box that had it
    // and has it no more was left.
    let asks = naming.held.is_none_or(|last| pass > last.saturating_add(1));
    if asks {
        ctx.memory_mut(|m| m.request_focus_with_filter(field, KEYS));
    }
    if naming.held.is_none() {
        let mut state = egui::text_edit::TextEditState::load(&ctx, field).unwrap_or_default();
        state.cursor.set_char_range(Some(CCursorRange::select_all_str(text)));
        state.store(&ctx, field);
    }
    let out = ui.put(
        area,
        TextEdit::singleline(text).id(field).font(theme::font(size::LABEL)).text_color(t.text).char_limit(NAME_CHARS).desired_width(area.width()),
    );
    out.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
    // A click in the box gives it the keyboard anew, without the keys it keeps.
    ui.memory_mut(|m| m.set_focus_lock_filter(field, KEYS));
    let focused = ui.memory(|m| m.has_focus(field));
    if focused {
        naming.held = Some(pass);
    }
    let (escape, enter) = ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
    if escape {
        Ending::Escaped
    } else if enter {
        Ending::Entered
    } else if focused || asks {
        Ending::Open
    } else {
        Ending::Left
    }
}

fn box_id() -> Id {
    Id::unique("explorer_name_box")
}

/// The command that writes the name `name` to what `node` stands for.
fn command_for(node: Node, name: &str) -> Option<(&'static str, Value)> {
    Some(match node {
        Node::Page(id) => ("page.rename", json!({ "id": id, "name": name })),
        Node::Shape { page, id } | Node::LayerShape { page, id, .. } => ("shape.rename", json!({ "id": id, "page": page, "name": name })),
        Node::Layer { page, ix } => ("layer.set", json!({ "page": page, "layer": ix, "name": name })),
        Node::Style(id) => ("style.rename", json!({ "id": id, "name": name })),
        Node::Master(id) => ("master.rename", json!({ "master": id, "name": name })),
        Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => return None,
    })
}
