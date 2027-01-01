//! The keyboard on the drawing: Escape, Delete, the arrow keys, F2, typing on a selected shape, and Shift+F10 and the Menu key (`keyboard_menu.rs`).
//!
//! These keys act on the selection whatever the pointer is over, so that a shape clicked can be deleted with the pointer on the ribbon. They
//! stand aside while a text box or any other text field has the keyboard, and while a menu is open or the card of a folded ribbon group is
//! (`DiacraftApp::menu_open`): Escape closes the menu or the card first, and the arrows, F2 and typing do nothing to the shapes meanwhile.

use diacraft_engine::draw::protect;
use egui::{Context, Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::drags::together::Act;
use crate::edit::phases::unread_words;
use crate::edit::{Cx, Tool, inch};
use crate::stencils::Kind;
use crate::stencils::shapes_window::shown_results;

/// The arrow keys and the way each moves a shape: (key, x, y), y up.
const ARROWS: [(Key, f64, f64); 4] =
    [(Key::ArrowLeft, -1.0, 0.0), (Key::ArrowRight, 1.0, 0.0), (Key::ArrowUp, 0.0, 1.0), (Key::ArrowDown, 0.0, -1.0)];

/// The most presses of the arrow keys one frame acts on: more than a key that repeats gives while a slow frame waits, and a bound on what one frame does.
const MAX_ARROW_PRESSES: usize = 64;

impl DiacraftApp {
    /// The stable identity of a gallery drag, without exposing the edit state to panels.
    pub(crate) fn tile_drag_key(&self) -> Option<String> {
        self.ui.edit.tile.as_ref().map(|drag| drag.master.key())
    }

    /// Calls off a tile's drag whose master the pane no longer shows: narrowed out by name, or one a search's results hold behind More results (or not at all).
    pub(crate) fn cancel_hidden_tile_drag(&mut self) {
        // A drag that a rest over a title took to another stencil has no tile there.
        if self.ui.stencils.drops.carried {
            return;
        }
        let visible = self.ui.edit.tile.as_ref().is_none_or(|drag| {
            let key = drag.master.key();
            self.ui.stencils.list.as_ref().and_then(|list| list.iter().find(|s| Some(&s.id) == self.ui.stencils.filter_stencil.as_ref())).is_some_and(
                |stencil| match &self.ui.stencils.search {
                    // The search results are not narrowed by name: the words in the box are what was searched for.
                    Some(found) if stencil.kind == Kind::Search => {
                        shown_results(stencil, &found.more).iter().any(|part| part.masters.iter().any(|m| m.key() == key))
                    }
                    _ => {
                        let query = self.ui.stencils.filter.to_lowercase();
                        stencil.masters.iter().any(|m| m.key() == key && m.name.to_lowercase().contains(&query))
                    }
                },
            )
        });
        if !visible {
            self.ui.edit.tile = None;
            self.ui.edit.tile_landing = None;
            self.ui.edit.tile_ghost = None;
            self.ui.edit.tile_shape = None;
        }
    }

    /// The drawing area's `Cx` as the last frame drew it, for a page: where things are without a frame to draw.
    pub(crate) fn cx_of(&self, page: u32) -> Option<Cx> {
        let area = self.ui.canvas_rect?;
        let view = *self.ui.views.get(&page)?;
        let settings = self.page_settings_now(page)?;
        Some(Cx { area, view, page, settings })
    }

    /// Whether the keys below should leave the keyboard to something else.
    pub(crate) fn keyboard_taken(&self, ctx: &Context) -> bool {
        // A field of a pane that has the focus, or has just lost it and is not yet finished: egui takes the focus from a box on an Escape as the frame begins, and
        // the Escape is the box's (it leaves the old value), not the drawing's (which would clear the selection).
        self.ui.backstage.is_some()
            || self.ui.edit.text.is_some()
            || self.is_modal_open()
            || ctx.egui_wants_keyboard_input()
            || self.pane_keys_held()
            || self.ui.panes.outside.keys_from_a_control()
            || self.find_keys_held(ctx)
            || self.comment_keys_held(ctx)
            || self.shape_filter_keys_held()
            || self.sheet_keys_held()
            || self.explorer_keys_held(ctx)
            || self.dock_border_keys_held(ctx)
            || self.help_keys_held()
            || self.external_data_keys_held()
            || self.simulation_results_keys_held()
    }

    /// Runs the keys that act on the drawing, once per frame, before anything is drawn.
    pub(crate) fn run_edit_keys(&mut self, ctx: &Context) {
        // Asked here, and not where Escape is read: egui closes a popup on Escape while it is drawn and leaves the key, so by the time the open text is drawn
        // the ribbon's menu is gone from its memory (`edit/typing/text.rs`).
        self.ui.menu_was_open = self.menu_open(ctx);
        if self.keyboard_taken(ctx) {
            return;
        }
        let Some(page) = self.current_page() else { return };
        // With a menu or a card open every key is the menu's or the card's: Escape closes it, and the arrows, F2 and typing leave the shapes alone.
        if self.menu_open(ctx) {
            return;
        }
        // Alt+Shift+F10 opens the menu of an action tag of the shape focused or selected, before Shift+F10, which would take it too (`action_tags.rs`).
        if self.run_tag_menu_key(ctx, page) {
            return;
        }
        // Shift+F10 and the Menu key open the drawing's own menu, with a selection or without (`keyboard_menu.rs`).
        if self.run_menu_key(ctx, page) {
            return;
        }
        // The vertex editor's keys, which the window took before egui read them (`points.rs`).
        self.points_keys(ctx);
        // Tab and Enter from shape to shape, taken before egui read them as well (`shape_focus.rs`).
        self.shape_focus_keys();
        // With the mini toolbar open Escape is the strip's: it closes it and leaves the selection (`mini_toolbar.rs`). The other keys stay the drawing's, unless a control of the strip has the focus.
        if self.wants_escape()
            && !self.mini_open(ctx)
            && !Self::magnifier_active(ctx)
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.escape();
        }
        if self.ui.edit.selection.is_empty() {
            // Guides selected alone take the arrow keys, and no other key below. With nothing selected the keys scroll the view (`canvas/scroll.rs`).
            if self.ui.edit.guides.is_empty() {
                self.run_scroll_keys(ctx, page);
            } else {
                self.run_arrow_keys(ctx, page);
            }
            return;
        }
        self.ensure_scene(page);
        // AutoConnect's keys: Alt with an arrow key clicks that arrow of the shape selected, Alt+Shift opens its flyout (`autoconnect.rs`).
        if self.auto_keys(ctx, page) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) {
            self.edit_selected_text(None);
        }
        self.run_arrow_keys(ctx, page);
        if let Some(typed) = typed_text(ctx) {
            self.edit_selected_text(Some(typed));
        }
    }

    /// The arrow keys on what is selected. Each press is one move and one undo step, also when several come in one frame, as a program that sends keys gives them
    /// or a slow frame collects them. **With Scroll Lock on** a press scrolls the drawing and moves nothing (`canvas/scroll/keys.rs`). Page Up, Page Down, Home and End scroll it too.
    fn run_arrow_keys(&mut self, ctx: &Context, page: u32) {
        if self.run_selection_scroll_keys(ctx, page) {
            return;
        }
        for (way, fine) in arrow_presses(ctx) {
            self.nudge(page, way, fine);
        }
    }

    /// Whether Escape has anything to do: a drag to drop, the Connector tool to leave, a selection to clear.
    fn wants_escape(&self) -> bool {
        let edit = &self.ui.edit;
        edit.gesture.is_some()
            || edit.auto.has_flyout()
            || edit.tool != Tool::Pointer
            || edit.painter.is_some()
            || !edit.selection.is_empty()
            || edit.tile.is_some()
            || edit.ruler.is_some()
            || !edit.guides.is_empty()
            || edit.focus_walk.focus().is_some()
    }

    /// Escape: it undoes the innermost thing that is on. A drag (a guide out of a ruler too), then the Format Painter, then a tool that is not the Pointer Tool,
    /// then the selection (a guide's too) and with it the focus of the shape walk. Area Select and Lasso Select stay on: Escape clears the selection and leaves them.
    pub(crate) fn escape(&mut self) {
        // The pin that shows goes with every Escape (`pin.rs`).
        self.ui.edit.pin.hide();
        // What a drawing tool's extension lines ran out from goes with every Escape (`extend.rs`).
        self.ui.edit.extend = crate::edit::drags::extend::Extend::default();
        // AutoConnect's flyout is the innermost thing that can be open: it goes first.
        if self.ui.edit.auto.close_flyout() {
            return;
        }
        if self.ui.edit.tile.is_some() {
            // The view goes back where it was, if the drag scrolled it, and so does the place it would have taken, with the bar and the ghost that show it.
            self.put_back_the_view_of_the_drag();
            self.ui.edit.call_off_drag();
            return;
        }
        if self.cancel_gesture() || self.ui.edit.ruler.take().is_some() {
            self.put_back_the_view_of_the_drag();
            return;
        }
        // A vertex the Pencil has selected, or the handles of an arc it shows, are cleared before the tool is left.
        if self.points_clear() {
            return;
        }
        // The painter is put down before the click that would use it ("Esc cancels before the click"), and the tool under it stays.
        if self.ui.edit.painter.take().is_some() {
            return;
        }
        if self.ui.edit.tool != Tool::Pointer && !matches!(self.ui.edit.tool, Tool::AreaSelect | Tool::Lasso) {
            self.end_join_master();
            self.set_tool(Tool::Pointer);
        } else {
            self.ui.edit.selection.clear();
            self.ui.edit.guides.clear();
            self.ui.edit.focus_walk.end();
        }
    }

    /// Moves the selection one press of an arrow key: **until a side of it comes to a ruler tick or a grid line, or to a guide, and with
    /// none ahead one ruler tick** as the ruler draws it at the zoom: `shape.move` with `snap: {zoom, scaling, view, nudge: {tick}}`, `dx` and `dy` giving the direction. The engine finds the
    /// place, so what a press does is what `snap.at` says of it. **Shift with an arrow key is a plain move by one screen point**, with no snap and no stops.
    /// **More shapes than one command snaps** move one ruler tick with no `snap`, as a drag of them sends none.
    ///
    /// **The page is made ready for the press**: the reader of pages makes the index of the shapes and the targets, off this thread, on the page the session keeps
    /// for the revision, which the command finds, so that a press on a ready page builds none of them here. The press that first meets the page asks for it and goes on (the command
    /// shares the reader's work, or does it); **after a press the page is asked for again** for the revision the press made, so that the next press, if it comes
    /// after the reader is done, finds it ready.
    fn nudge(&mut self, page: u32, (x, y): (f64, f64), fine: bool) {
        // With only guides selected the guides move, and with shapes selected too both do (`drags/together.rs`, `guide_keys.rs`).
        let both = !self.ui.edit.guides.is_empty() && !self.ui.edit.selection.is_empty();
        if both && Act::ArrowKeys.takes_guides() && self.nudge_together(page, (x, y), fine) {
            return;
        }
        if self.ui.edit.selection.is_empty() {
            self.nudge_guides(page, (x, y), fine);
            return;
        }
        // Shift with an arrow key on a connector whose ends are both glued moves a leg of its route, a screen point (`legs.rs`).
        if fine && self.nudge_leg(page, (x, y)) {
            return;
        }
        let Some(cx) = self.cx_of(page) else { return };
        let ids = self.selection_that_moves();
        if ids.is_empty() {
            return;
        }
        // `keys` names the undo step Move Objects.
        let step = key_step(&cx, self.scaling(), x != 0.0, fine);
        let mut params = json!({"ids": ids, "dx": inch(x * step), "dy": inch(y * step), "page": page, "keys": true, "zoom": cx.view.scale()});
        let snapped = !fine && ids.len() <= diacraft_engine::snap::MAX_SNAPPED_SHAPES;
        if snapped {
            let mut snap = self.snap_param(&cx);
            if let Some(words) = snap.as_object_mut() {
                words.insert("nudge".to_owned(), json!({"tick": inch(step)}));
            }
            if let Some(words) = params.as_object_mut() {
                words.insert("snap".to_owned(), snap);
            }
            self.make_ready_for_move(page, &ids);
        }
        // An arrow key that moves an attached event off its activity takes it off, and says so.
        let were_attached = self.attached_among(page, &ids);
        if let Some(answer) = self.run_edit("shape.move", &params) {
            self.noted_snap(&answer);
            self.keep_preview(page, &ids);
            self.say_if_let_go(page, &were_attached);
        }
        // Where the reader has a thread the next press can find the page ready; inline, the work would be done here for a press that may never come.
        if snapped && !self.ui.edit.reader.is_inline() {
            self.make_ready_for_move(page, &ids);
        }
    }

    /// The selected shapes that go when moved: not a connector whose ends are both glued.
    fn selection_that_moves(&self) -> Vec<u32> {
        let Some(scene) = &self.ui.edit.scene else { return Vec::new() };
        self.ui.edit.selection.iter().copied().filter(|id| scene.get(*id).is_some_and(crate::edit::scene::Item::moves_by_itself)).collect()
    }

    /// Delete: removes the selected shapes and the connectors glued to them (it removes the selection
    /// along with connectors attached to it). The engine's `shape.delete` takes those connectors itself, except one on a locked
    /// layer or on hidden ones only, which the pointer cannot pick and which stays with a free end.
    pub(crate) fn delete_selection(&mut self) {
        // With the Pencil on and a vertex selected, Delete takes the vertex out and not the shape (`points.rs`).
        if self.points_delete_vertex() {
            return;
        }
        self.delete_selected_whole();
    }

    /// Deletes what is selected, a shape whole also when the Pencil has one of its vertices selected.
    pub(crate) fn delete_selected_whole(&mut self) {
        let Some(page) = self.current_page() else { return };
        // The guides selected are deleted as guides (`guide.delete`): the shapes held to them stay where they are.
        if !self.ui.edit.guides.is_empty() && self.ui.edit.selection.is_empty() {
            let guides = self.ui.edit.guides.clone();
            self.delete_guides(page, &guides);
            return;
        }
        // Shapes and guides selected together (`drags/together.rs`): one `shape.delete` of all of them, one step named Delete; a guide goes as a shape does.
        if Act::Delete.takes_guides() && !self.ui.edit.guides.is_empty() {
            let shapes = self.ui.edit.selection.clone();
            let ids: Vec<u32> = shapes.iter().chain(self.ui.edit.guides.iter()).copied().collect();
            if let Some(answer) = self.run_delete(page, &ids) {
                self.ui.edit.after_removal(page, &answer, &shapes);
                self.ui.edit.guides.clear();
                self.ui.edit.gesture = None;
                self.ui.edit.after = None;
            }
            return;
        }
        let ids = self.ui.edit.selection.clone();
        if ids.is_empty() {
            return;
        }
        if let Some(answer) = self.run_delete(page, &ids) {
            self.ui.edit.after_removal(page, &answer, &ids);
            self.ui.edit.gesture = None;
            self.ui.edit.after = None;
        }
    }

    /// `shape.delete` of `ids` on `page`, as [`Self::run_edit`] runs it, except that a delete that removes nothing because every shape named is locked against deletion
    /// says nothing: a program is told why, the window is not.
    fn run_delete(&mut self, page: u32, ids: &[u32]) -> Option<Value> {
        match self.execute("shape.delete", &json!({"ids": ids, "page": page})) {
            Ok(answer) => Some(answer),
            Err(e) => {
                if !self.delete_lock_keeps_all(page, ids) {
                    self.say_failure(&e);
                }
                None
            }
        }
    }

    /// Whether a delete of `ids` on `page` removes nothing for the lock against deletion alone, as the engine says.
    fn delete_lock_keeps_all(&self, page: u32, ids: &[u32]) -> bool {
        let kept = self.session.document().and_then(|doc| protect::deletable(doc, page, ids).ok());
        kept.is_some_and(|split| split.taken().is_empty() && protect::kept_for_delete_lock(&split.passed))
    }

    /// Selects every shape of the page and every guide a click could select (Select All). A command for shapes takes the shapes alone.
    pub(crate) fn select_all(&mut self) {
        let Some(page) = self.current_page() else { return };
        self.ensure_scene(page);
        let (mut all, unread) = self.ui.edit.scene.as_ref().map(|scene| (scene.selectable_ids(), scene.unread)).unwrap_or_default();
        // Front to back, so that the frontmost shape is the primary one.
        all.reverse();
        let guides = self.guides_to_select(page);
        self.set_selection(page, all);
        self.ui.edit.guides = guides;
        self.ui.change_note = (unread > 0).then(|| unread_words(unread));
    }

    /// The guides of the page that Select All takes, points and lines: none on a hidden or a locked layer or kept from selection, and none with Guides cleared on the View tab.
    fn guides_to_select(&mut self, page: u32) -> Vec<u32> {
        if !self.ui.show_guides || !self.ensure_snap_page(page) {
            return Vec::new();
        }
        let Some(kept) = self.kept_page(page) else { return Vec::new() };
        let lines = kept.guides.iter().map(|g| g.id).chain(kept.slanted.iter().map(|g| g.id));
        let ids: Vec<u32> = kept.points.iter().map(|p| p.id).chain(lines).collect();
        let Some(scene) = &self.ui.edit.scene else { return Vec::new() };
        ids.into_iter().filter(|id| scene.selectable(*id)).collect()
    }
}

