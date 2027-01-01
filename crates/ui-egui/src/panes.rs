//! The docking panes at the four sides of the drawing area.
//!
//! The window keeps which panes are open, in which spaces and which tab of a space is on top (`PanesState`), per window and not in the
//! drawing. The panes read what the window already knows (the scene, the formatting of the selection, the view), and every change they make is a
//! command; only a pane's own view (Format Shape's tab, the open sections of its Effects tab, `effect_sections.rs`) is not. A pane opens from View,
//! Task Panes (`window.pane`), the launcher of Shape Styles, F3 for Format Shape and the page's context menu. A drag of its title or its header menu docks it at
//! a side (`dock.rs`) or floats it over the drawing (`inner_window.rs`, `PanesState::floats`), and the menu docks it with another pane. Ours, where no
//! specification settles it: the spaces share the dock's length, equally until a border between two is moved, and a pane opens in a space of its own at the end of the
//! dock it docked in last, at first the one at the right.

mod accessibility;
pub(crate) mod alt_text;
mod data_graphic_fields;
mod dock;
mod effect_3d;
mod effect_art;
mod effect_fields;
mod effect_sections;
pub(crate) mod explorer;
pub(crate) mod external_data;
pub(crate) mod fields;
pub(crate) mod format_fx;
pub(crate) mod format_shape;
mod hand_over;
mod issues;
pub(crate) mod measure;
mod pan_zoom;
mod pane;
mod rounding_presets;
mod section_folds;
mod shape_data;
mod shape_data_sets;
mod size_position;
mod step_buttons;
mod title;

pub use dock::{Side, Space};
pub use explorer::Branch;
pub use pane::Pane;

