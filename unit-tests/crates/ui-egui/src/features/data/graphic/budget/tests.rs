use diacraft_engine::Session;
use diacraft_engine::draw::data_graphic;
use egui::{Context, RawInput};
use serde_json::json;

use super::super::{GraphicTile, ItemType};
use super::PICTURES_A_FRAME;
use crate::{DiacraftApp, work};

/// One frame that asks for the designs' pictures at no pixels, at which none can be drawn → how many it tried to draw.
fn tried(ctx: &Context, app: &mut DiacraftApp) -> usize {
    work::reset();
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let _ = app.data_graphic_pictures(ui.ctx(), (0, 0));
    });
    out.textures_delta.clear();
    work::work().tile_pictures_made
}

#[test]
fn a_design_that_could_not_be_drawn_is_tried_again_only_when_the_drawing_changes() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).unwrap();
    let ctx = Context::default();
    let designs = data_graphic::designs().iter().filter(|d| d.follows.is_none()).count();
    let frames = designs.div_ceil(PICTURES_A_FRAME) + 1;
    assert_eq!((0..frames).map(|_| tried(&ctx, &mut app)).sum::<usize>(), designs, "each design is tried once");
    assert_eq!(tried(&ctx, &mut app), 0, "and not in the frames after");
    assert!(!app.data_graphic_pictures_waiting(&ctx), "none waits for a later frame, so none asks for one");
    app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    assert_eq!(tried(&ctx, &mut app), PICTURES_A_FRAME, "after an edit they are tried again, a few in a frame");
}

/// The gallery's tiles of another width are let go, whether they show a design, a style or a data graphic of the drawing: a zoom or a screen of another scale leaves one set.
#[test]
fn gallery_pictures_of_another_width_are_let_go() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).unwrap();
    let ctx = Context::default();
    let designs = data_graphic::designs().iter().filter(|d| d.follows.is_none()).count();
    let graphic = GraphicTile { name: "Mine".to_owned(), hidden: false, json: json!(null), sampled: json!(null), samples: Vec::new() };
    let frame = |app: &mut DiacraftApp, width: u32| {
        let mut out = ctx.run_ui(RawInput::default(), |ui| {
            let _ = app.data_graphic_pictures(ui.ctx(), (width, width));
            let _ = app.data_graphic_style_made(ui.ctx(), ItemType::ColorByValue, "", width);
            let _ = app.data_graphic_graphic_made(ui.ctx(), &graphic, width);
        });
        out.textures_delta.clear();
    };
    for _ in 0..designs.div_ceil(PICTURES_A_FRAME) + 2 {
        frame(&mut app, 60);
    }
    let kept = app.ui.data_graphics.pictures_kept();
    assert!(kept > 0, "designs are drawn");
    let (styles, graphics) = (app.ui.data_graphics.styles.len(), app.ui.data_graphics.graphics.len());
    assert_eq!((styles, graphics), (1, 1));
    for _ in 0..designs.div_ceil(PICTURES_A_FRAME) + 2 {
        frame(&mut app, 90);
    }
    assert_eq!(app.ui.data_graphics.pictures_kept(), kept, "one set of pictures is kept");
    assert_eq!((app.ui.data_graphics.styles.len(), app.ui.data_graphics.graphics.len()), (1, 1), "one tile of each is kept");
}
