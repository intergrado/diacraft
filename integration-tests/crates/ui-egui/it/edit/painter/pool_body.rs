//! The Format Painter carries the body of a pool with its look: a white source fills the pools it paints whole, and an open one leaves them open. The painter is run as a person runs it.

use diacraft_testkit::fixtures::landscape_session;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window_on, shape_ids};
use crate::support::{Rest, Window, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];
const WHITE: &str = "#ffffff";

/// What `shape.formatting` says of shape `id` now: whether its body is open, and its fill.
fn look(w: &mut Window, id: u32) -> (Value, Value) {
    let answer = w.state_mut().execute("shape.formatting", &json!({"ids": [id]})).unwrap();
    let shape = &answer["shapes"][0];
    (shape["open_body"].clone(), shape["fill"].clone())
}

/// The frame and the lane of a pool dropped at a height `y`.
fn pool(w: &mut Window, y: f64) -> [u32; 2] {
    let before = shape_ids(w);
    run_command(w, "shape.drop", json!({"master": "bpmn.pool", "x": 5.0, "y": y, "page": 1}));
    let new: Vec<u32> = shape_ids(w).into_iter().filter(|id| !before.contains(id)).collect();
    let parts: Vec<u32> = new.into_iter().filter(|id| look(w, *id).0.is_boolean()).collect();
    parts.try_into().unwrap()
}

/// The Format Painter from `source` onto `targets`.
fn paint(w: &mut Window, source: u32, targets: &[u32]) {
    w.state_mut().select(&[source]);
    w.rest();
    run_command(w, "format.painter", json!({"on": true}));
    run_command(w, "format.painter", json!({"to": targets}));
}

/// A white rectangle and a white pool paint a fresh pool whole, and a white pool paints a rectangle white.
#[test]
fn a_white_source_paints_a_pool_whole() {
    for theme in [None, Some("tidepool")] {
        let mut w = edit_window_on(landscape_session(), WIDE);
        if let Some(theme) = theme {
            run_command(&mut w, "theme.apply", json!({"theme": theme}));
        }
        drag_tile_to(&mut w, "Rectangle", 9.0, 7.0);
        let rectangle = shape_ids(&w)[0];
        run_command(&mut w, "shape.format", json!({"ids": [rectangle], "fill": WHITE, "page": 1}));
        let white = pool(&mut w, 5.0);
        paint(&mut w, rectangle, &white);
        for id in white {
            assert_eq!(look(&mut w, id), (json!(false), json!(WHITE)), "{theme:?}: from a rectangle, {id}");
        }
        let fresh = pool(&mut w, 2.5);
        paint(&mut w, white[0], &fresh);
        for id in fresh {
            assert_eq!(look(&mut w, id), (json!(false), json!(WHITE)), "{theme:?}: from a white pool, {id}");
        }
        drag_tile_to(&mut w, "Rectangle", 9.0, 2.0);
        let other = *shape_ids(&w).last().unwrap();
        paint(&mut w, white[1], &[other]);
        assert_eq!(look(&mut w, other).1, json!(WHITE), "{theme:?}: onto a rectangle");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A pool that nobody filled paints a pool open, one that was white too, and a rectangle takes the colour its heading has.
#[test]
fn an_open_pool_paints_a_pool_open() {
    for theme in [None, Some("tidepool")] {
        let mut w = edit_window_on(landscape_session(), WIDE);
        if let Some(theme) = theme {
            run_command(&mut w, "theme.apply", json!({"theme": theme}));
        }
        let source = pool(&mut w, 7.0);
        let fresh = pool(&mut w, 5.0);
        let white = pool(&mut w, 2.5);
        run_command(&mut w, "shape.format", json!({"ids": white, "fill": WHITE, "page": 1}));
        let shown = look(&mut w, source[0]).1;
        for target in [fresh, white] {
            paint(&mut w, source[0], &target);
            for id in target {
                assert_eq!(look(&mut w, id), (json!(true), shown.clone()), "{theme:?}: {id}");
            }
        }
        drag_tile_to(&mut w, "Rectangle", 9.0, 2.0);
        let rectangle = *shape_ids(&w).last().unwrap();
        paint(&mut w, source[0], &[rectangle]);
        assert_eq!(look(&mut w, rectangle).1, shown, "{theme:?}: onto a rectangle");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
