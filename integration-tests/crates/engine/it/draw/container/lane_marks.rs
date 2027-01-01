//! The mark of a dragged lane as the engine answers it: where a lane being dragged will land ("The mark of a
//! dragged lane", to -7; vectors). Each test asks the engine where the bar goes and then makes the release, or the drop,
//! for real.

use diacraft_engine::Session;
use diacraft_engine::draw::container::swimlane::{LaneTargets, lane_targets};
use diacraft_engine::draw::container::{ListPlace, lane_drag};
use diacraft_engine::snap::DropMaster;
use diacraft_engine::stencil::find_master;
use serde_json::{Value as Json, json};

use crate::draw::container::lanes::swimlane::{ids, structure};
use crate::draw::container::lanes::swimlane_cells::{opened, sample};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, run};

/// A bar: its two ends, in paper inches.
type Bar = ((f64, f64), (f64, f64));

/// The drawing: three lanes 6 inches long and 1.5 inches thick from (1, 8). → the session and the lanes in their order.
fn three_lanes(orientation: &str) -> (Session, Vec<u32>) {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 3, "orientation": orientation}));
    (s, ids(&made["lanes"]))
}

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

/// The lanes of a structure, in their order.
fn lanes_in(structure: &Json) -> Vec<u32> {
    structure["lanes"].as_array().unwrap().iter().map(|lane| number(&lane["id"])).collect()
}

/// The boxes of the lanes of a structure, in their order: left, bottom, right, top.
fn rects(structure: &Json) -> Vec<[f64; 4]> {
    let of = |lane: &Json| [0, 1, 2, 3].map(|n| lane["rect"][n].as_f64().unwrap());
    structure["lanes"].as_array().unwrap().iter().map(of).collect()
}

fn order(s: &mut Session) -> Vec<u32> {
    lanes_in(&structure(s))
}

/// The bars of a drag of `moving` that has gone `delta`.
fn places(s: &Session, moving: &[u32], delta: (f64, f64)) -> Vec<ListPlace> {
    lane_drag(doc(s), 1, moving).unwrap().places_at(delta)
}

/// The release of that drag; `Err` with the words where it is refused.
fn release(s: &mut Session, moving: &[u32], (dx, dy): (f64, f64)) -> Result<(), String> {
    s.execute("shape.move", &json!({"ids": moving, "dx": dx, "dy": dy})).map(|_| ()).map_err(|e| e.to_string())
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn assert_bar(place: &ListPlace, want: Bar, what: &str) {
    let (a, b) = place.bar;
    assert!(near(a.0, want.0.0) && near(a.1, want.0.1) && near(b.0, want.1.0) && near(b.1, want.1.1), "{what}: {place:?} for {want:?}");
}

#[test]
fn a_dragged_lane_has_a_bar_where_it_will_land_and_the_release_puts_it_there() {
    // (the lane dragged, how far, the bar's height and the order after the release, where there is a bar).
    type Want = Option<(f64, usize, [usize; 3])>;
    let rows: [(usize, (f64, f64), Want); 7] = [
        (0, (0.0, -1.4), None),
        (0, (0.0, -1.5), None),
        (0, (0.0, -1.6), Some((5.0, 1, [1, 0, 2]))),
        (0, (0.0, -3.1), Some((3.5, 2, [1, 2, 0]))),
        (2, (0.0, 1.6), Some((6.5, 1, [0, 2, 1]))),
        (2, (0.0, 3.1), Some((8.0, 0, [2, 0, 1]))),
        (1, (2.0, 0.0), None),
    ];
    for (lane, delta, want) in rows {
        let what = format!("lane {} by {delta:?}", lane + 1);
        let (mut s, lanes) = three_lanes("horizontal");
        let found = places(&s, &[lanes[lane]], delta);
        let before = steps(&s);
        release(&mut s, &[lanes[lane]], delta).unwrap();
        match want {
            None => {
                assert!(found.is_empty(), "{what}: {found:?}");
                assert_eq!(order(&mut s), lanes, "{what}");
                assert!(steps(&s) <= before + 1, "{what}");
            }
            Some((y, at, now)) => {
                assert_eq!(found.len(), 1, "{what}: {found:?}");
                assert_eq!(found[0].at, at, "{what}");
                assert_bar(&found[0], ((1.0, y), (7.0, y)), &what);
                assert_eq!(order(&mut s), now.map(|n| lanes[n]), "{what}");
                assert_eq!(steps(&s), before + 1, "{what}: one step");
            }
        }
    }
}

#[test]
fn standing_lanes_have_an_upright_bar_and_right_to_left_reads_from_the_right() {
    // W1, W2 and W3 from x 1 to 5.5, y 2 to 8.
    let (mut s, lanes) = three_lanes("vertical");
    let found = places(&s, &[lanes[0]], (1.6, 0.0));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].at, 1);
    assert_bar(&found[0], ((4.0, 2.0), (4.0, 8.0)), "W1 by 1.6");
    release(&mut s, &[lanes[0]], (1.6, 0.0)).unwrap();
    assert_eq!(order(&mut s), [lanes[1], lanes[0], lanes[2]]);

    let (mut s, lanes) = three_lanes("vertical");
    run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
    let boxes = rects(&structure(&mut s));
    assert!(boxes[0][0] > boxes[1][0], "the first lane is the rightmost: {boxes:?}");
    assert_eq!(order(&mut s), lanes);
    let found = places(&s, &[lanes[0]], (-1.6, 0.0));
    assert_eq!(found.len(), 1, "{found:?}");
    let edge = boxes[1][0];
    assert_bar(&found[0], ((edge, boxes[1][1]), (edge, boxes[1][3])), "on the neighbour's left edge");
    release(&mut s, &[lanes[0]], (-1.6, 0.0)).unwrap();
    assert_eq!(order(&mut s), [lanes[1], lanes[0], lanes[2]]);
}

