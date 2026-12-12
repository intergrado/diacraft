//! Resizing the paper by a Ctrl drag. The page and all its shapes stay untouched until release.

use diacraft_engine::draw::{MAX_PAGE_INCHES, MIN_PAGE_INCHES};
use egui::{Color32, Context, CursorIcon, Id, Key, PointerButton, Pos2, Rect, Response, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::edit::{Tool, held_keys};
use crate::theme::{self, Tokens, size};

use super::view::View;

const EDGE_REACH: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Near,
    Far,
}

#[derive(Clone, Copy)]
struct Edges {
    x: Option<Side>,
    y: Option<Side>,
}

impl Edges {
    fn at(page: Rect, at: Pos2) -> Option<Self> {
        if !page.is_finite() || !page.expand(EDGE_REACH).contains(at) {
            return None;
        }
        let edge = |at: f32, near: f32, far: f32| {
            let (a, b) = ((at - near).abs(), (at - far).abs());
            (a.min(b) <= EDGE_REACH).then_some(if a <= b { Side::Near } else { Side::Far })
        };
        // Y is up in paper coordinates: the near edge is the bottom rather than the top.
        let result = Self { x: edge(at.x, page.left(), page.right()), y: edge(at.y, page.bottom(), page.top()) };
        (result.x.is_some() || result.y.is_some()).then_some(result)
    }

    fn cursor(self) -> CursorIcon {
        match (self.x, self.y) {
            (Some(x), Some(y)) if x == y => CursorIcon::ResizeNeSw,
            (Some(_), Some(_)) => CursorIcon::ResizeNwSe,
            (Some(_), None) => CursorIcon::ResizeHorizontal,
            _ => CursorIcon::ResizeVertical,
        }
    }

    fn changed(self, before: (f64, f64), delta: (f64, f64)) -> Dimensions {
        let one = |old: f64, change: f64, side| match side {
            Some(Side::Near) => {
                let size = (old - change).clamp(MIN_PAGE_INCHES, MAX_PAGE_INCHES);
                (old - size, size)
            }
            Some(Side::Far) => (0.0, (old + change).clamp(MIN_PAGE_INCHES, MAX_PAGE_INCHES)),
            None => (0.0, old),
        };
        let (x, w) = one(before.0, delta.0, self.x);
        let (y, h) = one(before.1, delta.1, self.y);
        Dimensions { origin: (x, y), size: (w, h) }
    }
}

#[derive(Clone, Copy)]
struct Dimensions {
    origin: (f64, f64),
    size: (f64, f64),
}

#[derive(Clone, Copy)]
struct Gesture {
    drawing: u64,
    revision: u64,
    page: u32,
    edges: Edges,
    // Use this view through the drag, so a change of window or paint does not change the paper delta.
    view: View,
    area: Rect,
    initial: (f64, f64),
    start: (f64, f64),
    last: Pos2,
    cancelled: bool,
}

impl Gesture {
    fn dimensions(self) -> Dimensions {
        let at = self.view.to_page(self.area, self.last);
        self.edges.changed(self.initial, (at.0 - self.start.0, at.1 - self.start.1))
    }

    fn preview(self, draft: Dimensions) -> Preview {
        let (x, y) = draft.origin;
        let (w, h) = draft.size;
        let top_left = self.view.to_screen(self.area, (x, y + h));
        let bottom_right = self.view.to_screen(self.area, (x + w, y));
        Preview { rect: Rect::from_min_max(top_left, bottom_right), size: draft.size }
    }
}

pub(super) struct Preview {
    rect: Rect,
    size: (f64, f64),
}

#[derive(Default)]
pub(super) struct Input {
    pub captured: bool,
    pub committed: bool,
    pub cursor: Option<CursorIcon>,
    pub preview: Option<Preview>,
}

fn drag_id() -> Id {
    Id::unique("page_edge_resize")
}

pub(super) fn active(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp::<Gesture>(drag_id()).is_some())
}

