use super::super::tests::{grouped, stencils_master};
use super::super::*;
use crate::edit::geom::union;
use crate::edit::scene::Kind as ItemKind;

/// The master `name` of the bundled stencil that holds it, which is looked up in the table, and its figure.
fn bundled_figure(name: &str) -> Figure {
    let (stencil, master) = diacraft_engine::stencil::bundled_rows::rows()
        .iter()
        .find_map(|row| {
            let mut session = Session::new();
            session.execute("stencil.open", &json!({"id": row.id})).unwrap();
            let list = parse(&session.execute("stencil.list", &json!({})).unwrap());
            let master = list.iter().find(|s| s.id == row.id)?.masters.iter().find(|m| m.name == name)?.clone();
            Some((row.id, master))
        })
        .unwrap();
    Scratch::open_bundled(stencil, &Session::new()).unwrap().figure(&master).unwrap()
}

/// How much more the triangles of an area cover than the ring of it encloses, in shares of the figure's box: 0 where the fill is the ring and no more.
fn overshoot((points, triangles): &(Vec<P>, Vec<[usize; 3]>)) -> f64 {
    let ring = points.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>().abs() / 2.0;
    let covered: f64 = triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (points[t[0]], points[t[1]], points[t[2]]);
            ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
        })
        .sum();
    covered - ring
}

/// The fill of a crop is its rings: Almond joins holes to its outlines by bridges, and the triangles of each ring cover it and no more. So do those of every ring of every crop of the
/// garden stencils but one: a corner that encloses nothing is cut off without a triangle, so a ring has at most a triangle for each corner but two. The one is a ring of Thyme that crosses
/// itself: its cutting ends in a fan, as `triangulate` says of such a polygon, and the fill spills from the fan (docs/gaps.md). It passes the place (0.6692, 0.4356) of its member three
/// times. One pass goes from right to left, from (0.6848, 0.4400) to (0.6616, 0.4362), and another from top to bottom, from (0.6675, 0.4466) to (0.6676, 0.4200).
#[test]
fn a_crops_fill_covers_its_rings_and_no_more() {
    for area in &bundled_figure("Almond").areas {
        assert!(overshoot(area).abs() < 1.0e-7, "Almond: a ring of {} corners covers {} more than itself", area.0.len(), overshoot(area));
    }
    let (mut looked, mut spills) = (0, Vec::new());
    for row in diacraft_engine::stencil::bundled_rows::rows().iter().filter(|row| row.id.starts_with("crops-")) {
        let mut session = Session::new();
        session.execute("stencil.open", &json!({"id": row.id})).unwrap();
        let list = parse(&session.execute("stencil.list", &json!({})).unwrap());
        let masters = list.into_iter().find(|s| s.id == row.id).map(|s| s.masters).unwrap();
        let mut scratch = Scratch::open_bundled(row.id, &Session::new()).unwrap();
        for master in &masters {
            let Some(figure) = scratch.figure(master) else { continue };
            looked += 1;
            for area in &figure.areas {
                assert!(
                    area.1.len() <= area.0.len().saturating_sub(3),
                    "{}: a ring of {} corners has {} triangles",
                    master.name,
                    area.0.len(),
                    area.1.len()
                );
                if overshoot(area).abs() >= 1.0e-7 {
                    spills.push((master.name.clone(), area.0.len(), overshoot(area)));
                }
            }
        }
    }
    assert!(looked > 50, "{looked} crops");
    assert!(
        matches!(&spills[..], [(name, 531, more)] if name == "Thyme" && *more > 0.0 && *more < 0.11),
        "the master, the corners of its ring and what they cover more than it: {spills:?}"
    );
}

/// A crop is a group of art members whose outlines are `PolylineTo` rows: the outline of a tile is every ring of them, closed and filled. Lion's Mane Mushroom has the
/// longest ring of the crops, 2,593 points, which is past the 2,000 the scene reads of a shape's other rows. The stencil that holds a crop is looked up in the bundled table.
#[test]
fn a_crop_outline_holds_every_ring_of_its_art_closed() {
    for (name, longest) in [("Carrot", None), ("Lion\u{2019}s Mane Mushroom", Some(2593))] {
        let figure = bundled_figure(name);
        assert!(figure.lines.is_empty(), "{name}: every ring comes back to where it began: {} do not", figure.lines.len());
        assert!(!figure.areas.is_empty(), "{name}: an outline");
        for (points, triangles) in &figure.areas {
            assert!(points.len() >= 4 && !triangles.is_empty(), "{name}: a ring with {} points and {} triangles", points.len(), triangles.len());
        }
        if let Some(longest) = longest {
            assert_eq!(figure.areas.iter().map(|(p, _)| p.len()).max(), Some(longest), "{name}: its longest ring is whole");
        }
    }
}

