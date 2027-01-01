//! The keyboard in the Shapes window (to -17 and -27).
//!
//! F6 goes into the pane and out of it. In the pane, Tab and Shift+Tab go through its parts from the top (the minimise arrow, the search
//! box, More Shapes, the title list and the gallery; in search results also each heading's Open Stencil and More
//! results, from the top, which Enter or Space presses; a part that is not drawn, as More Shapes and the titles during a search, is passed
//! over. In the minimised strip, after its tiles, each heading button of the results). In the title list the arrows move between rows, Enter or Space shows one and Shift+F10 opens its menu. In the gallery
//! the arrows, Home, End, Page Up and Page Down move between masters, Shift+Enter selects or deselects, Ctrl+A selects all, Esc cancels,
//! Ctrl+Enter inserts the selected masters and Enter adds nothing. Alt+Spacebar opens the pane's own menu (Float Window). The keys the
//! pane takes are taken out of the frame before the shortcuts and the drawing's keys read it, so that Right, Delete or Ctrl+A in the
//! gallery never move, delete or select the shapes of the page; the other shortcuts (Undo, Save) stay.

use egui::{Context, Event, EventFilter, Id, Key, Modifiers, Rect, Response, Ui};

use crate::app::DiacraftApp;
use crate::commands::shortcuts::consume_exact;
use crate::edit::keyboard::keyboard_menu::{MenuAgain, opened_again};
use crate::panes::{Pane, Side};
use crate::stencils::selection::Move;
use crate::window::inner_window::Window;

/// A part of the pane that takes the keyboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The minimise arrow of the heading.
    Collapse,
    /// The arrow of the strip.
    Expand,
    /// The search box.
    Search,
    /// More Shapes (the icon of the strip).
    More,
    /// The title row of the stencil with this id.
    Title(String),
    /// The tile of the master with this key.
    Tile(String),
    /// The empty part of the gallery of a stencil that can change, which a press gives the keyboard.
    Gallery,
    /// **More results** under the heading of the stencil with this id in the search results.
    Results(String),
    /// The button of the heading of the stencil with this id in the minimised strip during a search.
    Heading(String),
    /// **Open Stencil** on the heading of the stencil with this id in the search results.
    OpenStencil(String),
    /// **Try Again** under a stencil that could not be loaded.
    TryAgain(String),
    /// **Close** of a stencil whose file could not be loaded.
    Close(String),
}

/// A menu the keyboard or a second right click asked for.
#[derive(Clone, Copy, Debug)]
pub struct KeyboardMenu(MenuAgain);

/// Where F6 stops.
#[derive(Clone, Copy, Debug)]
enum PaneStop {
    /// A button that has been drawn.
    Button(Id),
    /// A window that is folded to its strip.
    Folded(Window),
}

/// A part as the last frame drew it.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub id: Id,
    pub part: Part,
    pub rect: Rect,
}

impl Part {
    /// What the window's state says has the keyboard: `collapse`, `expand`, `search`, `more`, `title:<stencil id>`, `tile:<master id>`, `gallery`,
    /// `moreResults:<stencil id>`, `openStencil:<stencil id>`, `expandShapes:<stencil id>`, `tryAgain:<stencil id>` or `closeStencil:<stencil id>`.
    pub fn word(&self) -> String {
        match self {
            Part::Collapse => "collapse".to_owned(),
            Part::Expand => "expand".to_owned(),
            Part::Search => "search".to_owned(),
            Part::More => "more".to_owned(),
            Part::Title(id) => format!("title:{id}"),
            Part::Tile(key) => format!("tile:{}", super::master_of_key(key)),
            Part::Gallery => "gallery".to_owned(),
            Part::Results(id) => format!("moreResults:{id}"),
            Part::Heading(id) => format!("expandShapes:{id}"),
            Part::OpenStencil(id) => format!("openStencil:{id}"),
            Part::TryAgain(id) => format!("tryAgain:{id}"),
            Part::Close(id) => format!("closeStencil:{id}"),
        }
    }

    /// Which keys egui leaves to the part while it has the focus (egui would otherwise move the focus with Tab and the arrows, and drop it on Esc).
    fn filter(&self) -> Option<EventFilter> {
        let (arrows, escape) = match self {
            Part::Search => return None,
            Part::Collapse
            | Part::Expand
            | Part::More
            | Part::Results(_)
            | Part::Heading(_)
            | Part::OpenStencil(_)
            | Part::TryAgain(_)
            | Part::Close(_) => (false, false),
            Part::Title(_) => (true, false),
            Part::Tile(_) | Part::Gallery => (true, true),
        };
        Some(EventFilter { tab: true, horizontal_arrows: arrows, vertical_arrows: arrows, escape })
    }
}

