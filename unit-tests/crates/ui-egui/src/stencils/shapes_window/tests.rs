use super::results::fold_results;
use super::*;
use crate::stencils::metrics;
use crate::stencils::render_agreement::every_builtin_master;
use crate::window::icons;
use crate::window::widgets::closed_outline::tests::{overshoot, reach};

/// The masters whose tile runs out of its square: a line of theirs reaches more than three times as far as the shape, and is cut at the edge of the picture. They are the
/// evidence markers that measure, whose leader runs to a point on the page, and the two lifelines.
const CUT_LINES: [&str; 33] = [
    "crime-scene-evidence.baseball-bat",
    "crime-scene-evidence.blood-pool-large",
    "crime-scene-evidence.blood-pool-small",
    "crime-scene-evidence.blood-trail",
    "crime-scene-evidence.bullet-entrance",
    "crime-scene-evidence.bullet-exit",
    "crime-scene-evidence.claw-hammer",
    "crime-scene-evidence.cleaver",
    "crime-scene-evidence.crowbar",
    "crime-scene-evidence.generic-evidence",
    "crime-scene-evidence.hatchet",
    "crime-scene-evidence.ice-pick",
    "crime-scene-evidence.large-knife",
    "crime-scene-evidence.link-chain",
    "crime-scene-evidence.long-knife",
    "crime-scene-evidence.men-s-left",
    "crime-scene-evidence.men-s-right",
    "crime-scene-evidence.men-s-tracks",
    "crime-scene-evidence.numchuks",
    "crime-scene-evidence.pistol",
    "crime-scene-evidence.pistol-clip",
    "crime-scene-evidence.revolver",
    "crime-scene-evidence.rifle",
    "crime-scene-evidence.sawed-off-shotgun",
    "crime-scene-evidence.screwdriver",
    "crime-scene-evidence.shell-casing",
    "crime-scene-evidence.short-knife",
    "crime-scene-evidence.shotgun",
    "crime-scene-evidence.women-s-left",
    "crime-scene-evidence.women-s-right",
    "crime-scene-evidence.women-s-tracks",
    "uml-sequence.actor-lifeline",
    "uml-sequence.lifeline",
];

/// Sample the tessellated stroke at a shoulder gap in a compact 34-point preview.
/// The scene's contour stays exact; only its acute preview joins change.
fn shoulder_alpha(separate: bool, dark: bool) -> f32 {
    let master = stencils::builtin().into_iter().flat_map(|s| s.masters).find(|m| m.id == "arrows.four-way").unwrap();
    let mut figure = stencils::figure_of(&master).unwrap();
    assert_eq!(figure.areas[0].0.len(), 25);
    assert!(figure.separate_strokes);
    figure.separate_strokes = separate;
    let ctx = egui::Context::default();
    ctx.set_visuals(if dark { egui::Visuals::dark() } else { egui::Visuals::light() });
    let art = Art::Outline(Arc::new(figure));
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let ctx = ui.ctx();
        let painter = ctx.layer_painter(egui::LayerId::background());
        paint_art(&painter, Rect::from_min_size(pos2(0.0, 0.0), vec2(34.0, 34.0)), &art, &Tokens::get(ctx), true);
    });
    output.textures_delta.clear();
    let point = pos2(4.08 + 0.245 * 25.84, 4.08 + 0.245 * 25.84);
    let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
    let mut alpha: f32 = 0.0;
    for primitive in ctx.tessellate(output.shapes, output.pixels_per_point) {
        let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive else { continue };
        for indices in mesh.indices.as_chunks::<3>().0 {
            let (a, b, c) = (mesh.vertices[indices[0] as usize], mesh.vertices[indices[1] as usize], mesh.vertices[indices[2] as usize]);
            let det = cross(b.pos - a.pos, c.pos - a.pos);
            if det.abs() < 1e-6 {
                continue;
            }
            let v = cross(point - a.pos, c.pos - a.pos) / det;
            let w = cross(b.pos - a.pos, point - a.pos) / det;
            let u = 1.0 - v - w;
            if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                alpha = alpha.max(u * f32::from(a.color.a()) + v * f32::from(b.color.a()) + w * f32::from(c.color.a()));
            }
        }
    }
    alpha
}