/// The tile and the drag ghost are drawn from a drop of the master (`figure_of`), so a Down Ribbon's, whose root holds `FlipY` 1, is its Up master's turned over top to bottom
/// (S-R9, S-R10).
#[test]
fn a_down_ribbons_tile_is_its_up_ribbons_turned_over() {
    let masters = render_agreement::every_builtin_master();
    let figure = |id: &str| figure_of(masters.iter().find(|m| m.id == id).unwrap()).unwrap();
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
    for (up, down) in [("decorative.ribbon", "decorative.down-ribbon"), ("decorative.curved-up-ribbon", "decorative.curved-down-ribbon")] {
        let (a, b) = (figure(up), figure(down));
        assert!(near(a.aspect, b.aspect), "{down}: {:?} against {:?}", b.aspect, a.aspect);
        assert_eq!(a.areas.len(), 3, "{up}: the front panel and a tail at each end");
        assert_eq!(a.areas.len(), b.areas.len(), "{down}");
        let mut unlike_upright = false;
        for ((x, _), (y, _)) in a.areas.iter().zip(&b.areas) {
            assert_eq!(x.len(), y.len(), "{down}");
            assert!(x.iter().zip(y).all(|(p, q)| near((p.0, a.aspect.1 - p.1), *q)), "{down}: {x:?} turned over is not {y:?}");
            unlike_upright |= !x.iter().zip(y).all(|(p, q)| near(*p, *q));
        }
        assert!(unlike_upright, "{down}: the tile is not the Up master's own");
    }
}

#[test]
fn a_figure_has_marks_on_its_open_paths_in_the_box_of_its_geometry_and_none_on_a_closed_one() {
    // A hook that goes out 0.45 over a line 0.3 long, with a solid triangle at its end: the box is that of the geometry.
    let hook = vec![(0.0, 0.0), (0.0, 0.45), (0.3, 0.45), (0.3, 0.0)];
    let box_of_the_hook = ((0.0, 0.0), (0.3, 0.45));
    let figure = tile_figure(box_of_the_hook, &[hook], Some(Ends { begin: 0, end: 4, pattern: 3 }), false).unwrap();
    assert!((figure.aspect.0 - 0.3 / 0.45).abs() < 1.0e-9 && (figure.aspect.1 - 1.0).abs() < 1.0e-9, "{:?}", figure.aspect);
    assert_eq!(figure.pattern, 3);
    let (head, _) = &figure.fills[0];
    assert!(geom::distance(head[0], (0.3 / 0.45, 0.0)) < 1.0e-9, "the tip is on the last vertex: {head:?}");
    assert!(head[1..3].iter().all(|p| (p.1 - 2.0 * tile_ends::UNIT).abs() < 1.0e-9), "and the head lies up the last leg, which runs down: {head:?}");
    // A closed path has no ends.
    let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let figure = tile_figure(((0.0, 0.0), (1.0, 1.0)), &[square], Some(Ends { begin: 4, end: 4, pattern: 1 }), false).unwrap();
    assert_eq!((figure.areas.len(), figure.lines.len(), figure.fills.len(), figure.marks.len()), (1, 0, 0, 0));
    // Nothing to draw, or no box.
    assert!(tile_figure(((0.0, 0.0), (1.0, 1.0)), &[], Some(Ends::PLAIN), false).is_none());
    assert!(tile_figure(((0.0, 0.0), (0.0, 0.0)), &[vec![(0.0, 0.0), (1.0, 0.0)]], None, false).is_none());
    assert!(tile_figure(((0.0, 0.0), (f64::NAN, 1.0)), &[vec![(0.0, 0.0), (1.0, 0.0)]], None, false).is_none());
}