use egui::{Align2, CornerRadius, Pos2, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::window::inner_window::outside::OutsideState;
use crate::window::inner_window::{Floats, Window};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;
use dock::Form;
pub(crate) use dock::{DocksPrefs, inner_edge, paint_inner_edge};
pub(crate) use fields::{BoxLook, BoxRow, Field, FieldState, Target, Typed};
pub(crate) use pan_zoom::PanZoomState;

/// The height of a space's header, in points.
const HEAD_H: f32 = 28.0;
/// The height of the tab row of a space that holds more than one pane.
const TABS_H: f32 = 26.0;
/// The room between two spaces.
const GAP: f32 = 4.0;
/// The widest that the boxes and buttons of a pane are laid out in a dock above or below the drawing, which is as wide as the drawing, in points.
const WIDEST_FORM: f32 = 440.0;

/// What the window remembers of its panes: the spaces of its docks, and what the panes keep between frames.
#[derive(Default)]
pub(crate) struct PanesState {
    /// The spaces of all docks. Those of one side stand in their order in its dock, from the top down or from the left.
    pub spaces: Vec<Space>,
    /// Where the windows dock, what hides by itself, and the title that is held (`dock/docks.rs`).
    pub(crate) docks: dock::Docks,
    /// The windows that float over the drawing, the Shapes window and the panes, and where each last stood (`inner_window.rs`). A pane that floats is open and in no space.
    pub(crate) floats: Floats,
    /// What is kept of the windows that stand outside the program's window (`inner_window/outside.rs`).
    pub(crate) outside: OutsideState,
    /// The menu buttons of the panes' headers the last frame drew, docked or floating, in the order F6 goes through them (`shapes_window/keys.rs`).
    pub(crate) buttons: Vec<(Pane, egui::Id)>,
    /// The same of the frame before, for a window outside the program's, whose keys are read while the buttons of this frame are being drawn.
    pub(crate) last_buttons: Vec<(Pane, egui::Id)>,
    /// What the borders between the spaces keep between frames (`dock.rs`).
    pub(crate) borders: dock::DockBorders,
    /// A menu a key opened is to give the keyboard to its first row.
    pub(crate) focus_menu: bool,
    /// The panes the docks drew in this frame: one that floats from its dock or docks at another side in the same frame is drawn there in the next, so that none of its widgets is in two
    /// places at once.
    pub(crate) drawn_docked: Vec<Pane>,
    /// The number field being typed in, and the words about the one that was refused (`fields.rs`).
    pub(crate) fields: FieldState,
    /// The last answer of `shape.placement`, which Size & Position shows (`size_position.rs`).
    pub(crate) size: size_position::PlacementCache,
    /// The tab of Format Shape and the colours its Solid choices start from (`format_shape.rs`).
    pub(crate) format: format_shape::FormatState,
    /// What Pan & Zoom is doing with the pointer (`pan_zoom.rs`).
    pub(crate) pan_zoom: PanZoomState,
    /// The page of Drawing Explorer's tree last gone to, and the branches folded (`explorer.rs`).
    pub(crate) explorer: explorer::ExplorerState,
    /// The Master Explorer's tree, its folds and whether the person asked for it (`explorer/master_explorer.rs`).
    pub(crate) master: explorer::MasterExplorerState,
    /// The last `shapedata.list` the Shape Data window asked, and the variable list row being typed in (`shape_data.rs`).
    pub(crate) data: shape_data::DataCache,
    /// Which panes opened and closed, for a screen reader and for the keyboard (`title/news.rs`).
    pub(crate) news: title::PaneNews,
    /// What the Shape Data Sets window has chosen and ticked, and the name being typed in it (`shape_data_sets.rs`).
    pub(crate) sets: shape_data_sets::SetsState,
    /// The last reading of the shapes' alt text that the Alt Text tab of Format Shape drew (`alt_text.rs`).
    pub(crate) alt: alt_text::AltCache,
    /// The Accessibility pane's last check, the finding selected and how often it has checked (`accessibility.rs`).
    pub(crate) access: accessibility::AccessState,
    /// The Issues pane's list, the issue selected and the box that says no issue was found (`issues.rs`).
    pub(crate) issues: issues::IssuesState,
    /// The field highlighted in Data Graphic Fields and the last reading of the page's fields (`data_graphic_fields.rs`).
    pub(crate) data_fields: data_graphic_fields::FieldsState,
}

impl PanesState {
    /// Whether `pane` is open: in a space of a dock, or floating over the drawing.
    pub fn is_open(&self, pane: Pane) -> bool {
        self.is_docked(pane) || self.floats.is_floating(Window::Pane(pane))
    }

    /// Whether `pane` is in a space of a dock.
    pub(crate) fn is_docked(&self, pane: Pane) -> bool {
        self.spaces.iter().any(|s| s.panes.contains(&pane))
    }

    /// The panes in the spaces of the dock at the right from the top down, one list a space: what the window state says. The panes that float are in `PanesState::floats`.
    pub fn layout(&self) -> Vec<Vec<&'static str>> {
        self.layout_at(Side::Right)
    }

    /// The panes in the spaces of the dock at `side`, one list a space.
    pub(crate) fn layout_at(&self, side: Side) -> Vec<Vec<&'static str>> {
        self.spaces.iter().filter(|s| s.side == side).map(|s| s.panes.iter().map(|p| p.word()).collect()).collect()
    }

    /// The space `pane` is docked in.
    pub(crate) fn space_of(&self, pane: Pane) -> Option<&Space> {
        self.spaces.iter().find(|s| s.panes.contains(&pane))
    }

    /// The side at which `window` is docked now. `None` for one that floats or is closed.
    pub(crate) fn side_of(&self, window: Window) -> Option<Side> {
        match window {
            Window::Shapes => (!self.floats.is_floating(window)).then(|| self.docks.home(window)),
            Window::Pane(pane) => self.space_of(pane).map(|s| s.side),
        }
    }

    /// Opens `pane` in a space of its own at the end of the dock it docked in last, or floating where it stood when it was closed while it floated. A pane that is open stays where it is.
    pub fn open(&mut self, pane: Pane) {
        if self.is_open(pane) {
            return;
        }
        let window = Window::Pane(pane);
        match self.floats.take_reopen(window) {
            Some(place) => {
                self.floats.set(window, place);
                if self.outside.keeps_panes_inside() {
                    self.floats.come_in(window);
                }
            }
            None => {
                let hides = self.docks.take_hid(pane);
                self.dock_alone(pane, self.docks.home(window));
                if let Some(space) = self.spaces.last_mut() {
                    space.hides = hides;
                }
            }
        }
    }

    /// Opens `pane` docked, in a space of its own at the end of the dock it docked in last: a pane that floats is docked, and one that is docked stays where it is.
    pub(crate) fn open_docked(&mut self, pane: Pane) {
        self.floats.dock(Window::Pane(pane));
        if !self.is_docked(pane) {
            self.dock_alone(pane, self.docks.home(Window::Pane(pane)));
        }
    }

    /// Puts `pane` in a space of its own at the end of the dock at `side`, out of the one it was in. A pane that floats is docked.
    pub(crate) fn dock_alone(&mut self, pane: Pane, side: Side) {
        self.leave_dock(pane);
        self.floats.dock(Window::Pane(pane));
        self.docks.note_home(Window::Pane(pane), side);
        self.spaces.push(Space::of(pane, side));
    }

    /// Takes `pane` out of its space; a space with nothing left goes. A pane that floats is not touched.
    pub(crate) fn leave_dock(&mut self, pane: Pane) {
        for space in &mut self.spaces {
            if let Some(at) = space.panes.iter().position(|p| *p == pane) {
                space.panes.remove(at);
                space.active = space.active.min(space.panes.len().saturating_sub(1));
            }
        }
        self.spaces.retain(|s| !s.panes.is_empty());
    }

    /// Closes `pane`: it leaves its space, and a space with nothing left goes. A pane closed while it floats floats again where it stood when it opens, and one that hid by itself does so
    /// again.
    pub fn close(&mut self, pane: Pane) {
        if self.is_open(pane) {
            self.docks.note_closed(pane, self.space_of(pane).is_some_and(|s| s.hides));
        }
        self.leave_dock(pane);
        self.floats.close(Window::Pane(pane));
    }

    /// Puts `pane` in the space `with` is in, as a tab and the one on top; or, with no `with`, in a space of its own at the end of the dock it docked in last. `pane` is opened if it is
    /// not open, and a pane that floats is docked. → false when `with` is not docked (nothing changes).
    pub fn dock(&mut self, pane: Pane, with: Option<Pane>) -> bool {
        if let Some(with) = with
            && (with == pane || !self.is_docked(with))
        {
            return with == pane && self.is_open(pane);
        }
        let Some(with) = with else {
            self.dock_alone(pane, self.docks.home(Window::Pane(pane)));
            return true;
        };
        self.leave_dock(pane);
        self.floats.dock(Window::Pane(pane));
        if let Some(space) = self.spaces.iter_mut().find(|s| s.panes.contains(&with)) {
            space.panes.push(pane);
            space.active = space.panes.len() - 1;
            let side = space.side;
            self.docks.note_home(Window::Pane(pane), side);
        }
        true
    }

    /// Puts `pane` on top of its space. → false when it is not open.
    pub fn raise(&mut self, pane: Pane) -> bool {
        for space in &mut self.spaces {
            if let Some(at) = space.panes.iter().position(|p| *p == pane) {
                space.active = at;
                return true;
            }
        }
        false
    }

    /// The places in the list of spaces of the one `pane` is in and of the one it changes places with when it moves one place up or down its dock, or to the left or the right in a dock
    /// above or below the drawing. `None` at the end of the dock.
    pub(crate) fn neighbours(&self, pane: Pane, up: bool) -> Option<(usize, usize)> {
        let at = self.spaces.iter().position(|s| s.panes.contains(&pane))?;
        let side = self.spaces.get(at)?.side;
        let mut beside = self.spaces.iter().enumerate().filter(|(_, s)| s.side == side).map(|(n, _)| n);
        let to = if up { beside.take_while(|n| *n < at).last() } else { beside.find(|n| *n > at) };
        to.map(|to| (at, to))
    }

    /// Moves the space `pane` is in one place up or down its dock, or to the left or the right in a dock above or below the drawing.
    pub(crate) fn move_space(&mut self, pane: Pane, up: bool) {
        if let Some((at, to)) = self.neighbours(pane, up) {
            self.spaces.swap(at, to);
        }
    }

    /// Whether a window that floats, or a folded one that stands open, lies over the drawing at `at`: what is let go there goes to it.
    pub(crate) fn covers(&self, at: Pos2) -> bool {
        self.floats.covers(at) || self.docks.hiding.covers(at)
    }
}