#[test]
fn four_way_preview_keeps_air_between_its_arrowhead_shoulders_in_both_themes() {
    for dark in [false, true] {
        let joined = shoulder_alpha(false, dark);
        let separate = shoulder_alpha(true, dark);
        assert!(joined > 64.0, "joined miters reproduce the cramped gap: {joined}");
        assert!(separate < 8.0, "separate contour edges leave the gap open: {separate}");
    }
}

/// The square a tile's picture is painted in, at the origin.
fn picture_square() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(TILE_SIDE * FIGURE_SHARE, TILE_SIDE * FIGURE_SHARE))
}

/// The shapes that the tile of `master` paints in [`picture_square`], each with the part of the screen it is clipped to. `None` for a master with no figure.
fn tile_output(ctx: &egui::Context, master: &MasterInfo) -> Option<Vec<egui::epaint::ClippedShape>> {
    let art = Art::Outline(Arc::new(stencils::figure_of(master)?));
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint_art(&painter, picture_square(), &art, &Tokens::get(ui.ctx()), true);
    });
    output.textures_delta.clear();
    Some(output.shapes)
}

/// The shapes of [`tile_output`] without their clips.
fn tile_shapes(ctx: &egui::Context, master: &MasterInfo) -> Option<Vec<egui::Shape>> {
    Some(tile_output(ctx, master)?.into_iter().map(|clipped| clipped.shape).collect())
}

/// How far, in points, the ink of `shapes` reaches out of [`picture_square`] at one pixel to a point: 0 where all of it is inside. The clear edge of a smoothed line is no ink.
fn ink_outside(shapes: Vec<egui::Shape>) -> f32 {
    let inside = picture_square();
    let mut tessellator = egui::epaint::Tessellator::new(1.0, egui::epaint::TessellationOptions::default(), [1, 1], Vec::new());
    let mut mesh = egui::epaint::Mesh::default();
    for shape in shapes {
        tessellator.tessellate_shape(shape, &mut mesh);
    }
    let ink = mesh.vertices.iter().filter(|v| v.color.a() > 0);
    ink.map(|v| (inside.min.x - v.pos.x).max(v.pos.x - inside.max.x).max(inside.min.y - v.pos.y).max(v.pos.y - inside.max.y)).fold(0.0, f32::max)
}

/// The ids of the built-in masters that `measure` finds over `limit`, each with what it measured, and how many tiles were drawn. Each tile is read from a drop in a session of its
/// own, so four threads share them.
fn tiles_over(limit: f32, measure: fn(Vec<egui::Shape>) -> f32) -> (usize, Vec<(String, f32)>) {
    let masters = every_builtin_master();
    let over = |part: &[MasterInfo]| {
        let ctx = egui::Context::default();
        // The words of a tile are as wide as the window's own faces write them.
        ctx.set_fonts(crate::fonts::font_definitions());
        let drawn: Vec<(String, f32)> = part.iter().filter_map(|m| Some((m.id.clone(), measure(tile_shapes(&ctx, m)?)))).collect();
        (drawn.len(), drawn.into_iter().filter(|(_, out)| *out > limit).collect::<Vec<_>>())
    };
    let results: Vec<(usize, Vec<(String, f32)>)> = std::thread::scope(|scope| {
        let parts: Vec<_> = masters.chunks(masters.len().div_ceil(4)).map(|part| scope.spawn(move || over(part))).collect();
        parts.into_iter().map(|part| part.join().expect("a thread drew its tiles")).collect()
    });
    let checked: usize = results.iter().map(|(n, _)| n).sum();
    assert!(checked > 6_000, "{checked} tiles were drawn");
    (checked, results.into_iter().flat_map(|(_, found)| found).collect())
}

fn worst_overshoot(shapes: Vec<egui::Shape>) -> f32 {
    shapes.iter().map(overshoot).fold(0.0, f32::max)
}

