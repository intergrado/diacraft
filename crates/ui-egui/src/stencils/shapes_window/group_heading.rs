//! What stands above a part of the gallery: the divider, the heading of a group with its button and menu Open Stencil, and the hint of an empty group.
//!
//! In a search, the heading of a stencil that is not open has **Open Stencil** at its end and in its right-click menu.

use diacraft_i18n::{n_, text, tl};
use egui::{Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use super::menus::{self, MENU_WIDTH, Marks};
use super::{Section, keys, single_line};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::icons::{self, Base, Icon};
use crate::window::theme::{self, Tokens};
use crate::window::widgets::{self, paint_button_bg};

/// The words of the button and of its menu's item.
const OPEN: &str = n_!("Open Stencil");
/// The height of a heading's row.
const HEADING: f32 = 22.0;
/// The button's height and the side of its icon.
const BUTTON: f32 = 18.0;
const ICON: f32 = 14.0;
/// The room at each side of the button's icon and words, and between the name and the button.
const GAP: f32 = 4.0;
/// The least room the name keeps beside the button's words: with less, the button is its icon alone.
const NAME_ROOM: f32 = 64.0;

impl DiacraftApp {
    /// What stands above the tiles of `part`, in a gallery `width` wide with `inset` at each side. `quick_end` gets the height of the divider's line, where one is drawn.
    pub(super) fn gallery_part_header(&mut self, ui: &mut Ui, t: &Tokens, width: f32, inset: f32, part: &Section<'_>, quick_end: &mut Option<f32>) {
        if part.divider {
            // The divider between the Quick Shapes and the rest: a thin line, with room above and below.
            let (area, _) = ui.allocate_exact_size(vec2(width, 13.0), Sense::hover());
            ui.painter().hline(area.left() + inset..=area.right() - inset, area.center().y, Stroke::new(1.0, t.separator));
            self.note("shapes.quickDivider", area, true);
            *quick_end = Some(area.center().y);
        }
        if let Some(heading) = part.heading {
            let (area, _) = ui.allocate_exact_size(vec2(width, HEADING), Sense::hover());
            self.group_heading(ui, t, area, inset, part, heading);
            self.arrive_at_heading(ui, area, part);
        }
        if let Some(hint) = part.hint {
            let (area, response) = ui.allocate_exact_size(vec2(width, HEADING), Sense::hover());
            let hint = text(hint);
            let words = Rect::from_min_max(area.min + vec2(inset, 3.0), pos2(area.right() - inset, area.bottom() - 1.0));
            if single_line(ui, words, hint, theme::font(12.0), t.text_dim) {
                response.screen_tip(hint);
            }
            self.note("shapes.quickHint", area, true);
            self.illustration(ui, crate::Asset::EmptyQuickShapes, 64.0, t);
        }
    }

    /// The heading `name` of the group `part` in `area`: the name, cut before the button is, and in a search what says or offers whether its stencil is open.
    fn group_heading(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, inset: f32, part: &Section<'_>, name: &str) {
        let home = part.masters.first().and_then(|m| m.home.as_ref()).map(|h| h.id.as_str());
        let searched = home.filter(|_| self.ui.stencils.search.is_some());
        let closed = searched.filter(|id| !self.stencil_is_open(id));
        // The row is under the button, so the button takes the press on it. It takes no keyboard: the button is the stop of Tab.
        let sense = if closed.is_some() { Sense::CLICK } else { Sense::hover() };
        let row = ui.interact(area, ui.scope_id().with(("group_heading", home)), sense);
        let button = closed.map(|id| self.open_button(ui, t, area, inset, name, id));
        let end = button.as_ref().map_or(area.right() - inset, |b| b.rect.left() - GAP);
        let words = Rect::from_min_max(area.min + vec2(inset, 3.0), pos2(end, area.bottom() - 1.0));
        single_line(ui, words, name, theme::font_strong(11.5), t.text_dim);
        self.note(format!("shapes.group.{name}"), area, true);
        match (closed, button) {
            (Some(id), Some(button)) => {
                let chosen = self.heading_menu(t, &(button.clone() | row));
                if chosen || button.clicked() {
                    self.open_from_results(ui, id);
                }
            }
            _ => {
                if let Some(id) = searched {
                    row.screen_tip(tl!("This stencil is open"));
                    self.keep_keyboard_in_group(ui, id, part);
                }
            }
        }
    }

    /// Whether the stencil `id` of a group is open: a built-in one that is listed, or a stencil file.
    fn stencil_is_open(&self, id: &str) -> bool {
        let stencils = self.session.stencils();
        stencils.open_builtins().contains(&id) || stencils.iter().any(|s| s.id() == id)
    }

    /// The button Open Stencil at the right end of the heading `area`, of the stencil `id` called `name`: its icon and words where the name still has room, else the icon alone.
    fn open_button(&mut self, ui: &mut Ui, t: &Tokens, area: Rect, inset: f32, name: &str, id: &str) -> Response {
        let open = text(OPEN);
        let words = ui.painter().layout_no_wrap(open.to_owned(), theme::font(11.5), t.text);
        let spelled_out = ICON + words.size().x + 3.0 * GAP;
        let spelled = area.width() - 2.0 * inset - spelled_out - GAP >= NAME_ROOM;
        let wide = if spelled { spelled_out } else { ICON + 2.0 * GAP };
        let at = pos2((area.right() - inset - wide).max(area.left()), area.center().y - BUTTON / 2.0);
        let r = Rect::from_min_size(at, vec2(wide, BUTTON));
        let resp = ui.interact(r, open_button_id(ui, id), Sense::click());
        widgets::name_button(&resp, true, &tl!("Open Stencil {name}").replace("{name}", name));
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        let icon = Rect::from_center_size(pos2(r.left() + GAP + ICON / 2.0, r.center().y), vec2(ICON, ICON));
        let painter = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        icons::paint(&painter, icon, Icon::of(Base::FolderOpen), t, true);
        if spelled {
            painter.galley(pos2(icon.right() + GAP, r.center().y - words.size().y / 2.0), words, t.text);
        }
        self.note(format!("shapes.group.{name}.open"), r, true);
        self.pane_focusable(ui, &resp, keys::Part::OpenStencil(id.to_owned()));
        if resp.gained_focus() {
            ui.scroll_to_rect_animation(area, None, egui::style::ScrollAnimation::none());
        }
        resp.screen_tip(open)
    }

    /// The right-click menu of a heading and its button, which Shift+F10 and the Menu key open under the button. → whether Open Stencil was chosen.
    fn heading_menu(&mut self, t: &Tokens, heading: &Response) -> bool {
        let mut chosen = false;
        self.shapes_context_menu(heading).show(|ui| {
            ui.set_width(MENU_WIDTH);
            let item = menus::row(ui, t, text(OPEN), true, Marks::default());
            self.note("shapes.headingMenu.open", item.rect, true);
            chosen = item.clicked();
        });
        if chosen {
            egui::Popup::close_all(&heading.ctx);
        }
        chosen
    }

    /// Opens the stencil `id` as `stencil.open` does, at the end of the built-in stencils, and **does not put it on view**: another stencil on view would end the search
    /// (and -7). In the browser a stencil that is a file of its own is waited for, and asked for again after a fetch that failed. A refusal is told in
    /// the window's notice.
    fn open_from_results(&mut self, ui: &Ui, id: &str) {
        self.ui.stencils.keep_view = true;
        self.execute_or_say("stencil.open", &json!({ "id": id }));
        self.ui.stencils.keep_view = false;
        ui.ctx().request_repaint();
    }

    /// The button of the stencil `id` went when the stencil opened. Where it had the keyboard, the first shape of its group has it now.
    fn keep_keyboard_in_group(&mut self, ui: &Ui, id: &str, part: &Section<'_>) {
        if self.ui.stencils.pane.held_focus != Some(open_button_id(ui, id)) {
            return;
        }
        let first = part.masters.first().map(|m| m.key());
        self.ui.stencils.pane.roving.clone_from(&first);
        self.ui.stencils.pane.reveal_tile.clone_from(&first);
        self.ui.stencils.pane.focus_tile = first;
    }

    /// A button of the strip opens the pane at a heading of the results: the heading comes to the top of the gallery, and the keyboard, if it pressed, goes to the heading's first shape.
    fn arrive_at_heading(&mut self, ui: &mut Ui, area: Rect, part: &Section<'_>) {
        let home = part.masters.first().and_then(|m| m.home.as_ref()).map(|h| h.id.as_str());
        let Some((_, keys)) = self.ui.stencils.pane.open_heading.take_if(|(id, _)| home == Some(id.as_str())) else { return };
        ui.scroll_to_rect_animation(area, Some(egui::Align::Min), egui::style::ScrollAnimation::none());
        if keys {
            let first = part.masters.first().map(|m| m.key());
            self.ui.stencils.pane.roving.clone_from(&first);
            self.ui.stencils.pane.focus_tile = first;
        }
    }
}

/// The id of the button Open Stencil of the stencil `id` in the gallery `ui`.
fn open_button_id(ui: &Ui, id: &str) -> egui::Id {
    ui.scope_id().with(("open_stencil", id))
}