impl DiacraftApp {
    /// Whether `pane` is open.
    pub fn pane_open(&self, pane: Pane) -> bool {
        self.ui.panes.is_open(pane)
    }

    /// Whether a control that runs `window.pane` with `args` (the text of a JSON object) can run now, and if not why: the Shape
    /// Styles launcher opens Format Shape for the shapes selected and waits for one.
    pub(crate) fn pane_verdict(&self, args: &str) -> std::result::Result<(), String> {
        self.session.document().ok_or_else(|| "no document open".to_owned())?;
        self.pane_needs(args)?;
        let format_shape = serde_json::from_str::<Value>(args).ok().is_some_and(|v| v.get("pane").and_then(Value::as_str) == Some("format_shape"));
        if format_shape && self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// `window.pane`: opens, closes or toggles a pane.
    pub(crate) fn pane_command(&mut self, name: &str, shown: Option<bool>) -> diacraft_engine::Result<()> {
        let pane = Pane::from_name(name).ok_or_else(|| {
            let names: Vec<&str> = Pane::ALL.iter().map(|p| p.word()).collect();
            diacraft_engine::EngineError::BadParams {
                cmd: "window.pane".to_owned(),
                msg: format!("no pane `{}`; the panes are: {}", diacraft_engine::shown(name, 32), names.join(", ")),
            }
        })?;
        // The External Data window is shown where it docks, which may be below the drawing.
        if pane == Pane::ExternalData {
            let on = shown.unwrap_or(!self.external_data_shown());
            self.set_external_data_shown(on);
            return Ok(());
        }
        let on = shown.unwrap_or(!self.ui.panes.is_open(pane));
        if on {
            self.refuse_unready_pane(pane, "window.pane")?;
            self.show_pane(pane);
        } else {
            self.ui.panes.close(pane);
        }
        self.note_pane_asked(pane, on);
        Ok(())
    }

    /// Starts a frame of the panes, before any of them is drawn, whether or not one is open. (A value typed in a field is sent at the top of the frame, by `ui`.)
    fn begin_panes(&mut self) {
        // Where the Help pane is, when this frame draws it.
        self.help_area(None);
        self.ui.panes.last_buttons = std::mem::take(&mut self.ui.panes.buttons);
        self.ui.panes.drawn_docked.clear();
        self.ui.panes.fields.next_frame();
        self.ui.panes.alt.next_frame();
        self.ui.panes.access.next_frame();
        self.ui.panes.issues.next_frame();
        self.forget_stale_refusal();
        self.follow_master_explorer();
    }

    /// One space of the dock at a side: the header of the pane on top, its body, and the tab row when the space holds more than one pane.
    fn draw_space(&mut self, ui: &mut Ui, t: &Tokens, space: &Space, rect: Rect) {
        let Some(pane) = space.on_top() else { return };
        let tabs = if space.panes.len() > 1 { TABS_H } else { 0.0 };
        self.draw_pane_as(ui, t, pane, rect, tabs, Form::at(space.side));
        if tabs > 0.0 {
            let row = Rect::from_min_max(pos2(rect.left(), rect.bottom() - tabs), rect.max);
            self.pane_tabs(ui, t, space, row);
        }
    }

    /// A pane in `rect`, in a window of its own: its header over its body, and `tabs` points under them for the tab row of a space that holds several panes.
    pub(crate) fn draw_pane(&mut self, ui: &mut Ui, t: &Tokens, pane: Pane, rect: Rect, tabs: f32) {
        self.draw_pane_as(ui, t, pane, rect, tabs, Form::Over);
    }

    /// A pane in `rect`, with its header as `form` says.
    fn draw_pane_as(&mut self, ui: &mut Ui, t: &Tokens, pane: Pane, rect: Rect, tabs: f32, form: Form) {
        // The Help pane has a bar that stays and a topic that scrolls under it, so it lays itself out (`help/pane.rs`), in a ui whose ids do not change when it is
        // drawn above a dialog instead (`help/over_dialog.rs`), so that its scroll and focus stay. Its header is over it at every side.
        if pane == Pane::Help {
            let whole = Rect::from_min_max(rect.min, pos2(rect.right(), (rect.bottom() - tabs).max(rect.top() + HEAD_H)));
            if self.help_dialog_up() {
                self.help_leave_to_dialog(whole);
            } else {
                self.help_area(Some(rect));
                let mut inner = ui.new_child(UiBuilder::new().max_rect(whole).scope_id(egui::Id::unique("help.pane")));
                inner.set_clip_rect(whole);
                self.help_space(&mut inner, t, whole);
            }
            return;
        }
        let (head, body) = form.parts(rect, tabs);
        let below = self.is_data_window_below(pane);
        if !below {
            self.note(format!("pane.{}", pane.word()), rect, true);
        }
        match form {
            Form::Over => self.pane_head(ui, t, pane, head, rect),
            Form::Beside => self.upright_head(ui, t, pane, head, rect),
        }
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body));
        inner.set_clip_rect(body);
        // The External Data window has a list that scrolls and tabs of its own, so it lays itself out (`external_data/`).
        if pane == Pane::ExternalData {
            self.external_data_content(&mut inner, t, body);
            self.note("externaldata", if below { rect } else { body }, true);
            return;
        }
        let room = body.width() - 28.0;
        // A dock above or below the drawing is as wide as the drawing and low.
        let level = self.ui.panes.space_of(pane).is_some_and(|s| !s.side.is_upright());
        let room = if level && !pane.is_a_list() { room.min(WIDEST_FORM) } else { room };
        let shown = egui::ScrollArea::vertical().id_salt(("pane_body", pane.word())).auto_shrink([false, false]).show(&mut inner, |ui| {
            egui::Frame::new().inner_margin(egui::Margin { left: 10, right: 6, top: 8, bottom: 8 }).show(ui, |ui| {
                ui.set_width(room);
                self.pane_contents(ui, t, pane, body);
            });
        });
        self.note_rows(pane, shown.content_size.y);
    }

    /// What `pane` shows under its header, in `body`.
    fn pane_contents(&mut self, ui: &mut Ui, t: &Tokens, pane: Pane, body: Rect) {
        match pane {
            Pane::SizePosition => self.size_position_body(ui, t),
            Pane::FormatShape => self.format_shape_body(ui, t),
            Pane::PanZoom => self.pan_zoom_body(ui, t, body),
            Pane::DrawingExplorer => self.explorer_body(ui, t),
            Pane::MasterExplorer => self.master_explorer_body(ui, t),
            Pane::ShapeData => self.shape_data_body(ui, t),
            Pane::ShapeDataSets => self.shape_data_sets_body(ui, t),
            Pane::Comments => self.comments_body(ui, t),
            Pane::Accessibility => self.accessibility_body(ui, t),
            Pane::Compare => self.compare_body(ui, t),
            Pane::Issues => self.issues_body(ui, t),
            Pane::DataGraphicFields => self.data_graphic_fields_body(ui, t),
            Pane::RefreshConflicts => self.refresh_conflicts_body(ui, t),
            Pane::Simulation => self.simulation_body(ui, t),
            // They lay themselves out.
            Pane::Help | Pane::ExternalData => {}
        }
    }

    /// The Help pane in `area`: its header and its body. Noted as `pane.help`.
    pub(crate) fn help_space(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let head = Rect::from_min_size(area.min, vec2(area.width(), HEAD_H));
        let body = Rect::from_min_max(pos2(area.left(), head.bottom()), pos2(area.right(), area.bottom().max(head.bottom())));
        self.note(format!("pane.{}", Pane::Help.word()), area, true);
        self.pane_head(ui, t, Pane::Help, head, area);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(body));
        inner.set_clip_rect(body);
        self.help_pane_body(&mut inner, t, body);
    }

    /// The title, the menu of the docking choices and the close button. `whole` is the pane's rectangle, which its title drags out of the dock or about the drawing.
    fn pane_head(&mut self, ui: &Ui, t: &Tokens, pane: Pane, head: Rect, whole: Rect) {
        ui.painter().rect_filled(head, 0.0, t.panel_header_fill);
        ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, t.separator));
        let close = Rect::from_center_size(pos2(head.right() - 16.0, head.center().y), vec2(22.0, 22.0));
        let menu = Rect::from_center_size(pos2(close.left() - 14.0, head.center().y), vec2(22.0, 22.0));
        // The title, cut where the buttons begin.
        self.draw_title(ui, t, pane, Rect::from_min_max(head.min, pos2(menu.left() - 2.0, head.max.y)), whole);
        self.menu_button(ui, t, pane, menu);
        self.close_button(ui, t, pane, close);
    }

    /// The tabs along the bottom of a space that holds several panes.
    fn pane_tabs(&mut self, ui: &Ui, t: &Tokens, space: &Space, row: Rect) {
        ui.painter().rect_filled(row, 0.0, t.panel_header_fill);
        ui.painter().hline(row.x_range(), row.top(), Stroke::new(1.0, t.separator));
        let each = row.width() / space.panes.len() as f32;
        for (n, pane) in space.panes.iter().enumerate() {
            let r = Rect::from_min_size(pos2(row.left() + each * n as f32, row.top() + 1.0), vec2(each, row.height() - 1.0));
            let resp = ui.interact(r, ui.scope_id().with(("pane_tab", pane.word())), Sense::click());
            let active = n == space.active;
            let words = pane.shown_title();
            widgets::name_toggle(&resp, true, active, words);
            let round = CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 };
            if active {
                ui.painter().rect_filled(r.shrink2(vec2(2.0, 0.0)), round, t.panel_fill);
                ui.painter().rect_stroke(r.shrink2(vec2(2.0, 0.0)), round, Stroke::new(1.0, t.ribbon_border), egui::StrokeKind::Inside);
            } else if resp.hovered() {
                ui.painter().rect_filled(r.shrink2(vec2(2.0, 0.0)), round, t.hover);
            }
            let clip = ui.painter().with_clip_rect(r.shrink2(vec2(6.0, 0.0)));
            let font = theme::font(size::LABEL);
            let shown = title::fitted(ui, words, &font, r.width() - 12.0);
            clip.text(r.center(), Align2::CENTER_CENTER, &shown, font, if active { t.text } else { t.text_dim });
            self.note(format!("pane.tab.{}", pane.word()), r, true);
            if title::tip_when_cut(resp, &shown, words).clicked() && n != space.active {
                self.execute_or_say("window.paneTab", &serde_json::json!({ "pane": pane.word() }));
            }
        }
    }

    /// A drawing replaced the open one (an opened file, a new drawing): the edits that wait are dropped and every cache that was kept for a revision of the old
    /// drawing is forgotten, and the generation moves so that none of them is found again. **A session that is opened starts at revision 1 again**, so a cache
    /// keyed by the revision alone would show the old drawing's numbers for the new one until the first edit. What was asked of the old drawing is let go
    /// too: the questions, cards, dialogs and choosers (`forget_what_was_asked_of_the_old_drawing`).
    pub(crate) fn drawing_replaced(&mut self) {
        self.retire_recovery();
        self.ui.generation = self.drawings.next_generation();
        // The drawing's other views were of the one that is gone: the view in front stays, as the only one (`drawing_views.rs`).
        self.close_other_views();
        // A new or an opened drawing closes stencils: the sessions that draw their tiles must not keep their models alive.
        self.ui.stencils.forget_scratch();
        self.ui.initial_blank = None;
        self.forget_what_was_asked_of_the_old_drawing();
        // The card of an import was about the drawing that is gone.
        self.forget_import_note();
        self.forget_edits();
        self.ui.panes.size = Default::default();
        self.ui.panes.pan_zoom.forget_picture();
        self.ui.panes.explorer.forget_tree();
        self.forget_shape_data_pane();
        self.forget_data_sets_pane();
        self.forget_alt_pane();
        self.forget_access_pane();
        self.forget_issues_pane();
        self.forget_data_fields_pane();
        self.ui.format.forget_looks();
        // The sheets open were the old drawing's (`sheet.rs`).
        self.forget_sheets();
        // A copy's name was the old drawing's (`recent_menu.rs`).
        self.recent_menu.named_copy(None);
    }

    /// The window state's word for the panes.
    pub(crate) fn panes_state(&self) -> Value {
        serde_json::json!(self.ui.panes.layout())
    }

    /// A check box of the View tab's Task Panes menu or the Developer tab: whether the pane its command names is open.
    pub(crate) fn pane_checked(&self, args: &str) -> bool {
        serde_json::from_str::<Value>(args)
            .ok()
            .and_then(|v| v.get("pane").and_then(Value::as_str).and_then(Pane::from_name))
            .is_some_and(|pane| self.ui.panes.is_open(pane))
    }
}

/// A count of things as a plural form takes it.
fn plural_count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/panes/tests.rs"]
mod tests;
