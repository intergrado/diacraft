pub(super) mod ink;

use super::*;
use crate::edit::scene::Ink;

/// How far, as a share of the tile's longer side, a tile's line may stand off the master's own. A master holds its ends to four decimals of an inch and a drop makes them from the size in full.
const ROUNDED: f64 = 2.0e-5;

/// The corners of one stroke, in their order.
type Polyline = Vec<(f64, f64)>;

#[test]
fn a_stencil_file_is_listed_with_its_ids_for_a_drop_its_icons_and_without_its_hidden_masters() {
    let list = json!({"stencils": [
        {"id": "basic", "name": "Basic Shapes", "builtin": true, "masters": [{"id": "rectangle", "name": "Rectangle", "width": 1.0, "height": 1.0, "hidden": false, "icon": null}]},
        {"id": "file-1", "name": "Mine", "builtin": false, "masters": [
            {"id": "5", "name": "Box", "width": 2.0, "height": 1.0, "hidden": false, "icon": {"format": "ico", "bytes": 120}},
            {"id": "6", "name": "Secret", "width": 1.0, "height": 1.0, "hidden": true, "icon": null},
            {"id": "7", "name": "Line", "width": 1.0, "height": 0.0, "hidden": false, "icon": null}
        ]}
    ]});
    let stencils = parse(&list);
    assert!(stencils[0].builtin && !stencils[1].builtin);
    assert_eq!(stencils[0].masters[0].stencil, None, "a built-in master is dropped by its id alone");
    let names: Vec<&str> = stencils[1].masters.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Box", "Line"], "a hidden master is not a tile");
    assert!(stencils[1].masters.iter().all(|m| m.stencil.as_deref() == Some("file-1")));
    assert_eq!((stencils[1].masters[0].icon, stencils[1].masters[1].icon), (true, false));
    assert_ne!(stencils[0].masters[0].key(), stencils[1].masters[0].key());
    let key_of = |stencil: &str, id: &str| {
        MasterInfo {
            id: id.into(),
            name: "x".into(),
            width: 1.0,
            height: 1.0,
            one_d: false,
            autoconnect: true,
            part: false,
            report: false,
            stencil: Some(stencil.into()),
            member_of: None,
            icon: false,
            home: None,
            ends: None,
            prompt: None,
            pattern: None,
        }
        .key()
    };
    assert_ne!(key_of("file-1", "5"), key_of("file-2", "5"), "two stencils may have a master of one id");
    let many = json!({"stencils": [{"id": "f", "name": "F", "builtin": false, "masters": (0..3_000).map(|i| json!({"id": i.to_string(), "name": "m"})).collect::<Vec<_>>()}]});
    assert_eq!(parse(&many)[0].masters.len(), MAX_MASTERS);
}

#[test]
fn the_engines_own_stencils_are_listed_with_their_masters() {
    let stencils = builtin();
    let names: Vec<&str> = stencils.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names.first().copied(), Some("Basic Shapes"), "{names:?}");
    assert!(stencils.iter().all(|s| !s.masters.is_empty()), "{stencils:?}");
    let all: Vec<&str> = stencils.iter().flat_map(|s| s.masters.iter().map(|m| m.name.as_str())).collect();
    for name in ["Rectangle", "Diamond"] {
        assert!(all.contains(&name), "{name} in {all:?}");
    }
}

