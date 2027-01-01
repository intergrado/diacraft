//! The raw input of a frame: whose each finger is, what the gesture is, and the events egui is left with.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use egui::{Context, Event, Order, PointerButton, Pos2, TouchPhase};

use super::fingers::{Gesture, Under};
use super::mouse::Drag;
use super::{Act, MOST_FINGERS, Target};
use crate::app::DiacraftApp;
use crate::edit::{TapDo, Tool};

impl DiacraftApp {
    /// A flag set while lifting the finger that is down will open a text for typing. A host that has to raise a phone's keyboard from inside the touch itself,
    /// the browser, reads it there; the window clears it as soon as the finger moves, a second one comes, it has rested longer than a tap, or a finger touches
    /// something else while no text is open for typing.
    pub fn touch_keyboard_flag(&self) -> Arc<AtomicBool> {
        self.ui.touch.keyboard_flag()
    }

    /// Takes the fingers out of a frame's input before egui reads it, and gives the frame the pointer events that stand for them. A frame with no finger in it
    /// and none down is left as it is.
    pub(crate) fn touch_input(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        // What waited for the drawing area of a frame that did not draw it is dropped, so that nothing waits for ever.
        let drawn = self.ui.touch.canvas.is_some_and(|(_, pass)| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1);
        if !drawn {
            self.ui.touch.acts.clear();
        }
        let lost_window = events.iter().any(|e| matches!(e, Event::WindowFocused(false)));
        let mine_before = !self.ui.touch.mine.is_empty();
        let egui_held = !self.ui.touch.theirs.is_empty();
        // Where each touch event of the frame is, and whether its finger is egui's, in the events' order.
        let mut touches = Vec::new();
        for event in events.iter() {
            if let Event::Touch { id, phase, pos, .. } = event {
                let was_egui = self.ui.touch.theirs.contains(&id.0);
                self.touch_event(ctx, id.0, *phase, *pos);
                let egui = if *phase == TouchPhase::Start { self.ui.touch.theirs.contains(&id.0) } else { was_egui };
                touches.push((*pos, egui));
            }
        }
        if lost_window && self.ui.touch.fingers.any() {
            let mut out = Vec::new();
            self.ui.touch.fingers.abandon(&mut out);
            self.touch_gestures(ctx, &out);
        }
        if mine_before || !self.ui.touch.mine.is_empty() {
            self.strip_fingers(events, egui_held, &touches);
        } else if touches.is_empty() && events.iter().any(is_pointer) {
            // A real mouse or a pen that the system sends as one has been used.
            self.ui.touch.in_use = false;
        }
        if let Some(frame) = self.ui.touch.mouse.pop_front() {
            events.extend(frame);
        }
        if self.ui.touch.pending() {
            ctx.request_repaint();
        }
    }

    /// Takes the events of the window's own fingers, and the pointer events the system made of them, out of `events`. The system's pointer follows one finger at
    /// a time: its events are egui's while that finger is. `egui_held` says whether that finger was egui's as the frame began, and `touches` whose each touch event
    /// is; a press, and the move before it, is of the finger that came down where it is. (The desktop gives a finger's touch event before its pointer events, the
    /// browser after them.)
    fn strip_fingers(&mut self, events: &mut Vec<Event>, egui_held: bool, touches: &[(Pos2, bool)]) {
        let owner_at = |at: Pos2| touches.iter().find(|(pos, _)| *pos == at).map(|(_, egui)| *egui);
        let mut in_order = touches.iter();
        let mut pointer_is_egui = egui_held;
        events.retain(|event| match event {
            Event::Touch { .. } => in_order.next().is_some_and(|(_, egui)| *egui),
            Event::PointerMoved(at) => owner_at(*at).unwrap_or(pointer_is_egui),
            Event::PointerButton { pos, pressed: true, .. } => {
                pointer_is_egui = owner_at(*pos).unwrap_or(pointer_is_egui);
                pointer_is_egui
            }
            Event::PointerButton { .. } | Event::PointerGone => pointer_is_egui,
            _ => true,
        });
        // The ids of fingers that were lifted or lost are forgotten.
        if !self.ui.touch.fingers.any() {
            self.ui.touch.mine.clear();
        }
    }

    /// Whether a shape's text is open to be typed into: a reading view is not.
    fn typing_a_text(&self) -> bool {
        self.ui.edit.editing_text() && !self.reviewing()
    }

    /// A finger at rest longer than a tap opens the menu when it is lifted and no text: the flag is taken away then, in a frame asked for at that
    /// moment. Called while the frame is drawn: egui forgets a delayed frame asked for before its pass begins, as the raw input is read.
    pub(crate) fn keyboard_while_resting(&mut self, ctx: &Context) {
        if !self.ui.touch.keyboard_wanted() || self.ui.touch.fingers.resting().is_none() {
            return;
        }
        match self.ui.touch.fingers.tap_left(self.clock.now()) {
            // Just past the end of the tap's time, which is the last moment of a tap.
            Some(left) => ctx.request_repaint_after(left.saturating_add(Duration::from_millis(1))),
            None => self.ui.touch.set_keyboard(false),
        }
    }