/// Puts `id` on a layer of its own that is locked.
fn lock(s: &mut Session, id: u32) {
    run(s, "layer.add", json!({"name": "Frozen"}));
    run(s, "layer.assign", json!({"ids": [id], "layers": ["Frozen"]}));
    run(s, "layer.set", json!({"layer": "Frozen", "lock": true}));
}

fn guard(s: &mut Session, id: u32, cell: &str, inches: f64) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": format!("GUARD({inches} in)")}));
}

#[test]
fn there_is_no_bar_where_the_release_would_be_refused() {
    // V25 (a locked layer, a GUARD in the lane dragged) and two more the release refuses: a GUARD in a standing lane that would have to move, and a shape on a locked layer
    // that such a lane holds. A locked lane that stays where it is refuses nothing, and neither does a connector on a locked layer between two shapes of a lane that moves.
    type Setup = fn(&mut Session, &[u32]);
    let cases: [(&str, Setup, bool); 5] = [
        ("L2 on a locked layer", |s, l| lock(s, l[1]), true),
        ("a GUARD in the PinY of L2, which would move", |s, l| guard(s, l[1], "PinY", 5.75), true),
        (
            "a shape on a locked layer that L2 holds",
            |s, _| {
                let held = drop_shape(s, "rectangle", 4.0, 5.75);
                lock(s, held);
            },
            true,
        ),
        ("L3 on a locked layer, which stays", |s, l| lock(s, l[2]), false),
        (
            "a connector on a locked layer between two shapes that L2 holds",
            |s, _| {
                let [from, to] = [3.0, 6.0].map(|x| drop_shape(s, "rectangle", x, 5.75));
                let connector = number(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))["id"]);
                lock(s, connector);
            },
            false,
        ),
    ];
    let down = (0.0, -1.6);
    for (what, setup, refused) in cases {
        let (mut s, lanes) = three_lanes("horizontal");
        setup(&mut s, &lanes);
        let found = places(&s, &[lanes[0]], down);
        assert_eq!(found.is_empty(), refused, "{what}: {found:?}");
        assert_eq!(release(&mut s, &[lanes[0]], down).is_err(), refused, "{what}: the release");
    }
    // A GUARD in the PinY of the lane dragged holds it where it is and says nothing: no bar, and the release changes nothing.
    let (mut s, lanes) = three_lanes("horizontal");
    guard(&mut s, lanes[0], "PinY", 7.25);
    let (was, done) = (order(&mut s), steps(&s));
    assert!(places(&s, &[lanes[0]], down).is_empty(), "no bar");
    release(&mut s, &[lanes[0]], down).unwrap();
    assert_eq!((order(&mut s), steps(&s)), (was, done));
}

