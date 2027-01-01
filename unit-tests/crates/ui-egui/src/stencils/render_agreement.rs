//! The tile of a master and the page's picture of the shape it drops, held to each other for every master the engine has. A tile is the shape's
//! outline as the pointer reads it (`edit/scene.rs`), the page's picture the renderer's; they read the same cells, so they must agree on **which
//! geometry is there**: a hidden section (`NoShow`), a shape with no line and no fill (`LinePattern` 0 and `FillPattern` 0: the text boxes of a
//! group's members) and a path with no stroke and no fill (`NoLine` with `NoFill`) draw nothing on the page, and a tile that draws them is a blot
//! where the page has an open figure (the BPMN gateway, events, task and data object). Every master is dropped, the renderer draws the page onto a
//! target that records what it is told (in paper inches), and the tile holds to it both ways: **nothing the page does not draw** (every point of the
//! tile lies on a path the renderer stroked or filled), and **everything the page draws, except a line's ends** (every point where a recorded path's
//! curves join lies on the tile; a one-dimensional master is left out of this half, as the arrowheads of its ends are marks the tile draws apart,
//! `tile_ends.rs`). The letters of a shape are left out of both, and **so is a fill of the paper's own white with no colour under it**: a tile that
//! outlines it draws a box where the page has none (the box behind a valve of Pipes and Valves).

use std::sync::Arc;

use diacraft_engine::doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_render::{Limits, Paint, Renderer, SkipKind, Target};
use kurbo::{Affine, BezPath, PathEl, Point, Shape as _, Stroke};

use super::*;

/// How far, in paper inches, a point of the tile may be from the picture's path and the other way about: the picture's curves are flattened to a thousandth and the tile's arcs are
/// walked in pieces, so a point that is on one is a few thousandths from the other.
const NEAR: f64 = 0.01;

/// The same for a master of many metres, as a share of its size: the pieces of an arc of 30 m stand off it by more than [`NEAR`], and by a hundredth of a point in a tile.
const NEAR_SHARE: f64 = 2.0e-4;

/// The lowest channel of a colour that white paper hides: the paper's own white, and a theme's near-white (`#fcfbf8`).
const PAPER: u8 = 245;

/// The stencils of pipes, valves and fittings: the four Pipes and Valves stencils of Building Plan and the eight of Process Engineering (`/`).
const PIPES_AND_VALVES: [&str; 12] = [
    "pipes-1",
    "pipes-2",
    "valves-1",
    "valves-2",
    "pe-equipment-general",
    "pe-heat-exchangers",
    "pe-pumps",
    "pe-vessels",
    "pe-instruments",
    "pe-pipelines",
    "pe-valves-fittings",
    "pe-annotations",
];

/// A target that keeps the geometry it is told to stroke and to fill: paper inches, as the renderer hands it over. Nothing is kept that is painted with a colour that is clear, **and a white
/// fill with no colour under it is kept apart** (`blank`).
struct Recorder {
    size: (f64, f64),
    painted: Vec<BezPath>,
    blank: Vec<BezPath>,
    /// The box round everything filled with a colour so far: what a white fill must lie over to be seen.
    colours: Option<kurbo::Rect>,
}

impl Recorder {
    fn new(size: (f64, f64)) -> Recorder {
        Recorder { size, painted: Vec::new(), blank: Vec::new(), colours: None }
    }

    /// What the page shows. A page that has nothing but white on white (a label's box) shows that.
    fn shown(&self) -> &[BezPath] {
        if self.painted.is_empty() { &self.blank } else { &self.painted }
    }
}

