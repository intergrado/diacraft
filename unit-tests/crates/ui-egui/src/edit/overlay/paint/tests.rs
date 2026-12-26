use egui::{Color32, Rect};
use serde_json::json;

use super::*;

/// What a drag of a group draws is what its members paint: a BPMN gateway is its diamond and the box its name is typed in, and the markers it hides at its default Shape Data are not drawn
/// (nor their boxes).
#[test]
fn the_preview_of_a_group_draws_what_its_members_paint_and_nothing_of_the_markers_they_hide() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let dropped = session.execute("shape.drop", &json!({"master": "bpmn.gateway", "page": page, "x": 4.0, "y": 3.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let items = preview_items(&scene, &[id]);
    assert!(items.iter().any(|item| item.hidden), "the gateway has hidden markers");
    for item in items.iter().filter(|item| item.hidden) {
        assert!(preview_paths(item).is_empty(), "a marker nobody can see has no part in a preview");
    }
    let paths: Vec<Vec<P>> = items.iter().copied().flat_map(preview_paths).collect();
    assert_eq!(paths.len(), 2, "the diamond, and the box of the name: {paths:?}");
    let mut lengths: Vec<usize> = paths.iter().map(Vec::len).collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [4, 5], "a box has four corners and the diamond's outline comes back to its first: {paths:?}");
}

/// 2,500 shapes stretched as one paint no more previews than a drag draws, 2,000 in all: the shapes share the one allowance.
#[test]
fn two_thousand_five_hundred_shapes_stretched_as_one_paint_two_thousand_previews_in_all() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let drops: Vec<serde_json::Value> = (0..2_500_usize)
        .map(|i| {
            let (x, y) = (0.4 + (i % 50) as f64 * 0.25, 0.4 + (i / 50) as f64 * 0.25);
            json!({"command": "shape.drop", "params": {"master": "rectangle", "page": page, "x": x, "y": y}})
        })
        .collect();
    for batch in drops.chunks(250) {
        session.execute("command.batch", &json!({"commands": batch, "label": "Shapes"})).unwrap();
    }
    let doc = session.document().unwrap();
    let ids: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids.len(), 2_500, "every shape is in the set");
    let scene = Scene::build_all(doc, page, session.revision()).unwrap();
    let stretch = Stretch { lo: (0.0, 0.0), nlo: (0.0, 0.0), s: (1.0, 1.0) };
    let painted: usize = stretched_items(&scene, &ids, &stretch).iter().flat_map(|(item, _)| preview_paths(item)).count();
    assert_eq!(painted, 2_000, "the shapes of a stretch share the drag's allowance of previews");
}

/// The points of each path that stands for shape `id` in the preview of a drag, the fills read as when one begins, the shortest first.
fn dragged_lengths(session: &diacraft_engine::Session, page: u32, id: u32) -> Vec<usize> {
    let doc = session.document().unwrap();
    let scene = Scene::build(doc, page, session.revision()).unwrap();
    scene.read_fills(doc, &[id]);
    let mut lengths: Vec<usize> = preview_items(&scene, &[id]).into_iter().flat_map(preview_paths).map(|path| path.len()).collect();
    lengths.sort_unstable();
    lengths
}

/// A gate valve of Pipes and Valves stands on a white box with no line, which covers the pipe under it: its preview is the bow tie and its stem, with no box. The box shows where the
/// paper would show it (a light grey fill), where it has a line, and where it is all there is.
#[test]
fn a_white_box_with_no_line_is_no_part_of_a_preview_and_one_that_shows_or_stands_alone_is() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    session.execute("stencil.open", &json!({"id": "valves-1"})).unwrap();
    let id_of = |answer: serde_json::Value| u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let valve_params = json!({"stencil": "valves-1", "master": "valves-1.gate-valve", "page": page, "x": 4.0, "y": 5.0});
    let valve = id_of(session.execute("shape.drop", &valve_params).unwrap());
    assert_eq!(dragged_lengths(&session, page, valve), [2, 4, 4], "the two triangles and the stem, and no box");

    let grey = json!({"ids": [valve], "page": page, "fill": "#D9D9D9"});
    session.execute("shape.format", &grey).unwrap();
    assert_eq!(dragged_lengths(&session, page, valve), [2, 4, 4, 5], "a light grey box shows on the paper");
    session.execute("edit.undo", &json!({})).unwrap();

    let lined = json!({"id": valve, "page": page, "cell": "Geometry1.NoLine", "formula": "0"});
    session.execute("sheet.set_cell", &lined).unwrap();
    assert_eq!(dragged_lengths(&session, page, valve), [2, 4, 4, 5], "a white box with a line is outlined");

    let alone = id_of(session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 2.0, "y": 2.0})).unwrap());
    session.execute("sheet.set_cell", &json!({"id": alone, "page": page, "cell": "LinePattern", "formula": "0"})).unwrap();
    assert_eq!(dragged_lengths(&session, page, alone), [5], "a white box that is all there is stays");
}