#[test]
fn a_master_is_drawn_from_its_own_outline_and_a_diamond_from_its_four_corners() {
    let diamond = stencils_master("Diamond");
    let figure = figure_of(&diamond).expect("the engine has a diamond");
    assert_eq!(figure.areas.len(), 1);
    let (points, triangles) = &figure.areas[0];
    assert_eq!(points.len(), 5, "four corners, and the first again to close it");
    assert_eq!(triangles.len(), 2);
    // The listing sizes the master for the system's measurement region when there is no drawing, and the Diamond has a size for each: the longer side is 1.
    let want = (1.0, diamond.height / diamond.width);
    assert!(diamond.width > diamond.height, "{diamond:?}");
    assert!((figure.aspect.0 - want.0).abs() < 1e-9 && (figure.aspect.1 - want.1).abs() < 1e-9, "the longer side is 1: {:?}", figure.aspect);
    // A master that is not there has no outline.
    assert!(
        figure_of(&MasterInfo {
            id: "no_such_master".into(),
            name: "x".into(),
            width: 1.0,
            height: 1.0,
            one_d: false,
            autoconnect: true,
            part: false,
            report: false,
            stencil: None,
            member_of: None,
            icon: false,
            home: None,
            ends: None,
            prompt: None,
            pattern: None
        })
        .is_none()
    );
}

#[test]
fn batch_previews_keep_concavity_open_store_and_connector_direction() {
    let all = builtin();
    let master = |id: &str| all.iter().flat_map(|s| &s.masters).find(|m| m.id == id).unwrap();
    // The first batch's level Data Flow with its solid arrowhead (a later revision slants the shipped one and gives it end 13): a test-only legacy master.
    let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
    let shipped = master("gane-sarson.data-flow");
    let flow = &MasterInfo {
        id: "legacy.gane-sarson.data-flow".to_owned(),
        width: 1.5,
        height: 0.0,
        ends: Some(Ends { begin: 0, end: 4, pattern: 1 }),
        ..shipped.clone()
    };
    assert!(flow.one_d);
    let imported = MasterInfo { stencil: Some("file-1".into()), ..flow.clone() };
    assert!(!imported.directed_preview(), "an imported master never acquires the built-in arrow cue");
    assert_eq!(flow.height, 0.0);
    let figure = figure_of(flow).unwrap();
    assert!(figure.areas.is_empty());
    assert_eq!(figure.lines.len(), 1, "the shaft");
    assert_eq!((figure.fills.len(), figure.marks.len()), (1, 0), "and the solid triangle that end 4 is");
    let (head, triangles) = &figure.fills[0];
    assert_eq!((head.len(), triangles.len()), (4, 1), "three corners and the first again");
    assert!(geom::distance(head[0], (1.0, 0.0)) < 1.0e-9, "its tip is on the line's end, at the right of the figure: {head:?}");
    assert!(
        head[1].0 < 1.0 - 0.17 && head[2].0 < 1.0 - 0.17 && (head[1].1 - head[2].1).abs() > 0.17,
        "its back is 0.18 behind the tip and as wide: {head:?}"
    );
    let four_way = master("arrows.four-way");
    assert!(figure_of(four_way).unwrap().separate_strokes);
    let imported_four_way = MasterInfo { stencil: Some("file-1".into()), ..four_way.clone() };
    assert!(!figure_of(&imported_four_way).unwrap().separate_strokes, "an imported id never takes the built-in join treatment");
    let store = figure_of(master("gane-sarson.data-store")).unwrap();
    // Gane-Sarson's Data Store is still one open path of three sides (M18).
    assert!(store.areas.is_empty());
    assert_eq!(store.lines.len(), 1);
    assert_eq!(store.lines[0].len(), 4);
    assert_ne!(store.lines[0].first(), store.lines[0].last(), "right side stays open");
    for id in ["decorative.star-5", "decorative.heart", "decorative.cross", "arrows.right", "arrows.four-way"] {
        let figure = figure_of(master(id)).unwrap();
        assert_eq!(figure.areas.len(), 1, "{id}");
        let (points, triangles) = &figure.areas[0];
        assert_eq!(triangles.len(), points.len() - 3, "{id}: a concave polygon is triangulated fully");
    }
}