impl Target for Recorder {
    fn to_px(&self) -> Affine {
        Affine::new([100.0, 0.0, 0.0, -100.0, 0.0, self.size.1])
    }
    fn size(&self) -> (f64, f64) {
        self.size
    }
    fn fill(&mut self, path: &BezPath, paint: &Paint, _: bool) {
        let here = path.bounding_box();
        match paint {
            Paint::Solid(c) if c.a == 0 => {}
            Paint::Solid(c) if c.r.min(c.g).min(c.b) >= PAPER => {
                let seen = self.colours.is_some_and(|under| under.intersect(here).area() > 0.0);
                let kept = if seen { &mut self.painted } else { &mut self.blank };
                kept.push(path.clone());
            }
            _ => {
                self.colours = Some(self.colours.map_or(here, |under| under.union(here)));
                self.painted.push(path.clone());
            }
        }
    }
    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _: Affine) {
        self.fill(path, paint, even_odd);
    }
    fn stroke_with_paint_transform(&mut self, path: &BezPath, _: &Stroke, paint: &Paint, _: Affine) {
        // A run of no length paints nothing, whatever the cap, and a target takes it out.
        let path = diacraft_render::without_points(path);
        if !matches!(paint, Paint::Solid(c) if c.a == 0) && !path.is_empty() {
            self.painted.push(path.into_owned());
        }
    }
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {}
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<diacraft_render::Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
}

/// Every master of every built-in stencil, the ones a drawing has not opened too (`stencil.list`'s `available`): the Shapes window shows each of them on a drawing that opens it. A
/// bundled stencil's masters are a file's, dropped by the stencil's id and drawn from their own part or icon, and are none of these.
pub(crate) fn every_builtin_master() -> Vec<MasterInfo> {
    let mut session = Session::new();
    let list = session.execute("stencil.list", &json!({})).unwrap();
    for entry in list["available"].as_array().unwrap().iter().filter(|e| e["bundled"] != json!(true)) {
        session.execute("stencil.open", &json!({"id": entry["id"]})).unwrap();
    }
    parse(&session.execute("stencil.list", &json!({})).unwrap()).into_iter().flat_map(|s| s.masters).filter(|m| m.stencil.is_none()).collect()
}

/// The distance from `p` to the segment `a` to `b`.
fn to_segment(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
    geom::distance(p, (a.0 + t * dx, a.1 + t * dy))
}

/// Whether `p` is within `near` of one of the `lines`, which are polylines.
fn on_a_line(p: P, lines: &[Vec<P>], near: f64) -> bool {
    lines.iter().any(|line| match line.as_slice() {
        [only] => geom::distance(p, *only) <= near,
        _ => line.windows(2).any(|pair| matches!(pair, [a, b] if to_segment(p, *a, *b) <= near)),
    })
}

/// The polylines a recorded path is flattened to (a closed one comes back to where it began), and the points its curves join at.
fn flattened(path: &BezPath) -> (Vec<Vec<P>>, Vec<P>) {
    let mut lines: Vec<Vec<P>> = Vec::new();
    let mut joins: Vec<P> = Vec::new();
    let mut start: P = (0.0, 0.0);
    let to = |p: Point| (p.x, p.y);
    kurbo::flatten(path.elements().iter().copied(), 0.001, |el| match el {
        PathEl::MoveTo(p) => {
            start = to(p);
            lines.push(vec![start]);
        }
        PathEl::LineTo(p) => {
            if let Some(line) = lines.last_mut() {
                line.push(to(p));
            }
        }
        PathEl::ClosePath => {
            if let Some(line) = lines.last_mut() {
                line.push(start);
            }
        }
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    });
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => joins.push(to(p)),
            PathEl::ClosePath => {}
        }
    }
    (lines, joins)
}

/// What the renderer draws of the page `page`, and what it says it left out. The letters are no geometry: a frame that may lay out no text leaves them out, and says so.
/// Of the hatching inside a shape it says that it is near the reference and not the same, which is no matter here.
fn recorded(doc: &diacraft_engine::doc::Document, page: u32) -> (Recorder, Vec<diacraft_render::Skipped>) {
    let (w, h) = diacraft_render::page_paper_size(doc, page).unwrap();
    let mut recorder = Recorder::new((w * 100.0, h * 100.0));
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits { max_text_chars: 0, ..Limits::default() });
    renderer.set_paper(None);
    let skipped = renderer
        .draw_onto(doc, page, &mut recorder)
        .into_iter()
        .filter(|s| !matches!(s.kind, SkipKind::TextCharBudget | SkipKind::PatternApproximate))
        .collect();
    (recorder, skipped)
}

