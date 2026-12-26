//! The shapes of a stencil in a topic (`![alt](stencil:id)`): a grid of tiles, each a picture of a shape with its name, drawn with the Shapes window's art and kept in
//! its caches. The stencil is not opened. In the browser version a stencil's file is asked for once its block has stayed in view, one file at a time.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::stencil::store::{self, LoadState};
use diacraft_engine::stencil::{builtin_stencil, bundled_rows};
use diacraft_i18n::tl;
use egui::text::LayoutJob;
use egui::{Align, CornerRadius, Rect, Role, Sense, Ui, UiBuilder, WidgetInfo, accesskit, pos2, vec2};
use serde_json::json;

use super::blocks::Page;
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::stencils::shapes_window::paint_art;
use crate::stencils::{self, Art, MasterInfo, StencilInfo};
use crate::window::theme::{self, size};

/// How long a block stays in view before the pane asks for its stencil's file.
const REST_IN_VIEW: Duration = Duration::from_millis(500);
/// The narrowest a tile is made: the pane takes as many of these across as it holds, and shares what is left among them.
const TILE_MIN: f32 = 76.0;
/// The side of the square a shape's picture is drawn in.
const ART: f32 = 48.0;
const GAP: f32 = 6.0;
const PAD: f32 = 4.0;

/// A stencil as its block draws it.
pub(super) struct Shapes {
    stencil: StencilInfo,
    /// The files its pictures are drawn from, each once.
    files: Vec<String>,
}

/// What the Help pane keeps of the stencils its topics draw.
#[derive(Default)]
pub(super) struct ShapesState {
    /// Each stencil, listed once: `None` for one this build does not know.
    held: HashMap<String, Option<Arc<Shapes>>>,
    /// The first file that a block in view of this frame has not asked for.
    pub(super) wanted: Option<String>,
    /// That file, and since when a block has wanted it.
    waiting: Option<(String, Duration)>,
    /// The file the pane asked for that has not come.
    asked: Option<String>,
}

impl Page<'_> {
    /// The block of the stencil `id`, whose words are `alt`: its tiles, or `alt` alone for a stencil this build does not know.
    pub(super) fn shapes(&mut self, ui: &mut Ui, id: &str, alt: &str) {
        let Some(shapes) = self.app.help_shapes(id) else {
            self.caption(ui, alt, "help.caption");
            return;
        };
        if shapes.stencil.masters.is_empty() {
            // The list of its shapes has not come yet (the browser): the words stand alone until it has.
            self.caption(ui, alt, "help.caption");
            if matches!(store::rows::state(), LoadState::Failed(_)) {
                self.shapes_failed(ui, id);
            }
            return;
        }
        let font = theme::font(size::LABEL - 1.0);
        let row = ui.fonts_mut(|f| f.row_height(&font));
        let width = ui.available_width();
        let columns = (((width + GAP) / (TILE_MIN + GAP)).floor().max(1.0) as usize).max(1);
        let tile = vec2(((width - GAP * (columns - 1) as f32) / columns as f32).max(1.0), PAD + ART + PAD + 2.0 * row + PAD);
        let rows = shapes.stencil.masters.len().div_ceil(columns);
        // The room is known from the number of shapes, so that nothing moves when the pictures come.
        let height = (rows as f32 * (tile.y + GAP) - GAP).max(0.0);
        let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        self.out.notes.push((format!("help.shapes.{id}"), area, true));
        let ready = shapes.files.iter().all(|file| store::load_state(file) == LoadState::Ready);
        if !ready && area.intersects(ui.clip_rect()) {
            self.app.help_want_shapes(&shapes.files);
        }
        let n = self.out.grids;
        self.out.grids += 1;
        let mut grid = ui.new_child(UiBuilder::new().max_rect(area).id_salt(("help_shapes", id, n)));
        let node = grid.unique_id();
        grid.ctx().accesskit_node_builder(node, |node| {
            node.set_role(accesskit::Role::Group);
            node.set_label(alt);
        });
        for (at, master) in shapes.stencil.masters.iter().enumerate() {
            let corner = area.min + vec2((at % columns) as f32 * (tile.x + GAP), (at / columns) as f32 * (tile.y + GAP));
            self.shape_tile(&mut grid, Rect::from_min_size(corner, tile), master, at, ready);
        }
        if shapes.files.iter().any(|file| matches!(store::load_state(file), LoadState::Failed(_))) {
            self.shapes_failed(ui, id);
        }
    }

    fn shapes_failed(&mut self, ui: &mut Ui, id: &str) {
        // i18n: Said under the names of a stencil's shapes in a help topic when its file could not be fetched.
        let words = tl!("The shapes of this stencil could not be loaded.");
        self.caption(ui, words, &format!("help.shapes.failed.{id}"));
    }

    /// The tile of `master`, the `at`th of its grid, in `rect`: its picture and, under it, its name cut to two lines, with the whole name as its tip. It is only a
    /// picture, with its name for a screen reader. Only a tile in view is drawn, and only then is its picture read; with `ready` false it is a box.
    fn shape_tile(&mut self, grid: &mut Ui, rect: Rect, master: &MasterInfo, at: usize, ready: bool) {
        let response = grid.interact(rect, grid.unique_id().with(at), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &master.name));
        if !rect.intersects(grid.clip_rect()) {
            return;
        }
        let art = if ready { self.app.art_of(grid.ctx(), master) } else { Art::Box(master.width, master.height) };
        let t = self.t;
        let painter = grid.painter().with_clip_rect(rect.intersect(grid.clip_rect()));
        painter.rect_filled(rect, CornerRadius::same(4), t.panel_header_fill);
        let figure = Rect::from_center_size(pos2(rect.center().x, rect.top() + PAD + ART / 2.0), vec2(ART, ART));
        paint_art(&painter, figure, &art, t, true);
        let mut name = LayoutJob::simple(master.name.clone(), theme::font(size::LABEL - 1.0), t.text, (rect.width() - PAD).max(1.0));
        name.wrap.max_rows = 2;
        name.wrap.overflow_character = Some('\u{2026}');
        name.halign = Align::Center;
        let galley = grid.fonts_mut(|f| f.layout_job(name));
        painter.galley(pos2(rect.center().x, figure.bottom() + PAD), galley, t.text);
        response.screen_tip(master.name.clone());
    }
}

