//! What a drag lets go on a stencil of the Shapes window (-3 and -6): shapes of the page become a master of it, and a master is copied into it or moved within it.

use std::time::Duration;

use egui::{Context, CursorIcon, Pos2, Rect, Ui, ViewportId, pos2, vec2};
use serde_json::{Value, json};

use super::place_among::place_among;
use crate::app::DiacraftApp;
use crate::edit::held_keys;
use crate::stencils::{Kind, MasterInfo, StencilInfo};
use crate::window::theme::Tokens;

/// How long a drag rests over a stencil's title before that stencil opens.
const TITLE_REST: Duration = Duration::from_millis(600);
/// How near, in points, the top or the bottom of the tiles a drag scrolls them.
const EDGE: f32 = 24.0;
/// How far a drag at an edge scrolls in a second, in points.
const SCROLL_SPEED: f32 = 360.0;

/// What the window keeps of a drag over its stencils.
#[derive(Debug, Default)]
pub(crate) struct DropState {
    /// The gallery as the last frame drew it.
    pub gallery: Option<Gallery>,
    /// The title rows as the last frame drew them.
    pub titles: Vec<TitleRow>,
    /// The place the bar shows in the gallery.
    pub bar: Option<usize>,
    /// Shapes of the page are over a stencil: the drawing draws no marks of the drag.
    pub over: bool,
    /// A tile's drag goes on though its tile is no longer drawn: a rest over a title opened another stencil.
    pub carried: bool,
    /// The stencil of the master a tile's drag carries.
    pub from: String,
    /// The title a drag rests on, and since when.
    pub rest: Option<(String, Duration)>,
    /// The stencil a rest opens once the window has drawn.
    pub open: Option<String>,
}

/// The gallery of the stencil on view, as a frame drew it.
#[derive(Clone, Debug)]
pub(crate) struct Gallery {
    pub stencil: String,
    /// A stencil of its own, and not one the window gathers.
    pub real: bool,
    pub editable: bool,
    /// The part of the gallery in view.
    pub area: Rect,
    /// Each tile of a stencil open for editing: the master's id and where it stands, in the window's order.
    pub tiles: Vec<(String, Rect)>,
    /// A word in the box orders the tiles: a drop goes to the end.
    pub sorted: bool,
    /// How far the tiles are scrolled, and how far they can be.
    pub scroll: (f32, f32),
    pub drawn: Drawn,
}

/// A title row, as a frame drew it.
#[derive(Clone, Debug)]
pub(crate) struct TitleRow {
    pub stencil: String,
    pub real: bool,
    pub editable: bool,
    pub rect: Rect,
    pub drawn: Drawn,
}

/// When and where a part of the Shapes window was drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drawn {
    /// The pass of the program's window.
    pub pass: u64,
    /// In a window outside the program's, whose points are its own.
    pub outside: bool,
}

/// What letting a tile go does.
#[derive(Clone, Copy)]
enum Deed {
    Copy,
    Move,
    /// The stencil is not open for editing: the engine says so.
    Refuse,
}

impl DiacraftApp {
    /// Shapes of the page moved over a stencil: while they are held the pointer, the bar and the scroll of the tiles say what letting go does; let go, they leave the page for a new master of the
    /// stencil, or stay with Ctrl held, and a stencil that is not open for editing is left with the engine's words. → whether a stencil has them.
    pub(crate) fn drag_shapes_onto_a_stencil(&mut self, ctx: &Context) -> bool {
        self.ui.stencils.drops.over = false;
        if self.tile_drag_key().is_none() {
            self.ui.stencils.drops.bar = None;
        }
        // A finger carries no shape of the page into the pane.
        if self.ui.touch.in_use() {
            return false;
        }
        let Some(pointer) = ctx.input(|i| i.pointer.latest_pos()) else { return false };
        let Some(shapes) = self.shapes_being_moved(pointer) else { return false };
        let Some(gallery) = self.gallery_at(ctx, pointer) else { return false };
        let (down, held) = ctx.input(|i| (i.pointer.primary_down(), held_keys(i)));
        let copies = held.command || held.ctrl;
        if down {
            self.ui.stencils.drops.over = true;
            ctx.set_cursor_icon(match (gallery.editable, copies) {
                (false, _) => CursorIcon::NoDrop,
                (true, true) => CursorIcon::Copy,
                (true, false) => CursorIcon::Move,
            });
            self.show_the_place(ctx, &gallery, pointer, gallery.editable);
        } else {
            self.ui.stencils.drops.bar = None;
            self.put_back_the_view_of_the_drag();
            self.ui.edit.call_off_drag();
            if gallery.real {
                self.make_master(&gallery, pointer, &shapes, !copies);
            }
        }
        true
    }

