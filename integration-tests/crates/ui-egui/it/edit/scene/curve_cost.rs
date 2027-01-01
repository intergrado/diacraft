//! What the pointer's scene costs on a page of 5,000 shapes with curves and on pages of 2,000 groups: a table printed for a person to read.

use std::hint::black_box;
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_testkit::package::{cell, shape};
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

use crate::edit::scene::curved_shapes::{BACK, MOVE, Row, path};
use crate::files::fixture::{boxed, group, page_with, placed, write};
use crate::support::TempDir;

/// How often each time is taken; the least is printed, which other work on the machine disturbs least.
const TAKES: u32 = 5;
/// How far from a line a click still meets it at 100% zoom, in inches.
const REACH: f64 = 5.0 / 96.0;
const ARC: Row<'static> = ("ArcTo", &[("X", "0.8"), ("Y", "0"), ("A", "-0.3")]);
const DOME: Row<'static> = ("RelCubBezTo", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "1.333333333"), ("C", "1"), ("D", "1.333333333")]);

/// The place of the `n`th of 50 in a row.
fn place(n: u32) -> (f64, f64) {
    (1.5 * f64::from(n % 50), 2.0 * f64::from(n / 50))
}

/// `n` filled shapes of an arc and a cubic curve each.
fn curved(n: u32) -> String {
    (0..n)
        .map(|i| {
            let (x, y) = place(i);
            shape(i + 1, &[placed(x, y, 0.8, 0.5), path(true, &[MOVE, ARC, DOME, BACK])].concat())
        })
        .collect()
}

/// `n` groups of two boxes and a curve that stands far above them, each with the cells `cells`.
fn grouped(n: u32, cells: &str) -> String {
    (0..n)
        .map(|i| {
            let (x, y) = place(i);
            let first = 4 * i + 1;
            let curve = shape(first + 3, &[placed(0.1, 1.4, 0.8, 0.1), path(false, &[MOVE, ARC])].concat());
            let members = [boxed(first + 1, 0.0, 0.0, 0.5, 0.4), boxed(first + 2, 0.5, 0.0, 0.5, 0.4), curve].concat();
            group(first, &placed(x, y, 1.0, 0.5), cells, &members)
        })
        .collect()
}

/// The least time `work` takes in [`TAKES`] runs.
fn least(mut work: impl FnMut()) -> Duration {
    (0..TAKES)
        .map(|_| {
            let started = Instant::now();
            work();
            started.elapsed()
        })
        .min()
        .unwrap_or_default()
}

/// One line of the table for the page of `shapes`.
fn print_costs(what: &str, shapes: &str, on: (f64, f64)) {
    let dir = TempDir::new("curve-cost");
    let file = write(dir.path(), "cost.vsdx", &page_with(shapes));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let begin = || Scene::begun(None, doc, page, session.revision()).unwrap();
    let built = least(|| drop(Scene::build(doc, page, session.revision())));
    let (mut shares, mut longest, mut total) = (0, Duration::ZERO, Duration::ZERO);
    let mut read = begin();
    loop {
        let started = Instant::now();
        let whole = read.read_for(on, Duration::from_millis(20));
        let took = started.elapsed();
        (shares, longest, total) = (shares + 1, longest.max(took), total + took);
        if whole {
            break;
        }
    }
    let first = (0..TAKES)
        .map(|_| {
            let scene = begin();
            let started = Instant::now();
            let _ = scene.hit(on, REACH);
            started.elapsed()
        })
        .min()
        .unwrap_or_default();
    let warm = least(|| {
        black_box(read.hit(on, REACH).map(|item| item.id));
    });
    let nothing = least(|| {
        black_box(read.hit((-50.0, -50.0), REACH).map(|item| item.id));
    });
    let cold_nothing = {
        let scene = Scene::build(doc, page, session.revision()).unwrap();
        let started = Instant::now();
        let _ = scene.hit((-50.0, -50.0), REACH);
        started.elapsed()
    };
    let ms = |t: Duration| t.as_secs_f64() * 1e3;
    println!(
        "{what} | build {:.1} ms | read ahead {shares} shares, {:.1} ms, longest {:.1} ms | first pick {:.2} ms | pick {:.3} ms | pick nothing {:.3} ms | first pick of nothing after build {:.2} ms",
        ms(built),
        ms(total),
        ms(longest),
        ms(first),
        ms(warm),
        ms(nothing),
        ms(cold_nothing)
    );
}

#[test]
#[ignore = "timed: what the pointer's scene of a page of 5,000 curved shapes and of 2,000 groups costs, for a person to read"]
fn timed_the_scene_of_pages_of_curves_and_groups() {
    let last = place(4_999);
    print_costs("5,000 curved shapes", &curved(5_000), (last.0 + 0.4, last.1 + 0.3));
    let last = place(1_999);
    print_costs("2,000 groups", &grouped(2_000, ""), (last.0 + 0.25, last.1 + 0.2));
    print_costs("2,000 groups set to group only", &grouped(2_000, &cell("SelectMode", "0")), (last.0 + 0.25, last.1 + 0.2));
}