#[test]
fn every_one_dimensional_master_the_engine_has_is_drawn_with_the_marks_its_list_gives_it_inside_its_card() {
    let mut seen = 0;
    for stencil in builtin() {
        for master in stencil.masters.iter().filter(|m| m.one_d) {
            seen += 1;
            let ends = master.ends.unwrap_or_else(|| panic!("{}: the list gives a one-dimensional master its ends", master.id));
            let figure = figure_of(master).unwrap_or_else(|| panic!("{} has no figure", master.id));
            assert_eq!(figure.pattern, ends.pattern, "{}: the line has the pattern the list gives", master.id);
            let marked = !figure.fills.is_empty() || !figure.marks.is_empty();
            assert_eq!(marked, ends.begin != 0 || ends.end != 0, "{}: marks for the ends the list gives: {ends:?}", master.id);
            let all = figure
                .areas
                .iter()
                .flat_map(|a| a.0.iter())
                .chain(figure.lines.iter().flatten())
                .chain(figure.fills.iter().flat_map(|f| f.0.iter()))
                .chain(figure.marks.iter().flatten());
            for p in all {
                assert!(
                    p.0.is_finite() && p.1.is_finite() && p.0 > -0.3 && p.0 < 1.3 && p.1 > -0.3 && p.1 < 1.3,
                    "{}: {p:?} is off its card",
                    master.id
                );
            }
        }
    }
    assert!(seen >= 1, "the Data Flow is one");
}

/// A page with `count` rectangles grouped, and the group's `ID`.
pub(super) fn grouped(count: usize) -> (Session, u32, u32) {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let mut ids = Vec::new();
    for k in 0..count {
        let at = json!({"master": "rectangle", "page": page, "x": 1.0 + 0.01 * k as f64, "y": 4.0});
        ids.push(session.execute("shape.drop", &at).unwrap()["id"].as_u64().unwrap());
    }
    let group = session.execute("shape.group", &json!({"ids": ids, "page": page})).unwrap()["id"].as_u64().unwrap();
    (session, page, u32::try_from(group).unwrap())
}

#[test]
fn a_hostile_group_is_drawn_to_the_caps_and_no_further() {
    let (session, page, group) = grouped(MAX_TILE_MEMBERS + 44);
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let item = scene.get(group).unwrap();
    assert_eq!(members_of(&scene, group).len(), MAX_TILE_MEMBERS, "the members read are capped");
    let (_, paths) = drawn(&scene, &[item]);
    assert_eq!(paths.len(), MAX_TILE_MEMBERS);
    // The points: the paths in order, the one that crosses the limit shortened, the rest left out.
    let long: Vec<Vec<P>> = (0..10).map(|_| (0..5_000).map(|k| (f64::from(k), 0.0)).collect()).collect();
    let cut = cut_to(long.clone(), 12_000);
    assert_eq!(cut.iter().map(Vec::len).collect::<Vec<_>>(), [5_000, 5_000, 2_000]);
    assert_eq!(cut_to(long.clone(), 0), Vec::<Vec<P>>::new());
    assert_eq!(cut_to(long, usize::MAX).len(), 10);
    assert!(cut_to(vec![vec![], vec![(0.0, 0.0)]], 5).len() == 1, "an empty path is left out");
}

