use diacraft_testkit_base::tsv::{self, Row};

use super::*;
use crate::draw::route::{Axis, Dir, across, flaws};
use crate::draw::route_clear::Quad;
use crate::draw::style::route_style_of;

/// The places and the corners that a script of the rule by the author of its text gives them.
const TABLE: &str = include_str!("turns.tsv");

/// How a line of style `code` turns on a page of one drawing inch to an inch on paper, `avenue` between its shapes.
fn turning(code: f64, avenue: f64) -> Turning {
    Turning { style: route_style_of(code), is_curved: false, upright: Axis::Y, avenue, per_inch: 1.0 }
}

fn lengths(avenue: f64, node: f64) -> Lengths {
    Lengths::of_turns(1.0, (avenue, avenue), (node, node))
}

/// An end of a row of the table: a free place, or the middle of a side of a box.
fn end(text: &str, is_whole: bool) -> (P, EndFacts) {
    let numbers = |text: &str| -> Vec<f64> { text.split(',').map(|n| n.parse().unwrap()).collect() };
    let Some((side, sides)) = text.split_once(':') else {
        let at = numbers(text);
        return ((at[0], at[1]), EndFacts::default());
    };
    let [left, bottom, right, top] = numbers(sides)[..] else { panic!("{text}") };
    let quad: Quad = [(left, bottom), (right, bottom), (right, top), (left, top)];
    let (x, y) = ((left + right) / 2.0, (bottom + top) / 2.0);
    let (at, dir) = match side {
        "L" => ((left, y), Dir::Left),
        "R" => ((right, y), Dir::Right),
        "B" => ((x, bottom), Dir::Down),
        _ => ((x, top), Dir::Up),
    };
    (at, EndFacts { dir: Some(dir), quad: Some(quad), whole: is_whole, has_points: true, ..EndFacts::default() })
}

/// The two ends of a row, the way it turns and the lengths of its page.
fn asked(row: &Row) -> ([(P, EndFacts); 2], Turning, Lengths) {
    let is_whole = row.get("kind").starts_with("whole");
    let ends = ["begin", "end"].map(|end_of| end(row.get(end_of), is_whole));
    (ends, turning(row.f64("style"), row.f64("avenue")), lengths(row.f64("avenue"), row.f64("node")))
}

fn near_all(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 2.0e-6 && (p.1 - q.1).abs() < 2.0e-6)
}

#[test]
fn lines_run_as_the_rule_has_them_at_every_place_of_the_table() {
    let rows = tsv::rows(TABLE);
    let mut wrong = Vec::new();
    for row in &rows {
        let ([(b, from), (e, to)], turning, lengths) = asked(row);
        let is_on_sides = from.whole && to.whole && from.dir == to.dir.map(Dir::opposite);
        let (got, _) = right_angle([b, e], [&from, &to], is_on_sides, &turning, &lengths);
        let want: Vec<P> = row
            .get("points")
            .split(' ')
            .map(|p| {
                let (x, y) = p.split_once(',').unwrap();
                (x.parse().unwrap(), y.parse().unwrap())
            })
            .collect();
        if !near_all(&got, &want) {
            let cells: Vec<&str> = ["kind", "style", "avenue", "node", "begin", "end", "points"].map(|cell| row.get(cell)).to_vec();
            wrong.push(format!("{}\n    but runs {got:?}", cells.join(" ")));
        }
    }
    assert!(rows.len() > 1000, "{} rows", rows.len());
    let shown = wrong.iter().take(20).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{} of {} lines run another way:\n{shown}", wrong.len(), rows.len());
}