#[test]
fn there_is_no_bar_for_a_list_that_moves_itself_nor_for_a_lane_its_locks_hold() {
    let (mut s, lanes) = three_lanes("horizontal");
    let st = structure(&mut s);
    let down = (0.0, -1.6);
    assert_eq!(places(&s, &[lanes[0]], down).len(), 1, "the fixture: a bar for the lane alone");
    for with in ["frame", "lane_list"] {
        let found = places(&s, &[number(&st[with]), lanes[0]], down);
        assert!(found.is_empty(), "with the {with} too: {found:?}");
    }
    run(&mut s, "sheet.set_cell", json!({"id": lanes[0], "page": 1, "cell": "LockMoveY", "formula": "1"}));
    assert!(places(&s, &[lanes[0]], down).is_empty(), "LockMoveY holds it where it is");
}

#[test]
fn a_phase_has_no_bar() {
    // A phase keeps its place, dragged alone or with a lane.
    for orientation in ["horizontal", "vertical"] {
        let mut s = blank_session();
        let made = run(
            &mut s,
            "swimlane.create",
            json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 3, "phases": 2, "orientation": orientation}),
        );
        let (lanes, phases, lane_list) = (ids(&made["lanes"]), ids(&made["phases"]), number(&made["lane_list"]));
        // Past the middle of the next phase, along the lanes; then with a lane past the middle of the next lane, across them.
        let (along, both) = if orientation == "horizontal" { ((3.5, 0.0), (3.5, -1.6)) } else { ((0.0, -3.5), (1.6, -3.5)) };
        assert!(places(&s, &[phases[0]], along).is_empty(), "{orientation}: a phase alone");
        let found = places(&s, &[phases[0], lanes[0]], both);
        assert!(!found.is_empty() && found.iter().all(|place| place.list == lane_list), "{orientation}: {found:?}");
    }
}

/// A distance from `-span` to `span`, the next of the seed's.
fn distance(seed: &mut u64, span: f64) -> f64 {
    *seed = seed.wrapping_add(1);
    let unit = f64::from(u32::try_from(diacraft_doc::splitmix64(*seed) >> 40).unwrap()) / f64::from(1_u32 << 24);
    (unit * 2.0 - 1.0) * span
}

/// The bar of `place` lies on the far edge of the lane of `standing` it goes after, else on the near edge of the first, in `structure`.
fn assert_on_edge(structure: &Json, standing: &[u32], place: &ListPlace, what: &str) {
    let (now, boxes) = (lanes_in(structure), rects(structure));
    let upright = structure["orientation"] == "vertical";
    let mirrored = upright && structure["direction"] == "right_to_left";
    let lane = place.at.checked_sub(1).map_or(standing[0], |n| standing[n]);
    let b = boxes[now.iter().position(|id| *id == lane).unwrap()];
    let (near_edge, far_edge) = match (upright, mirrored) {
        (false, _) => (b[3], b[1]),
        (true, false) => (b[0], b[2]),
        (true, true) => (b[2], b[0]),
    };
    let edge = if place.at == 0 { near_edge } else { far_edge };
    let (a, z) = place.bar;
    let (first, second) = if upright { (a.0, z.0) } else { (a.1, z.1) };
    assert!(near(first, edge) && near(second, edge), "{what}: {place:?} at {edge}");
}

/// Holds the bars of a drag of `moving` by `delta` against what the release then does, and puts the drawing back.
fn agrees(s: &mut Session, what: &str, moving: &[u32], delta: (f64, f64)) {
    let before = structure(s);
    let now = lanes_in(&before);
    let found = places(s, moving, delta);
    let had = steps(s);
    release(s, moving, delta).unwrap_or_else(|e| panic!("{what}: {e}"));
    let after = order(s);
    if steps(s) > had {
        run(s, "edit.undo", json!({}));
    }
    assert_eq!(order(s), now, "{what}: the drawing is put back");
    let standing = |ids: &[u32]| ids.iter().filter(|id| !moving.contains(id)).copied().collect::<Vec<u32>>();
    assert_eq!(standing(&after), standing(&now), "{what}: the lanes that stand keep their order");
    let before_it = |ids: &[u32], lane: u32| ids.iter().take_while(|id| **id != lane).filter(|id| !moving.contains(id)).count();
    let mut want: Vec<usize> =
        moving.iter().filter(|lane| before_it(&now, **lane) != before_it(&after, **lane)).map(|lane| before_it(&after, *lane)).collect();
    want.sort_unstable();
    want.dedup();
    let mut got: Vec<usize> = found.iter().map(|place| place.at).collect();
    got.sort_unstable();
    assert_eq!(got, want, "{what}: {now:?} to {after:?}");
    if found.is_empty() {
        assert_eq!(after, now, "{what}: with no bar the order is today's");
    }
    let others = standing(&now);
    for place in &found {
        assert_on_edge(&before, &others, place, what);
    }
}

