//! The box a master's name is typed in, over the lower edge of its tile: Enter and a press elsewhere keep the name, Escape
//! and an empty name drop it, and the box closes when its master goes away.

use diacraft_i18n::tl;
use egui::text::CCursorRange;
use egui::{Area, Id, Key, Modifiers, Order, Rect, TextEdit, Ui, pos2, vec2};
use serde_json::json;

use super::keys::Part;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The least width of the box, in points.
const LEAST_WIDTH: f32 = 120.0;
/// The height of the box.
const HEIGHT: f32 = 24.0;
/// The most characters of a master's name.
const NAME_CHARS: usize = 255;
/// The frames in which the box asks for the keyboard: a menu that opens it gives the keyboard back to the tile as it closes.
const SETTLING: u8 = 3;

/// The box while it is open.
#[derive(Clone, Debug)]
pub(crate) struct RenameBox {
    /// The stencil and the master it renames, as the commands name them.
    stencil: String,
    master: String,
    /// The key of the master's tile.
    key: String,
    /// The name the master has.
    was: String,
    /// What is typed.
    text: String,
    /// The frames the box has been drawn in, up to [`SETTLING`].
    age: u8,
}

/// What a frame of the box saw.
#[derive(Default)]
struct Seen {
    escape: bool,
    enter: bool,
    clicked_elsewhere: bool,
    has_focus: bool,
}

impl RenameBox {
    /// Whether the box has ended: by Enter, Escape, a press elsewhere (not the one that opened it), or the keyboard going on once it was settled.
    fn finished(&self, seen: &Seen) -> bool {
        seen.enter || seen.escape || (self.age > 0 && seen.clicked_elsewhere) || (self.age >= SETTLING && !seen.has_focus)
    }

    /// The name to give the master: none for Escape, an empty name and the name it has.
    fn name_to_keep(&self, escaped: bool) -> Option<&str> {
        let typed = self.text.trim();
        (!escaped && !typed.is_empty() && typed != self.was).then_some(typed)
    }
}

impl DiacraftApp {
    /// Opens the box over the tile `key` of `stencil`, with the name selected.
    pub(super) fn begin_rename(&mut self, stencil: &str, key: &str) {
        let stencils = self.stencil_list();
        let listed = stencils.iter().find(|s| s.id == stencil).and_then(|s| s.masters.iter().find(|m| m.key() == key));
        let Some(master) = listed else { return };
        self.ui.stencils.renaming = Some(RenameBox {
            stencil: stencil.to_owned(),
            master: master.id.clone(),
            key: key.to_owned(),
            was: master.name.clone(),
            text: master.name.clone(),
            age: 0,
        });
        self.ui.stencils.pane.reveal_tile = Some(key.to_owned());
    }

    /// Draws the box over its tile, in the gallery `gallery`, and ends it as the person says. A master that is gone takes the box with it; a tile that is no longer on view
    /// (another stencil, a filter) keeps the name, as a press elsewhere does.
    pub(super) fn master_rename_box(&mut self, ui: &Ui, t: &Tokens, gallery: Rect) {
        let Some(mut rename) = self.ui.stencils.renaming.take() else { return };
        let stencils = self.stencil_list();
        if !stencils.iter().any(|s| s.id == rename.stencil && s.masters.iter().any(|m| m.key() == rename.key)) {
            return;
        }
        let on_view = self.changeable_view().as_deref() == Some(rename.stencil.as_str());
        let part = Part::Tile(rename.key.clone());
        let tile = self.ui.stencils.pane.parts.iter().find(|d| on_view && d.part == part).map(|d| d.rect);
        let Some(tile) = tile else {
            self.keep_master_name(&rename, false);
            return;
        };
        let width = tile.width().max(LEAST_WIDTH);
        let left = (tile.center().x - width / 2.0).clamp(gallery.left(), (gallery.right() - width).max(gallery.left()));
        let area = Rect::from_min_size(pos2(left, tile.bottom() - HEIGHT), vec2(width, HEIGHT));
        let seen = draw_box(ui, t, area, &mut rename);
        self.note("shapes.rename", area, true);
        if !rename.finished(&seen) {
            rename.age = rename.age.saturating_add(1).min(SETTLING);
            self.ui.stencils.renaming = Some(rename);
            return;
        }
        // Enter and Escape give the keyboard back to the tile. A press elsewhere has already given it to what was pressed.
        if seen.enter || seen.escape {
            self.ui.stencils.pane.focus_tile = Some(rename.key.clone());
        }
        self.keep_master_name(&rename, seen.escape);
    }

    /// Gives the master the name typed in its box.
    fn keep_master_name(&mut self, rename: &RenameBox, escaped: bool) {
        let Some(name) = rename.name_to_keep(escaped) else { return };
        let params = json!({"stencil": rename.stencil, "master": rename.master, "name": name});
        if let Err(e) = self.execute("master.rename", &params) {
            self.say_failure(&e);
        }
    }
}

/// Draws the text field of the box in `area`, above everything else. → what happened in it.
fn draw_box(ui: &Ui, t: &Tokens, area: Rect, rename: &mut RenameBox) -> Seen {
    let field = Id::unique("master_rename_box");
    let ctx = ui.ctx();
    if rename.age < SETTLING {
        ctx.memory_mut(|m| m.request_focus(field));
    }
    if rename.age == 0 {
        let mut state = egui::text_edit::TextEditState::load(ctx, field).unwrap_or_default();
        state.cursor.set_char_range(Some(CCursorRange::select_all_str(&rename.text)));
        state.store(ctx, field);
    }
    let shown = Area::new(field.with("area")).order(Order::Foreground).fixed_pos(area.min).constrain(false).fade_in(false).movable(false);
    let out = shown.show(ctx, |ui| {
        let edit = TextEdit::singleline(&mut rename.text).id(field).font(theme::font(size::BAR)).text_color(t.text).char_limit(NAME_CHARS);
        ui.add_sized(area.size(), edit.desired_width(area.width()))
    });
    let out = out.inner;
    out.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
    // Escape and the arrows are the box's: without this egui takes the focus from it as the frame begins.
    ctx.memory_mut(|m| {
        m.set_focus_lock_filter(field, egui::EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true });
    });
    let escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let enter = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    Seen { escape, enter, clicked_elsewhere: out.clicked_elsewhere(), has_focus: out.has_focus() || out.gained_focus() }
}