/// The ends of the dashes among `shapes`.
fn ends_of(shapes: &[Shape]) -> Vec<[Pos2; 2]> {
    shapes.iter().filter_map(|shape| if let Shape::LineSegment { points, .. } = shape { Some(*points) } else { None }).collect()
}

/// What `clipped_dashes` draws of `points` in `area` is what `Shape::dashed_line` draws of them, without the dashes outside `area`: the same ends, in the same order.
fn assert_the_whole_lines_dashes(area: Rect, points: &[Pos2]) {
    let stroke = Stroke::new(1.0, Color32::WHITE);
    let shown = area.expand(stroke.width.max(1.0));
    let whole: Vec<[Pos2; 2]> =
        ends_of(&Shape::dashed_line(points, stroke, 5.0, 3.0)).into_iter().filter(|[a, b]| Rect::from_two_pos(*a, *b).intersects(shown)).collect();
    let drawn = ends_of(&clipped_dashes(area, points, stroke, 5.0, 3.0));
    assert!(!whole.is_empty(), "the line shows");
    assert_eq!(drawn.len(), whole.len(), "{drawn:?} against {whole:?}");
    for (d, w) in drawn.iter().zip(&whole) {
        assert!((d[0] - w[0]).length() < 1.0e-2 && (d[1] - w[1]).length() < 1.0e-2, "{d:?} against {w:?}");
    }
}

#[test]
fn a_line_that_starts_outside_the_area_keeps_the_step_of_its_dashes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    assert_the_whole_lines_dashes(area, &[pos2(-1003.0, 50.0), pos2(500.0, 53.0)]);
}

#[test]
fn the_step_of_the_dashes_is_carried_over_corners_outside_the_area() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 400.0));
    assert_the_whole_lines_dashes(area, &[pos2(10.0, 200.0), pos2(10.0, -1005.0), pos2(301.0, -1005.0), pos2(301.0, 200.0)]);
}

#[test]
fn a_segment_that_misses_the_area_has_no_dashes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    assert!(clipped_dashes(area, &[pos2(200.0, 0.0), pos2(300.0, 90.0)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0).is_empty());
}

#[test]
fn a_line_with_a_point_that_is_not_a_number_has_no_dashes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let points = [pos2(10.0, 10.0), pos2(bad, 50.0)];
        assert!(clipped_dashes(area, &points, Stroke::new(1.0, Color32::WHITE), 5.0, 3.0).is_empty(), "{bad}");
    }
}

/// A line of 2^27 points and more, where a dash is less than the next place that an `f32` holds, costs no more than one across the area, and its dashes stand
/// in step with the far end of the line: 8 points apart from a whole number of periods. 960,000,000 points is 1,000,000 inches at 1,000 percent.
#[test]
fn a_line_longer_than_a_coordinate_holds_in_whole_points_costs_what_the_area_shows_and_keeps_its_step() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    for far in [134_217_728.0_f32, 960_000_000.0] {
        let drawn = ends_of(&clipped_dashes(area, &[pos2(-far, 50.0), pos2(far, 50.0)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0));
        assert!((12..=15).contains(&drawn.len()), "{far}: {} dashes across 102 points", drawn.len());
        for [a, b] in drawn {
            let off = a.x.rem_euclid(8.0);
            assert!(off.min(8.0 - off) < 1.0e-3 && (b.x - a.x - 5.0).abs() < 1.0e-3, "{far}: a dash from {} to {}", a.x, b.x);
        }
    }
}

