use diacraft_testkit_base::tsv::{self, Row};

use super::*;
use crate::draw::connectors::EndFacts;
use crate::draw::route::right_angle::right_angle;
use crate::draw::route::turn::Turning;
use crate::draw::route::{Axis, flaws, keeps_ways};
use crate::draw::route_clear::{clear, route_clear};
use crate::draw::style::route_style_of;

/// Lines whose legs come near one of their two shapes, as the VSDX application draws them.
const TABLE: &str = include_str!("near_shapes.tsv");
/// The least step on a page with a color scheme, in millimeters.
const LEAST: f64 = 0.176 * MM;
const MM: f64 = 25.4;

/// An end of a line: its place, the way it leaves by, and its box.
#[derive(Clone, Copy, Debug)]
struct End {
    at: P,
    way: Dir,
    quad: Quad,
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|n| n.parse().unwrap()).collect()
}

fn end(text: &str) -> End {
    let (side, sides) = text.split_once(':').unwrap();
    let [left, bottom, right, top] = numbers(sides)[..] else { panic!("{text}") };
    let (x, y) = ((left + right) / 2.0, (bottom + top) / 2.0);
    let (at, way) = match side {
        "L" => ((left, y), Dir::Left),
        "R" => ((right, y), Dir::Right),
        "B" => ((x, bottom), Dir::Down),
        _ => ((x, top), Dir::Up),
    };
    End { at, way, quad: [(left, bottom), (right, bottom), (right, top), (left, top)] }
}

fn lengths_of(row: &Row) -> Lengths {
    let pair = |name: &str| (numbers(row.get(name))[0], numbers(row.get(name))[1]);
    let least = if row.get("scheme") == "yes" { LEAST } else { 0.0 };
    Lengths::of_turns(MM, pair("avenue"), pair("node")).no_less_than(least)
}

/// The line that a style draws between two connection points.
fn routed([begin, end]: [End; 2], code: f64, lengths: &Lengths) -> Vec<P> {
    let turning = Turning { style: route_style_of(code), is_curved: false, upright: Axis::Y, avenue: 7.5, per_inch: MM };
    let [from, to] = [begin, end].map(|end| EndFacts { dir: Some(end.way), quad: Some(end.quad), has_points: true, ..EndFacts::default() });
    right_angle([begin.at, end.at], [&from, &to], false, &turning, lengths).0
}

fn between([begin, end]: [End; 2], lengths: &Lengths) -> Vec<P> {
    by_halves([begin.at, end.at], [begin.way, end.way], [&begin.quad, &end.quad], lengths)
}

/// The route that takes no heed of how near a leg passes a shape.
fn plain_or_round([begin, end]: [End; 2], lengths: &Lengths) -> Vec<P> {
    route_clear(begin.at, Some(begin.way), end.at, Some(end.way), [Some(&begin.quad), Some(&end.quad)], None, lengths)
}

/// The table is rounded to a thousandth of a millimeter, and a middle of a side to half of that.
fn is_same(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01)
}

