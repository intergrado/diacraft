//! The pane minimised to a strip: the arrow that expands it, the More Shapes icon, and one column of the masters of the stencil on view, as
//! large as the strip holds. Above or below the drawing the strip lies level, with one row of masters. The strip selects, drags and opens the menus of its tiles as
//! the gallery does. During a search it lists the results: a button for each heading, which opens the pane there, then the shapes the heading shows.

use diacraft_engine::stencil::store::LoadState;
use diacraft_i18n::tl;
use egui::{Frame, Panel, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

use super::{Section, TILE_GAP, keys, menus, name_counts, single_line};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::{Side, paint_inner_edge};
use crate::stencils::{Kind, StencilInfo, metrics};
use crate::window::theme::{self, Tokens};
use crate::window::widgets::{self, paint_button_bg};

/// Space round the strip's tiles, in points.
const STRIP_GAP: f32 = 2.0;
/// The height of a heading's button in the strip, and of its row.
const HEADING_BUTTON: f32 = 18.0;
const HEADING_ROW: f32 = 22.0;

impl DiacraftApp {
    /// The pane minimised to a strip, at the side where it docks.
    pub(super) fn shapes_strip(&mut self, ui: &mut Ui, t: &Tokens) {
        let side = self.shapes_side();
        let m = metrics::at(ui.ctx().pixels_per_point());
        let panel = match side {
            Side::Left => Panel::left("shapes_strip"),
            Side::Right => Panel::right("shapes_strip_right"),
            Side::Top => Panel::top("shapes_strip_top"),
            Side::Bottom => Panel::bottom("shapes_strip_bottom"),
        };
        let panel = panel.exact_size(m.strip).show_separator_line(false).frame(Frame::new().fill(t.panel_fill)).show(ui, |ui| {
            let area = ui.max_rect();
            ui.set_min_size(area.size());
            self.note("shapes.strip", area, true);
            self.strip_expand(ui, t, area);
            let start = self.strip_more(ui, t, area);
            let tiles = if side.is_upright() { area.with_min_y(start.y) } else { area.with_min_x(start.x) };
            let mut child = ui.new_child(UiBuilder::new().max_rect(tiles));
            child.set_clip_rect(tiles.intersect(ui.clip_rect()));
            let across = if side.is_upright() { area.width() } else { area.height() };
            let size = (across - 2.0 * (m.left + STRIP_GAP)).max(8.0);
            self.strip_tiles(&mut child, t, size);
        });
        paint_inner_edge(ui, t, side, panel.response.rect);
    }

    /// The place in the strip `area` that is `along` points from its start, in the middle across.
    fn strip_place(&self, area: Rect, along: f32) -> Pos2 {
        if self.shapes_side().is_upright() { pos2(area.center().x, area.top() + along) } else { pos2(area.left() + along, area.center().y) }
    }

    /// The arrow at the top of the strip.
    fn strip_expand(&mut self, ui: &Ui, t: &Tokens, area: Rect) {
        let r = Rect::from_center_size(self.strip_place(area, 15.0), vec2(24.0, 22.0));
        let resp = ui.interact(r, ui.scope_id().with("shapes_expand"), Sense::click());
        let words = tl!("Expand the Shapes window");
        widgets::name_button(&resp, true, words);
        paint_button_bg(ui, r, &resp, true, false, t, 4);
        super::paint_chevron(ui, r.center(), self.shapes_side() == Side::Right, t.text);
        self.note("shapes.expand", r, true);
        self.pane_focusable(ui, &resp, keys::Part::Expand);
        self.shapes_pane_menu(&resp, t);
        if resp.screen_tip(words).clicked() {
            self.ui.shapes_collapsed = false;
        }
    }

    /// The More Shapes icon after the arrow; → where the strip's heading ends.
    fn strip_more(&mut self, ui: &Ui, t: &Tokens, area: Rect) -> Pos2 {
        let r = Rect::from_center_size(self.strip_place(area, 43.0), vec2(28.0, 26.0));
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
        let (end, pen) = (r.max + vec2(6.0, 6.0), Stroke::new(1.0, t.separator));
        if self.shapes_side().is_upright() {
            ui.painter().hline(area.left() + 6.0..=area.right() - 6.0, end.y, pen);
        } else {
            ui.painter().vline(end.x, area.top() + 6.0..=area.bottom() - 6.0, pen);
        }
        end + vec2(4.0, 4.0)
    }

    /// One column of the masters of the stencil on view, `side` points square, in the minimised strip, or one row of them in a level strip; during a search, the headings of the results and
    /// what each shows.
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
        if !self.shapes_side().is_upright() {
            self.level_strip_tiles(ui, t, side, stencil);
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

    /// One row of the masters of `stencil`, `side` points square, in the strip of a pane that docks above or below the drawing. The wheel scrolls it.
    fn level_strip_tiles(&mut self, ui: &mut Ui, t: &Tokens, side: f32, stencil: &StencilInfo) {
        let names = name_counts(&stencil.masters);
        ui.style_mut().always_scroll_the_only_direction = true;
        let mut scroll = egui::ScrollArea::horizontal()
            .id_salt("shapes_strip_masters")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = self.ui.stencils.pane.gallery_jump.take() {
            scroll = scroll.horizontal_scroll_offset(offset);
        }
        let high = ui.available_height();
        let shown = scroll.show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for part in &self.gallery_sections(stencil, "") {
                    if stencil.kind == Kind::Search {
                        ui.allocate_ui(vec2(side + TILE_GAP, high), |ui| self.strip_heading(ui, t, side, part));
                    }
                    self.ui.stencils.pane.grid.row(part.masters.iter().map(|master| master.key()));
                    for master in &part.masters {
                        let (area, _) = ui.allocate_exact_size(vec2(side + TILE_GAP, high), Sense::hover());
                        let r = Rect::from_center_size(pos2(area.left() + side / 2.0, area.center().y), vec2(side, side));
                        let unique = names.get(master.name.as_str()) == Some(&1);
                        self.master_tile(ui, t, r, master, unique, part.quick, &stencil.id);
                    }
                }
            });
        });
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
