use diacraft_testkit_base::tsv::{self, Row};

use super::*;
use crate::draw::connectors::EndFacts;
use crate::draw::route::length_of;
use crate::draw::route::right_angle::right_angle;
use crate::draw::route_clear::by_halves;
use crate::draw::style::route_style_of;

/// Lines that go round one of their two shapes, as the VSDX application draws them.
const TABLE: &str = include_str!("detours.tsv");
/// Lines of the simple styles that have a direction, as the VSDX application draws them.
const HALF_WAY: &str = include_str!("half_way.tsv");
/// The least step on a page with a color scheme, in millimeters.
const LEAST: f64 = 0.176 * MM;
const MM: f64 = 25.4;

/// A line of the table: its two ends, the lengths of its page, and its corners.
struct Line {
    ends: [(P, EndFacts); 2],
    lengths: Lengths,
    corners: Vec<P>,
    /// How often it turns round the first box and round the second.
    turns: (usize, usize),
    is_upright: bool,
    overlaps: bool,
    name: String,
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|n| n.parse().unwrap()).collect()
}

fn end(text: &str) -> (P, EndFacts) {
    let (side, sides) = text.split_once(':').unwrap();
    let [left, bottom, right, top] = numbers(sides)[..] else { panic!("{text}") };
    let (x, y) = ((left + right) / 2.0, (bottom + top) / 2.0);
    let (at, dir) = match side {
        "L" => ((left, y), Dir::Left),
        "R" => ((right, y), Dir::Right),
        "B" => ((x, bottom), Dir::Down),
        _ => ((x, top), Dir::Up),
    };
    (
        at,
        EndFacts {
            dir: Some(dir),
            quad: Some([(left, bottom), (right, bottom), (right, top), (left, top)]),
            has_points: true,
            ..EndFacts::default()
        },
    )
}

fn lengths_of(row: &Row) -> Lengths {
    let pair = |name: &str| (numbers(row.get(name))[0], numbers(row.get(name))[1]);
    let least = if row.get("scheme") == "yes" { LEAST } else { 0.0 };
    Lengths::of_turns(MM, pair("avenue"), pair("node")).no_less_than(least)
}

fn corners_of(row: &Row) -> Vec<P> {
    row.get("points").split(' ').map(|p| (numbers(p)[0], numbers(p)[1])).collect()
}

fn line(row: &Row) -> Line {
    let turns = match row.get("turns") {
        "two round the first" => (2, 1),
        "two round the second" => (1, 2),
        "three round the first" => (3, 1),
        "three round the second" => (1, 3),
        other => panic!("{other}"),
    };
    Line {
        ends: ["begin", "end"].map(|name| end(row.get(name))),
        lengths: lengths_of(row),
        corners: corners_of(row),
        turns,
        is_upright: row.get("leg") == "upright",
        overlaps: row.get("overlap") == "yes",
        name: ["turns", "leg", "overlap", "scheme", "begin", "end"].map(|name| row.get(name)).join(" | "),
    }
}

fn lines() -> Vec<Line> {
    let rows = tsv::rows(TABLE);
    assert!(rows.len() > 70, "{} rows", rows.len());
    rows.iter().map(line).collect()
}

/// How a line of the style `code` turns, in millimeters.
fn turning(code: f64) -> Turning {
    Turning { style: route_style_of(code), is_curved: false, upright: Axis::Y, avenue: 7.5, per_inch: MM }
}

fn routed([(b, from), (e, to)]: &[(P, EndFacts); 2], turning: &Turning, lengths: &Lengths) -> Vec<P> {
    right_angle([*b, *e], [from, to], false, turning, lengths).0
}

/// The line as it is before its leg is put beside a shape.
fn plain([(b, from), (e, to)]: &[(P, EndFacts); 2], lengths: &Lengths) -> Vec<P> {
    by_halves([*b, *e], [from.dir.unwrap(), to.dir.unwrap()], [from.quad.as_ref().unwrap(), to.quad.as_ref().unwrap()], lengths)
}