impl DiacraftApp {
    pub(super) fn resize_page_input(&mut self, response: &Response, page: u32, area: Rect, size: (f64, f64), view: &mut View) -> Input {
        let ctx = &response.ctx;
        let key = drag_id();
        let (pointer, mods, pressed, released, down, escape, lost_focus) = ctx.input(|i| {
            (
                i.pointer.latest_pos().filter(|p| p.x.is_finite() && p.y.is_finite()),
                held_keys(i),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
                i.key_pressed(Key::Escape),
                i.events.iter().any(|event| matches!(event, egui::Event::WindowFocused(false))),
            )
        });
        if let Some(mut gesture) = ctx.data(|d| d.get_temp::<Gesture>(key)) {
            if let Some(pointer) = pointer {
                gesture.last = pointer;
            }
            gesture.cancelled |= escape
                || self.is_modal_open()
                || gesture.drawing != self.ui.generation
                || gesture.revision != self.session().revision()
                || gesture.page != page;
            let mut answer = Input { captured: true, ..Default::default() };
            if lost_focus || released || !down {
                ctx.data_mut(|d| d.remove::<Gesture>(key));
                // A focus or pointer capture loss is a cancellation, not a deliberate release.
                if released && !lost_focus && !gesture.cancelled {
                    let draft = gesture.dimensions();
                    if draft.size != gesture.initial {
                        let (origin_x, origin_y) = draft.origin;
                        let (width, height) = draft.size;
                        let params = json!({
                            "commands": [
                                {"command": "page.auto_size", "params": {"page": page, "on": false}},
                                {"command": "page.size", "params": {"page": page, "width": width, "height": height, "origin_x": origin_x, "origin_y": origin_y}}
                            ],
                            "label": "Resize page",
                        });
                        match self.execute("command.batch", &params) {
                            Ok(_) => {
                                // The paper's new origin and all carried content stay under the pointer's old view.
                                view.center.0 -= origin_x;
                                view.center.1 -= origin_y;
                                view.fitted = false;
                                answer.committed = true;
                            }
                            Err(why) => self.set_notice(&diacraft_engine::shown(&why.to_string(), 300)),
                        }
                    }
                }
            } else {
                if !gesture.cancelled {
                    answer.cursor = Some(gesture.edges.cursor());
                    answer.preview = Some(gesture.preview(gesture.dimensions()));
                }
                ctx.data_mut(|d| d.insert_temp(key, gesture));
            }
            return answer;
        }

        let can_resize = (mods.command || mods.ctrl)
            && !mods.shift
            && !mods.alt
            && !lost_focus
            && !self.is_modal_open()
            && !self.ui.edit.dragging()
            && self.tool() == Tool::Pointer
            && response.hovered();
        let Some(at) = pointer.filter(|_| can_resize) else { return Input::default() };
        let Some(edges) = Edges::at(view.page_rect(area, size), at) else { return Input::default() };
        if pressed {
            let gesture = Gesture {
                drawing: self.ui.generation,
                revision: self.session().revision(),
                page,
                edges,
                view: *view,
                area,
                initial: size,
                start: view.to_page(area, at),
                last: at,
                cancelled: false,
            };
            ctx.data_mut(|d| d.insert_temp(key, gesture));
        }
        Input { captured: pressed, cursor: Some(edges.cursor()), ..Default::default() }
    }

    pub(super) fn paint_page_resize(&mut self, ui: &Ui, area: Rect, t: &Tokens, draft: Preview) {
        let painter = ui.painter_at(area);
        painter.rect_filled(draft.rect, 0.0, t.accent.gamma_multiply(0.06));
        painter.rect_stroke(draft.rect, 0.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        let (width, height) = draft.size;
        let label = painter.layout_no_wrap(format!("{width:.2} × {height:.2} in"), theme::font(size::LABEL), t.accent_text);
        let bounds = label.size() + vec2(12.0, 6.0);
        let x = draft.rect.right().min(area.right() - bounds.x).max(area.left());
        let y = (draft.rect.top() - bounds.y - 5.0).clamp(area.top(), (area.bottom() - bounds.y).max(area.top()));
        let box_rect = Rect::from_min_size(pos2(x, y), bounds);
        painter.rect_filled(box_rect, 3.0, t.accent);
        painter.galley(box_rect.min + vec2(6.0, 3.0), label, Color32::PLACEHOLDER);
        self.note("canvas.resizePage", box_rect, true);
    }
}