/// How far, in points, a corner of `shapes` goes past what a mitre of its own line may reach: 0 where none does. A heavy line reaches farther than the plain one, and a thin one may reach as far as it.
fn past_its_mitre(shapes: Vec<egui::Shape>) -> f32 {
    fn past(shape: &egui::Shape) -> f32 {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().map(past).fold(0.0, f32::max),
            egui::Shape::Path(path) => (overshoot(shape) - reach(path.stroke.width.max(icons::STENCIL_STROKE_WIDTH))).max(0.0),
            _ => 0.0,
        }
    }
    shapes.iter().map(past).fold(0.0, f32::max)
}

#[test]
fn the_tile_of_the_moon_viewing_ceremony_has_no_spike_at_the_points_of_its_star() {
    let masters = every_builtin_master();
    let moon = masters.iter().find(|m| m.id == "icons-holidays.moon-viewing-ceremony").expect("the Holidays stencil has the moon");
    let out = worst_overshoot(tile_shapes(&egui::Context::default(), moon).expect("its tile has a figure"));
    assert!(out <= reach(icons::STENCIL_STROKE_WIDTH), "the moon's tile goes {out} points beyond the box of its lines");
}

#[test]
fn no_tile_of_a_built_in_master_goes_past_the_box_of_its_lines_at_a_sharp_point() {
    let (checked, found) = tiles_over(0.0, past_its_mitre);
    let failed: Vec<String> = found.iter().map(|(id, out)| format!("{id}: {out:.2}")).collect();
    assert!(failed.is_empty(), "{} of {checked} tiles go past the box of their lines:\n{}", failed.len(), failed.join("\n"));
}

#[test]
fn no_tile_of_a_built_in_master_has_ink_outside_its_square_but_the_cut_lines() {
    let (checked, found) = tiles_over(0.05, ink_outside);
    let mut out: Vec<&str> = found.iter().map(|(id, _)| id.as_str()).collect();
    out.sort_unstable();
    assert_eq!(out, CUT_LINES, "of {checked} tiles, those with ink outside their square");
}

/// How far, in points, `figure` stands out of the square its picture is painted in: at the top, whatever stands there, and at any side with what is no open line.
fn cut_off(figure: &crate::stencils::Figure) -> f32 {
    let picture = picture_square();
    let (origin, scale) = figure.placed_in(picture.shrink(picture.width() * 0.12));
    let at = |p: &(f64, f64)| pos2(origin.x + (p.0 * scale) as f32, origin.y - (p.1 * scale) as f32);
    let closed = figure.areas.iter().chain(&figure.fills).flat_map(|(points, _)| points).chain(figure.marks.iter().flatten()).map(at);
    let over = closed.map(|p| picture.signed_distance_to_pos(p)).fold(0.0, f32::max);
    figure.lines.iter().flatten().map(|p| picture.min.y - at(p).y).fold(over, f32::max)
}

#[test]
fn no_tile_of_a_built_in_master_is_cut_at_its_top_or_loses_a_closed_part() {
    let masters = every_builtin_master();
    let check = |part: &[MasterInfo]| {
        let figures = part.iter().filter_map(|master| Some((&master.id, stencils::figure_of(master)?)));
        figures.map(|(id, figure)| (id.clone(), cut_off(&figure))).filter(|(_, out)| *out > 0.0).collect::<Vec<_>>()
    };
    let found: Vec<(String, f32)> = std::thread::scope(|scope| {
        let parts: Vec<_> = masters.chunks(masters.len().div_ceil(4)).map(|part| scope.spawn(move || check(part))).collect();
        parts.into_iter().flat_map(|part| part.join().expect("a thread read its figures")).collect()
    });
    assert!(found.is_empty(), "these tiles are cut, by so many points: {found:?}");
}