/// `count` lanes of unequal thickness.
fn unequal(count: usize, orientation: &str) -> Session {
    let mut s = blank_session();
    let made =
        run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.0, "lanes": count, "orientation": orientation}));
    for (n, lane) in ids(&made["lanes"]).into_iter().enumerate() {
        let thick = 0.6 + 0.2 * f64::from(u32::try_from((n * 3) % 4).unwrap());
        run(&mut s, "swimlane.resize", json!({"id": lane, "size": thick}));
    }
    s
}

#[test]
fn the_bar_says_what_the_release_does() {
    let mut drawings: Vec<(String, Session)> = Vec::new();
    for count in [3, 4, 7] {
        for orientation in ["horizontal", "vertical"] {
            drawings.push((format!("{count} {orientation} lanes"), unequal(count, orientation)));
        }
    }
    for orientation in ["horizontal", "vertical"] {
        let mut s = unequal(4, orientation);
        run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
        drawings.push((format!("{orientation} lanes, mirrored"), s));
    }
    let mut pool = blank_session();
    drop_shape(&mut pool, "bpmn.pool", 5.5, 6.0);
    for _ in 0..3 {
        run(&mut pool, "swimlane.insert", json!({}));
    }
    drawings.push(("a BPMN pool".to_owned(), pool));
    let (file, _dir, _path) = opened(&sample(true));
    drawings.push(("another program's file".to_owned(), file));

    let mut seed = 0x4c41_4e45_u64;
    for (name, mut s) in drawings {
        let st = structure(&mut s);
        let lanes = lanes_in(&st);
        let upright = st["orientation"] == "vertical";
        let span: f64 = st["lanes"].as_array().unwrap().iter().map(|lane| lane["thickness"].as_f64().unwrap()).sum();
        let moved = |seed: &mut u64| {
            let (along, across) = (distance(seed, span), distance(seed, 0.3));
            if upright { (along, across) } else { (across, along) }
        };
        for (n, lane) in lanes.iter().enumerate() {
            for turn in 0..60 {
                let delta = moved(&mut seed);
                agrees(&mut s, &format!("{name}, lane {n}, turn {turn}, by {delta:?}"), &[*lane], delta);
            }
        }
        // Two lanes at once.
        for turn in 0..60 {
            let delta = moved(&mut seed);
            agrees(&mut s, &format!("{name}, lanes 0 and 2, turn {turn}, by {delta:?}"), &[lanes[0], lanes[2]], delta);
        }
    }
}

// ---- a lane dragged from the Shapes window ---------------------------------------------------------------------------------------------------------

/// Each structure of the page as `swimlane.info` tells it.
fn structures(s: &mut Session) -> Vec<Json> {
    run(s, "swimlane.info", json!({}))["structures"].as_array().unwrap().clone()
}

/// The lanes of each structure of the page, in their order.
fn lanes_of_all(s: &mut Session) -> Vec<Vec<u32>> {
    structures(s).iter().map(lanes_in).collect()
}

fn targets(s: &Session, master: &str) -> Option<LaneTargets> {
    lane_targets(doc(s), 1, DropMaster::Stock(find_master(master).unwrap()))
}

/// Holds the bar of the tile of `master` at `point` against what the drop there then does, and puts the drawing back. → whether there was a bar.
fn drop_agrees(s: &mut Session, what: &str, master: &str, point: (f64, f64)) -> bool {
    let before = structures(s);
    let were = lanes_of_all(s);
    let found = targets(s, master).unwrap().place_at(point);
    let had = steps(s);
    let made = run(s, "shape.drop", json!({"master": master, "page": 1, "x": point.0, "y": point.1}));
    match found {
        Some(place) => {
            let list = |st: &&Json| number(&st["lane_list"]) == place.list;
            let after = structures(s);
            let now = lanes_in(after.iter().find(list).unwrap_or_else(|| panic!("{what}: no list {} in {after:?}", place.list)));
            assert_eq!(now.iter().position(|lane| *lane == number(&made["id"])), Some(place.at), "{what}: {place:?} and {were:?} to {now:?}");
            let was = before.iter().find(list).unwrap();
            assert_on_edge(was, &lanes_in(was), &place, what);
        }
        None => assert_eq!(lanes_of_all(s), were, "{what}: with no bar the lanes are today's"),
    }
    if steps(s) > had {
        run(s, "edit.undo", json!({}));
    }
    assert_eq!(lanes_of_all(s), were, "{what}: the drawing is put back");
    found.is_some()
}