/// The dashes of a line that runs through the view from 4.8e17 points away on either side (a shape 1e16 inches wide, outlined): an `f64` steps by 64 there, more than a dash and its
/// gap, so the walk counts the periods the view holds and places each dash from where the part in view begins.
#[test]
fn a_dashed_line_from_immensely_far_off_comes_back_with_the_dashes_the_view_holds() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    let stroke = Stroke::new(1.0, Color32::WHITE);
    let drawn = ends_of(&clipped_dashes(area, &[pos2(-4.8e17, 50.0), pos2(4.8e17, 50.0)], stroke, 5.0, 3.0));
    assert!((124..=127).contains(&drawn.len()), "{} dashes across 1,002 points", drawn.len());
    for (k, [a, b]) in drawn.iter().enumerate() {
        assert!((b.x - a.x - 5.0).abs() < 1.0e-3 && a.y == 50.0 && b.y == 50.0, "dash {k} from {a:?} to {b:?}");
    }
    // One period after another across the view, not all on one spot.
    assert!(drawn.windows(2).all(|w| (w[1][0].x - w[0][0].x - 8.0).abs() < 1.0e-3), "{drawn:?}");
    assert!(drawn.first().is_some_and(|[a, _]| a.x <= 7.0) && drawn.last().is_some_and(|[_, b]| b.x >= 990.0), "{drawn:?}");
}

/// The same line at a zoom where the sum that finds the place in view is coarser than the view: along an axis the line's own ends say what shows.
#[test]
fn a_dashed_line_along_an_axis_shows_across_the_view_however_far_its_ends_are() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    let stroke = Stroke::new(1.0, Color32::WHITE);
    for far in [1.2e19_f32, 1.0e30, f32::MAX] {
        let across = ends_of(&clipped_dashes(area, &[pos2(far, 50.0), pos2(-far, 50.0)], stroke, 5.0, 3.0));
        assert!((124..=127).contains(&across.len()), "{far}: {} dashes across 1,002 points", across.len());
        // A dash may run past the edge of the view by its own length, where the painter clips it.
        assert!(across.iter().all(|[a, b]| (-6.0..=1006.0).contains(&a.x) && (-6.0..=1006.0).contains(&b.x)), "{far}: {across:?}");
        let down = ends_of(&clipped_dashes(area, &[pos2(500.0, -far), pos2(500.0, far)], stroke, 5.0, 3.0));
        assert!((12..=14).contains(&down.len()), "{far}: {} dashes down 102 points", down.len());
    }
}

/// The dots of an extension line are made along the part of it in view, which stays in view however far the line's ends lie: `Shape::dotted_line` walks what it is given dot by dot in
/// `f32`, and a part of millions of points would not end.
#[test]
fn the_part_of_a_far_line_that_is_dotted_stays_in_the_view() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    // Ends a shade more than a whole 2^57 apart: the shares of the line where it enters and leaves the view round to two different `f32`.
    let step = 2.0_f32.powi(34);
    let (a, b) = (pos2(-8_388_609.0 * step, 50.0), pos2(8_388_608.0 * step, 50.0));
    let (from, to) = cut_to(area, a, b).expect("the line crosses the view");
    assert!(area.contains(from) && area.contains(to), "from {from:?} to {to:?}");
    assert!(to.x - from.x > 990.0, "the whole width of the view: from {from:?} to {to:?}");
}

/// A group among several shapes stretched as one draws its members as the release leaves them, a member that repositions keeping its size.
#[test]
fn a_group_in_a_set_draws_its_members_as_the_release_leaves_them() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let mut run = |command: &str, params: serde_json::Value| session.execute(command, &params).unwrap_or_else(|e| panic!("`{command}`: {e}"));
    let drawn = |answer: serde_json::Value| u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let a = drawn(run("shape.draw", json!({"page": page, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})));
    let b = drawn(run("shape.draw", json!({"page": page, "tool": "rectangle", "points": [[3.0, 1.0], [4.0, 2.0]]})));
    let g = drawn(run("shape.group", json!({"ids": [a, b], "page": page})));
    let c = drawn(run("shape.draw", json!({"page": page, "tool": "rectangle", "points": [[5.0, 1.0], [6.0, 2.0]]})));
    run("shape.set_behavior", json!({"ids": [a], "in_group": "reposition", "page": page}));
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    // The joint box of the set, stretched twice across and one and a half times up from its lower left corner.
    let (lo, size) = ((1.0, 1.0), (5.0, 1.0));
    let stretch = Stretch { lo, nlo: lo, s: (2.0, 1.5) };
    let shown: Vec<Vec<P>> = stretched_items(&scene, &[g, c], &stretch)
        .iter()
        .flat_map(|(item, go)| preview_paths(item).into_iter().map(|path| path.iter().map(|p| go.point(&stretch, *p)).collect()))
        .collect();
    session
        .execute("shape.resize", &json!({"page": page, "ids": [g, c], "x": lo.0, "y": lo.1, "width": size.0 * 2.0, "height": size.1 * 1.5}))
        .unwrap();
    let after = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let now: Vec<Vec<P>> = preview_items(&after, &[g, c]).into_iter().flat_map(preview_paths).collect();
    assert_eq!(shown.len(), now.len(), "paths");
    for (k, (preview, released)) in shown.iter().zip(&now).enumerate() {
        for (p, q) in preview.iter().zip(released) {
            assert!((p.0 - q.0).abs() < 1.0e-6 && (p.1 - q.1).abs() < 1.0e-6, "path {k}: the preview at {p:?}, the shape at {q:?}");
        }
    }
}

