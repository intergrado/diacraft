//! The pane minimised to a strip: the arrow that expands it, the More Shapes icon, and one column of the masters of the stencil on view, as
//! large as the strip holds. The strip selects, drags and opens the menus of its tiles as the gallery does. During a search it lists the results: a button for each
//! heading, which opens the pane there, then the shapes the heading shows.

use diacraft_engine::stencil::store::LoadState;
use diacraft_i18n::tl;
use egui::{Frame, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use super::{Section, TILE_GAP, keys, menus, name_counts, single_line};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::stencils::{Kind, metrics};
use crate::window::theme::{self, Tokens};
use crate::window::widgets::{self, paint_button_bg};

/// Space round the strip's tiles, in points.
const STRIP_GAP: f32 = 2.0;
/// The height of a heading's button in the strip, and of its row.
const HEADING_BUTTON: f32 = 18.0;
const HEADING_ROW: f32 = 22.0;

impl DiacraftApp {
    /// The pane minimised to a strip.
    pub(super) fn shapes_strip(&mut self, ui: &mut Ui, t: &Tokens) {
        let m = metrics::at(ui.ctx().pixels_per_point());
        let panel =
            egui::Panel::left("shapes_strip").exact_size(m.strip).show_separator_line(false).frame(Frame::new().fill(t.panel_fill)).show(ui, |ui| {
                let area = ui.max_rect();
                ui.set_min_size(area.size());
                self.note("shapes.strip", area, true);
                self.strip_expand(ui, t, area);
                let below = self.strip_more(ui, t, area);
                let tiles = Rect::from_min_max(pos2(area.left(), below), area.max);
                let mut child = ui.new_child(UiBuilder::new().max_rect(tiles));
                child.set_clip_rect(tiles.intersect(ui.clip_rect()));
                let side = (area.width() - 2.0 * (m.left + STRIP_GAP)).max(8.0);
                self.strip_tiles(&mut child, t, side);
            });
        let rect = panel.response.rect;
        ui.painter().vline(rect.right(), rect.y_range(), Stroke::new(1.0, t.separator));
    }

    /// The arrow at the top of the strip.
    fn strip_expand(&mut self, ui: &Ui, t: &Tokens, area: Rect) {
        let r = Rect::from_center_size(pos2(area.center().x, area.top() + 15.0), vec2(24.0, 22.0));
        let resp = ui.interact(r, ui.scope_id().with("shapes_expand"), Sense::click());
        let words = tl!("Expand the Shapes window");
        widgets::name_button(&resp, true, words);
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        super::paint_chevron(ui, r.center(), false, t.text);
        self.note("shapes.expand", r, true);
        self.pane_focusable(ui, &resp, keys::Part::Expand);
        self.shapes_pane_menu(&resp, t);
        if resp.screen_tip(words).clicked() {
            self.ui.shapes_collapsed = false;
        }
    }

    /// The More Shapes icon under the arrow; → the bottom of the strip's heading.
    fn strip_more(&mut self, ui: &Ui, t: &Tokens, area: Rect) -> f32 {
        let r = Rect::from_center_size(pos2(area.center().x, area.top() + 43.0), vec2(28.0, 26.0));
        let resp = ui.interact(r, ui.scope_id().with("shapes_strip_more"), Sense::click());
        let words = tl!("More Shapes");
        widgets::name_button(&resp, true, words);
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        paint_more_icon(ui, r.center(), t);
        self.note("shapes.stripMore", r, true);
        self.pane_focusable(ui, &resp, keys::Part::More);
        let stencils = self.stencil_list();
        let available = std::sync::Arc::clone(&self.ui.stencils.available);
        let mut chosen = None;
        let shown = egui::Popup::menu(&resp.screen_tip(words))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| chosen = self.strip_menu(ui, t, &stencils, &available));
        self.after_more_menu(ui.ctx(), shown.is_some(), chosen);
        let bottom = r.bottom() + 6.0;
        ui.painter().hline(area.left() + 6.0..=area.right() - 6.0, bottom, Stroke::new(1.0, t.separator));
        bottom + 4.0
    }

    /// One column of the masters of the stencil on view, `side` points square, in the minimised strip; during a search, the headings of the results and what each shows.
    fn strip_tiles(&mut self, ui: &mut Ui, t: &Tokens, side: f32) {
        let stencils = self.stencil_list();
        let current = self.current_stencil_index();
        let Some(stencil) = stencils.get(current) else { return };
        let names = name_counts(&stencil.masters);
        // The strip has no group to drop a master across.
        self.ui.stencils.zones = None;
        // A stencil whose file is on its way, or could not be had, has no tile to show; the pane says why.
        if self.stencil_file_of_pane(stencil) != LoadState::Ready {
            return;
        }
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("shapes_strip_masters")
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .max_height(ui.available_height().max(0.0))
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = self.ui.stencils.pane.gallery_jump.take() {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let mut rows_top = ui.cursor().top();
        let area_top = rows_top;
        let shown = scroll.show(ui, |ui| {
            rows_top = ui.cursor().top();
            ui.spacing_mut().item_spacing.y = 0.0;
            for part in &self.gallery_sections(stencil, "") {
                if stencil.kind == Kind::Search {
                    self.strip_heading(ui, t, side, part);
                }
                for master in &part.masters {
                    self.ui.stencils.pane.grid.row([master.key()]);
                    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), side + TILE_GAP), Sense::hover());
                    let r = Rect::from_center_size(pos2(area.center().x, area.top() + side / 2.0), vec2(side, side));
                    let unique = names.get(master.name.as_str()) == Some(&1);
                    self.master_tile(ui, t, r, master, unique, part.quick, &stencil.id);
                }
            }
        });
        self.ui.touch.gallery_offset = (area_top - rows_top).max(0.0);
        self.note("shapes.strip.gallery", shown.inner_rect, true);
    }

    /// The button of a heading of the results: small, with as much of the heading's name as fits and the whole name in its tip. A press opens the pane at the heading; from the keyboard,
    /// on its first shape.
    fn strip_heading(&mut self, ui: &mut Ui, t: &Tokens, side: f32, part: &Section<'_>) {
        let (Some(heading), Some(home)) = (part.heading, part.masters.first().and_then(|m| m.home.as_ref())) else { return };
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADING_ROW), Sense::hover());
        let r = Rect::from_center_size(area.center(), vec2(side, HEADING_BUTTON));
        let resp = ui.interact(r, ui.scope_id().with(("strip_heading", &home.id)), Sense::click());
        let label = tl!("Expand shapes: {name}").replace("{name}", heading);
        widgets::name_button(&resp, true, &label);
        ui.painter().rect_filled(r, menus::ROUND, t.panel_header_fill);
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        single_line(ui, r.shrink2(vec2(3.0, 0.0)), heading, theme::font_strong(10.0), t.text_dim);
        self.note(format!("shapes.expandShapes.{}", home.id), r, true);
        if resp.gained_focus() {
            ui.scroll_to_rect_animation(r, None, egui::style::ScrollAnimation::none());
        }
        self.pane_focusable(ui, &resp, keys::Part::Heading(home.id.clone()));
        let from_keys = resp.has_focus();
        if resp.screen_tip(label.as_str()).clicked() {
            self.ui.shapes_collapsed = false;
            self.ui.stencils.pane.open_heading = Some((home.id.clone(), from_keys));
            ui.ctx().request_repaint();
        }
    }
}

/// A stencil drawn as three shapes: the icon of More Shapes.
fn paint_more_icon(ui: &Ui, c: egui::Pos2, t: &Tokens) {
    let ink = Stroke::new(1.3, t.text);
    let painter = ui.painter();
    painter.rect_stroke(Rect::from_center_size(c + vec2(-4.5, -4.0), vec2(8.0, 6.0)), 1.0, ink, StrokeKind::Middle);
    painter.circle_stroke(c + vec2(5.0, -4.0), 3.5, ink);
    painter.add(egui::Shape::closed_line(vec![c + vec2(0.0, 1.0), c + vec2(5.0, 8.0), c + vec2(-5.0, 8.0)], ink));
}
