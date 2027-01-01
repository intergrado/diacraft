use egui::pos2;

use super::*;
use crate::stencils::accents::{Accents, ROOM};
use crate::stencils::render_agreement::every_builtin_master;
use crate::stencils::{Figure, MasterInfo, figure_of};

/// The pen of a tile.
fn pen() -> Stroke {
    Stroke::new(1.35, egui::Color32::WHITE)
}

/// The straight pieces `shapes` paint, each with how far from it a place of the line may lie to be on it.
fn painted(shapes: &[Shape]) -> Vec<([Pos2; 2], f32)> {
    const ON: f32 = 0.02;
    let mut all = Vec::new();
    for shape in shapes {
        match shape {
            Shape::LineSegment { points, .. } => all.push((*points, ON)),
            Shape::Path(path) => {
                all.extend(path.points.windows(2).map(|pair| ([pair[0], pair[1]], ON)));
                if path.closed {
                    all.push(([path.points[path.points.len() - 1], path.points[0]], ON));
                }
            }
            Shape::Vec(shapes) => all.extend(painted(shapes)),
            // The dots of a level or an upright row are squares of whole pixels, at most half a pixel beside the line.
            Shape::Mesh(squares) => all.extend(squares.vertices.chunks(4).map(|corners| {
                let square = egui::Rect::from_points(&corners.iter().map(|v| v.pos).collect::<Vec<_>>());
                ([square.center(); 2], square.width() / 2.0 + 0.5)
            })),
            // The round corner of a line that turns back on itself.
            Shape::Circle(_) => {}
            other => panic!("a line is drawn as {other:?}"),
        }
    }
    all
}

/// How many marks `ink` makes along `line`, and whether it covers all of it.
fn marks_along(line: &[Pos2], ink: &[([Pos2; 2], f32)]) -> (usize, bool) {
    let on = |p: Pos2| {
        ink.iter().any(|([a, b], reach)| {
            let (run, to) = (*b - *a, p - *a);
            let at = if run.length_sq() > 0.0 { (to.dot(run) / run.length_sq()).clamp(0.0, 1.0) } else { 0.0 };
            (to - run * at).length() < *reach
        })
    };
    let mut places = Vec::new();
    for pair in line.windows(2) {
        let steps = ((pair[0].distance(pair[1]) / 0.1).ceil() as usize).max(1);
        places.extend((0..steps).map(|step| on(pair[0].lerp(pair[1], (step as f32 + 0.5) / steps as f32))));
    }
    let begun = places.iter().enumerate().filter(|(at, inked)| **inked && (*at == 0 || !places[at - 1])).count();
    (begun, places.iter().all(|inked| *inked))
}

/// The marks on each stretch of `line` drawn with the pattern `number`: 1 for a stretch that is whole.
fn marks_of(line: &[Pos2], number: u8) -> Vec<usize> {
    let ink = painted(&patterned(vec![line.to_vec()], pen(), dashes(number).unwrap(), 1.0));
    stretches(line).0.iter().map(|stretch| marks_along(&stretch.points, &ink).0).collect()
}

#[test]
fn the_pattern_table_gives_marks_and_gaps_and_a_solid_line_none() {
    assert_eq!(dashes(1), None);
    assert_eq!(dashes(0), None, "a line of pattern 0 is drawn solid on a tile");
    assert_eq!(dashes(2), Some(&[7_u8, 5][..]));
    assert_eq!(dashes(3), Some(&[0_u8, 5][..]));
    assert_eq!(dashes(4), Some(&[7_u8, 5, 0, 5][..]));
    assert_eq!(dashes(23), Some(&[1_u8, 2][..]));
    assert_eq!(dashes(24), None);
    assert_eq!(dashes(254), None);
    assert!((2..=23).all(|p| dashes(p).is_some_and(|t| t.len() % 2 == 0 && t.len() >= 2)), "marks and gaps in pairs");
}

#[test]
fn a_short_line_has_smaller_dashes_that_begin_and_end_with_it() {
    let line = [pos2(0.0, 0.0), pos2(33.0, 0.0)];
    assert_eq!(marks_of(&line, 2), [4]);
    let ink = painted(&patterned(vec![line.to_vec()], pen(), dashes(2).unwrap(), 1.0));
    assert_eq!((ink[0].0[0], ink.len()), (line[0], 4));
    assert!(ink[3].0[1].distance(line[1]) < 0.01, "{ink:?}");
    // A line with room for the dashes of the table has them as long as they are there.
    let long = vec![pos2(0.0, 0.0), pos2(100.0, 0.0)];
    assert_eq!(patterned(vec![long], pen(), dashes(2).unwrap(), 1.0).len(), 9);
}