#[test]
fn a_cut_line_stops_at_the_edge_of_the_picture() {
    let masters = every_builtin_master();
    let marker = masters.iter().find(|m| m.id == "crime-scene-evidence.baseball-bat").expect("the Crime Scene Evidence stencil has the bat");
    let painted = tile_output(&egui::Context::default(), marker).expect("its tile has a figure");
    assert!(!painted.is_empty());
    for clipped in painted {
        assert!(picture_square().contains_rect(clipped.clip_rect), "a shape of the tile is clipped to {:?} only", clipped.clip_rect);
    }
}

/// How far, in points, the lines of the tile of `master`, painted as a tile paints its picture, reach beyond the box of the points they are drawn through, and how many points of
/// their mesh are more than two widths of the pen out. The mesh is made with no smooth edge, so it is the ink of the line itself.
fn ink_beyond_the_figure(master: &MasterInfo) -> (f32, usize) {
    let art = Art::Outline(Arc::new(stencils::figure_of(master).expect("the master has a figure")));
    let picture = Rect::from_min_size(pos2(0.0, 0.0), vec2(TILE_SIDE * FIGURE_SHARE, TILE_SIDE * FIGURE_SHARE));
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint_art(&painter, picture, &art, &Tokens::get(ui.ctx()), true);
    });
    output.textures_delta.clear();
    let mut paths = Vec::new();
    output.shapes.iter().for_each(|clipped| paths_in(&clipped.shape, &mut paths));
    let figure = Rect::from_points(&paths.iter().flat_map(|path| path.points.iter().copied()).collect::<Vec<_>>());
    let mut mesh = egui::Mesh::default();
    let options = egui::epaint::TessellationOptions { feathering: false, ..Default::default() };
    let mut tessellator = egui::epaint::Tessellator::new(1.0, options, [1, 1], Vec::new());
    paths.iter().for_each(|path| tessellator.tessellate_path(path, &mut mesh));
    let beyond = |at: egui::Pos2| {
        if !(at.x.is_finite() && at.y.is_finite()) {
            return f32::INFINITY;
        }
        (figure.min.x - at.x).max(at.x - figure.max.x).max(figure.min.y - at.y).max(at.y - figure.max.y).max(0.0)
    };
    let farthest = mesh.vertices.iter().map(|v| beyond(v.pos)).fold(0.0, f32::max);
    (farthest, mesh.vertices.iter().filter(|v| beyond(v.pos) > 2.0 * icons::STENCIL_STROKE_WIDTH + 0.01).count())
}

/// The paths that `shape` draws.
fn paths_in<'a>(shape: &'a egui::Shape, into: &mut Vec<&'a egui::epaint::PathShape>) {
    match shape {
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| paths_in(shape, into)),
        egui::Shape::Path(path) => into.push(path),
        _ => {}
    }
}

/// The Kubernetes icons that shot out the longest spikes, the Role first: their many short sides turn back on each other. Each stays within two widths of the pen of its figure.
#[test]
fn the_tiles_of_the_kubernetes_icons_keep_their_ink_by_their_figure() {
    let masters = every_builtin_master();
    let mut spiked = Vec::new();
    for key in ["role", "rb", "sc", "ns", "sts", "kubelet"] {
        let id = format!("kubernetes.{key}");
        let master = masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"));
        let (farthest, outside) = ink_beyond_the_figure(master);
        println!(
            "{id}: {farthest:.2} points beyond its figure ({:.1} widths of the pen), {outside} mesh points past two widths",
            farthest / icons::STENCIL_STROKE_WIDTH
        );
        if outside > 0 {
            spiked.push(id);
        }
    }
    assert!(spiked.is_empty(), "lines go past two widths of the pen beyond their figure: {spiked:?}");
}

