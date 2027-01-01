//! No two masters of one stencil have the same tile, unless the page draws them the same too: the pairs that are left stand in `alike.tsv`, each with what tells them apart on the page.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use diacraft_render::{Limits, Node, Op, Paint, Recorder, Renderer};
use kurbo::Affine;
use serde_json::json;

use super::super::super::tests::figure_in_units;
use super::super::super::{Session, StencilInfo, parse, runs_report};
use super::*;
use crate::edit::scene::Scene;

/// The groups of masters of one stencil whose tiles are the same though the page draws them differently: the ids, and the reason.
const LEFT: &str = include_str!("alike.tsv");

/// The same on a US page, where a drop has the US size: with `TILES_ALIKE` the test writes it beside the other list.
const LEFT_US: &str = include_str!("alike-us.tsv");

/// What the page draws of a master, in four readings, from the one with the least in it.
struct Look {
    /// The paths alone, each with whether it is filled.
    paths: String,
    /// The weights and the dashes of the lines.
    lines: String,
    colours: String,
    words: String,
}

fn listed(units: &str) -> Vec<String> {
    let list = if units == "us" { LEFT_US } else { LEFT };
    list.lines().filter(|line| !line.starts_with('#') && !line.is_empty()).map(str::to_owned).collect()
}

/// What a tile shows, to an eighth of a point, for two tiles to be told apart by.
fn shown(figure: &Figure) -> String {
    let figure = figure.accents.simpler.as_deref().unwrap_or(figure);
    let place = |p: &P| ((p.0 * ROOM * 8.0).round() as i64, (p.1 * ROOM * 8.0).round() as i64);
    let paths = |paths: &mut dyn Iterator<Item = &Vec<P>>| {
        let mut all: Vec<Vec<(i64, i64)>> = paths
            .map(|path| {
                let mut places: Vec<(i64, i64)> = path.iter().map(place).collect();
                places.dedup();
                places
            })
            .collect();
        all.sort();
        all.dedup();
        all
    };
    let words: Vec<_> = figure
        .accents
        .words
        .iter()
        .map(|w| (w.text.as_str(), place(&w.at), (w.size * ROOM * 2.0).round() as i64, (w.angle * 100.0).round() as i64, w.strong, w.underlined))
        .collect();
    let areas = paths(&mut figure.areas.iter().map(|(points, _)| points));
    let (lines, fills, marks) =
        (paths(&mut figure.lines.iter()), paths(&mut figure.fills.iter().map(|(points, _)| points)), paths(&mut figure.marks.iter()));
    let a = &figure.accents;
    format!(
        "{areas:?}{lines:?}{fills:?}{marks:?}{words:?}{}{:?}{:?}{:?}{:?}{:?}{:?}",
        figure.pattern, a.solid, a.tinted, a.broken_areas, a.broken_lines, a.pen, a.written
    )
}

fn read(nodes: &[Node], by: Affine, look: &mut Look) {
    for node in nodes {
        let colour = |paint: &Paint| if let Paint::Solid(c) = paint { format!("{},{},{},{};", c.r, c.g, c.b, c.a) } else { "gradient;".to_owned() };
        let mut path = |path: &kurbo::BezPath, kind: char| {
            let round = |n: f64| (n * 200.0).round() as i64;
            look.paths.push(kind);
            for el in (by * path.clone()).elements() {
                let end = el.end_point().unwrap_or_default();
                write!(look.paths, "{},{} ", round(end.x), round(end.y)).unwrap();
            }
        };
        match &node.op {
            Op::Fill { path: p, paint, .. } | Op::FillWithPaintTransform { path: p, paint, .. } => {
                path(p, 'f');
                look.colours += &colour(paint);
            }
            Op::Stroke { path: p, stroke, paint, .. } => {
                path(p, 's');
                write!(look.lines, "{:.4} {:?};", stroke.width, stroke.dash_pattern).unwrap();
                look.colours += &colour(paint);
            }
            Op::Transform { transform, inner } => read(inner, by * *transform, look),
            Op::Clip { inner, .. } | Op::Blur { inner, .. } => read(inner, by, look),
            Op::Masked { content, .. } => read(content, by, look),
            Op::Image { .. } => look.paths += "picture",
        }
    }
}

/// Every stencil the program has, with its masters: those it builds in code and those it carries as files.
fn stencils(units: &str) -> Vec<StencilInfo> {
    let mut session = Session::new();
    session.execute("file.new", &json!({"units": units})).unwrap();
    let list = session.execute("stencil.list", &json!({})).unwrap();
    let mut all = parse(&list);
    for entry in list["available"].as_array().unwrap() {
        // One at a time: the files of the largest do not fit side by side in the room a program gives them.
        session.execute("stencil.open", &json!({"id": entry["id"]})).unwrap();
        all.extend(parse(&session.execute("stencil.list", &json!({})).unwrap()).into_iter().filter(|stencil| json!(stencil.id) == entry["id"]));
        session.execute("stencil.close", &json!({"id": entry["id"]})).unwrap();
    }
    all
}

/// Whether the masters of `stencil` are those of a file the program carries.
fn is_a_file(stencil: &StencilInfo) -> bool {
    stencil.masters.iter().any(|master| master.stencil.is_some())
}