    /// The cursor of a tile's drag over the stencils, with the bar, the scroll of the tiles and the rest over a title that opens its stencil; `None` where the drag is not over a stencil that
    /// has a say.
    pub(crate) fn tile_over_a_stencil(&mut self, ctx: &Context, master: &MasterInfo) -> Option<CursorIcon> {
        self.note_source(master);
        self.ui.stencils.drops.bar = None;
        let pointer = self.pointer_in_the_window(ctx)?;
        if let Some(row) = self.title_at(ctx, pointer) {
            self.rest_on_title(ctx, &row);
            return self.deed_on_title(&row).map(cursor_of);
        }
        self.ui.stencils.drops.rest = None;
        let gallery = self.gallery_at(ctx, pointer)?;
        let deed = self.deed(&gallery, pointer);
        self.show_the_place(ctx, &gallery, pointer, matches!(deed, Some(Deed::Copy | Deed::Move)));
        deed.map(cursor_of)
    }

    /// A tile let go on a stencil: a master of another stencil is copied into it, one of its own is moved, and a stencil that is not open for editing is refused in the engine's words.
    /// → whether the drop was a stencil's to take.
    pub(crate) fn drop_on_a_stencil(&mut self, ctx: &Context, master: &MasterInfo) -> bool {
        self.note_source(master);
        let Some(pointer) = self.pointer_in_the_window(ctx) else { return false };
        let drops = &mut self.ui.stencils.drops;
        (drops.bar, drops.rest, drops.open) = (None, None, None);
        if let Some(row) = self.title_at(ctx, pointer) {
            if self.deed_on_title(&row).is_none() {
                return false;
            }
            self.copy_master(&row.stencil, master, None);
            return true;
        }
        let Some(gallery) = self.gallery_at(ctx, pointer) else { return false };
        match self.deed(&gallery, pointer) {
            Some(Deed::Copy | Deed::Refuse) => {
                let at = self.place_in_stencil(&gallery, pointer, None);
                self.copy_master(&gallery.stencil, master, at);
                true
            }
            Some(Deed::Move) => {
                self.move_master(&gallery, pointer, master);
                true
            }
            None => false,
        }
    }

    /// Keeps the gallery as it was drawn, for what a drag lets go on it.
    pub(super) fn note_gallery(&mut self, ctx: &Context, stencil: &StencilInfo, area: Rect, tiles: Vec<(String, Rect)>, scroll: (f32, f32)) {
        let sorted = stencil.kind != Kind::Search && !self.ui.stencils.filter.is_empty();
        self.ui.stencils.drops.gallery = Some(Gallery {
            stencil: stencil.id.clone(),
            real: stencil.kind == Kind::Normal,
            editable: stencil.editable,
            area,
            tiles,
            sorted,
            scroll,
            drawn: self.drawn_now(ctx),
        });
    }

    /// Keeps a title row as it was drawn.
    pub(super) fn note_title_row(&mut self, ui: &Ui, stencil: &StencilInfo, rect: Rect) {
        let rect = rect.intersect(ui.clip_rect());
        let drawn = self.drawn_now(ui.ctx());
        let row = TitleRow { stencil: stencil.id.clone(), real: stencil.kind == Kind::Normal, editable: stencil.editable, rect, drawn };
        self.ui.stencils.drops.titles.push(row);
    }

    /// The pass and the window that draw now.
    fn drawn_now(&self, ctx: &Context) -> Drawn {
        Drawn { pass: ctx.cumulative_pass_nr_for(ViewportId::ROOT), outside: self.ui.panes.outside.here().is_some() }
    }