#[test]
fn the_tile_is_72_points_and_the_starting_width_fits_three_of_them() {
    assert_eq!(TILE_SIDE, 72.0);
    // The starting pane's gallery (its width less the margins) is three columns of the full side at both scales, and a pane of 96, 174, 252 and
    // 330 points shows one to four.
    for ppp in [1.0, 1.25] {
        assert_eq!(tile_grid(metrics::at(ppp).width - PAD * 2.0, 58), (72.0, 3), "{ppp}");
    }
    for (pane, columns) in [(96.0, 1), (174.0, 2), (252.0, 3), (330.0, 4)] {
        assert_eq!(tile_grid(pane - PAD * 2.0, 58), (72.0, columns), "{pane}");
        if columns > 1 {
            assert_eq!(tile_grid(pane - 1.0 - PAD * 2.0, 58), (72.0, columns - 1), "{pane} less one");
        }
    }
    // The figure keeps its share of the card: 43.2 of 72.
    assert!((TILE_SIDE * FIGURE_SHARE - 43.2).abs() < 1.0e-4);
}

#[test]
fn a_wider_gallery_makes_more_columns_of_the_same_side() {
    // Widths from the narrowest pane up, less the margins.
    for (usable, columns) in [(96.0, 1), (149.0, 1), (150.0, 2), (227.0, 2), (228.0, 3), (305.0, 3), (306.0, 4), (336.0, 4)] {
        assert_eq!(tile_grid(usable, 58), (72.0, columns), "{usable} points wide");
    }
    // Never more columns than tiles, and at least one.
    assert_eq!(tile_grid(336.0, 3), (72.0, 3));
    assert_eq!(tile_grid(336.0, 0), (72.0, 1));
}

#[test]
fn a_surface_narrower_than_a_tile_makes_one_column_of_a_square_that_fits() {
    assert_eq!(tile_grid(40.0, 5), (40.0, 1));
    assert_eq!(tile_grid(0.5, 5), (0.5, 1));
}

fn master(id: &str, name: &str, home: Option<(&str, &str)>) -> MasterInfo {
    MasterInfo {
        id: id.into(),
        name: name.into(),
        width: 1.0,
        height: 1.0,
        one_d: false,
        autoconnect: true,
        part: false,
        report: false,
        stencil: None,
        member_of: None,
        icon: false,
        home: home.map(|(id, name)| stencils::Home { id: id.into(), name: name.into() }),
        ends: None,
        prompt: None,
        pattern: None,
    }
}

fn stencil(kind: Kind, masters: Vec<MasterInfo>, quick: usize, customized: bool) -> StencilInfo {
    StencilInfo {
        id: "s".into(),
        name: "S".into(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters,
        patterns: Vec::new(),
        kind,
        quick,
        customized,
        editable: false,
        unsaved: false,
    }
}

fn names<'a>(section: &Section<'a>) -> Vec<&'a str> {
    section.masters.iter().map(|m| m.name.as_str()).collect()
}

#[test]
fn a_stencil_is_laid_out_as_its_quick_shapes_a_divider_and_the_rest() {
    let s = stencil(Kind::Normal, vec![master("a", "Alpha", None), master("b", "Beta", None), master("c", "Gamma", None)], 2, true);
    let parts = sections(&s, "");
    assert_eq!(parts.len(), 2);
    assert_eq!((names(&parts[0]), parts[0].quick, parts[0].divider, parts[0].hint), (vec!["Alpha", "Beta"], true, false, None));
    assert_eq!((names(&parts[1]), parts[1].quick, parts[1].divider), (vec!["Gamma"], false, true), "the divider stands above the rest");
    // No Quick Shape: no group, no divider.
    let plain = stencil(Kind::Normal, s.masters.clone(), 0, false);
    let none = sections(&plain, "");
    assert_eq!(none.len(), 1);
    assert!(!none[0].divider && !none[0].quick);
    // A group the drawing emptied shows its hint above the divider; the hint is not shown while the filter narrows the names.
    let empty_group = stencil(Kind::Normal, s.masters.clone(), 0, true);
    let emptied = sections(&empty_group, "");
    assert_eq!((emptied[0].hint, emptied[0].masters.len(), emptied[1].divider), (Some("Drop Quick Shapes here"), 0, true));
    assert_eq!(sections(&empty_group, "gam")[0].hint, None);
    // Every master a group holds: no rest, no divider.
    let full = stencil(Kind::Normal, s.masters.clone(), 3, true);
    assert_eq!(sections(&full, "").len(), 1);
    // The filter narrows each part, and drops a part that has nothing left.
    let filtered = sections(&s, "gam");
    assert_eq!(filtered.len(), 1);
    assert_eq!((names(&filtered[0]), filtered[0].divider), (vec!["Gamma"], false), "a divider between nothing and the rest is not drawn");
    // A stencil file with no group set has an empty one, with its hint.
    let mut file = stencil(Kind::Normal, s.masters.clone(), 0, false);
    file.builtin = false;
    let parts = sections(&file, "");
    assert_eq!((parts[0].hint, parts[0].masters.len(), parts[1].divider), (Some("Drop Quick Shapes here"), 0, true));
    // A group longer than the list is a group of the list.
    let long = stencil(Kind::Normal, s.masters.clone(), 99, true);
    assert_eq!(sections(&long, "").len(), 1);
}