/// A session to drop the masters of `stencil` in: one that is a file stays open in it.
fn session_of(stencil: &StencilInfo, units: &str) -> Session {
    let mut session = Session::new();
    session.execute("file.new", &json!({"units": units})).unwrap();
    if is_a_file(stencil) {
        session.execute("stencil.open", &json!({"id": stencil.id})).unwrap();
    }
    session
}

/// What the page draws of `master` dropped on an empty page of `session`; `None` for one that a bare page refuses.
fn look_of(session: &mut Session, master: &MasterInfo, units: &str) -> Option<Look> {
    if runs_report(master) {
        return None;
    }
    if master.stencil.is_none() {
        session.execute("file.new", &json!({"units": units})).unwrap();
    }
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let mut drop = json!({"master": master.id, "page": page, "x": 5.0, "y": 4.0});
    if let Some(stencil) = &master.stencil {
        drop["stencil"] = json!(stencil);
    }
    session.execute("shape.drop", &drop).ok()?;
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    renderer.set_limits(Limits::unlimited_time());
    renderer.set_words(false);
    let mut recorder = Recorder::new(60_000, 60_000, Affine::new([200.0, 0.0, 0.0, -200.0, 20_000.0, 20_000.0]));
    let mut look = Look { paths: String::new(), lines: String::new(), colours: String::new(), words: String::new() };
    let doc = session.document().unwrap();
    renderer.draw_onto(doc, page, &mut recorder);
    read(&recorder.finish().nodes, Affine::IDENTITY, &mut look);
    let scene = Scene::build_all(doc, page, session.revision()).unwrap();
    for item in scene.items.iter().chain(scene.members.iter()) {
        look.words += item.said.as_deref().unwrap_or_default();
        look.words.push('|');
    }
    if master.stencil.is_some() {
        session.execute("edit.undo", &json!({})).unwrap();
    }
    Some(look)
}

/// What tells the drawings of `looks` apart, in the words of the list; `None` where nothing does.
fn reason(looks: &[Look]) -> Option<&'static str> {
    let differ = |of: fn(&Look) -> &String| looks.windows(2).any(|pair| of(&pair[0]) != of(&pair[1]));
    if differ(|look| &look.paths) {
        return Some("a detail too small for a tile, or the size");
    }
    match (differ(|look| &look.colours), differ(|look| &look.lines), differ(|look| &look.words)) {
        (true, ..) => Some("colour"),
        (false, true, _) => Some("the weight of the lines"),
        (false, false, true) => Some("words"),
        (false, false, false) => None,
    }
}

/// The groups of masters of `stencil` that share a tile and not a drawing.
fn alike_in(stencil: &StencilInfo, units: &str) -> Vec<String> {
    let mut session = session_of(stencil, units);
    let mut tiles: BTreeMap<String, Vec<&MasterInfo>> = BTreeMap::new();
    for master in &stencil.masters {
        let figure = figure_in_units(&mut session, master.stencil.as_deref(), master, units);
        tiles
            .entry(figure.map_or_else(|| format!("a box of {:.2}", master.width / master.height), |figure| shown(&figure)))
            .or_default()
            .push(master);
    }
    let mut left = Vec::new();
    for group in tiles.into_values().filter(|group| group.len() > 1) {
        let looks: Vec<(&MasterInfo, Look)> = group.into_iter().filter_map(|master| Some((master, look_of(&mut session, master, units)?))).collect();
        let ids: Vec<&str> = looks.iter().map(|(master, _)| master.id.as_str()).collect();
        let looks: Vec<Look> = looks.into_iter().map(|(_, look)| look).collect();
        left.extend(reason(&looks).map(|reason| format!("{}\t{}\t{reason}", stencil.id, ids.join(" "))));
    }
    left
}

/// With `TILES_ALIKE` set to a file the list is written there, and not read.
#[test]
fn no_two_masters_of_a_stencil_have_one_tile_but_those_the_list_gives_a_reason_for() {
    for units in ["metric", "us"] {
        let (files, stencils): (Vec<StencilInfo>, Vec<StencilInfo>) = stencils(units).into_iter().partition(is_a_file);
        assert!(stencils.len() > 250 && !files.is_empty(), "{units}: {} stencils and {} files", stencils.len(), files.len());
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut found: Vec<String> = std::thread::scope(|scope| {
            let work = || {
                let one = || stencils.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
                std::iter::from_fn(one).flat_map(|stencil| alike_in(stencil, units)).collect::<Vec<String>>()
            };
            let threads: Vec<_> = (0..4).map(|_| scope.spawn(work)).collect();
            threads.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
        });
        found.extend(files.iter().flat_map(|stencil| alike_in(stencil, units)));
        found.sort();
        if let Some(file) = std::env::var_os("TILES_ALIKE") {
            let head: String = LEFT.lines().take_while(|line| line.starts_with('#')).map(|line| format!("{line}\n")).collect();
            let path = std::path::PathBuf::from(file);
            let path = if units == "metric" { path } else { path.with_file_name("alike-us.tsv") };
            std::fs::write(path, head + &found.join("\n") + "\n").unwrap();
            continue;
        }
        let expected = listed(units);
        let new: Vec<&String> = found.iter().filter(|line| !expected.contains(*line)).collect();
        let gone: Vec<&String> = expected.iter().filter(|line| !found.contains(*line)).collect();
        assert!(
            new.is_empty() && gone.is_empty(),
            "{units}: {} groups share a tile and are not listed:\n{new:#?}\n{} are listed and share none:\n{gone:#?}",
            new.len(),
            gone.len()
        );
    }
}