/// The figure of the built-in master `id`.
fn figure_named(id: &str) -> Figure {
    let masters = render_agreement::every_builtin_master();
    figure_of(masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"))).unwrap_or_else(|| panic!("{id} has no figure"))
}

/// The figure of `master` dropped on a new drawing of `session` in `units`; `stencil` is the stencil file's id in that session, for a master of one.
pub(super) fn figure_in_units(session: &mut Session, stencil: Option<&str>, master: &MasterInfo, units: &str) -> Option<Figure> {
    figure_in(session, stencil, master, &json!({"units": units}))
}

/// The figure of the built-in master `id` in `units`.
fn figure_named_in(id: &str, units: &str) -> Figure {
    let masters = render_agreement::every_builtin_master();
    let master = masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"));
    figure_in_units(&mut Session::new(), None, master, units).unwrap_or_else(|| panic!("{id} has no figure in {units} units"))
}

/// A block arrow is a line with two ends and a group: its tile is the arrow its members draw, as large across as the arrow is, and not the line from its begin to its end.
#[test]
fn a_block_arrow_with_two_ends_shows_its_arrow_and_not_the_line_between_its_ends() {
    for units in ["metric", "us"] {
        for id in ["blocks.1d-single", "blocks.1d-single-open", "blocks-perspective.1d-left-right-arrow", "blocks-perspective.1d-up-down-arrow"] {
            let figure = figure_named_in(id, units);
            let (across, up) = figure.aspect;
            assert!(across.min(up) > 0.4, "{id} in {units} units is an arrow with a body: {:?}", figure.aspect);
            assert!(
                figure.areas.iter().map(|(points, _)| points).chain(&figure.lines).any(|path| path.len() >= 7),
                "{id} in {units} units draws its head and its shaft: {figure:?}"
            );
            assert!(figure.fills.is_empty() && figure.marks.is_empty(), "{id} in {units} units has no line ends of its own");
            let between_the_ends = |line: &Vec<P>| line.len() == 2 && geom::distance(line[0], line[1]) > 0.99;
            assert!(!figure.lines.iter().any(between_the_ends), "{id} in {units} units draws the line from its begin to its end: {:?}", figure.lines);
        }
    }
}

/// A master whose drop places more than one shape is drawn with all of them: a list with the items it is filled with, a chart's frame with its rows and columns, a timeline with its marks.
#[test]
fn a_master_that_places_several_shapes_shows_them_all() {
    // The tab bar: its line, and an outline for each of its three tabs.
    let tabs = figure_named("ui-dialogs.tab-bar");
    assert!(tabs.areas.len() + tabs.lines.len() >= 4, "{} areas and {} lines", tabs.areas.len(), tabs.lines.len());
    for (id, least) in [
        ("ui-toolbars.drop-down-menu", 4),
        ("todo-list.task-list", 7),
        ("todo-list.task-list-4", 8),
        ("timeline.line-timeline", 8),
        ("gantt.gantt-chart-frame", 20),
    ] {
        let figure = figure_named(id);
        let parts = figure.areas.len() + figure.lines.len();
        assert!(parts >= least, "{id} shows {parts} parts, and its drop places {least} at least");
    }
}

/// A slider holds the ticks it does not show as lines of no length, out to the right of it: the page paints nothing of them, and they have no part in the tile's box.
#[test]
fn a_line_of_no_length_has_no_part_in_a_tile() {
    let slider = figure_named("ui-controls.slider");
    let apart = |path: &Vec<P>| path.iter().any(|p| geom::distance(*p, path[0]) > 1.0e-6);
    assert!(slider.lines.iter().all(apart), "{:?}", slider.lines);
    let right = slider.areas.iter().map(|(points, _)| points).chain(&slider.lines).flatten().map(|p| p.0).fold(0.0, f64::max);
    assert!(right > 0.95, "the slider is as long as its tile: {right}");
}

/// A Swimlane's drop makes the flowchart round it, and its tile is the lane alone.
#[test]
fn a_part_of_a_structure_is_drawn_without_the_structure_its_drop_makes() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let dropped = session.execute("shape.drop", &json!({"master": "xfunc.swimlane", "page": page, "x": 5.0, "y": 4.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let lane = scene.get(id).unwrap();
    assert_eq!(placed(&scene, lane, true).iter().map(|s| s.id).collect::<Vec<_>>(), [id]);
    assert!(placed(&scene, lane, false).len() > 1, "the drop makes the structure");
    assert!(render_agreement::every_builtin_master().iter().find(|m| m.id == "xfunc.swimlane").unwrap().part);
}

/// A white fill with no line is no part of a tile, unless a colour lies under it or it is all there is.
#[test]
fn a_white_fill_with_no_line_is_drawn_only_over_a_colour_or_alone() {
    let square = |at: f64, side: f64| vec![(at, at), (at + side, at), (at + side, at + side), (at, at + side), (at, at)];
    let (big, small, apart) = (square(0.0, 4.0), square(1.0, 1.0), square(9.0, 1.0));
    let white = Ink { line: false, colour: false };
    let colour = Ink { line: false, colour: true };
    let cases = [
        ("a box behind a line figure goes", vec![(&big, white), (&small, Ink::LINE)], vec![&small]),
        ("a white fill over a line goes", vec![(&big, Ink::LINE), (&small, white)], vec![&big]),
        ("a white detail over a colour stays", vec![(&big, colour), (&small, white)], vec![&big, &small]),
        ("a colour painted over the white afterwards does not show it", vec![(&big, white), (&small, colour)], vec![&small]),
        ("nor does a colour beside it", vec![(&big, colour), (&apart, white)], vec![&big]),
        ("alone, it is all the tile has to show", vec![(&big, white), (&small, white)], vec![&big, &small]),
        ("nothing is nothing", Vec::new(), Vec::new()),
    ];
    for (what, given, kept) in cases {
        assert_eq!(Item::seen(given), kept, "{what}");
    }
}

pub(super) fn stencils_master(name: &str) -> MasterInfo {
    builtin().into_iter().flat_map(|s| s.masters).find(|m| m.name == name).unwrap()
}

pub(super) fn listed(id: &str, name: &str, masters: &[(&str, &str)], file: bool) -> serde_json::Value {
    json!({"id": id, "name": name, "builtin": !file, "masters": masters.iter().map(|(i, n)| json!({"id": i, "name": n, "width": 1.0, "height": 1.0})).collect::<Vec<_>>()})
}

#[test]
fn the_quick_shapes_of_a_stencil_go_first_in_their_order_and_the_quick_stencil_gathers_them() {
    let mut list = parse(&json!({"stencils": [
        listed("basic", "Basic Shapes", &[("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")], false),
        listed("file-1", "Mine", &[("1", "One"), ("2", "Two")], true),
    ]}));
    let answer = json!({"stencils": [
        {"stencil": "basic", "name": "Basic Shapes", "builtin": true, "customized": true, "masters": [{"id": "c", "name": "C"}, {"id": "a", "name": "A"}, {"id": "zzz", "name": "Gone"}, {"id": "c", "name": "C"}]},
        {"stencil": "file-1", "name": "Mine", "builtin": false, "customized": false, "masters": [{"id": "2", "name": "Two"}]},
        {"stencil": "unknown", "name": "No such", "builtin": true, "masters": [{"id": "q", "name": "Q"}]},
    ]});
    let quick = apply_quick(&mut list, &answer).unwrap();
    let names: Vec<&str> = list[0].masters.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["C", "A", "B", "D"], "the group first, in its order, the rest as they were");
    assert_eq!((list[0].quick, list[0].customized), (2, true), "a master the list does not have, and a repeat, are not counted");
    assert_eq!((list[1].quick, list[1].customized), (1, false));
    assert_eq!(list[1].masters[0].name, "Two");
    // The Quick Shapes stencil: every group's masters, each told which stencil it is in, and the ones of a stencil file dropped by that file.
    assert_eq!((quick.kind, quick.id.as_str(), quick.name.as_str()), (Kind::Quick, QUICK_ID, "Quick Shapes"));
    assert!(quick.is_gathered());
    let homes: Vec<(&str, &str)> = quick.masters.iter().map(|m| (m.home.as_ref().unwrap().id.as_str(), m.id.as_str())).collect();
    assert_eq!(homes, [("basic", "c"), ("basic", "a"), ("basic", "zzz"), ("basic", "c"), ("file-1", "2"), ("unknown", "q")]);
    assert_eq!(quick.masters[4].stencil.as_deref(), Some("file-1"));
    assert_eq!(quick.masters[0].stencil, None);
    // An answer with no stencils is no Quick Shapes stencil.
    assert!(apply_quick(&mut list, &json!({})).is_none());
}

/// The lines a routed master's first `Geometry` section draws with its own values, in the tile's coordinates: one polyline for each stroke, fitted into the box a tile of the master is fitted to.
/// That box holds the frame as the window reads it, from the pin less the local pin and not turned, and what is painted. With the lines goes whether the master's own path is slanted: its ends
/// neither level nor upright.
fn master_lines_in_tile(master_id: &str) -> Option<(Vec<Polyline>, bool)> {
    use diacraft_engine::doc::{Document, Owner, Resolver, ShapeRef, SheetRef};
    use diacraft_geom::kurbo::{PathEl, Point, Size, flatten};
    let spec = diacraft_engine::stencil::find_master(master_id)?;
    let mut doc = Document::new_blank();
    let mid = diacraft_engine::stencil::ensure_master_in(&mut doc, spec, diacraft_engine::stencil::Units::Us).ok()?;
    let at = SheetRef::Shape(ShapeRef::top(Owner::Master(mid), 0));
    let resolver = Resolver::new(&doc);
    let worked = diacraft_engine::draw::worked::Worked::new(&doc);
    let number = |name: &str| worked.number_named(&at, name).unwrap_or(0.0);
    let (width, height) = (number("Width"), number("Height"));
    let pose = diacraft_engine::draw::Pose {
        pin: (number("PinX"), number("PinY")),
        loc: (number("LocPinX"), number("LocPinY")),
        angle: number("Angle"),
        flip_x: number("FlipX") != 0.0,
        flip_y: number("FlipY") != 0.0,
    };
    let sections = resolver.effective_sections(&at, "Geometry")?;
    let key = sections.first()?;
    let rows = resolver.effective_rows(&at, key)?;
    let (rows, _) = worked.geom_rows(&at, key, &rows);
    let built = diacraft_geom::build_paths(&rows, Size::new(width, height)).ok()?;
    let mut strokes: Vec<Polyline> = Vec::new();
    flatten(built.stroke, 1.0e-9, |element| match element {
        PathEl::MoveTo(Point { x, y }) => strokes.push(vec![(x, y)]),
        PathEl::LineTo(Point { x, y }) => strokes.last_mut().into_iter().for_each(|line| line.push((x, y))),
        _ => {}
    });
    strokes.retain(|line| line.len() > 1);
    let low = (pose.pin.0 - pose.loc.0, pose.pin.1 - pose.loc.1);
    let frame = [low, (low.0 + width, low.1 + height)];
    let (mut left, mut right, mut bottom, mut top) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for (x, y) in frame.into_iter().chain(strokes.iter().flatten().map(|p| pose.up(*p))) {
        (left, right, bottom, top) = (left.min(x), right.max(x), bottom.min(y), top.max(y));
    }
    let longest = (right - left).max(top - bottom);
    if longest.is_nan() || longest <= 0.0 {
        return None;
    }
    let fit = |p: &(f64, f64)| {
        let p = pose.up(*p);
        ((p.0 - left) / longest, (p.1 - bottom) / longest)
    };
    let slanted = (number("EndX") - number("BeginX")).abs() > 1.0e-9 && (number("EndY") - number("BeginY")).abs() > 1.0e-9;
    let lines: Vec<Polyline> = strokes.iter().map(|line| line.iter().map(fit).collect()).collect();
    (!lines.is_empty()).then_some((lines, slanted))
}

/// The distance from `p` to the nearest of the segments of the polylines `lines`.
fn distance_to_lines(p: (f64, f64), lines: &[Polyline]) -> f64 {
    let to_segment = |a: (f64, f64), b: (f64, f64)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let t = if length > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
        (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
    };
    lines.iter().flat_map(|line| line.windows(2)).map(|pair| to_segment(pair[0], pair[1])).fold(f64::INFINITY, f64::min)
}

/// The length of the polylines `lines` together.
fn length_of(lines: &[Polyline]) -> f64 {
    lines.iter().flat_map(|line| line.windows(2)).map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1)).sum()
}