    /// Whether `drawn` is of this pass or the one before, in the window that the drag's pointer is in.
    fn is_shown(&self, ctx: &Context, drawn: Drawn) -> bool {
        let now = ctx.cumulative_pass_nr_for(ViewportId::ROOT);
        now.saturating_sub(drawn.pass) <= 1 && drawn.outside == self.hand_from_outside().is_some()
    }

    /// The bar where a dragged master goes, over the tiles.
    pub(super) fn paint_drop_bar(&mut self, ui: &Ui, t: &Tokens) {
        if self.tile_drag_key().is_none() && !self.is_moving_shapes(None) {
            return;
        }
        let drops = &self.ui.stencils.drops;
        let (Some(place), Some(gallery)) = (drops.bar, drops.gallery.as_ref()) else { return };
        let bar = bar_rect(gallery, place);
        ui.painter().with_clip_rect(gallery.area).rect_filled(bar, 1.0, t.accent);
        self.note("shapes.dropBar", bar, true);
    }

    /// What a tile's drag asks of the window once it has drawn: the stencil a rest opens, and the steps of a drag whose tile is gone.
    pub(super) fn follow_tile_drag(&mut self, ctx: &Context) {
        if let Some(stencil) = self.ui.stencils.drops.open.take() {
            if let Err(e) = self.execute("window.stencil", &json!({"stencil": stencil})) {
                self.say_failure(&e);
            }
            ctx.request_repaint();
        } else if self.ui.stencils.drops.carried {
            self.run_carried_tile(ctx);
        }
    }

    /// Selects the master `id` that landed, where its stencil is on view, and brings its tile into view; the keyboard stays where it was.
    fn select_landed(&mut self, stencil: &str, id: Option<&str>) {
        let Some(id) = id.filter(|_| self.ui.stencils.filter_stencil.as_deref() == Some(stencil)) else { return };
        let key = format!("{stencil}\u{1}{id}");
        let pane = &mut self.ui.stencils.pane;
        pane.selection.only(&key);
        pane.roving = Some(key.clone());
        pane.reveal_tile = Some(key);
    }

    /// `master.from_shapes` of `shapes` of the page on view, at the pointer's place, taking them off the page where `take`.
    fn make_master(&mut self, gallery: &Gallery, pointer: Pos2, shapes: &[u32], take: bool) {
        let Some(page) = self.current_page() else { return };
        let mut params = json!({"stencil": gallery.stencil, "page": page, "shapes": shapes, "take": take});
        if let (Some(at), Some(map)) = (self.place_in_stencil(gallery, pointer, None), params.as_object_mut()) {
            map.insert("at".to_owned(), json!(at));
        }
        match self.execute("master.from_shapes", &params) {
            Ok(answer) => {
                let id = answer.get("id").and_then(Value::as_u64).map(|id| id.to_string());
                self.select_landed(&gallery.stencil, id.as_deref());
            }
            Err(e) => self.say_failure(&e),
        }
    }

    /// `master.copy_to` of `master` from its stencil into `stencil`, at `at` (the end with none).
    fn copy_master(&mut self, stencil: &str, master: &MasterInfo, at: Option<usize>) {
        let mut params = json!({"from": self.ui.stencils.drops.from, "masters": [master.id], "stencil": stencil});
        if let (Some(at), Some(map)) = (at, params.as_object_mut()) {
            map.insert("at".to_owned(), json!(at));
        }
        match self.execute("master.copy_to", &params) {
            Ok(answer) => {
                let id = answer.pointer("/added/0/id").and_then(Value::as_u64).map(|id| id.to_string());
                self.select_landed(stencil, id.as_deref());
            }
            Err(e) => self.say_failure(&e),
        }
    }