/// How far one press of an arrow key goes, in inches: with Shift one screen point, else one tick of the ruler along the axis the key moves on, on a display of `scaling`
/// pixels to a point; never less than a millionth of an inch, the least the engine takes.
pub(super) fn key_step(cx: &Cx, scaling: f64, horizontal: bool, fine: bool) -> f64 {
    if fine {
        return cx.reach(1.0);
    }
    crate::canvas::grid::ruler_tick(&cx.settings, cx.view.scale(), scaling, horizontal).unwrap_or(0.125).max(1.0e-6)
}

/// The Alt and Alt+Shift presses of the arrow keys in the frame in the order they came, taken from the input: the key and whether Shift was held. Those past
/// [`MAX_ARROW_PRESSES`] are taken too, and dropped.
pub(in crate::edit) fn alt_arrow_presses(ctx: &Context) -> Vec<(Key, bool)> {
    ctx.input_mut(|input| {
        let mut presses = Vec::new();
        input.events.retain(|event| {
            let Event::Key { key, pressed: true, modifiers, .. } = event else { return true };
            if !ARROWS.iter().any(|(arrow, ..)| arrow == key) {
                return true;
            }
            // Shift first: a key pressed with Shift also matches the plain one.
            let fine = modifiers.matches_logically(Modifiers::ALT | Modifiers::SHIFT);
            if !fine && !modifiers.matches_logically(Modifiers::ALT) {
                return true;
            }
            if presses.len() < MAX_ARROW_PRESSES {
                presses.push((*key, fine));
            }
            false
        });
        presses
    })
}

