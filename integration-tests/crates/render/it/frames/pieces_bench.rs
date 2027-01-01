//! What a page taken apart costs, by hand: the page as it is drawn today, the page without some of its shapes, and those shapes in pieces. Then a layout that lays every line anew: each
//! box in a piece, all lines in one, and the lines once more as they were.
//! `[BENCH_THREADS=8] cargo test -p diacraft-render --release --test it pieces_bench -- --ignored --nocapture`.

use std::time::{Duration, Instant};

use diacraft_render::{Parallel, Part, Renderer, View, default_threads};
use kurbo::{Affine, Rect};

use crate::frames::frame::frame_time::diagram_on;

/// The least time of ten runs of `draw`, after one that lays the text out.
fn least(mut draw: impl FnMut()) -> Duration {
    draw();
    let mut one = || {
        let began = Instant::now();
        draw();
        began.elapsed()
    };
    (0..10).map(|_| one()).min().unwrap_or_default()
}

/// A page of 60 by 40 inches, seen whole.
fn view() -> View {
    View { to_px: Affine::new([30.0, 0.0, 0.0, -30.0, 0.0, 1200.0]), width: 1800, height: 1200 }
}

fn renderer(threads: usize) -> Renderer {
    let mut renderer = Renderer::new();
    renderer.set_parallel(Parallel::with_threads(threads));
    renderer.set_paper(None);
    renderer
}

/// The three pictures of a layout of `columns` by `rows` boxes that lays all their lines anew.
fn boxes_with_lines(columns: u32, rows: u32, threads: usize) {
    let (doc, view, within) = (diagram_on(columns, rows, false, 60.0, 40.0), view(), Rect::new(0.0, 0.0, 1800.0, 1200.0));
    // A line of the page is an instance of master 2.
    let (lines, boxes): (Vec<_>, Vec<_>) = doc.page(1).unwrap().shapes.iter().partition(|shape| shape.master == Some(2));
    let ids = |shapes: &[&std::sync::Arc<diacraft_doc::Shape>]| shapes.iter().map(|shape| shape.id).collect::<Vec<u32>>();
    let (lines, boxes) = (ids(&lines), ids(&boxes));
    let as_they_were = [Part { group: None, shapes: lines.clone(), within }];
    let parts: Vec<Part> = boxes.iter().map(|id| Part { group: None, shapes: vec![*id], within }).chain(as_they_were.clone()).collect();
    let all: Vec<u32> = boxes.iter().chain(&lines).copied().collect();
    let mut renderer = renderer(threads);
    let before = least(|| drop(renderer.render_pieces(&doc, 1, &view, &as_they_were, 8_192)));
    let sheet = least(|| drop(renderer.render_pieces(&doc, 1, &view, &parts, 8_192)));
    let ground = least(|| drop(renderer.render_without(&doc, 1, &view, &all)));
    let together = before + sheet + ground;
    eprintln!(
        "PIECES BENCH: {} boxes and {} lines laid anew, {threads} threads: the lines as they were {before:?}, the pieces {sheet:?}, the page without them {ground:?}, together {together:?}",
        boxes.len(),
        lines.len()
    );
}

#[test]
#[ignore = "a timing, run by hand"]
fn pieces_bench() {
    let threads = std::env::var("BENCH_THREADS").ok().and_then(|n| n.parse().ok()).unwrap_or_else(default_threads);
    // Pages of 50, 200, 1,000 and 5,000 shapes, half of them connectors.
    for (columns, rows, moved) in [(5, 5, 25), (10, 10, 100), (25, 20, 500), (50, 50, 500)] {
        let doc = diagram_on(columns, rows, false, 60.0, 40.0);
        let shapes: Vec<u32> = doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let ids = &shapes[..shapes.len().min(moved)];
        let view = view();
        let within = Rect::new(0.0, 0.0, 1800.0, 1200.0);
        let parts: Vec<Part> = ids.iter().map(|id| Part { group: None, shapes: vec![*id], within }).collect();
        let mut renderer = renderer(threads);
        let today = least(|| drop(renderer.render(&doc, 1, &view)));
        let ground = least(|| drop(renderer.render_without(&doc, 1, &view, ids)));
        let sheet = least(|| drop(renderer.render_pieces(&doc, 1, &view, &parts, 8_192)));
        eprintln!(
            "PIECES BENCH: {} shapes on the page, {} in pieces, {threads} threads: the page {today:?}, the page without them {ground:?}, the pieces {sheet:?}",
            shapes.len(),
            parts.len()
        );
    }
    // A drag: so many boxes in one piece, and nothing else.
    for (columns, rows) in [(6, 5), (10, 10), (20, 10), (25, 20)] {
        let (doc, view, within) = (diagram_on(columns, rows, false, 60.0, 40.0), view(), Rect::new(0.0, 0.0, 1800.0, 1200.0));
        let shapes: Vec<u32> = doc.page(1).unwrap().shapes.iter().filter(|shape| shape.master == Some(1)).map(|shape| shape.id).collect();
        let part = [Part { group: None, shapes, within }];
        let mut renderer = renderer(threads);
        let copy = least(|| drop(renderer.render_pieces(&doc, 1, &view, &part, 8_192)));
        eprintln!("PIECES BENCH: {} boxes in a drag, one piece: {copy:?}", part[0].shapes.len());
    }
    // 45, 60, 95, 114 and 190 shapes that change.
    for (columns, rows) in [(5, 5), (8, 4), (10, 5), (10, 6), (10, 10)] {
        boxes_with_lines(columns, rows, threads);
    }
}