#[test]
fn a_group_is_drawn_to_its_members_at_every_depth_in_the_box_of_them_all() {
    let (mut session, page, inner) = grouped(2);
    let outer = {
        let third = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 6.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap();
        session.execute("shape.group", &json!({"ids": [inner, third], "page": page})).unwrap()["id"].as_u64().unwrap()
    };
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let item = scene.get(u32::try_from(outer).unwrap()).unwrap();
    assert_eq!(item.kind, ItemKind::Group);
    assert!(item.outline.is_empty(), "a group has no geometry of its own");
    let (frame, paths) = drawn(&scene, &[item]);
    assert_eq!(paths.len(), 3, "the three rectangles, two of them in the group inside: {paths:?}");
    let members = members_of(&scene, u32::try_from(outer).unwrap());
    assert_eq!(members.len(), 4, "the inner group, its two members and the third rectangle");
    let box_of = members.iter().fold(item.frame, |b, m| union(b, m.bounds));
    assert_eq!(frame, box_of, "the box of the group and every member");
    let figure = tile_figure(frame, &paths, None, false).unwrap();
    assert_eq!(figure.areas.len(), 3, "each member a closed outline, and no box of the group's own");
}

/// Every master of every stencil has an outline to draw, and the round ones are round: a terminator's ends are walked, not cut off.
#[test]
fn every_master_the_engine_has_can_be_drawn_and_a_round_end_is_round() {
    for stencil in builtin() {
        for master in &stencil.masters {
            let figure = figure_of(master).unwrap_or_else(|| panic!("{} has no outline", master.name));
            assert!(!figure.areas.is_empty() || !figure.lines.is_empty(), "{}", master.name);
            // The side corners of the observed Pentagon, Hexagon and Heptagon, with their points, stand just outside their boxes (M7).
            let out = match master.id.as_str() {
                "pentagon" => 0.03,
                "hexagon" => 0.08,
                "heptagon" => 0.015,
                _ => 0.01,
            };
            for (points, _) in &figure.areas {
                assert!(points.iter().all(|p| p.0.is_finite() && p.1.is_finite() && p.0 > -out && p.0 < 1.0 + out), "{}: {points:?}", master.name);
            }
        }
    }
    let terminator = figure_of(&stencils_master("Start/End")).unwrap();
    assert!(terminator.areas[0].0.len() > 16, "a stadium's ends are many small pieces: {}", terminator.areas[0].0.len());
}

/// Each hole of a sign cut from its plate is a section of its own, so the sign has many: its tile draws every one, the swimmer's head and arm above the waves among them.
#[test]
fn a_tile_draws_every_hole_of_a_sign_cut_from_its_plate() {
    use diacraft_engine::doc::{Owner, Resolver, SheetRef};
    let masters = render_agreement::every_builtin_master();
    let master = masters.iter().find(|m| m.id == "recreation-shapes.swimming").unwrap();
    let figure = figure_of(master).unwrap();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let drop = json!({"master": master.id, "page": page, "x": 4.0, "y": 5.0});
    let id = u32::try_from(session.execute("shape.drop", &drop).unwrap()["id"].as_u64().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let shape = doc.find_shape(Owner::Page(page), id).unwrap();
    let sections = Resolver::new(doc).effective_sections(&SheetRef::Shape(shape), "Geometry").unwrap().len();
    assert!(sections >= 10, "{sections}");
    assert_eq!((figure.areas.len(), figure.lines.len()), (sections, 0));
}

/// What the picture of a figure of `paths` shows, their box being a frame of 1 by 1.
fn shown_of(paths: &[Vec<P>]) -> (P, P) {
    tile_figure(((0.0, 0.0), (1.0, 1.0)), paths, None, false).unwrap().shown()
}

/// A square that fills the frame, closed.
fn frame_square() -> Vec<P> {
    vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]
}

#[test]
fn a_figure_inside_its_frame_shows_the_frame() {
    assert_eq!(shown_of(&[frame_square()]), ((0.0, 0.0), (1.0, 1.0)));
    let dot = vec![(0.3, 0.3), (0.7, 0.7)];
    assert_eq!(shown_of(&[dot]), ((0.0, 0.0), (1.0, 1.0)), "not the box of what it draws: the frame, as ever");
}

#[test]
fn a_figure_with_a_part_outside_its_frame_shows_all_it_draws() {
    let arm = vec![(1.0, 0.5), (1.5, 0.5)];
    let below = vec![(0.0, -0.25), (1.0, -0.25), (0.5, 0.0), (0.0, -0.25)];
    let shown = shown_of(&[frame_square(), arm, below]);
    assert_eq!(shown, ((0.0, -0.25), (1.5, 1.25)));
}

