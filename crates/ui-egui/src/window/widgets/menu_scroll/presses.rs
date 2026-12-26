//! The press on a list's scroll strip: taken from the input before egui reads it, so that a menu that closes on a click stays open and no row under the strip hears it.
//!
//! A menu closes on any click in it, and a submenu on a click inside its rectangle: a strip that was a widget of the menu would close the menu it scrolls. The press and its
//! release are therefore not given to egui at all. The pointer's moves still are, so the strip knows the pointer that rests on it.

use egui::{Context, Event, Id, LayerId, Plugin, PointerButton, Pos2, RawInput, Rect};

use super::edge::Edge;

/// The most strips and presses kept: a menu, its submenus and the lists inside them.
const MOST: usize = 32;

/// The strips the last pass drew, and the presses on them that no list has taken yet.
#[derive(Default)]
pub(super) struct StripPresses {
    drawn: Vec<Drawn>,
    pressed: Vec<(Id, Edge)>,
    /// The button whose press was taken: its release is taken too.
    holding: Option<PointerButton>,
}

/// One strip as a pass drew it.
#[derive(Clone, Copy)]
struct Drawn {
    list: Id,
    edge: Edge,
    layer: LayerId,
    rect: Rect,
    pass: u64,
}

impl StripPresses {
    /// The plugin of this context, added at the first strip that asks for it.
    pub(super) fn with<R>(ctx: &Context, f: impl FnOnce(&mut StripPresses) -> R) -> Option<R> {
        if ctx.with_plugin(|_: &mut StripPresses| ()).is_none() {
            ctx.add_plugin(StripPresses::default());
        }
        ctx.with_plugin(f)
    }

    /// Records that the list `list` drew the strip of `edge` at `rect` in the layer `layer` this pass.
    pub(super) fn drew(&mut self, list: Id, edge: Edge, layer: LayerId, rect: Rect, pass: u64) {
        self.drawn.retain(|d| d.pass.saturating_add(1) >= pass && !(d.list == list && d.edge == edge));
        if self.drawn.len() < MOST {
            self.drawn.push(Drawn { list, edge, layer, rect, pass });
        }
    }

    /// The strips the pass `pass` drew.
    pub(super) fn drawn_in(&self, pass: u64) -> impl Iterator<Item = (Edge, Rect)> + '_ {
        self.drawn.iter().filter(move |d| d.pass == pass).map(|d| (d.edge, d.rect))
    }

    /// Whether the strip of `edge` of `list` was pressed since the last time it was asked: true once a press.
    pub(super) fn take(&mut self, list: Id, edge: Edge) -> bool {
        let before = self.pressed.len();
        self.pressed.retain(|p| *p != (list, edge));
        before != self.pressed.len()
    }

    /// The strip that is on top at `pos`.
    fn under(&self, ctx: &Context, pos: Pos2) -> Option<(Id, Edge)> {
        let layer = ctx.layer_id_at(pos)?;
        self.drawn.iter().find(|d| d.layer == layer && d.rect.contains(pos)).map(|d| (d.list, d.edge))
    }

    /// Whether `event` is the strip's own and egui is not to have it. A press on a strip is noted for its list.
    fn swallow(&mut self, ctx: &Context, event: &Event) -> bool {
        let Event::PointerButton { pos, button, pressed, .. } = event else { return false };
        if !*pressed {
            let mine = self.holding == Some(*button);
            if mine {
                self.holding = None;
            }
            return mine;
        }
        let Some(strip) = self.under(ctx, *pos) else { return false };
        if self.pressed.len() < MOST {
            self.pressed.push(strip);
        }
        self.holding = Some(*button);
        // A frame that scrolls the list by a page.
        ctx.request_repaint();
        true
    }
}

impl Plugin for StripPresses {
    fn debug_name(&self) -> &'static str {
        "menu scroll strips"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        // A strip that was not drawn in the last pass is gone with its menu: a press there is the window's again.
        let pass = ctx.cumulative_pass_nr();
        self.drawn.retain(|d| d.pass.saturating_add(1) >= pass);
        if self.drawn.is_empty() && self.holding.is_none() {
            return;
        }
        input.events.retain(|event| !self.swallow(ctx, event));
    }
}