/// The table is rounded to a thousandth of a millimeter, and a middle of a side to half of that.
fn is_same(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01)
}

#[track_caller]
fn assert_none(wrong: &[String]) {
    assert!(wrong.is_empty(), "{} lines run another way:\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

/// The ends with every place carried by `carry`, and every way by the same.
fn carried(ends: &[(P, EndFacts); 2], carry: impl Fn(P) -> P + Copy) -> [(P, EndFacts); 2] {
    ends.clone().map(|(at, facts)| {
        let dir = facts.dir.map(|dir| dir.in_frame(carry));
        (carry(at), EndFacts { dir, quad: facts.quad.map(|quad| quad.map(carry)), ..facts })
    })
}

/// The box that the leg between the two turns to different sides stands half the space between shapes off: whether it is the first one, and whether it is the second. Neither for a line with no such leg.
fn beside_which(points: &[P], ends: &[(P, EndFacts); 2], lengths: &Lengths) -> [bool; 2] {
    let Some(first) = only_change(points) else { return [false; 2] };
    let is_upright = (points[first].0 - points[first + 1].0).abs() < 1.0e-6;
    ends.each_ref().map(|(_, facts)| {
        let (left, bottom, right, top) = extent(facts.quad.as_ref().unwrap());
        let (at, low, high, off) =
            if is_upright { (points[first].0, left, right, lengths.jog.0) } else { (points[first].1, bottom, top, lengths.jog.1) };
        (at - (low - off)).abs() < 0.01 || (at - (high + off)).abs() < 0.01
    })
}

#[test]
fn every_line_of_the_table_stands_beside_the_shape_it_is_read_beside() {
    let mut wrong = Vec::new();
    for line in lines() {
        let first = only_change(&line.corners).unwrap();
        assert_eq!((first, line.corners.len() - first - 2), line.turns, "{}", line.name);
        for code in [1.0, 9.0] {
            let got = routed(&line.ends, &turning(code), &line.lengths);
            if !is_same(&got, &line.corners) {
                wrong.push(format!("{code} | {}\n    {got:?}\n    want {:?}", line.name, line.corners));
            }
        }
    }
    assert_none(&wrong);
}

/// The mirror images of the lines, left for right, top for bottom and both, are ours: the rule names an upright and a level leg, and no side.
#[test]
fn the_mirror_image_of_a_line_is_the_line_of_the_mirrored_shapes() {
    let mut wrong = Vec::new();
    for line in lines() {
        for (sx, sy) in [(-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let mirror = |(x, y): P| (sx * x, sy * y);
            let got = routed(&carried(&line.ends, mirror), &turning(1.0), &line.lengths);
            let want: Vec<P> = line.corners.iter().copied().map(mirror).collect();
            if !is_same(&got, &want) {
                wrong.push(format!("{sx} {sy} | {}\n    {got:?}\n    want {want:?}", line.name));
            }
        }
    }
    assert_none(&wrong);
}

/// The begin for the end is ours too. The shape that a line goes round is the same one from either end, so with boxes that overlap it runs along the same corners. With others the upright leg goes
/// to the shape that is the begin's, and the level one to the end's.
#[test]
fn the_line_drawn_the_other_way_goes_by_its_own_begin() {
    let mut wrong = Vec::new();
    for line in lines() {
        let [first, second] = line.ends.clone();
        let ends = [second, first];
        let mut got = routed(&ends, &turning(1.0), &line.lengths);
        let is_right = if line.overlaps {
            got.reverse();
            is_same(&got, &line.corners)
        } else {
            let [begin, end] = beside_which(&got, &ends, &line.lengths);
            got.len() == line.corners.len() && (length_of(&got) - length_of(&line.corners)).abs() < 0.05 && if line.is_upright { begin } else { end }
        };
        if !is_right {
            wrong.push(format!("{}\n    {got:?}", line.name));
        }
    }
    assert_none(&wrong);
}

/// In a group that lies on its side the leg that is upright on the page is level in the frame.
#[test]
fn in_a_group_on_its_side_every_line_is_the_same_on_the_page() {
    let over = |(x, y): P| (y, x);
    let lying = Turning { upright: Axis::X, ..turning(1.0) };
    let wrong: Vec<String> = lines()
        .into_iter()
        .filter_map(|line| {
            let got: Vec<P> = routed(&carried(&line.ends, over), &lying, &line.lengths.changed_over()).into_iter().map(over).collect();
            (!is_same(&got, &line.corners)).then(|| format!("{}\n    {got:?}", line.name))
        })
        .collect();
    assert_none(&wrong);
}

/// One end on the whole of its shape is as one on a point of it.
#[test]
fn a_line_with_one_end_on_a_whole_shape_goes_by_the_same_rule() {
    let mut wrong = Vec::new();
    for line in lines() {
        for which in [0, 1] {
            let mut ends = line.ends.clone();
            ends[which].1.whole = true;
            let got = routed(&ends, &turning(1.0), &line.lengths);
            if !is_same(&got, &line.corners) {
                wrong.push(format!("whole {which} | {}\n    {got:?}", line.name));
            }
        }
    }
    assert_none(&wrong);
}

/// Where the boxes overlap along the leg, a flowchart and an organization chart put it beside the shape that the line does not go round. The two styles that start level or upright do so after three turns,
/// and go by the way of the leg after two.
#[test]
fn the_other_styles_put_the_leg_beside_a_shape_of_their_own_where_the_boxes_overlap() {
    let mut wrong = Vec::new();
    for line in lines() {
        let by_way = if line.is_upright { 0 } else { 1 };
        let other = if line.turns.0 == 1 { 0 } else { 1 };
        let is_after_three = line.turns.0 == 3 || line.turns.1 == 3;
        for code in [3.0, 4.0, 5.0, 6.0, 10.0, 11.0, 12.0, 13.0, 21.0, 22.0] {
            let got = routed(&line.ends, &turning(code), &line.lengths);
            let wanted = if line.overlaps && (code < 20.0 || is_after_three) { other } else { by_way };
            // The leg stays where it was if there is no room for it beside that shape.
            if !beside_which(&got, &line.ends, &line.lengths)[wanted] && !is_same(&got, &plain(&line.ends, &line.lengths)) {
                wrong.push(format!("{code} | {}\n    {got:?}", line.name));
            }
        }
    }
    assert_none(&wrong);
}

#[test]
fn a_simple_style_with_a_direction_has_the_leg_half_way_between_the_shapes() {
    let mut wrong = Vec::new();
    let rows = tsv::rows(HALF_WAY);
    assert!(rows.len() > 30, "{} rows", rows.len());
    for row in rows {
        let (ends, want) = (["begin", "end"].map(|name| end(row.get(name))), corners_of(&row));
        let got = routed(&ends, &turning(numbers(row.get("style"))[0]), &lengths_of(&row));
        if !is_same(&got, &want) {
            wrong.push(format!("{} | {} {}\n    {got:?}\n    want {want:?}", row.get("style"), row.get("begin"), row.get("end")));
        }
    }
    assert_none(&wrong);
}

/// The lines that other styles draw beside a shape are as long in a simple style, with as many corners. The leg stands half way where the boxes leave room between them, and is as it was elsewhere.
#[test]
fn a_leg_half_way_makes_no_line_longer_whichever_way_it_is_drawn() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    for line in lines() {
        let [first, second] = line.ends.clone();
        for ends in [[first.clone(), second.clone()], [second, first]] {
            let was = plain(&ends, &line.lengths);
            for code in [17.0, 18.0, 19.0, 20.0] {
                let got = routed(&ends, &turning(code), &line.lengths);
                let at = only_change(&got).unwrap();
                let is_upright = (got[at].0 - got[at + 1].0).abs() < 1.0e-6;
                let [a, b] = ends.each_ref().map(|(_, facts)| span(facts.quad.as_ref().unwrap(), if is_upright { Axis::Y } else { Axis::X }));
                let (place, middle) = (if is_upright { got[at].0 } else { got[at].1 }, if a.1 < b.0 { (a.1 + b.0) / 2.0 } else { (b.1 + a.0) / 2.0 });
                let is_half_way = (place - middle).abs() < 1.0e-6;
                count += usize::from(is_half_way);
                let is_as_long = got.len() == was.len() && (length_of(&got) - length_of(&was)).abs() < 1.0e-6;
                if !is_as_long || (!is_half_way && got != was) {
                    wrong.push(format!("{code} | {}\n    {got:?}\n    was {was:?}", line.name));
                }
            }
        }
    }
    assert!(count > 100, "{count} legs half way");
    assert_none(&wrong);
}

/// Of every two sides of boxes near and far: the line is as long as it was, has as many corners, and stays off both boxes by as much as any other, whichever way it is drawn.
#[test]
fn a_leg_that_is_moved_makes_no_line_longer_and_brings_none_nearer_to_a_shape() {
    let boxes = [
        "0,0,25,19",
        "5,3,18,15",
        "26,0,51,19",
        "28,19,53,38",
        "30,24,62,30",
        "-33,8,-8,27",
        "13,-41,76,-5",
        "61,51,86,70",
        "-70,-60,-30,-40",
        "-6,-30,40,-24",
    ];
    let ends: Vec<(P, EndFacts)> = boxes.iter().flat_map(|of| ["L", "R", "B", "T"].map(|side| end(&format!("{side}:{of}")))).collect();
    let (mut wrong, mut count) = (Vec::new(), 0);
    for least in [0.0, LEAST] {
        let lengths = Lengths::of_turns(MM, (7.5, 7.5), (2.5, 2.5)).no_less_than(least);
        for (begin, last) in ends.iter().flat_map(|begin| ends.iter().map(move |last| (begin, last))) {
            let pair = [begin.clone(), last.clone()];
            let ways = pair.each_ref().map(|(_, facts)| facts.dir.unwrap());
            if begin.1.quad == last.1.quad || ways[0] == ways[1].opposite() {
                continue;
            }
            let (was, got) = (plain(&pair, &lengths), routed(&pair, &turning(1.0), &lengths));
            count += usize::from(was != got);
            let quads = pair.each_ref().map(|(_, facts)| facts.quad.unwrap());
            let is_fine = was == got
                || (got.len() == was.len()
                    && (length_of(&got) - length_of(&was)).abs() < 1.0e-6
                    && flaws(&got) == 0
                    && clear(&got, &quads.iter().collect::<Vec<_>>(), lengths.clearance));
            if !is_fine {
                wrong.push(format!("{:?} to {:?}\n    {got:?}\n    was {was:?}", begin.0, last.0));
            }
        }
    }
    assert!(count > 100, "{count} legs moved");
    assert_none(&wrong);
}

/// Shapes with less than two turns between them have no place for the leg that is off both, and lines of other turns have no such leg.
#[test]
fn a_line_with_no_room_or_no_such_leg_stays() {
    let lengths = Lengths::of_turns(MM, (7.5, 7.5), (2.5, 2.5));
    let near = [end("T:0,0,25,19"), end("L:30,-40,55,-21")];
    assert_eq!(routed(&near, &turning(1.0), &lengths), plain(&near, &lengths), "5 mm between the boxes");
    for (what, begin, last) in [("one bend", "R:0,0,25,19", "B:60,40,85,59"), ("two turns to one side", "R:0,0,25,19", "R:60,40,85,59")] {
        let ends = [end(begin), end(last)];
        assert_eq!(only_change(&plain(&ends, &lengths)), None, "{what}");
        assert_eq!(routed(&ends, &turning(1.0), &lengths), plain(&ends, &lengths), "{what}");
    }
}
