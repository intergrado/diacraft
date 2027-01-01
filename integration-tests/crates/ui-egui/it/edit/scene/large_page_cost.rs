//! What the pointer's scene costs on a page of thousands of BPMN Tasks, and how far into the page a click finds the parts of a Task: a table printed for a person to read.

use std::time::{Duration, Instant};

use diacraft_testkit_base::cost::status_kib;
use diacraft_ui_egui::edit::scene::{Item, Scene};
use serde_json::json;

use crate::support::large_page::LargePage;

/// How often each time is taken; the least is printed, which other work on the machine disturbs least.
const TAKES: u32 = 5;

/// How far from a line a click still meets it at 100% zoom, in inches.
const REACH: f64 = 5.0 / 96.0;

/// The least time `work` takes in [`TAKES`] runs, and what it gave last.
fn least<T>(mut work: impl FnMut() -> T) -> (Duration, T) {
    let mut run = || {
        let started = Instant::now();
        let made = work();
        (started.elapsed(), made)
    };
    let mut best = run();
    for _ in 1..TAKES {
        let next = run();
        best = (best.0.min(next.0), next.1);
    }
    best
}

/// The bytes an item holds: itself and the lists of points it keeps.
fn held(item: &Item) -> usize {
    let points: usize = item.outline.iter().map(|path| path.capacity() * size_of::<(f64, f64)>() + size_of::<Vec<(f64, f64)>>()).sum();
    size_of::<Item>() + points + item.painted.capacity() + item.inks.capacity() * 2 + item.text_blocks.capacity() * size_of::<[(f64, f64); 4]>()
}

/// What a click on shape `at` picks, on its name for a Task: the shape, and with it selected the member under the pointer.
fn picked(scene: &Scene, made: &LargePage, at: usize) -> (Option<u32>, Option<u32>) {
    let p = if made.has_names() { made.name_at(at) } else { made.middle(at) };
    let top = scene.hit(p, REACH).map(|item| item.id);
    (top, top.and_then(|top| scene.hit_child(top, p, REACH)).map(|item| item.id))
}

/// What it takes to read a scene ahead to its end, `p` under the pointer: how many frames' shares, and the longest of them.
fn read_to_its_end(scene: &mut Scene, p: (f64, f64)) -> (usize, Duration) {
    let (mut shares, mut longest) = (0, Duration::ZERO);
    loop {
        let started = Instant::now();
        let whole = scene.read_for(p, Duration::from_millis(20));
        (shares, longest) = (shares + 1, longest.max(started.elapsed()));
        if whole {
            return (shares, longest);
        }
    }
}

/// One line of the table: what the scene of `made` costs, and the first shape and the first name of a Task that a click on it misses.
fn print_costs(what: &str, mut made: LargePage) {
    let begin = |made: &LargePage, before: Option<&Scene>| {
        Scene::begun(before, made.session.document().unwrap(), made.page, made.session.revision()).unwrap()
    };
    let rss = || status_kib("VmRSS").unwrap_or(0);
    let last = made.len() - 1;
    let before = rss();
    let mut kept = begin(&made, None);
    let (shares, longest) = read_to_its_end(&mut kept, made.middle(last));
    let grown = rss().saturating_sub(before);
    let (begun, _) = least(|| begin(&made, None));
    // The pick of the press that made the scene, which reads the shapes near it, and the picks after it.
    let first_pick = |_| {
        let scene = begin(&made, None);
        let started = Instant::now();
        picked(&scene, &made, last);
        started.elapsed()
    };
    let cold = (0..TAKES).map(first_pick).min().unwrap_or_default();
    let (warm, _) = least(|| picked(&kept, &made, last));
    let (no_pick, _) = least(|| kept.hit((0.1, 0.1), REACH).map(|item| item.id));
    let bytes: usize = kept.items.iter().chain(&kept.members).map(held).sum();
    let (tops, members) = (kept.items.len(), kept.members.len());
    let unread = begin(&made, None);
    let missed = (0..=last).find(|at| picked(&unread, &made, *at).0 != Some(made.shapes[*at]));
    let missed_name = (0..=last).find(|at| made.has_names() && picked(&unread, &made, *at).1 != Some(made.name_of(*at)));
    made.session.execute("shape.move", &json!({"ids": [made.shapes[7]], "dx": 0.125, "dy": 0, "page": made.page})).unwrap();
    let (moved, _) = least(|| read_to_its_end(&mut begin(&made, Some(&kept)), (0.0, 0.0)));
    let (ms, us) = (|t: Duration| t.as_secs_f64() * 1e3, |t: Duration| t.as_secs_f64() * 1e6);
    println!(
        "{} {what} | {tops} | {members} | {:.1} | {shares} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {missed:?} | {missed_name:?}",
        made.len(),
        ms(begun),
        ms(longest),
        ms(moved),
        us(cold),
        us(warm),
        us(no_pick),
        bytes as f64 / 1e6,
        grown as f64 / 1e3,
    );
}

#[test]
#[ignore = "timed: a table of what the scene of pages of up to 5,000 Tasks and 10,000 rectangles costs, for a person to read in a release build"]
fn timed_the_scene_of_a_page_of_thousands_of_shapes() {
    println!(
        "page | top-level read | members read | begin ms | shares | longest share ms | after a move ms | first pick us | pick us | pick nothing us | items MB | process MB | first shape missed | first name missed"
    );
    for tasks in [450, 1_700, 5_000] {
        print_costs("Tasks", LargePage::of_tasks(tasks));
    }
    for rectangles in [5_000, 10_000] {
        print_costs("rectangles", LargePage::of_rectangles(rectangles));
    }
}