    /// One touch event of the frame.
    fn touch_event(&mut self, ctx: &Context, id: u64, phase: TouchPhase, pos: Pos2) {
        let mut out = Vec::new();
        let now = self.clock.now();
        match phase {
            TouchPhase::Start => self.touch_start(ctx, id, pos, &mut out),
            _ if self.ui.touch.theirs.contains(&id) => {
                if matches!(phase, TouchPhase::End | TouchPhase::Cancel) {
                    self.ui.touch.theirs.retain(|other| *other != id);
                }
            }
            TouchPhase::Move => self.ui.touch.fingers.moved(id, pos, &mut out),
            TouchPhase::End => self.ui.touch.fingers.ended(id, pos, now, &mut out),
            TouchPhase::Cancel => self.ui.touch.fingers.lost(id, &mut out),
        }
        self.touch_gestures(ctx, &out);
    }

    /// A finger comes down: it is egui's if it lands on something of egui's, the window's if it lands on the drawing or a master.
    fn touch_start(&mut self, ctx: &Context, id: u64, pos: Pos2, out: &mut Vec<Gesture>) {
        let touch = &mut self.ui.touch;
        // Lost fingers leave nothing behind.
        touch.theirs.retain(|other| *other != id);
        if !touch.fingers.any() {
            touch.mine.clear();
        }
        if !self.ui.touch.fingers.any() && self.ui.touch.theirs.is_empty() {
            self.bring_the_touched_to_the_front(ctx, pos);
        }
        let target = self.touch_target(ctx, pos);
        let touch = &self.ui.touch;
        let theirs_down = !touch.theirs.is_empty();
        let mine_down = touch.fingers.any();
        if theirs_down || !mine_down && target.is_none() {
            // A finger on a button or a menu opens no text; a text that is open for typing keeps its keyboard.
            if !self.typing_a_text() {
                self.ui.touch.set_keyboard(false);
            }
            if self.ui.touch.theirs.len() < MOST_FINGERS {
                self.ui.touch.theirs.push(id);
            }
            return;
        }
        if self.ui.touch.mine.len() < MOST_FINGERS {
            self.ui.touch.mine.push(id);
        }
        let under = match &target {
            Some(Target::Tile(_)) => Under::Master,
            Some(Target::Canvas) if self.finger_rests_on_a_shape(pos) => Under::Shape,
            _ => Under::Nothing,
        };
        if mine_down {
            self.ui.touch.set_keyboard(false);
        } else {
            self.ui.touch.in_use = true;
            self.ui.touch.target = target;
            let opens = self.lift_opens_text(pos);
            self.ui.touch.set_keyboard(opens);
        }
        self.ui.touch.fingers.start(id, pos, self.clock.now(), under, out);
    }

    /// Where a finger at `pos` lands: a master's tile, the bare drawing area, or neither.
    fn touch_target(&self, ctx: &Context, pos: Pos2) -> Option<Target> {
        if self.presenting() || self.is_modal_open() || self.ui.backstage.is_some() {
            return None;
        }
        let pass = ctx.cumulative_pass_nr();
        let layer = ctx.layer_id_at(pos);
        let touch = &self.ui.touch;
        let fresh = |drawn: u64| pass.saturating_sub(drawn) <= 1;
        if fresh(touch.tiles_pass)
            && let Some(hit) = touch.tiles.iter().find(|t| t.rect.contains(pos) && layer.is_none_or(|l| l == t.layer || l.order == Order::Background))
        {
            return Some(Target::Tile(hit.key.clone()));
        }
        let (area, drawn) = touch.canvas?;
        let bare = fresh(drawn)
            && area.contains(pos)
            && layer.is_none_or(|l| l.order == Order::Background)
            && !self.auto_in_flyout(pos)
            && !self.ui.panes.covers(pos);
        bare.then_some(Target::Canvas)
    }

    /// Whether the finger at `pos` rests on a shape, with the Pointer Tool: another finger's tap then adds to the selection.
    fn finger_rests_on_a_shape(&mut self, pos: Pos2) -> bool {
        if self.ui.edit.tool != Tool::Pointer || self.ui.edit.painter.is_some() {
            return false;
        }
        let Some(cx) = self.current_page().and_then(|page| self.cx_of(page)) else { return false };
        self.finger_hit(&cx, pos).is_some()
    }

    /// Whether lifting a finger put down at `pos` would open a text for typing.
    fn lift_opens_text(&mut self, pos: Pos2) -> bool {
        if self.ui.touch.target != Some(Target::Canvas) {
            return false;
        }
        if matches!(self.ui.edit.tool, Tool::Text | Tool::VerticalText) {
            return true;
        }
        let Some(cx) = self.current_page().and_then(|page| self.cx_of(page)) else { return false };
        matches!(self.finger_tap(&cx, pos), TapDo::Text(_))
    }

