//! What a rebuild of the line jumps reads on a page of ten thousand connectors when one of them was routed, counted in rows, and what it takes, timed by hand in the profile of the
//! shipped program. A time is printed and never asserted: the machine and its load decide it.

use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_doc::{Cell, Connect, Connects, Document, Owner, Shape, Value};
use serde_json::{Value as Json, json};

use super::super::{current_rows, refresh};
use super::arcs_of;
use crate::Session;

/// The connectors of the largest page.
const CROWD: u32 = 10_000;

fn run(s: &mut Session, id: &str, params: Json) -> Json {
    // The boxes have four connection points, one in the middle of each side: the legacy rectangle, read for the drop alone.
    let _legacy = params["master"].as_str().is_some_and(|master| master.starts_with("legacy.")).then(crate::stencil::synthetic::legacy::install);
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A page with two boxes, 1 and 2, and the connector 3 from the right side of the first to the left side of the second: a route of four rows.
fn one_pair() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    for (x, y) in [(1.5, 1.0), (4.5, 2.5)] {
        run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": x, "y": y}));
    }
    run(&mut s, "connector.add", json!({"from": {"id": 1, "point": 3}, "to": {"id": 2, "point": 1}}));
    s
}

/// A copy of `shape` under the `ID` `id`, `by` away on the page, whose formulas name the boxes `first` and the one after it in place of 1 and 2.
fn copy_of(shape: &Shape, id: u32, by: (f64, f64), first: u32) -> Arc<Shape> {
    let mut copy = Shape { id, ..shape.clone() };
    let sheet = Arc::make_mut(&mut copy.sheet);
    for (name, far) in [("PinX", by.0), ("BeginX", by.0), ("EndX", by.0), ("PinY", by.1), ("BeginY", by.1), ("EndY", by.1)] {
        let Some(cell) = sheet.cells.get_mut(name) else { continue };
        let place = cell.value.as_ref().and_then(Value::number).unwrap() + far;
        let value = Value::from_text(&place.to_string());
        let named = |text: &str| text.replace("Sheet.1!", &format!("Sheet.{first}!")).replace("Sheet.2!", &format!("Sheet.{}!", first + 1));
        let moved = match cell.formula.text() {
            Some(text) => Cell::with_formula(&named(text), Some(value)),
            None => Cell::constant(value),
        };
        *cell = moved.with_unit("IN");
    }
    Arc::new(copy)
}

/// A page of `n` such pairs, fifty to a row, each clear of the others: the boxes `3k + 1` and `3k + 2` and the connector `3k + 3`.
fn pairs(n: u32) -> Session {
    let mut s = one_pair();
    s.edit("a page of pairs", |doc| {
        let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
        let mut connects: Vec<Connect> = page.connects.iter().cloned().collect();
        let (pair, glue) = (shapes.clone(), connects.clone());
        for k in 1..n {
            let by = (6.0 * f64::from(k % 50), 3.0 * f64::from(k / 50));
            shapes.extend(pair.iter().map(|shape| copy_of(shape, shape.id + 3 * k, by, 3 * k + 1)));
            connects.extend(glue.iter().map(|c| Connect { from_sheet: c.from_sheet + 3 * k, to_sheet: c.to_sheet + 3 * k, ..c.clone() }));
        }
        page.shapes = shapes.into_iter().collect();
        page.connects = Connects::from_vec(connects);
        Ok(())
    })
    .unwrap();
    s
}

/// A page of two boxes with `n` connectors between them, each a copy of the first and glued as it is.
fn one_shape_of(n: u32) -> Session {
    let mut s = one_pair();
    s.edit("connectors of one shape", |doc| {
        let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
        let first = page.shapes.iter().find(|x| x.id == 3).map(|x| Shape::clone(x)).unwrap();
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
        let mut connects: Vec<Connect> = page.connects.iter().cloned().collect();
        let glue = connects.clone();
        for id in 4..n + 3 {
            shapes.push(Arc::new(Shape { id, ..first.clone() }));
            connects.extend(glue.iter().map(|x| Connect { from_sheet: id, ..x.clone() }));
        }
        page.shapes = shapes.into_iter().collect();
        page.connects = Connects::from_vec(connects);
        Ok(())
    })
    .unwrap();
    s
}

/// The rows of the route of connector `id`, counted.
fn route_rows(doc: &Document, id: u32) -> u64 {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    current_rows(doc, &at).unwrap().len() as u64
}

/// The time a rebuild of the jumps takes after the connectors `routed` were routed, and the rows of routes it reads: those merged from the sheets they are held on.
fn rebuilt(doc: &Document, routed: &[u32]) -> (Duration, u64) {
    let mut copy = doc.clone();
    diacraft_doc::work::reset();
    let start = Instant::now();
    refresh(&mut copy, doc, 1, routed, false).unwrap();
    (start.elapsed(), diacraft_doc::work::rows_merged())
}