impl DiacraftApp {
    /// The stencil `id` as a block draws it, listed the first time it is asked for.
    fn help_shapes(&mut self, id: &str) -> Option<Arc<Shapes>> {
        self.ui.help.shapes.held.entry(id.to_owned()).or_insert_with(|| shapes_of(id).map(Arc::new)).clone()
    }

    /// The stencils that were listed are listed again: the rows of their shapes have come (`host/stencil_host/master_rows.rs`).
    pub(crate) fn help_forget_shapes(&mut self) {
        self.ui.help.shapes.held.clear();
    }

    /// A block in view needs `files`: the first nobody has asked for is the one the pane asks for next.
    fn help_want_shapes(&mut self, files: &[String]) {
        if let Some(file) = files.iter().find(|file| store::load_state(file) == LoadState::Idle) {
            self.ui.help.shapes.wanted.get_or_insert_with(|| file.clone());
        }
    }

    /// Asks for the file a block in view has wanted for half a second, when no other the pane asked for is on its way. The window fetches it as it fetches any
    /// stencil's file (`host/stencil_host.rs`).
    pub(super) fn help_ask_for_shapes(&mut self, ctx: &egui::Context) {
        let state = &mut self.ui.help.shapes;
        if state.asked.as_deref().is_some_and(|file| store::load_state(file) == LoadState::Loading) {
            return;
        }
        state.asked = None;
        let Some(file) = state.wanted.take() else {
            state.waiting = None;
            return;
        };
        let now = self.clock.now();
        let since = state.waiting.as_ref().filter(|(held, _)| *held == file).map_or(now, |(_, since)| *since);
        let waited = now.saturating_sub(since);
        if waited < REST_IN_VIEW {
            state.waiting = Some((file, since));
            ctx.request_repaint_after(REST_IN_VIEW.saturating_sub(waited));
            return;
        }
        store::request(&file);
        state.waiting = None;
        state.asked = Some(file);
        ctx.request_repaint();
    }
}

/// The built-in stencil `id` with its shapes, from the program's own listing of it (nothing is opened or read), and the files their pictures need. `None` for an id
/// that is no stencil a person can open.
fn shapes_of(id: &str) -> Option<Shapes> {
    let listing = match builtin_stencil(id).filter(|spec| spec.offered()) {
        Some(spec) => spec.listing(),
        None => bundled_rows::find(id).filter(|row| row.masters > 0)?.listing(),
    };
    let stencil = stencils::parse(&json!({ "stencils": [listing] })).into_iter().next()?;
    let files: BTreeSet<String> = stencil.masters.iter().filter_map(file_of).collect();
    Some(Shapes { stencil, files: files.into_iter().collect() })
}

/// The stencil whose file `master`'s picture is read from; `None` for one drawn by the program or carried in it.
fn file_of(master: &MasterInfo) -> Option<String> {
    match &master.stencil {
        Some(stencil) => store::has_file(stencil).then(|| stencil.clone()),
        None if stencils::drawn_in_code(&master.id).is_some() => None,
        None => store::file_of(&master.id).map(str::to_owned),
    }
}