    /// `master.move` of `master` within the stencil on view to the pointer's place; one that stands above the divider leaves the Quick Shapes first.
    fn move_master(&mut self, gallery: &Gallery, pointer: Pos2, master: &MasterInfo) {
        let stencil = gallery.stencil.clone();
        // Past every other master, as the engine counts them, is the end.
        let to = self.place_in_stencil(gallery, pointer, Some(&master.id)).map_or(u32::MAX, |to| u32::try_from(to).unwrap_or(u32::MAX));
        if self.is_quick_shape(&stencil, &master.id)
            && let Err(e) = self.execute("stencil.remove_quick", &json!({"stencil": stencil, "master": master.id}))
        {
            self.say_failure(&e);
            return;
        }
        match self.execute("master.move", &json!({"stencil": stencil, "masters": [master.id], "to": to})) {
            Ok(_) => self.select_landed(&stencil, Some(&master.id)),
            Err(e) => self.say_failure(&e),
        }
    }

    /// Where a master dropped at `pointer` goes in the stencil's own order, hidden masters counted: before the tile that [`place_among`] names; `None`: the end. `moved` is the master
    /// that moves, which is not counted.
    fn place_in_stencil(&mut self, gallery: &Gallery, pointer: Pos2, moved: Option<&str>) -> Option<usize> {
        if gallery.sorted {
            return None;
        }
        let place = place_among(&rects_of(gallery), pointer);
        let anchor = gallery.tiles.iter().skip(place).map(|(id, _)| id.as_str()).find(|id| Some(*id) != moved)?;
        self.stencil_order(&gallery.stencil).iter().filter(|id| Some(id.as_str()) != moved).position(|id| id == anchor)
    }

    /// The ids of the masters of the stencil `stencil` as the engine orders them, hidden ones too.
    fn stencil_order(&mut self, stencil: &str) -> Vec<String> {
        let mut params = json!({"document": true});
        if let (Some(page), Some(map)) = (self.current_page(), params.as_object_mut()) {
            map.insert("page".to_owned(), json!(page));
        }
        let Ok(answer) = self.session.execute("stencil.list", &params) else { return Vec::new() };
        let listed = answer.get("stencils").and_then(Value::as_array).into_iter().flatten();
        let Some(found) = listed.into_iter().find(|s| s.get("id").and_then(Value::as_str) == Some(stencil)) else { return Vec::new() };
        let masters = found.get("masters").and_then(Value::as_array).into_iter().flatten();
        masters.filter_map(|m| m.get("id").and_then(Value::as_str).map(str::to_owned)).collect()
    }

    /// Keeps the stencil the dragged master is copied from: the one it is dropped from, else the one it was found in, else the one on view. A drag that another stencil took over keeps
    /// what it began with.
    fn note_source(&mut self, master: &MasterInfo) {
        if self.ui.stencils.drops.carried {
            return;
        }
        let own = master.stencil.as_ref().or(master.member_of.as_ref()).or(master.home.as_ref().map(|home| &home.id));
        let from = own.or(self.ui.stencils.filter_stencil.as_ref()).cloned().unwrap_or_default();
        self.ui.stencils.drops.from = from;
    }

    /// The pointer in the points of the window that shows the Shapes window: a drag from a window outside the program's has its own.
    fn pointer_in_the_window(&self, ctx: &Context) -> Option<Pos2> {
        match self.hand_from_outside() {
            Some(hand) => hand.over_own.then_some(hand.own),
            None => ctx.input(|i| i.pointer.latest_pos()),
        }
    }

    /// The gallery of the last frame where it has `pointer`.
    fn gallery_at(&self, ctx: &Context, pointer: Pos2) -> Option<Gallery> {
        self.ui.stencils.drops.gallery.as_ref().filter(|g| self.is_shown(ctx, g.drawn) && g.area.contains(pointer)).cloned()
    }

    /// The title row of the last frame that has `pointer`.
    fn title_at(&self, ctx: &Context, pointer: Pos2) -> Option<TitleRow> {
        self.ui.stencils.drops.titles.iter().find(|row| self.is_shown(ctx, row.drawn) && row.rect.contains(pointer)).cloned()
    }