#[test]
fn a_stretch_with_no_room_for_four_marks_is_whole_and_the_others_are_broken() {
    // A connector with a short end under its arrowhead.
    let elbow = [pos2(0.0, 0.0), pos2(16.0, 0.0), pos2(16.0, 33.0), pos2(24.0, 33.0)];
    let marks = marks_of(&elbow, 2);
    assert!(marks[0] >= 4 && marks[1] >= 4 && marks[2] == 1, "{marks:?}");
    // A box that is flat: its long sides are broken, and each short side is one line with no gap at its corners.
    let flat = [pos2(0.0, 0.0), pos2(33.0, 0.0), pos2(33.0, 7.0), pos2(0.0, 7.0), pos2(0.0, 0.0)];
    assert_eq!(marks_of(&flat, 7).iter().filter(|marks| **marks == 1).count(), 2);
    // A small ring of dots, and one that is large enough.
    let ring = |radius: f32| {
        (0..=48).map(|k| pos2(0.0, 0.0) + egui::Vec2::angled(std::f32::consts::TAU * (k % 48) as f32 / 48.0) * radius).collect::<Vec<_>>()
    };
    assert_eq!(marks_of(&ring(1.6), 3), [1]);
    assert!(marks_of(&ring(16.0), 3)[0] > 10);
    assert!(!is_broken(&ring(1.6), 1.35, dashes(3).unwrap()) && is_broken(&ring(16.0), 1.35, dashes(3).unwrap()));
}

/// A file's line may run a million tiles out, or run over itself a thousand times: it is drawn whole, and not as a shape for each of its dashes.
#[test]
fn a_line_that_runs_far_out_of_the_tile_is_not_broken_into_dashes() {
    let table = dashes(2).unwrap();
    let line = |to: f32| vec![egui::pos2(0.0, 0.0), egui::pos2(to, 0.0)];
    let across = |to: f32| patterned(vec![line(to)], pen(), table, 1.0).len();
    assert!(across(33.0) > 2);
    for far in [1.0e4, 1.0e30, f32::INFINITY, f32::NAN] {
        assert_eq!(across(far), 1, "{far}");
    }
    assert!(patterned(vec![line(33.0); 10], pen(), table, 1.0).len() > 20);
    assert_eq!(patterned(vec![line(33.0); 1_000], pen(), table, 1.0).len(), 1_000);
    // A pen of no width has no dashes.
    assert_eq!(patterned(vec![line(33.0)], Stroke::new(0.0, egui::Color32::WHITE), table, 1.0).len(), 1);
}

/// What is wrong with the broken lines of `figure` on a tile: a stretch with some marks and fewer than four.
fn faults(figure: &Figure) -> Vec<String> {
    let (_, (w, h)) = figure.shown();
    let point = ROOM / w.max(h);
    let Accents { broken_areas, broken_lines, pen, .. } = &figure.accents;
    let pen = Stroke::new(pen.width(), egui::Color32::WHITE);
    let areas = broken_areas.iter().map(|(at, number)| (&figure.areas[*at].0, *number));
    let lines = broken_lines.iter().map(|(at, number)| (&figure.lines[*at], *number));
    let own = figure.lines.iter().filter(|_| figure.pattern != 1).map(|line| (line, figure.pattern));
    let mut faults = Vec::new();
    for (path, number) in areas.chain(lines).chain(own) {
        let line: Vec<Pos2> = path.iter().map(|p| pos2((p.0 * point) as f32, (p.1 * point) as f32)).collect();
        let ink = painted(&patterned(vec![line.clone()], pen, dashes(number).unwrap(), 1.0));
        for stretch in stretches(&line).0 {
            let (marks, is_whole) = marks_along(&stretch.points, &ink);
            if marks < 4 && !is_whole {
                faults.push(format!("{marks} marks of pattern {number} on {:.0} points", length(&stretch.points)));
            }
        }
    }
    faults
}

#[test]
fn no_tile_of_a_built_in_master_breaks_a_line_into_fewer_than_four_marks() {
    let masters = every_builtin_master();
    let check = |part: &[MasterInfo]| {
        let figures = part.iter().filter_map(|master| Some((&master.id, figure_of(master)?)));
        figures.map(|(id, figure)| (id.clone(), faults(&figure))).filter(|(_, faults)| !faults.is_empty()).collect::<Vec<_>>()
    };
    let found: Vec<(String, Vec<String>)> = std::thread::scope(|scope| {
        let parts: Vec<_> = masters.chunks(masters.len().div_ceil(4)).map(|part| scope.spawn(move || check(part))).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    assert!(found.is_empty(), "{} tiles: {found:#?}", found.len());
}