impl DiacraftApp {
    /// The right-click menu of `response`, a part of the pane, which Shift+F10 opens under it.
    pub(super) fn shapes_context_menu<'a>(&mut self, response: &Response) -> egui::Popup<'a> {
        let popup = egui::Popup::context_menu(response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        let mut menu = self.ui.stencils.pane.keyboard_menu.map(|m| m.0);
        let popup = opened_again(popup, response, &mut menu);
        self.ui.stencils.pane.keyboard_menu = menu.map(KeyboardMenu);
        popup
    }

    /// Notes that `response` is the part `part` of the pane, and gives egui the keys it keeps while it has the focus.
    pub(super) fn pane_focusable(&mut self, ui: &Ui, response: &Response, part: Part) {
        if response.has_focus() {
            if let Some(filter) = part.filter() {
                ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
            }
            self.ui.stencils.pane.focus = Some(part.word());
            if let Part::Tile(key) = &part {
                self.ui.stencils.pane.roving = Some(key.clone());
            }
        }
        self.ui.stencils.pane.parts.push(Drawn { id: response.id, part, rect: response.rect });
    }

    /// The pane's keys, before the shortcuts and the drawing's keys read the frame.
    pub(super) fn prepare_pane_keys(&mut self, ctx: &Context) {
        if self.is_modal_open() || self.ui.backstage.is_some() || self.ui.edit.editing_text() {
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        let here = focused.and_then(|id| self.ui.stencils.pane.parts.iter().find(|d| d.id == id)).cloned();
        // F6 goes from window to window, and the program's window knows them all.
        if self.ui.panes.outside.here().is_none() && take_alone(ctx, Key::F6) {
            self.toggle_pane_focus(ctx, here.as_ref());
            return;
        }
        if self.run_pane_button_key(ctx) {
            return;
        }
        let Some(here) = here else { return };
        if take(ctx, Modifiers::ALT, Key::Space) {
            egui::Popup::open_id(ctx, pane_menu_id());
            self.ui.stencils.pane.focus_pane_menu = true;
            return;
        }
        // With a menu open the keys are the menu's.
        if self.menu_open(ctx) || here.part == Part::Search {
            return;
        }
        if let Some(back) = tab(ctx) {
            self.tab_within_pane(ctx, &here.part, back);
            return;
        }
        match &here.part {
            Part::Title(_) => self.title_keys(ctx, &here),
            Part::Tile(key) => self.tile_keys(ctx, &here, key),
            Part::Gallery => self.empty_gallery_keys(ctx, &here),
            Part::OpenStencil(_) => self.heading_keys(ctx, &here),
            Part::Collapse | Part::Expand | Part::Search | Part::More | Part::Results(_) | Part::Heading(_) | Part::TryAgain(_) | Part::Close(_) => {}
        }
    }

    /// A pane's menu button, which F6 reached: Alt+Space or Shift+F10 opens its menu, whose first row is Float Window or Dock Window. → whether it did.
    pub(crate) fn run_pane_button_key(&mut self, ctx: &Context) -> bool {
        let is_button = |id: &Id| self.ui.panes.buttons.iter().chain(&self.ui.panes.last_buttons).any(|(_, button)| button == id);
        let Some(button) = ctx.memory(|m| m.focused()).filter(is_button) else { return false };
        if !take(ctx, Modifiers::ALT, Key::Space) && !take(ctx, Modifiers::SHIFT, Key::F10) {
            return false;
        }
        egui::Popup::open_id(ctx, button.with("popup"));
        self.ui.panes.focus_menu = true;
        ctx.request_repaint();
        true
    }

    /// Where Tab goes from the top: the first drawn part of each kind, with the row of the stencil on view; then the gallery's parts as they are drawn (the tile the keyboard was
    /// last on, and in search results every Open Stencil and More results); in the strip then every heading button.
    pub(super) fn stops(&mut self) -> Vec<Drawn> {
        let current = self.current_stencil();
        let pane = &self.ui.stencils.pane;
        let of = |kind: u8| pane.parts.iter().filter(move |d| stop(&d.part) == kind);
        let title = of(3).find(|d| matches!(&d.part, Part::Title(id) if Some(id) == current.as_ref())).or_else(|| of(3).next());
        let wanted = pane.roving.as_ref().into_iter().chain(pane.selection.keys().first());
        let tile = wanted.filter_map(|key| of(4).find(|d| matches!(&d.part, Part::Tile(k) if k == key))).next().or_else(|| of(4).next());
        let gallery = pane.parts.iter().filter(|d| match &d.part {
            Part::Tile(_) => tile.is_some_and(|tile| tile.id == d.id),
            Part::Results(_) | Part::OpenStencil(_) | Part::TryAgain(_) | Part::Close(_) => true,
            _ => false,
        });
        [of(0).next(), of(1).next(), of(2).next(), title].into_iter().flatten().chain(gallery).chain(of(6)).cloned().collect()
    }

    /// F6: into the Shapes pane at its top, on to the menu button of each pane in turn (the floating ones too), on to the table of a simulation's results, and back to the
    /// drawing after the last. A pane that is folded to its strip opens on the way. One that stands outside the program's window has its turn too, and its window comes to
    /// the front (`inner_window/outside/keyboard.rs`).
    fn toggle_pane_focus(&mut self, ctx: &Context, here: Option<&Drawn>) {
        let stops = self.pane_stops();
        let focused = self.pane_of_f6().or_else(|| ctx.memory(|m| m.focused()));
        let at = stops.iter().position(|stop| matches!(stop, PaneStop::Button(id) if focused == Some(*id)));
        let top = self.stops().first().map(|d| d.id);
        // In a Shapes window outside the program's, F6 leaves it as it does inside.
        let here = here.is_some() || self.ui.panes.outside.keys_window() == Some(Window::Shapes);
        let next = match (here, at) {
            // On a pane's button: the next pane's, or the drawing after the last.
            (_, Some(i)) => stops.get(i + 1).copied(),
            // In the Shapes pane: the first pane's button, or the drawing when none is open.
            (true, None) => stops.first().copied(),
            // Elsewhere: the Shapes pane at its top, else the first pane's button.
            (false, None) if self.is_folded(Window::Shapes) => Some(PaneStop::Folded(Window::Shapes)),
            (false, None) => top.map(PaneStop::Button).or_else(|| stops.first().copied()),
        };
        match next {
            Some(PaneStop::Button(id)) => {
                let pane = self.ui.panes.buttons.iter().find(|(_, button)| *button == id).map(|(pane, _)| Window::Pane(*pane));
                match pane.or((top == Some(id)).then_some(Window::Shapes)) {
                    Some(window) => self.give_keyboard_to(ctx, window, id),
                    None => ctx.memory_mut(|m| m.request_focus(id)),
                }
            }
            Some(PaneStop::Folded(window)) => {
                self.unfold_for_the_keyboard(ctx, window);
                self.bring_program_to_front(ctx);
            }
            None => {
                if let Some(id) = focused.filter(|_| here || at.is_some()) {
                    ctx.memory_mut(|m| m.surrender_focus(id));
                }
                self.bring_program_to_front(ctx);
            }
        }
    }

    /// The menu button of the pane outside the program's window in which F6 was pressed, whatever had the keyboard in it.
    fn pane_of_f6(&self) -> Option<Id> {
        let window = self.ui.panes.outside.keys_window()?;
        let mut buttons = self.ui.panes.buttons.iter();
        buttons.find(|(pane, _)| Window::Pane(*pane) == window).map(|(_, id)| *id)
    }

    /// Where F6 stops after the Shapes pane: the menu button of the pane on top of each space, dock by dock, and of each pane that floats, then the table of a simulation's results.
    fn pane_stops(&self) -> Vec<PaneStop> {
        let panes = &self.ui.panes;
        let docked =
            Side::ALL.into_iter().flat_map(|side| panes.spaces.iter().filter(move |s| s.side == side)).filter_map(|s| s.panes.get(s.active).copied());
        let floating = panes.floats.iter().filter_map(|(window, _)| if let Window::Pane(pane) = window { Some(pane) } else { None });
        let stop = |pane: Pane| {
            let button = panes.buttons.iter().find(|(of, _)| *of == pane).map(|(_, id)| PaneStop::Button(*id));
            button.or_else(|| self.is_folded(Window::Pane(pane)).then_some(PaneStop::Folded(Window::Pane(pane))))
        };
        docked.chain(floating).filter_map(stop).chain(self.simulation_results_stop().map(PaneStop::Button)).collect()
    }

    /// Tab and Shift+Tab walk the parts, round from the last to the first.
    fn tab_within_pane(&mut self, ctx: &Context, part: &Part, back: bool) {
        let stops = self.stops();
        let count = stops.len();
        if count == 0 {
            return;
        }
        // The very part, where it is a stop (there are several More results), else the stop of its kind.
        let at = stops.iter().position(|d| d.part == *part).or_else(|| stops.iter().position(|d| stop(&d.part) == stop(part)));
        // The empty part of a gallery has no stop: it goes on from the title of its stencil, and back to it.
        let next = if matches!(part, Part::Gallery) {
            let Some(title) = stops.iter().position(|d| matches!(d.part, Part::Title(_))) else { return };
            if back { title } else { (title + 1) % count }
        } else {
            let Some(at) = at else { return };
            if back { (at + count - 1) % count } else { (at + 1) % count }
        };
        if let Some(next) = stops.get(next) {
            self.focus_part(ctx, next.clone());
        }
    }

    /// Gives the focus to a part, and brings it into view.
    fn focus_part(&mut self, ctx: &Context, drawn: Drawn) {
        ctx.memory_mut(|m| m.request_focus(drawn.id));
        match drawn.part {
            Part::Title(id) => self.ui.stencils.pane.reveal_title = Some(id),
            Part::Tile(key) => {
                self.ui.stencils.pane.roving = Some(key.clone());
                self.ui.stencils.pane.reveal_tile = Some(key);
            }
            Part::Results(id) => self.ui.stencils.pane.reveal_more = Some(id),
            _ => {}
        }
    }

    /// Asks for the menu of `here`, which opens under it in this frame.
    fn ask_menu(&mut self, ctx: &Context, here: &Drawn) {
        self.ui.stencils.pane.keyboard_menu =
            Some(KeyboardMenu(MenuAgain { widget: here.id, at: here.rect.left_bottom(), fresh: true, after: false }));
        ctx.request_repaint();
    }

    /// The title list: the arrows move between its rows (Enter and Space are egui's click), and Shift+F10 opens the row's menu.
    fn title_keys(&mut self, ctx: &Context, here: &Drawn) {
        if take(ctx, Modifiers::SHIFT, Key::F10) {
            self.ask_menu(ctx, here);
            return;
        }
        let rows: Vec<Drawn> = self.ui.stencils.pane.parts.iter().filter(|d| matches!(d.part, Part::Title(_))).cloned().collect();
        let Some(at) = rows.iter().position(|d| d.id == here.id) else { return };
        let up = take(ctx, Modifiers::NONE, Key::ArrowUp);
        let down = take(ctx, Modifiers::NONE, Key::ArrowDown);
        // The rows are one column: the arrows left and right do nothing here.
        take(ctx, Modifiers::NONE, Key::ArrowLeft);
        take(ctx, Modifiers::NONE, Key::ArrowRight);
        let to = match (up, down) {
            (true, _) => at.checked_sub(1),
            (_, true) => Some(at + 1),
            _ => None,
        };
        if let Some(row) = to.and_then(|to| rows.get(to)) {
            self.focus_part(ctx, row.clone());
        }
    }

    /// Open Stencil of a heading: Shift+F10 and the Menu key open its menu (Enter and Space are egui's click).
    fn heading_keys(&mut self, ctx: &Context, here: &Drawn) {
        if take(ctx, Modifiers::SHIFT, Key::F10) || take(ctx, Modifiers::NONE, Key::Menu) {
            self.ask_menu(ctx, here);
        }
    }

    /// The gallery (and -16).
    fn tile_keys(&mut self, ctx: &Context, here: &Drawn, key: &str) {
        const MOVES: [(Key, Move); 8] = [
            (Key::ArrowLeft, Move::Previous),
            (Key::ArrowRight, Move::Next),
            (Key::ArrowUp, Move::Up),
            (Key::ArrowDown, Move::Down),
            (Key::Home, Move::RowStart),
            (Key::End, Move::RowEnd),
            (Key::PageUp, Move::ColumnStart),
            (Key::PageDown, Move::ColumnEnd),
        ];
        self.gallery_events(ctx, Some(key));
        // On a stencil that cannot change these keys do nothing, and they are not the drawing's.
        for gone in [Key::Delete, Key::Backspace, Key::F2] {
            take(ctx, Modifiers::NONE, gone);
        }
        if take(ctx, Modifiers::SHIFT, Key::F10) {
            self.ask_menu(ctx, here);
            return;
        }
        for (pressed, to) in MOVES {
            if take(ctx, Modifiers::NONE, pressed)
                && let Some(next) = self.ui.stencils.pane.grid.go(key, to)
            {
                self.ui.stencils.pane.selection.only(&next);
                let drawn = self.ui.stencils.pane.parts.iter().find(|d| d.part == Part::Tile(next.clone())).cloned();
                if let Some(drawn) = drawn {
                    self.focus_part(ctx, drawn);
                }
            }
        }
        if take(ctx, Modifiers::COMMAND, Key::Enter) {
            if let Err(e) = self.execute("shapes.insertSelected", &serde_json::json!({})) {
                self.say_failure(&e);
            }
        } else if take(ctx, Modifiers::SHIFT, Key::Enter) {
            self.ui.stencils.pane.selection.toggle(key);
        }
        take(ctx, Modifiers::NONE, Key::Enter);
        if take(ctx, Modifiers::COMMAND, Key::A) {
            self.select_every_master();
        }
        if take(ctx, Modifiers::NONE, Key::Escape) {
            // The tile that is dragged has the keyboard: Escape ends the drag first, and leaves the selection of the pane.
            if self.ui.edit.dragging() {
                self.ui.edit.call_off_drag();
            } else {
                self.ui.stencils.pane.selection.clear();
            }
        }
    }
}

impl DiacraftApp {
    /// The gallery's clipboard and, on a stencil that can change, the keys that change it. `focused` is the key of the tile with the keyboard.
    /// Nothing typed, copied or deleted in the stencil acts on the drawing.
    fn gallery_events(&mut self, ctx: &Context, focused: Option<&str>) {
        let (copy, cut, paste) = ctx.input(|i| {
            let has = |wanted: fn(&Event) -> bool| i.events.iter().any(wanted);
            (has(|e| matches!(e, Event::Copy)), has(|e| matches!(e, Event::Cut)), has(|e| matches!(e, Event::Paste(_))))
        });
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Text(_) | Event::Copy | Event::Cut | Event::Paste(_))));
        // Ctrl+C copies the selected masters.
        if copy && let Err(e) = self.execute("shapes.copy", &serde_json::json!({})) {
            self.say_failure(&e);
        }
        self.gallery_edit_keys(ctx, focused, cut, paste);
    }

    /// The empty part of a gallery that can change: its clipboard and editing keys, Ctrl+A, and Shift+F10 for its menu.
    fn empty_gallery_keys(&mut self, ctx: &Context, here: &Drawn) {
        self.gallery_events(ctx, None);
        if take(ctx, Modifiers::SHIFT, Key::F10) {
            self.ask_menu(ctx, here);
        }
        if take(ctx, Modifiers::COMMAND, Key::A) {
            self.select_every_master();
        }
    }

    fn select_every_master(&mut self) {
        let keys: Vec<String> = self.ui.stencils.pane.grid.keys().cloned().collect();
        self.ui.stencils.pane.selection.all(keys);
    }
}