    /// What letting a tile go on `gallery` does; `None`: the window's own drop (across the divider) or nothing.
    fn deed(&self, gallery: &Gallery, pointer: Pos2) -> Option<Deed> {
        if !gallery.real {
            return None;
        }
        if gallery.stencil != self.ui.stencils.drops.from {
            return Some(if gallery.editable { Deed::Copy } else { Deed::Refuse });
        }
        // Above the divider the drop is a Quick Shape, as in every stencil.
        let quick = self.ui.stencils.zones.as_ref().is_some_and(|z| z.stencil == gallery.stencil && z.quick.contains(pointer));
        (gallery.editable && !quick).then_some(Deed::Move)
    }

    /// What letting a tile go on the title `row` does.
    fn deed_on_title(&self, row: &TitleRow) -> Option<Deed> {
        (row.real && row.stencil != self.ui.stencils.drops.from).then_some(if row.editable { Deed::Copy } else { Deed::Refuse })
    }

    /// A drag over the title `row`: after [`TITLE_REST`] a stencil that is open for editing and not on view is opened.
    fn rest_on_title(&mut self, ctx: &Context, row: &TitleRow) {
        if !(row.real && row.editable) || self.ui.stencils.filter_stencil.as_ref() == Some(&row.stencil) {
            self.ui.stencils.drops.rest = None;
            return;
        }
        let now = self.clock.now();
        let since = match &self.ui.stencils.drops.rest {
            Some((on, since)) if *on == row.stencil => *since,
            _ => now,
        };
        self.ui.stencils.drops.rest = Some((row.stencil.clone(), since));
        match TITLE_REST.checked_sub(now.saturating_sub(since)) {
            Some(left) if !left.is_zero() => ctx.request_repaint_after(left),
            _ => {
                let drops = &mut self.ui.stencils.drops;
                (drops.open, drops.carried) = (Some(row.stencil.clone()), true);
                ctx.request_repaint();
            }
        }
    }

    /// The bar at the place a drop takes where it puts a master there (`bar`), and the tiles scrolled where the drag rests at their top or bottom edge.
    fn show_the_place(&mut self, ctx: &Context, gallery: &Gallery, pointer: Pos2, bar: bool) {
        let place = if gallery.sorted { gallery.tiles.len() } else { place_among(&rects_of(gallery), pointer) };
        self.ui.stencils.drops.bar = bar.then_some(place);
        self.scroll_at_edge(ctx, gallery, pointer);
    }

    /// Scrolls the tiles toward the edge of the gallery that the drag rests within [`EDGE`] points of.
    fn scroll_at_edge(&mut self, ctx: &Context, gallery: &Gallery, pointer: Pos2) {
        let toward = if pointer.y < gallery.area.top() + EDGE {
            -1.0
        } else if pointer.y > gallery.area.bottom() - EDGE {
            1.0
        } else {
            return;
        };
        let (offset, most) = gallery.scroll;
        let next = (offset + toward * SCROLL_SPEED * ctx.input(|i| i.stable_dt).clamp(0.0, 0.05)).clamp(0.0, most.max(0.0));
        // The one thing here that moves by itself: a frame is asked for while the tiles scroll, and none for a drag that is only held.
        if (next - offset).abs() > 0.1 {
            self.ui.stencils.pane.gallery_jump = Some(next);
            ctx.request_repaint();
        }
    }
}

fn cursor_of(deed: Deed) -> CursorIcon {
    match deed {
        Deed::Copy => CursorIcon::Copy,
        Deed::Move => CursorIcon::Move,
        Deed::Refuse => CursorIcon::NoDrop,
    }
}

fn rects_of(gallery: &Gallery) -> Vec<Rect> {
    gallery.tiles.iter().map(|(_, rect)| *rect).collect()
}

/// Where the bar of `place` stands: before its tile, or after the last one; at the top of a gallery with none.
fn bar_rect(gallery: &Gallery, place: usize) -> Rect {
    match (gallery.tiles.get(place), gallery.tiles.last()) {
        (Some((_, tile)), _) => Rect::from_min_size(pos2(tile.left() - 4.0, tile.top()), vec2(2.0, tile.height())),
        (None, Some((_, last))) => Rect::from_min_size(pos2(last.right() + 2.0, last.top()), vec2(2.0, last.height())),
        (None, None) => Rect::from_min_size(gallery.area.left_top() + vec2(12.0, 12.0), vec2(2.0, 72.0)),
    }
}