/// What in the tile `lines` differs from the master's own lines `of_master`, in words. The marks of the ends may shorten a line at each end, by no more than the share of it that the marks
/// take.
fn differences(of_master: &[Polyline], lines: &[Polyline]) -> Option<String> {
    if lines.is_empty() {
        return Some("the tile has no line".to_owned());
    }
    if let Some(off) = lines.iter().flatten().map(|p| distance_to_lines(*p, of_master)).find(|d| *d > ROUNDED) {
        return Some(format!("the tile's line leaves the master's by {off}"));
    }
    let mut bends = of_master.iter().flat_map(|line| line.iter().skip(1).take(line.len().saturating_sub(2)));
    if let Some(bend) = bends.find(|p| distance_to_lines(**p, lines) > ROUNDED) {
        return Some(format!("the tile misses the bend of the master's line at {bend:?}"));
    }
    (length_of(lines) < 0.4 * length_of(of_master)).then(|| "the tile shows less than the master's line".to_owned())
}

/// The figure of what a drop of `master` on a page makes, read as its tile reads it.
fn figure_of_a_drop(master: &MasterInfo) -> Option<Figure> {
    let mut session = Session::new();
    session.execute("file.new", &json!({"units": "us"})).ok()?;
    let page = session.document()?.pages.iter().next()?.id;
    let answer = session.execute("shape.drop", &json!({"master": master.id, "page": page, "x": 5.0, "y": 4.0})).ok()?;
    let id = crate::answer::id_of(&answer, "id")?;
    let scene = Scene::build_all(session.document()?, page, session.revision())?;
    let item = scene.get(id)?;
    let ends = (master.directed_preview() && !item.is_group).then(|| master.ends.unwrap_or(Ends::PLAIN));
    figure_with_accents(&scene, &placed(&scene, item, master.part), ends, false)
}