#[track_caller]
fn assert_none(wrong: &[String]) {
    assert!(wrong.is_empty(), "{} lines run another way:\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn every_line_of_the_table_passes_a_shape_or_goes_round_it_as_read() {
    let rows = tsv::rows(TABLE);
    assert!(rows.len() > 50, "{} rows", rows.len());
    let mut wrong = Vec::new();
    for row in rows {
        let ends = ["begin", "end"].map(|name| end(row.get(name)));
        let want: Vec<P> = row.get("points").split(' ').map(|p| (numbers(p)[0], numbers(p)[1])).collect();
        let got = routed(ends, numbers(row.get("style"))[0], &lengths_of(&row));
        let is_right =
            if row.get("places") == "yes" { is_same(&got, &want) } else { got.len() == want.len() && keeps_ways(&got, ends[0].way, ends[1].way) };
        if !is_right {
            wrong.push(format!("{} {} {}\n    {got:?}\n    want {want:?}", row.get("line"), row.get("begin"), row.get("end")));
        }
    }
    assert_none(&wrong);
}

/// Two boxes of 25 by 19 mm. The line goes up out of the first one and down along the second, whose near side is moved to and fro: it passes that side at just over a third of its turn, and at
/// just under a third it goes round.
#[test]
fn a_last_leg_passes_a_shape_at_a_third_of_the_turn_and_no_nearer() {
    let lengths = Lengths::of_turns(MM, (7.5, 7.5), (2.5, 2.5));
    for (gap, passes) in [(1.26, true), (1.24, false)] {
        // The last leg stands a turn left of the second box, and so this far right of the first one.
        let left = 25.0 + gap + 3.75;
        let ends = [end("T:0,0,25,19"), end(&format!("L:{left},-60,{},-41", left + 25.0))];
        let got = between(ends, &lengths);
        let upright = got.windows(2).find(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-9 && leg[1].1 < 0.0).map(|leg| leg[0].0).unwrap();
        assert_eq!((upright - left + 3.75).abs() < 1.0e-9, passes, "{gap}: {got:?}");
    }
}

/// Of every two sides of boxes near and far that do not face each other: the line leaves its ends by their ways and enters no shape that it did not enter before. One that keeps off both shapes by
/// itself is as it was.
#[test]
fn no_line_loses_its_way_and_a_line_with_room_keeps_its_own() {
    let boxes = [
        "0,0,25,19",
        "5,3,18,15",
        "26,0,51,19",
        "25.4,19.3,53,38",
        "30,24,62,30",
        "-33,8,-8,27",
        "13,-41,76,-0.4",
        "61,51,86,70",
        "20,10,45,29",
        "-6,-30,40,-24",
    ];
    let ends: Vec<End> = boxes.iter().flat_map(|of| ["L", "R", "B", "T"].map(|side| end(&format!("{side}:{of}")))).collect();
    let (mut wrong, mut changed) = (Vec::new(), 0);
    for least in [0.0, LEAST] {
        let lengths = Lengths::of_turns(MM, (7.5, 7.5), (2.5, 2.5)).no_less_than(least);
        for (begin, last) in ends.iter().flat_map(|begin| ends.iter().map(move |last| (*begin, *last))) {
            if begin.quad == last.quad || begin.way == last.way.opposite() {
                continue;
            }
            let (was, got) = (plain_or_round([begin, last], &lengths), between([begin, last], &lengths));
            changed += usize::from(was != got);
            let plain = route::route(begin.at, Some(begin.way), last.at, Some(last.way), None, &lengths);
            let boxes = [Some(&begin.quad), Some(&last.quad)];
            let has_room = passes(&plain, boxes, lengths.jog, lengths.jog);
            let is_fine = got.first() == Some(&begin.at)
                && got.last() == Some(&last.at)
                && (was == got || (keeps_ways(&got, begin.way, last.way) && flaws(&got) == 0 && clear(&got, &[&begin.quad, &last.quad], 0.0)));
            if !is_fine || (has_room && got != plain) {
                wrong.push(format!("{begin:?} to {last:?}\n    {got:?}\n    was {was:?}"));
            }
        }
    }
    assert!(changed > 100, "{changed} lines go another way");
    assert_none(&wrong);
}

/// An end inside the other shape has no way out of it, at any distance: the line is the one it was.
#[test]
fn a_line_with_no_way_round_is_the_one_it_was() {
    let lengths = Lengths::of_turns(MM, (7.5, 7.5), (2.5, 2.5));
    for (from, to) in ["L", "R", "B", "T"].into_iter().flat_map(|from| ["L", "R", "B", "T"].map(|to| (from, to))) {
        let ends = [end(&format!("{from}:0,0,50,38")), end(&format!("{to}:15,9,35,29"))];
        if ends[0].way == ends[1].way.opposite() {
            continue;
        }
        assert_eq!(between(ends, &lengths), plain_or_round(ends, &lengths), "{from} to {to}");
    }
}