/// Draws shape `id` with a plain line where the drop drew it with a master as its pattern (`LinePattern` 254: a signal line of the instruments). The page draws copies of that master, its
/// marks and gaps, and the tile is a short line with the pattern the list gives, which has no master's art. → how many undo steps this made.
fn drawn_plain(session: &mut Session, page: u32, id: u32) -> usize {
    let doc = session.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let pattern = Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct("LinePattern"))
        .and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()));
    if pattern != Some(254.0) {
        return 0;
    }
    session.execute("shape.format", &json!({"ids": [id], "page": page, "pattern": 1})).unwrap();
    1
}

/// What the renderer strokes and fills of `master` dropped on a drawing, and what its tile is drawn from, held to each other; the words of the first disagreement.
fn disagreement(master: &MasterInfo) -> Option<String> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    // Keep the whole master on the recording page, including a page frame's separate corner marks and shapes turned on drop.
    let (paper_w, paper_h) = diacraft_render::page_paper_size(session.document().unwrap(), page).unwrap();
    // A master drawn to scale is listed at its size in drawing units, up to hundreds of metres (a stadium); on this 1:1 page it drops at its size on paper, so the page grows
    // no further than a page may.
    let span = (master.width.hypot(master.height) + 1.0).min(9_999.0);
    let (w, h) = (paper_w.max(span), paper_h.max(span));
    if w > paper_w || h > paper_h {
        session.execute("page.size", &json!({"page": page, "width": w, "height": h})).unwrap();
    }
    let dropped = session.execute("shape.drop", &json!({"master": master.id, "page": page, "x": w/2.0, "y": h/2.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    drawn_plain(&mut session, page, id);
    let doc = session.document().unwrap();
    let scene = Scene::build_all(doc, page, session.revision()).unwrap();
    let named = scene.get(id).unwrap();
    let (_, tile) = drawn(&scene, &placed(&scene, named, master.part));

    let (recorder, skipped) = recorded(doc, page);
    if !skipped.is_empty() {
        return Some(format!("the page is drawn with a skip: {skipped:?}"));
    }
    let (mut lines, mut joins) = (Vec::new(), Vec::new());
    for path in recorder.shown() {
        let (l, j) = flattened(path);
        lines.extend(l);
        joins.extend(j);
    }
    // A master that paints nothing (a text label) is drawn by neither: the window gives its tile a plain box.
    if lines.is_empty() {
        return (!tile.is_empty()).then(|| "the tile draws paths where the page draws nothing".to_owned());
    }
    if figure_of(master).is_none() {
        return Some("the page draws it and its tile has no figure".to_owned());
    }
    // A line with two ends that is a group (a block arrow) is drawn from its members, which have no marks of its own.
    // The marks at the ends of a one-dimensional master are centred on the vertices of its line, and the picture's line stops under them: a mark is the tile's own (`tile_ends.rs`), and
    // the end of the line it is drawn on is not asked to be on the picture's.
    let ends_apart = master.directed_preview() && !named.is_group;
    let near = NEAR.max(NEAR_SHARE * span);
    if let Some(p) = a_piece_off(&tile, &lines, ends_apart, near) {
        return Some(format!("the tile draws a line through ({:.3}, {:.3}) where the page draws none", p.0, p.1));
    }
    for path in &tile {
        let last = path.len().saturating_sub(1);
        if let Some((_, p)) = path.iter().enumerate().find(|(at, p)| !(ends_apart && (*at == 0 || *at == last)) && !on_a_line(**p, &lines, near)) {
            return Some(format!("the tile draws a path through ({:.3}, {:.3}) where the page draws nothing", p.0, p.1));
        }
    }
    if !ends_apart && let Some(p) = joins.iter().find(|p| !on_a_line((p.0, p.1), &tile, near)) {
        return Some(format!("the page draws through ({:.3}, {:.3}) where the tile draws nothing", p.0, p.1));
    }
    None
}

#[test]
fn the_tile_of_every_master_the_engine_has_draws_what_the_page_draws_of_the_shape_and_nothing_else() {
    let masters = every_builtin_master();
    assert!(masters.len() > 150, "the engine's stencils hold {} masters", masters.len());
    // A Separator on a bare page is refused: its tile is its master's own figure, which no drop on a page draws. A Swimlane
    // dropped there makes the structure, whose frame and phase the page draws beside the lane its tile is.
    let asked = |m: &&MasterInfo| {
        // A report master places no shape of its own but a report's table: its tile is its own figure.
        !m.id.starts_with("xfunc.separator")
            && !m.id.starts_with("xfunc.swimlane")
            && !crate::stencils::runs_report(m)
            && !diacraft_engine::schedule::seams::follows_another(&m.id)
    };
    let words = |m: &MasterInfo| disagreement(m).map(|why| format!("{}: {why}", m.id));
    // Each master is dropped in a session of its own, so four threads share them.
    let failed: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = masters
            .chunks(masters.len().div_ceil(4))
            .map(|part| scope.spawn(move || part.iter().filter(asked).filter_map(words).collect::<Vec<String>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    assert!(failed.is_empty(), "{} of {} masters disagree:\n{}", failed.len(), masters.len(), failed.join("\n"));
}

/// **A tile follows the curves of its master as the page draws them**: the round corners of a cloud tile, the wavy foot of a document, the bend of a drain, and the glyphs and ornaments made of
/// curves. Their vertices alone would give cut corners and a flat foot.
#[test]
fn the_tile_of_a_master_with_curves_follows_them_as_the_page_draws_them() {
    let masters = every_builtin_master();
    for id in [
        "cloud.general",
        "audit.lined-document",
        "dwv-fittings.quarter-bend",
        "embellishments.quill-comma",
        "icons-process.arrow-circle",
        "kubernetes.api",
        "pictogram.man",
    ] {
        let master = masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"));
        assert_eq!(disagreement(master), None, "{id}");
    }
}

#[test]
fn the_tiles_of_the_bpmn_and_the_other_notation_shapes_are_their_default_figures() {
    let masters = every_builtin_master();
    let figure = |id: &str| {
        figure_of(masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"))).unwrap_or_else(|| panic!("{id} has no figure"))
    };
    // A gateway is its diamond, with none of the markers it hides at its default Shape Data, nor the box its name is in.
    let gateway = figure("bpmn.gateway");
    assert_eq!((gateway.areas.len(), gateway.lines.len()), (1, 0), "{gateway:?}");
    assert_eq!(gateway.areas[0].0.len(), 5, "four corners and the first again");
    // A task is its rounded rectangle, and a data object its page with the folded corner.
    let task = figure("bpmn.task");
    assert_eq!((task.areas.len(), task.lines.len()), (1, 0), "{task:?}");
    let object = figure("bpmn.data-object");
    assert_eq!((object.areas.len(), object.lines.len()), (1, 1), "the page, and the fold: {object:?}");
    // The events are rings that close (one, one and two), in a square: the name under an event is not part of its figure.
    for (id, rings) in [("bpmn.start-event", 1), ("bpmn.end-event", 1), ("bpmn.intermediate-event", 2)] {
        let event = figure(id);
        assert_eq!((event.areas.len(), event.lines.len()), (rings, 0), "{id}: {event:?}");
        assert!((event.aspect.0 - 1.0).abs() < 1.0e-6 && (event.aspect.1 - 1.0).abs() < 1.0e-6, "{id}: {:?}", event.aspect);
    }
    // A label that has no line and no fill paints nothing, and has no figure: the window draws it as a plain box.
    assert!(figure_of(masters.iter().find(|m| m.id == "c4.title").unwrap()).is_none());
}

/// A session with a drawing and the bundled stencil `id` open, and the stencil's masters as the window lists them.
fn opened(id: &str) -> (Session, Vec<MasterInfo>) {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("stencil.open", &json!({"id": id})).unwrap();
    let listed = parse(&session.execute("stencil.list", &json!({})).unwrap());
    let masters = listed.into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no stencil {id}")).masters;
    (session, masters)
}

/// The first point a quarter, a half or three quarters along a piece of `tile` that is on none of the `lines` of the page. The ends of a line with marks stop short under them
/// (`tile_ends.rs`), so with `ends_apart` its first and last pieces are not asked.
fn a_piece_off(tile: &[Vec<P>], lines: &[Vec<P>], ends_apart: bool, near: f64) -> Option<P> {
    for path in tile {
        let pieces = path.len().saturating_sub(1);
        for (at, pair) in path.windows(2).enumerate() {
            let [a, b] = pair else { continue };
            if ends_apart && (at == 0 || at + 1 == pieces) {
                continue;
            }
            let along = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if let Some(p) = [0.25, 0.5, 0.75].into_iter().map(along).find(|p| !on_a_line(*p, lines, near)) {
                return Some(p);
            }
        }
    }
    None
}

/// The first piece of `master`'s tile that the page draws nothing under: the master of the stencil `stencil` is dropped on the drawing of `session`, read as its tile reads it and drawn by
/// the renderer, and the drop is taken back. A point a quarter, a half and three quarters along each piece must be on something the page shows.
fn a_line_the_page_lacks(session: &mut Session, stencil: &str, master: &MasterInfo) -> Option<String> {
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let params = json!({"stencil": stencil, "master": master.id, "page": page, "x": 4.0, "y": 5.0});
    let id = u32::try_from(session.execute("shape.drop", &params).unwrap()["id"].as_u64().unwrap()).unwrap();
    let steps = 1 + drawn_plain(session, page, id);
    let doc = session.document().unwrap();
    let scene = Scene::build_all(doc, page, session.revision()).unwrap();
    let (_, tile) = drawn(&scene, &placed(&scene, scene.get(id).unwrap(), false));
    let (recorder, _) = recorded(doc, page);
    for _ in 0..steps {
        session.execute("edit.undo", &json!({})).unwrap();
    }
    let lines: Vec<Vec<P>> = recorder.shown().iter().flat_map(|path| flattened(path).0).collect();
    if tile.is_empty() {
        return (!lines.is_empty()).then(|| "the page draws it and its tile has no figure".to_owned());
    }
    a_piece_off(&tile, &lines, master.directed_preview(), NEAR)
        .map(|p| format!("the tile draws a line through ({:.3}, {:.3}) where the page draws none", p.0, p.1))
}

#[test]
fn the_tile_of_every_pipes_and_valves_master_draws_no_line_the_page_does_not_draw() {
    let (mut failed, mut looked) = (Vec::new(), 0);
    for stencil in PIPES_AND_VALVES {
        let (mut session, masters) = opened(stencil);
        // A report master places a report's table and no shape of its own.
        for master in masters.iter().filter(|m| !m.report) {
            looked += 1;
            failed.extend(a_line_the_page_lacks(&mut session, stencil, master).map(|why| format!("{}: {why}", master.id)));
        }
    }
    assert!(looked > 200, "{looked} masters");
    assert!(failed.is_empty(), "{} of {looked} tiles draw a line the page does not:\n{}", failed.len(), failed.join("\n"));
}

/// The gate valve of Pipes and Valves - Valves 1 is two triangles that meet at a point, and its stem, as the page draws it: the white box it stands on, which has no line, is no part
/// of its tile.
#[test]
fn the_tile_of_a_gate_valve_is_its_bow_tie_and_stem_with_no_box_round_them() {
    let (_, masters) = opened("valves-1");
    let gate = masters.iter().find(|m| m.id == "valves-1.gate-valve").unwrap();
    let figure = figure_of(gate).unwrap();
    assert_eq!((figure.areas.len(), figure.lines.len()), (2, 1), "{figure:?}");
    assert!(figure.areas.iter().all(|(corners, _)| corners.len() == 4), "two triangles, each closed on its first corner: {figure:?}");
}