#[test]
fn a_swimlane_from_the_stencil_has_a_bar_where_the_drop_puts_it() {
    // (where the ghost's middle is, the bar's height).
    for (at, y) in [((4.0, 6.2), 6.5), ((4.0, 5.3), 5.0), ((9.0, 6.0), 3.5)] {
        let (mut s, _) = three_lanes("horizontal");
        let found = targets(&s, "xfunc.swimlane").unwrap().place_at(at).unwrap();
        assert_bar(&found, ((1.0, y), (7.0, y)), &format!("at {at:?}"));
        assert!(drop_agrees(&mut s, "V31", "xfunc.swimlane", at));
    }
}

/// A pool with three lanes.
fn pool_of_three() -> Session {
    let mut s = blank_session();
    drop_shape(&mut s, "bpmn.pool", 5.5, 6.0);
    for _ in 0..2 {
        run(&mut s, "swimlane.insert", json!({}));
    }
    s
}

#[test]
fn the_tile_s_bar_says_what_the_drop_does() {
    const SWIMLANES: [&str; 2] = ["xfunc.swimlane", "xfunc.swimlane-vertical"];
    let mut drawings: Vec<(String, Session, [&str; 2])> = Vec::new();
    for orientation in ["horizontal", "vertical"] {
        drawings.push((format!("{orientation} lanes"), three_lanes(orientation).0, SWIMLANES));
        let (mut s, _) = three_lanes(orientation);
        run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
        drawings.push((format!("{orientation} lanes, right to left"), s, SWIMLANES));
    }
    drawings.push(("a pool of three lanes".to_owned(), pool_of_three(), ["bpmn.lane", "xfunc.swimlane"]));
    let (mut two, _) = three_lanes("horizontal");
    run(&mut two, "swimlane.create", json!({"x": 1.0, "y": 2.8, "length": 5.0, "thickness": 0.8, "lanes": 2}));
    drawings.push(("two flowcharts".to_owned(), two, SWIMLANES));

    let mut seed = 0x5449_4c45_u64;
    for (name, mut s, masters) in drawings {
        // The box that holds every lane of the page; the points lie over it and up to 0.75 inch beside it.
        let all: Vec<[f64; 4]> = structures(&mut s).iter().flat_map(rects).collect();
        let [x0, y0, x1, y1] =
            all.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        let mut without = 0;
        for turn in 0..80 {
            let master = masters[turn % 2];
            let x = f64::midpoint(x0, x1) + distance(&mut seed, (x1 - x0) / 2.0 + 0.75);
            let y = f64::midpoint(y0, y1) + distance(&mut seed, (y1 - y0) / 2.0 + 0.75);
            if !drop_agrees(&mut s, &format!("{name}, turn {turn}, {master} at ({x}, {y})"), master, (x, y)) {
                without += 1;
            }
        }
        // A Swimlane always has its place; BPMN's Lane has none beside its pool.
        assert_eq!(without > 0, masters.contains(&"bpmn.lane"), "{name}: {without} without a bar");
    }
}

#[test]
fn only_a_lane_over_lanes_has_targets() {
    assert!(targets(&blank_session(), "xfunc.swimlane").is_none(), "a page with no lanes");
    let (s, _) = three_lanes("horizontal");
    for master in ["process", "xfunc.separator", "bpmn.pool"] {
        assert!(targets(&s, master).is_none(), "{master} is no lane");
    }
    // BPMN's Lane goes into a pool alone: no bar over a flowchart that is no pool, and none beside a pool.
    assert!(targets(&s, "bpmn.lane").unwrap().place_at((4.0, 6.0)).is_none());
    let pool = pool_of_three();
    let lanes = targets(&pool, "bpmn.lane").unwrap();
    assert!(lanes.place_at((5.5, 6.0)).is_some());
    // Far to the right of the pool.
    assert!(lanes.place_at((30.0, 6.0)).is_none());
}