/// The part's kind, for the order of Tab: the same for every row and every tile.
fn stop(part: &Part) -> u8 {
    match part {
        Part::Collapse | Part::Expand => 0,
        Part::Search => 1,
        Part::More => 2,
        Part::Title(_) => 3,
        Part::Tile(_) => 4,
        Part::Results(_) | Part::OpenStencil(_) | Part::TryAgain(_) | Part::Close(_) => 5,
        Part::Heading(_) => 6,
        // No stop of Tab: a press gives it the keyboard.
        Part::Gallery => 7,
    }
}

/// The id of the pane's own menu.
pub(super) fn pane_menu_id() -> Id {
    Id::unique("shapes_pane_menu")
}

/// Takes a press of `key` out of the frame, with the modifiers `modifiers` held (egui lets an extra Shift or Alt match): → whether there was one.
fn take(ctx: &Context, modifiers: Modifiers, key: Key) -> bool {
    ctx.input_mut(|i| i.consume_key(modifiers, key))
}

/// Takes a press of `key` with **no modifier at all** out of the frame: → whether there was one.
fn take_alone(ctx: &Context, key: Key) -> bool {
    ctx.input_mut(|i| consume_exact(i, Modifiers::NONE, key))
}

/// Tab or Shift+Tab: → whether it goes back.
fn tab(ctx: &Context) -> Option<bool> {
    if take(ctx, Modifiers::SHIFT, Key::Tab) { Some(true) } else { take(ctx, Modifiers::NONE, Key::Tab).then_some(false) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/keys/tests.rs"]
mod tests;