/// The arrow presses of the frame in the order they came, taken from the input: the way of each (x, y, y up) and whether Shift was held. Those past
/// [`MAX_ARROW_PRESSES`] are taken too, and dropped.
fn arrow_presses(ctx: &Context) -> Vec<((f64, f64), bool)> {
    ctx.input_mut(|input| {
        let mut presses = Vec::new();
        input.events.retain(|event| {
            let Event::Key { key, pressed: true, modifiers, .. } = event else { return true };
            let Some(&(_, x, y)) = ARROWS.iter().find(|(arrow, ..)| arrow == key) else { return true };
            // Shift first: a key pressed with Shift also matches the plain key.
            let fine = modifiers.matches_logically(Modifiers::SHIFT);
            if !fine && !modifiers.matches_logically(Modifiers::NONE) {
                return true;
            }
            if presses.len() < MAX_ARROW_PRESSES {
                presses.push(((x, y), fine));
            }
            false
        });
        presses
    })
}

/// The text typed this frame that should start editing a shape's text: printable characters that a person typed ([`crate::shortcuts::types_text`]): with no Ctrl or Alt held, **with AltGr** (€, @, ł, ś:
/// Ctrl and Alt together off a Mac) and, on a Mac, with Option (å); not the text a Ctrl or Command chord leaves behind.
fn typed_text(ctx: &Context) -> Option<String> {
    // Before the input is borrowed: `Context::os` reads the context, which `input` holds.
    let os = ctx.os();
    ctx.input(|i| {
        if !crate::commands::shortcuts::types_text(os, &i.modifiers) {
            return None;
        }
        i.events.iter().find_map(|e| match e {
            Event::Text(text) if !text.is_empty() && !text.chars().any(char::is_control) => Some(text.clone()),
            _ => None,
        })
    })
}
