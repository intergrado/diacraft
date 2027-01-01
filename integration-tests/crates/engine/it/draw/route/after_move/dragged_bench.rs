//! What the routes of a drag cost, by hand: which connectors a drag touches, and the routes that the release would give the ones it pulls, as the window asks for them while the pointer moves.

use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::draw::{dragged_connectors, dragged_paths};
use serde_json::{Value, json};

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The least time of ten runs of `work`.
fn least(mut work: impl FnMut()) -> Duration {
    let mut one = || {
        let began = Instant::now();
        work();
        began.elapsed()
    };
    (0..10).map(|_| one()).min().unwrap_or_default()
}

/// Three rows of `count` boxes, each of the middle row joined to the one above it and the one below it: the middle row is dragged.
#[test]
#[ignore = "a timing, run by hand"]
fn dragged_bench() {
    for count in [1_u32, 30, 100] {
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        s.execute("page.size", &json!({"page": 1, "width": 2.0 * f64::from(count) + 4.0, "height": 12.0})).unwrap();
        let mut row = |y: f64| -> Vec<u32> {
            let corners = |at: u32| [[2.0 * f64::from(at) + 1.0, y], [2.0 * f64::from(at) + 2.0, y + 1.0]];
            (0..count).map(|at| id_of(&s.execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": corners(at)})).unwrap())).collect()
        };
        let (above, middle, below) = (row(9.0), row(5.0), row(1.0));
        for (from, to) in middle.iter().zip(&above).chain(middle.iter().zip(&below)) {
            s.execute("connector.add", &json!({"page": 1, "from": {"id": from}, "to": {"id": to}})).unwrap();
        }
        let doc = s.document().unwrap();
        let touched = least(|| drop(dragged_connectors(doc, 1, &middle)));
        let pulled: Vec<u32> = dragged_connectors(doc, 1, &middle).pulled.iter().map(|(id, _)| *id).collect();
        let routes = least(|| drop(dragged_paths(doc, 1, &middle, (0.7, 0.4), &pulled)));
        eprintln!("DRAGGED BENCH: {count} boxes dragged, {} connectors pulled: found in {touched:?}, laid in {routes:?}", pulled.len());
        assert_eq!(dragged_paths(doc, 1, &middle, (0.7, 0.4), &pulled).len(), pulled.len());
    }
}
