//! The look of a handle that a lock holds (`docs/commands/shapes.md`): a thin line from
//! the lower left to the upper right through each sizing handle a size lock holds, in the grey of the handle's edge, and through the end of a
//! line that `LockBegin`, `LockEnd` or `LockWidth` holds. The handles keep their size, their place and what they do; a shape with no lock is
//! painted as before.

use diacraft_ui_egui::theme::{Tokens, select};
use egui::{Pos2, Shape};
use serde_json::json;

use crate::edit::draw::lock_ghost::{drop_at, execute, protect, resize_to, select as select_ids, window};
use crate::edit::select_look::selection_look::{handles, painted};
use crate::edit::text::editing::at;
use crate::support::Window;

/// The eight handles of a box 2 by 1 inches with its middle at (4, 5): their name and their place on the page.
const HANDLE_POINTS: [(&str, (f64, f64)); 8] = [
    ("n", (4.0, 5.5)),
    ("s", (4.0, 4.5)),
    ("e", (5.0, 5.0)),
    ("w", (3.0, 5.0)),
    ("ne", (5.0, 5.5)),
    ("nw", (3.0, 5.5)),
    ("se", (5.0, 4.5)),
    ("sw", (3.0, 4.5)),
];

/// The thin diagonal lines of the handle grey the last frame painted, from the lower left to the upper right: the mark of a handle a lock holds
/// (the rotation handle's stem is upright and is not one).
fn bars(w: &Window) -> Vec<[Pos2; 2]> {
    let t = Tokens::light();
    painted(w)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::LineSegment { points, stroke }
                if stroke.color == t.select_box
                    && (stroke.width - select::BOX_LINE).abs() < 1e-3
                    && (points[0].x - points[1].x).abs() > 0.1
                    && (points[0].y - points[1].y).abs() > 0.1 =>
            {
                Some(points)
            }
            _ => None,
        })
        .collect()
}

/// Whether `bar` passes through the screen point `at`.
fn through(bar: [Pos2; 2], at: Pos2) -> bool {
    let mid = bar[0] + (bar[1] - bar[0]) * 0.5;
    (mid - at).length() < 1.0
}

/// A rectangle 2 by 1 inches at (4, 5) with the `locks`, selected.
fn locked_rect(locks: &[&str]) -> Window {
    let mut w = window();
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    resize_to(&mut w, id, 2.0, 1.0);
    protect(&mut w, id, locks);
    select_ids(&mut w, &[id]);
    w
}

/// A line drawn from (2, 5) to (4, 6) with the `locks`, selected; its two ends on the screen, begin first.
fn drawn_line(locks: &[&str]) -> (Window, Pos2, Pos2) {
    let mut w = window();
    let drawn = execute(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 5.0], [4.0, 6.0]]}));
    let id = u32::try_from(drawn["id"].as_u64().unwrap()).unwrap();
    protect(&mut w, id, locks);
    select_ids(&mut w, &[id]);
    let (begin, end) = (at(&w, 2.0, 5.0), at(&w, 4.0, 6.0));
    (w, begin, end)
}

/// With `LockWidth` the four corners and the middles of the two upright sides have the line, with `LockHeight` the corners and the
/// middles of the two level sides, and with both all eight. `LockAspect` alone holds no handle today (all eight move in proportion), so it has
/// none. The eight handles keep their size and place, and a shape with no lock has no line and is painted as before.
#[test]
fn a_handle_that_a_size_lock_holds_has_a_thin_line_through_it() {
    let all = ["n", "s", "e", "w", "ne", "nw", "se", "sw"];
    let cases: [(&[&str], Vec<&str>); 5] = [
        (&[], vec![]),
        (&["width"], vec!["e", "w", "ne", "nw", "se", "sw"]),
        (&["height"], vec!["n", "s", "ne", "nw", "se", "sw"]),
        (&["width", "height"], all.to_vec()),
        (&["aspect"], vec![]),
    ];
    for (locks, marked) in cases {
        let w = locked_rect(locks);
        let found = bars(&w);
        for bar in &found {
            assert!(bar[0].x < bar[1].x && bar[0].y > bar[1].y, "{locks:?}: a line from lower left to upper right: {bar:?}");
        }
        for (name, (x, y)) in HANDLE_POINTS {
            let spot = at(&w, x, y);
            let want = marked.contains(&name);
            let has = found.iter().any(|bar| through(*bar, spot));
            assert_eq!(has, want, "{locks:?}: handle {name} at {spot:?}; painted lines {found:?}");
        }
        assert_eq!(found.len(), marked.len(), "{locks:?}: one line for each held handle: {found:?}");
        let circles = handles(&w);
        assert_eq!(circles.len(), 8, "{locks:?}: the eight handles stay: {circles:?}");
        for (name, (x, y)) in HANDLE_POINTS {
            let spot = at(&w, x, y);
            assert!(
                circles.iter().any(|(c, width)| (*c - spot).length() < 1.0 && (*width - select::HANDLE).abs() < 0.1),
                "{locks:?}: handle {name} stays at {spot:?} and {} points wide: {circles:?}",
                select::HANDLE
            );
        }
    }
}

/// `LockAspect` beside `LockWidth` or `LockHeight` leaves no size to change, as both size locks do, so all eight handles have the line.
/// By itself it leaves all eight to size the shape in proportion, and none has it.
#[test]
fn the_proportions_locked_beside_one_size_lock_mark_all_eight_handles() {
    for (locks, marked) in [(&["aspect", "width"][..], true), (&["aspect", "height"][..], true), (&["aspect"][..], false)] {
        let w = locked_rect(locks);
        let found = bars(&w);
        for (name, (x, y)) in HANDLE_POINTS {
            let spot = at(&w, x, y);
            let has = found.iter().any(|bar| through(*bar, spot));
            assert_eq!(has, marked, "{locks:?}: handle {name} at {spot:?}; painted lines {found:?}");
        }
        assert_eq!(found.len(), if marked { 8 } else { 0 }, "{locks:?}: one line for each held handle: {found:?}");
    }
}

/// On a line the end that `LockBegin` holds, the end that `LockEnd` holds, and both ends that `LockWidth` holds have the line.
#[test]
fn a_line_end_that_a_lock_holds_has_a_thin_line_through_it() {
    for (locks, begin, end) in [
        (&[][..], false, false),
        (&["begin"][..], true, false),
        (&["end"][..], false, true),
        (&["begin", "end"][..], true, true),
        (&["width"][..], true, true),
    ] {
        let (w, b, e) = drawn_line(locks);
        let found = bars(&w);
        for bar in &found {
            assert!(bar[0].x < bar[1].x && bar[0].y > bar[1].y, "{locks:?}: a line from lower left to upper right: {bar:?}");
        }
        assert_eq!(found.iter().any(|bar| through(*bar, b)), begin, "{locks:?}: begin end at {b:?}; painted lines {found:?}");
        assert_eq!(found.iter().any(|bar| through(*bar, e)), end, "{locks:?}: end at {e:?}; painted lines {found:?}");
        assert_eq!(found.len(), usize::from(begin) + usize::from(end), "{locks:?}: {found:?}");
    }
}