    /// What each gesture means.
    fn touch_gestures(&mut self, ctx: &Context, gestures: &[Gesture]) {
        for gesture in gestures {
            match *gesture {
                Gesture::DragStart { start, at } => self.drag_start(ctx, start, at),
                Gesture::DragMove { at } => self.drag_move(at),
                Gesture::DragEnd { at } => self.drag_end(at),
                Gesture::DragOff => self.drag_off(),
                Gesture::Tap { at } => match self.ui.touch.target.clone() {
                    Some(Target::Tile(key)) => self.ui.touch.act(Act::AddAtMiddle(key)),
                    _ => self.ui.touch.act(Act::Tap(at)),
                },
                Gesture::Hold { at } => match self.ui.touch.target {
                    Some(Target::Tile(_)) => self.ui.touch.click(at, PointerButton::Secondary),
                    _ => self.ui.touch.act(Act::Hold(at)),
                },
                Gesture::HeldTap { held, at } => self.held_tap(ctx, held, at),
                Gesture::Pinch { from, to, factor } => {
                    self.ui.touch.set_keyboard(false);
                    egui::Popup::close_all(ctx);
                    self.ui.touch.act(Act::Pinch { from, to, factor });
                }
            }
        }
    }

    /// The one finger has gone past the slop: a drag of a thing, a move of the page, a master taken out or a list scrolled.
    fn drag_start(&mut self, ctx: &Context, start: Pos2, at: Pos2) {
        self.ui.touch.set_keyboard(false);
        let drag = match self.ui.touch.target.clone() {
            // Across the list takes the master out, along it scrolls.
            Some(Target::Tile(_)) if (at.x - start.x).abs() >= (at.y - start.y).abs() => self.mouse_drag(start, at, start),
            Some(Target::Tile(_)) => {
                let offset = self.ui.touch.gallery_offset;
                self.ui.touch.act(Act::ScrollTiles(offset + (start.y - at.y)));
                Drag::Scroll { start: start.y, offset }
            }
            _ => {
                egui::Popup::close_all(ctx);
                let grab = self.current_page().and_then(|page| self.cx_of(page)).and_then(|cx| self.finger_grab(&cx, start));
                match grab {
                    Some(press) => self.mouse_drag(start, at, press),
                    None => {
                        self.ui.touch.act(Act::Pan(at - start));
                        Drag::Pan { last: at }
                    }
                }
            }
        };
        self.ui.touch.drag = Some(drag);
    }

    /// The primary button goes down at `press`, which stands for where the finger came down, and the pointer goes on as the finger does.
    fn mouse_drag(&mut self, start: Pos2, at: Pos2, press: Pos2) -> Drag {
        let offset = press - start;
        self.ui.touch.press(press, PointerButton::Primary);
        self.ui.touch.move_to(at + offset);
        Drag::Mouse { offset, at: at + offset }
    }

    fn drag_move(&mut self, at: Pos2) {
        let Some(drag) = self.ui.touch.drag else { return };
        self.ui.touch.drag = Some(match drag {
            Drag::Pan { last } => {
                self.ui.touch.act(Act::Pan(at - last));
                Drag::Pan { last: at }
            }
            Drag::Mouse { offset, .. } => {
                self.ui.touch.move_to(at + offset);
                Drag::Mouse { offset, at: at + offset }
            }
            Drag::Scroll { start, offset } => {
                self.ui.touch.act(Act::ScrollTiles(offset + (start - at.y)));
                drag
            }
        });
    }

    fn drag_end(&mut self, at: Pos2) {
        self.drag_move(at);
        if let Some(Drag::Mouse { at, .. }) = self.ui.touch.drag.take() {
            self.ui.touch.release(at, PointerButton::Primary);
        }
    }

    /// The drag under way is called off as Escape calls it off.
    fn drag_off(&mut self) {
        if let Some(Drag::Mouse { at, .. }) = self.ui.touch.drag.take() {
            self.ui.edit.call_off_drag();
            self.ui.touch.let_go(at);
        }
    }

    /// A finger tapped while another rested: a drop from the master under the resting one, or a shape added to the selection.
    fn held_tap(&mut self, ctx: &Context, held: Pos2, at: Pos2) {
        if self.touch_target(ctx, at) != Some(Target::Canvas) {
            return;
        }
        match self.ui.touch.target.clone() {
            Some(Target::Tile(key)) => {
                self.ui.touch.act(Act::DropAt { key, at });
                self.ui.touch.fingers.use_resting();
            }
            _ => {
                let Some(cx) = self.current_page().and_then(|page| self.cx_of(page)) else { return };
                if self.finger_hit(&cx, at).is_some() {
                    self.ui.touch.act(Act::HeldTap { held, at });
                    self.ui.touch.fingers.use_resting();
                }
            }
        }
    }
}

fn is_pointer(event: &Event) -> bool {
    matches!(event, Event::PointerMoved(_) | Event::PointerButton { .. })
}