#[test]
fn the_gathering_stencils_are_a_run_for_each_stencil_headed_by_its_name() {
    let masters = vec![
        master("a", "Alpha", Some(("x", "Stencil X"))),
        master("b", "Beta", Some(("x", "Stencil X"))),
        master("c", "Gamma", Some(("y", "Stencil Y"))),
        master("d", "Delta", Some(("x", "Stencil X"))),
    ];
    let found = stencil(Kind::Search, masters.clone(), 0, false);
    let parts = sections(&found, "");
    let heads: Vec<Option<&str>> = parts.iter().map(|p| p.heading).collect();
    assert_eq!(heads, [Some("Stencil X"), Some("Stencil Y"), Some("Stencil X")], "a run for each stretch of one stencil, in order");
    // The Quick Shapes stencil names the groups when there are several stencils, and not when there is one.
    let quick = stencil(Kind::Quick, masters, 0, false);
    assert!(sections(&quick, "").iter().all(|p| p.heading.is_some()));
    let narrowed = sections(&quick, "gam");
    assert_eq!((narrowed.len(), narrowed[0].heading), (1, Some("Stencil Y")), "the filter leaves the group that has a match, still named");
    let one = stencil(Kind::Quick, vec![master("a", "Alpha", Some(("x", "Stencil X")))], 0, false);
    assert_eq!(sections(&one, "")[0].heading, None);
    // No Quick Shapes at all: no run, and the gallery says there are none.
    let empty = stencil(Kind::Quick, vec![], 0, false);
    assert!(sections(&empty, "").is_empty());
    // The results of a search with nothing found are no run.
    let nothing = stencil(Kind::Search, vec![], 0, false);
    assert!(sections(&nothing, "").is_empty());
}

#[test]
fn a_heading_of_the_search_results_shows_four_then_all() {
    assert_eq!([0_u8, 1, 2, 200].map(|presses| shown_of(30, presses)), [4, 30, 30, 30]);
    assert_eq!([0_u8, 1].map(|presses| shown_of(3, presses)), [3, 3]);
    let masters: Vec<MasterInfo> = (1..=30)
        .map(|n| master(&n.to_string(), &format!("Gadget {n}"), Some(("g", "Gadgets"))))
        .chain((1..=4).map(|n| master(&format!("w{n}"), &format!("Widget {n}"), Some(("w", "Widgets")))))
        .collect();
    let found = stencil(Kind::Search, masters, 0, false);
    let mut presses = stencils::Presses::new();
    for (times, shown, more) in [(0, 4, Some("g")), (1, 30, None), (2, 30, None)] {
        presses.insert("g".to_owned(), times);
        let mut parts = sections(&found, "");
        fold_results(&mut parts, &presses);
        assert_eq!((parts[0].masters.len(), parts[0].more), (shown, more), "{times} presses");
        assert_eq!(names(&parts[0])[..4], ["Gadget 1", "Gadget 2", "Gadget 3", "Gadget 4"], "the first four keep their places");
        assert_eq!((parts[1].masters.len(), parts[1].more), (4, None), "a heading of four has no More results");
    }
}