#[test]
fn in_a_group_that_lies_on_its_side_every_line_is_the_same_on_the_page() {
    let over = |(x, y): P| (y, x);
    let turned = |end: &EndFacts| EndFacts {
        dir: end.dir.map(|dir| match dir {
            Dir::Right => Dir::Up,
            Dir::Up => Dir::Right,
            Dir::Left => Dir::Down,
            Dir::Down => Dir::Left,
        }),
        quad: end.quad.map(|quad| quad.map(over)),
        ..end.clone()
    };
    for row in tsv::rows(TABLE) {
        let ([(b, from), (e, to)], turning, lengths) = asked(&row);
        let is_on_sides = from.whole && to.whole && from.dir == to.dir.map(Dir::opposite);
        let (on_page, other) = right_angle([b, e], [&from, &to], is_on_sides, &turning, &lengths);
        let lying = Turning { upright: across(turning.upright), ..turning };
        let (in_group, other_in_group) =
            right_angle([over(b), over(e)], [&turned(&from), &turned(&to)], is_on_sides, &lying, &lengths.changed_over());
        let back: Vec<P> = in_group.into_iter().map(over).collect();
        assert!(near_all(&back, &on_page), "{} {} {}: {back:?} and on the page {on_page:?}", row.get("style"), row.get("begin"), row.get("end"));
        assert_eq!(other.map(|path| path.len()), other_in_group.map(|path| path.len()));
    }
}

#[test]
fn every_line_is_made_of_level_and_upright_legs_and_never_runs_back_over_itself() {
    let sides = ["L", "R", "B", "T"];
    let boxes = ["0,0,1,0.75", "0.2,0.1,0.7,0.6", "1,0,2,0.75", "1.1,0.75,2.1,1.5", "-1.3,0.3,-0.3,1.05", "0.5,-1.6,3,-0.2", "2.4,2,3.4,2.75"];
    let places = ["2,3", "0.5,2", "-1,0.375", "1.05,0.4", "0.5,-0.05", "3,0.375", "1.2,0.9"];
    let on_boxes = boxes.iter().flat_map(|of| sides.iter().map(move |side| format!("{side}:{of}")));
    let ends: Vec<String> = on_boxes.chain(places.iter().map(ToString::to_string)).collect();
    let mut wrong = Vec::new();
    for code in [1.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 17.0, 18.0, 21.0, 22.0] {
        for begin in &ends {
            for last in &ends {
                for is_whole in [false, true] {
                    let ((b, from), (e, to)) = (end(begin, is_whole), end(last, is_whole));
                    // The rule has a line that runs straight back into the shape its end lies in.
                    let (got, _) = right_angle([b, e], [&from, &to], false, &turning(code, 0.375), &lengths(0.375, 0.125));
                    let is_slant = is_whole && matches!(code, 7.0 | 8.0) && got.len() == 2;
                    let is_square = got.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-9 || (leg[0].1 - leg[1].1).abs() < 1.0e-9);
                    if near(b, e) {
                        continue;
                    }
                    if got.first() != Some(&b) || got.last() != Some(&e) || got.len() > 8 || !(is_square || is_slant) || flaws(&got) > 0 {
                        wrong.push(format!("{code} from {begin} to {last}, whole {is_whole}: {got:?}"));
                    }
                }
            }
        }
    }
    let shown = wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{} lines are flawed:\n{shown}", wrong.len());
}

#[test]
fn hostile_numbers_do_not_panic_or_grow() {
    let (at, held) = end("R:0,0,1,0.75", true);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e300, -1.0e300, 1.0e-300] {
        for code in 0..=22 {
            for spaced in [0.375, bad] {
                let (turning, lengths) = (turning(f64::from(code), spaced), lengths(spaced, spaced));
                let broken = EndFacts { quad: Some([(bad, 0.0), (1.0, bad), (bad, bad), (0.0, 1.0)]), ..held.clone() };
                for (first, last) in
                    [(&held, &EndFacts::default()), (&broken, &held), (&EndFacts::default(), &EndFacts::default()), (&broken, &broken)]
                {
                    for place in [(bad, 0.0), (0.5, bad), (bad, bad), (3.0, 3.0)] {
                        assert!(right_angle([at, place], [first, last], true, &turning, &lengths).0.len() <= 8);
                        assert!(right_angle([place, at], [last, first], false, &turning, &lengths).0.len() <= 8);
                    }
                }
            }
        }
    }
}