/// Far enough out along a line, the next place that an `f64` holds is more than a period on. The call still comes back, with no more dashes than cross the area's
/// diagonal.
#[test]
fn a_line_so_long_that_a_period_is_lost_in_a_place_on_it_ends_with_no_more_dashes_than_the_area_holds() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    let drawn = ends_of(&clipped_dashes(area, &[pos2(-4.8e17, 50.0), pos2(4.8e17, 50.0)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0));
    assert!((1..=128).contains(&drawn.len()), "{} dashes", drawn.len());
}

#[test]
fn a_sloping_line_so_long_that_a_period_is_lost_in_a_place_on_it_ends_too() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    let drawn = ends_of(&clipped_dashes(area, &[pos2(-4.8e17, -2.4e17), pos2(4.8e17, 2.4e17)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0));
    assert!((1..=128).contains(&drawn.len()), "{} dashes", drawn.len());
}

#[test]
fn a_line_of_a_thousand_million_points_has_a_dash_at_every_period_across_the_area() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    let drawn = ends_of(&clipped_dashes(area, &[pos2(-5.0e8, 50.0), pos2(5.0e8, 50.0)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0));
    assert_eq!(drawn.len(), 126, "{drawn:?}");
    for (n, [a, b]) in (0_u8..).zip(drawn) {
        let x = f32::from(n) * 8.0;
        assert!((a - pos2(x, 50.0)).length() < 1.0e-3 && (b - pos2(x + 5.0, 50.0)).length() < 1.0e-3, "dash {n} from {a:?} to {b:?}");
    }
}

#[test]
fn a_far_line_with_a_point_that_is_not_a_number_comes_back_with_no_shapes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 100.0));
    assert!(clipped_dashes(area, &[pos2(-4.8e17, 50.0), pos2(4.8e17, f32::NAN)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0).is_empty());
}

/// Both ends of what `cut_to` keeps of the line from `a` to `b` lie inside `area`, and the dotted line between them shows and holds no more dots
/// than the area's width holds.
fn assert_cut_keeps_the_shown_dots(area: Rect, a: Pos2, b: Pos2) {
    let (p, q) = cut_to(area, a, b).expect("the line crosses the area");
    assert!(area.contains(p) && area.contains(q), "{p:?} and {q:?} lie outside {area:?}");
    let dots = Shape::dotted_line(&[p, q], Color32::WHITE, DOT_GAP, DOT).len();
    let most = (area.width() / DOT_GAP) as usize + 2;
    assert!((1..=most).contains(&dots), "{} dots between {p:?} and {q:?}", dots);
}

#[test]
fn a_far_horizontal_extension_line_is_cut_to_the_area_with_no_more_dots_than_it_holds() {
    let area = Rect::from_min_max(pos2(10.0, 0.0), pos2(1010.0, 100.0));
    assert_cut_keeps_the_shown_dots(area, pos2(-4.8e17, 50.0), pos2(4.8e17, 50.0));
}

#[test]
fn a_far_slanted_extension_line_is_cut_to_the_area_with_no_more_dots_than_it_holds() {
    let area = Rect::from_min_max(pos2(10.0, 0.0), pos2(1010.0, 100.0));
    assert_cut_keeps_the_shown_dots(area, pos2(-4.8e17, -4.8e17), pos2(4.8e17, 4.8e17));
}

#[test]
fn cut_to_keeps_a_line_inside_the_area_as_it_is_and_drops_one_that_misses_it() {
    let area = Rect::from_min_max(pos2(10.0, 0.0), pos2(1010.0, 100.0));
    let line = (pos2(100.0, 50.0), pos2(900.0, 50.0));
    assert_eq!(cut_to(area, line.0, line.1), Some(line));
    assert_eq!(cut_to(area, pos2(100.0, 200.0), pos2(900.0, 200.0)), None);
}
