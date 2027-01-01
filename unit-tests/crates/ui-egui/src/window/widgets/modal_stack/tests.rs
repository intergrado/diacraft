use egui::{Area, Context, Event, Id, LayerId, Modal, Modifiers, Order, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

use super::*;
use crate::window::widgets::modal_place::{modal, modal_area};

const MIDDLE: Pos2 = pos2(400.0, 300.0);

/// One pass with what `draw` shows in it, the dialogs stacked at its end.
fn pass(ctx: &Context, events: Vec<Event>, mut draw: impl FnMut(&Context)) {
    let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), events, ..RawInput::default() };
    let mut output = ctx.run_ui(raw, |ui| {
        draw(ui.ctx());
        stack_dialogs(ui.ctx());
    });
    output.textures_delta.clear();
}

fn show(ctx: &Context, name: &'static str) {
    modal(ctx, Id::unique(name)).show(ctx, |ui| ui.label(name));
}

fn layer(name: &'static str) -> LayerId {
    Modal::default_area(Id::unique(name)).layer()
}

/// Whether `upper` stands over `lower`.
fn stands_over(ctx: &Context, upper: LayerId, lower: LayerId) -> bool {
    let order: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    order.iter().position(|l| *l == upper) > order.iter().position(|l| *l == lower)
}

/// A press and its release at the middle of the window.
fn tap() -> Vec<Event> {
    let button = |pressed| Event::PointerButton { pos: MIDDLE, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    vec![Event::PointerMoved(MIDDLE), button(true), button(false)]
}

#[test]
fn a_dialog_that_comes_up_stands_over_one_pressed_in_the_same_pass() {
    let ctx = Context::default();
    // The upper one was on the screen before, so its layer is under that of the lower one.
    pass(&ctx, Vec::new(), |ctx| show(ctx, "upper"));
    pass(&ctx, Vec::new(), |_| {});
    pass(&ctx, Vec::new(), |ctx| show(ctx, "lower"));
    pass(&ctx, Vec::new(), |ctx| show(ctx, "lower"));
    // The press on the lower one and the upper one's first pass come together.
    pass(&ctx, tap(), |ctx| {
        show(ctx, "lower");
        show(ctx, "upper");
    });
    pass(&ctx, Vec::new(), |ctx| {
        show(ctx, "lower");
        show(ctx, "upper");
    });
    assert!(stands_over(&ctx, layer("upper"), layer("lower")));
}

#[test]
fn a_dialog_that_comes_up_stands_over_one_made_after_it_in_the_frame() {
    let ctx = Context::default();
    pass(&ctx, Vec::new(), |ctx| show(ctx, "later_in_the_frame"));
    for _ in 0..2 {
        pass(&ctx, Vec::new(), |ctx| {
            show(ctx, "comes_up");
            show(ctx, "later_in_the_frame");
        });
    }
    assert!(stands_over(&ctx, layer("comes_up"), layer("later_in_the_frame")));
}

#[test]
fn dialogs_that_come_up_together_stand_in_the_order_they_are_made() {
    let ctx = Context::default();
    for _ in 0..2 {
        pass(&ctx, Vec::new(), |ctx| {
            show(ctx, "first");
            show(ctx, "second");
            show(ctx, "third");
        });
    }
    assert!(stands_over(&ctx, layer("second"), layer("first")));
    assert!(stands_over(&ctx, layer("third"), layer("second")));
}

#[test]
fn a_dialog_made_twice_in_a_pass_is_stacked_once() {
    let ctx = Context::default();
    for _ in 0..2 {
        pass(&ctx, Vec::new(), |ctx| {
            let area = modal_area(ctx, Id::unique("card"), egui::Align2::CENTER_CENTER, egui::Vec2::ZERO);
            modal(ctx, Id::unique("card")).area(area).show(ctx, |ui| ui.label("card"));
            show(ctx, "over");
        });
    }
    assert!(stands_over(&ctx, layer("over"), layer("card")));
}

#[test]
fn with_no_dialog_the_layers_keep_their_order() {
    let ctx = Context::default();
    let areas = [Id::unique("below"), Id::unique("above")];
    let draw = |ctx: &Context| {
        for id in areas {
            Area::new(id).order(Order::Foreground).fixed_pos(pos2(10.0, 10.0)).show(ctx, |ui| ui.label("area"));
        }
    };
    pass(&ctx, Vec::new(), draw);
    let before: Vec<LayerId> = ctx.memory(|m| m.layer_ids().collect());
    pass(&ctx, Vec::new(), |ctx| {
        draw(ctx);
        stack_dialogs(ctx);
        assert!(areas.iter().all(|id| ctx.memory(|m| m.areas().parent_layer(LayerId::new(Order::Foreground, *id))).is_none()));
    });
    assert_eq!(ctx.memory(|m| m.layer_ids().collect::<Vec<_>>()), before);
}