/// One connector was routed on a page of ten thousand: the rebuild reads the route it had, the one it has and those of the connectors near it, and none of the others.
#[test]
fn a_rebuild_reads_the_routes_near_the_one_that_changed_and_not_the_ten_thousand_of_the_page() {
    let mut s = pairs(CROWD);
    let own = route_rows(s.document().unwrap(), 3);
    assert_eq!((own, s.document().unwrap().page(1).unwrap().shapes.len()), (4, 3 * CROWD as usize));
    let (_, alone) = rebuilt(s.document().unwrap(), &[3]);
    assert!(alone <= 2 * own, "{alone} rows read for a connector that none is near: its route has {own}, before and after");
    // A level line over the upright legs of the first two pairs. It crosses the route that changed and is written with all of its jumps, so the second pair is read too.
    let line = run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 1.75}, "to": {"x": 12.5, "y": 1.75}}));
    let line = u32::try_from(line["id"].as_u64().unwrap()).unwrap();
    assert_eq!(arcs_of(&s, line), 2, "the line jumps over both");
    let doc = s.document().unwrap();
    let (_, near) = rebuilt(doc, &[3]);
    // The line's rows are looked at once for its route and once for what is in it beside legs and jumps.
    let most = 2 * own + 2 * route_rows(doc, line) + route_rows(doc, 6);
    assert!(near <= most, "{near} rows read, {most} are those of the connector, of the line across it and of the pair the line crosses too");
}

fn median(mut times: Vec<Duration>) -> f64 {
    times.sort_unstable();
    times.get(times.len() / 2).map_or(0.0, |middle| middle.as_secs_f64() * 1000.0)
}

/// Prints the middle time of `times` moves of box 1, up and down in turn, and of a rebuild of the jumps after each, for the connectors `routed`. The first move makes what the
/// session keeps of the page and is printed apart.
fn time_the_moves(what: &str, mut s: Session, routed: &[u32], times: usize) {
    let (mut moves, mut rebuilds, mut rows) = (Vec::with_capacity(times), Vec::with_capacity(times), 0);
    let mut first = Duration::ZERO;
    for k in 0..=times {
        crate::tally::draw::reset();
        let dy = if k % 2 == 0 { 0.2 } else { -0.2 };
        let start = Instant::now();
        run(&mut s, "shape.move", json!({"ids": [1], "page": 1, "dx": 0.0, "dy": dy}));
        let moved = start.elapsed();
        let (rebuild, read) = rebuilt(s.document().unwrap(), routed);
        rows = read;
        if k == 0 {
            first = moved;
        } else {
            moves.push(moved);
            rebuilds.push(rebuild);
        }
    }
    eprintln!(
        "{what}: a move {:.1} ms (the first {:.1} ms), the jumps {:.1} ms and {rows} rows, {} routed",
        median(moves),
        first.as_secs_f64() * 1000.0,
        median(rebuilds),
        crate::tally::draw::connectors_routed()
    );
}

/// Timed by hand: a glued shape is moved on a page of 1,000, of 5,000 and of 10,000 connectors, each between two boxes of its own.
#[test]
#[ignore = "times a move on crowded pages; run by hand in a release build"]
fn timed_a_move_of_a_glued_shape_beside_a_thousand_to_ten_thousand_connectors() {
    for n in [1_000, 5_000, CROWD] {
        time_the_moves(&format!("{n} connectors between pairs of boxes"), pairs(n), &[3], 9);
    }
}

/// Timed by hand: the shape that ten thousand connectors are glued to is moved, which routes every one of them.
#[test]
#[ignore = "times a move on crowded pages; run by hand in a release build"]
fn timed_a_move_of_the_shape_ten_thousand_connectors_are_glued_to() {
    let routed: Vec<u32> = (3..CROWD + 3).collect();
    time_the_moves(&format!("{CROWD} connectors of one shape"), one_shape_of(CROWD), &routed, 3);
}

/// Timed by hand: the jumps of every connector are made again on a page of 100 level lines across 100 upright ones, 10,000 crossings.
#[test]
#[ignore = "times a rebuild over thousands of crossings; run by hand in a release build"]
fn timed_a_rebuild_of_the_jumps_over_ten_thousand_crossings() {
    use crate::draw::connectors::{End, attach_connector_above};
    let mut doc = Document::new_blank();
    let mut line = |from: (f64, f64), to: (f64, f64)| {
        attach_connector_above(&mut doc, 1, &End::Point { x: from.0, y: from.1 }, &End::Point { x: to.0, y: to.1 }, 0).unwrap();
    };
    for k in 0..100 {
        let at = f64::from(k) * 0.3;
        line((-1.0, at), (31.0, at));
        line((at, -1.0), (at, 31.0));
    }
    let mut times = Vec::new();
    for _ in 0..7 {
        let mut copy = doc.clone();
        crate::tally::draw::reset();
        let start = Instant::now();
        refresh(&mut copy, &doc, 1, &[], true).unwrap();
        times.push(start.elapsed());
    }
    eprintln!("10,000 crossings: a rebuild {:.1} ms, {} pairs of legs", median(times), crate::tally::draw::pairs_tested());
}