#[test]
fn a_lone_line_that_reaches_far_is_cut_and_a_closed_part_that_does_is_not() {
    let leader = vec![(0.0, 0.0), (-5.0, -5.0)];
    assert_eq!(shown_of(&[frame_square(), leader]), ((0.0, 0.0), (1.0, 1.0)), "the frame: the leader is cut");
    let arm = vec![(1.0, 0.5), (3.0, 0.5)];
    assert_eq!(shown_of(&[frame_square(), arm]), ((0.0, 0.0), (3.0, 1.0)), "three times as long as the frame and no more: shown whole");
    let wing = vec![(1.0, 0.0), (4.0, 0.0), (4.0, 1.0), (1.0, 0.0)];
    assert_eq!(shown_of(&[frame_square(), wing]), ((0.0, 0.0), (4.0, 1.0)), "a closed part is never cut");
}

/// An actor stands on its frame, and its lifeline runs five frames down from it: the actor is shown from head to foot, with the beginning of the line.
#[test]
fn a_picture_that_cuts_a_line_shows_all_the_rest_and_the_beginning_of_the_line() {
    let head = vec![(0.4, 1.0), (0.6, 1.0), (0.6, 1.2), (0.4, 1.2), (0.4, 1.0)];
    let (body, lifeline) = (vec![(0.5, 1.0), (0.5, 0.4)], vec![(0.5, -5.0), (0.5, 0.0)]);
    let shown = |paths: &[Vec<P>]| tile_figure(((0.0, 0.0), (1.0, 0.5)), paths, None, false).unwrap().shown();
    let ((left, bottom), (wide, high)) = shown(&[head, body, lifeline.clone()]);
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-9;
    assert!(near(left, 0.0) && near(bottom, -0.22) && near(wide, 1.0) && near(high, 1.42), "{left}, {bottom}: {wide} by {high}");
    // An object is as wide as its frame, and the square round it has room for that much of the line.
    let object = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5), (0.0, 0.0)];
    assert_eq!(shown(&[object.clone(), lifeline]), ((0.0, 0.0), (1.0, 0.5)));
    // A lifeline that is drawn as its dashes is one line all the same, and the object keeps its size.
    let dashes = (0..14).map(|k| f64::from(k) * -0.4).map(|top| vec![(0.5, top), (0.5, top - 0.27)]);
    assert_eq!(shown(&[object].into_iter().chain(dashes).collect::<Vec<_>>()), ((0.0, 0.0), (1.0, 0.5)));
}

/// The box of a duct pattern is a fiftieth of a millimetre wide, and its lines ten millimetres long: they are the shape, and the picture shows them whole.
#[test]
fn a_figure_that_is_nothing_but_lines_far_larger_than_its_frame_is_shown_whole() {
    let (upper, lower) = (vec![(-80.0, 80.0), (80.0, 80.0)], vec![(-80.0, -80.0), (80.0, -80.0)]);
    let shown = |paths: &[Vec<P>]| tile_figure(((0.0, 0.0), (0.3, 1.0)), paths, None, false).unwrap().shown();
    assert_eq!(shown(&[upper.clone(), lower.clone()]), ((-80.0, -80.0), (160.0, 160.0)));
    // A speck in the frame is no shape either. A mark that takes half of the frame is one, and its lines are leaders.
    let mark = |side: f64| vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side), (0.0, 0.0)];
    assert_eq!(shown(&[upper.clone(), lower.clone(), mark(0.1)]), ((-80.0, -80.0), (160.0, 160.0)));
    let (_, (wide, high)) = shown(&[upper, lower, mark(0.5)]);
    assert!(wide.max(high) < 3.0, "{wide} by {high}");
}

/// A check box is a small square at the left of a wide frame, whose words the tile leaves out: its picture is the square, and a figure that takes up two fifths of its frame keeps its place in it.
#[test]
fn a_figure_that_is_a_speck_in_its_frame_fills_its_picture() {
    let square = |side: f64| vec![(0.1, 0.1), (0.1 + side, 0.1), (0.1 + side, 0.1 + side), (0.1, 0.1 + side), (0.1, 0.1)];
    let figure = |side: f64| Figure { aspect: (1.0, 1.0), areas: vec![(square(side), Vec::new())], pattern: 1, ..Figure::default() };
    let (lo, size) = figure(0.1).shown();
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9;
    assert!(near(lo, (0.1, 0.1)) && near(size, (0.1, 0.1)), "{lo:?} {size:?}");
    assert_eq!(figure(0.4).shown(), ((0.0, 0.0), (1.0, 1.0)));
    // A single point has no box to fill a picture with.
    assert_eq!(figure(0.0).shown(), ((0.0, 0.0), (1.0, 1.0)));
}