/// Whether two figures draw the same lines and the same areas, point for point.
fn same_drawing(a: &Figure, b: &Figure) -> bool {
    let paths = |figure: &Figure| figure.lines.iter().chain(figure.areas.iter().map(|area| &area.0)).cloned().collect::<Vec<_>>();
    let (a, b) = (paths(a), paths(b));
    a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 1.0e-6))
}

/// Every built-in master of a connector that a drop routes. One whose own path is level or upright shows in its tile the line its first `Geometry` section holds, and no route that a drop gives
/// it. One whose own path is slanted shows what a drop on a page makes. A master whose line pattern is itself a master is left out: its tile is what that pattern draws, not the line.
#[test]
fn the_tile_of_every_built_in_line_master_keeps_a_level_path_and_shows_a_slanted_one_as_dropped() {
    let masters = render_agreement::every_builtin_master();
    let (mut kept, mut dropped) = (0usize, 0usize);
    let mut wrong = Vec::new();
    for master in &masters {
        let Some(spec) = diacraft_engine::stencil::find_master(&master.id) else { continue };
        if !spec.is_connector() || spec.is_fixed_1d() || master.ends.is_some_and(|ends| ends.pattern == 254) {
            continue;
        }
        let Some((of_master, slanted)) = master_lines_in_tile(&master.id) else {
            wrong.push(format!("{}: no line in its first Geometry section", master.id));
            continue;
        };
        *(if slanted { &mut dropped } else { &mut kept }) += 1;
        let Some(figure) = figure_in(&mut Session::new(), None, master, &json!({ "units": "us" })) else {
            wrong.push(format!("{}: no tile figure", master.id));
            continue;
        };
        let how = if slanted {
            let as_a_drop = figure_of_a_drop(master).is_some_and(|drop| same_drawing(&figure, &drop));
            (!as_a_drop).then(|| "the tile of this slanted master is not what a drop makes".to_owned())
        } else {
            differences(&of_master, &figure.lines)
        };
        if let Some(how) = how {
            wrong.push(format!("{}: {how}", master.id));
        }
    }
    assert!(kept > 0 && dropped > 0, "looked at {kept} level or upright line masters and {dropped} slanted ones");
    assert!(wrong.is_empty(), "{} of {} line masters have tiles that are not as they should be:\n{}", wrong.len(), kept + dropped, wrong.join("\n"));
}
