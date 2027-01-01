mod alike;

use std::sync::LazyLock;

use serde_json::json;

use super::super::render_agreement::every_builtin_master;
use super::super::tests::grouped;
use super::super::{Kind as StencilKind, MasterInfo, figure_of, figure_with_accents, members_of};
use super::*;
use crate::edit::scene::Scene;

pub(super) static MASTERS: LazyLock<Vec<MasterInfo>> = LazyLock::new(every_builtin_master);

/// The figure of the built-in master `id`.
pub(super) fn figure(id: &str) -> Figure {
    let master = MASTERS.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"));
    figure_of(master).unwrap_or_else(|| panic!("{id} has no figure"))
}

/// The words of the tile of `id`, in order.
fn words(id: &str) -> Vec<String> {
    figure(id).accents.words.into_iter().map(|word| word.text).collect()
}

#[test]
fn a_part_the_page_fills_with_black_is_solid() {
    for (id, solid, areas) in [
        ("uml-class.composite", 1, 1),
        ("uml-activity.initial-node", 1, 1),
        ("uml-activity.fork-node", 1, 1),
        ("uml-state.initial-state", 1, 1),
        ("ee-transmission-paths-classic.junction", 1, 1),
        // A bullseye: the disc is solid and the ring round it is not.
        ("uml-activity.final-node", 1, 2),
        ("uml-state.final-state", 1, 2),
    ] {
        let figure = figure(id);
        assert_eq!((figure.accents.solid.len(), figure.areas.len()), (solid, areas), "{id}: {:?}", figure.accents);
    }
    // An open diamond and a ring stay outlines.
    for id in ["bpmn.gateway", "bpmn.start-event", "uml-activity.decision"] {
        assert_eq!(figure(id).accents, Accents::default(), "{id}");
    }
}

#[test]
fn a_dark_plate_with_a_light_picture_on_it_and_a_picture_in_colours_keep_their_outlines() {
    for id in ["cloud-databases.database", "recreation-shapes.campground", "workflow-departments-3d.purchasing"] {
        let accents = figure(id).accents;
        assert!(accents.solid.is_empty() && accents.tinted.is_empty(), "{id}: {accents:?}");
    }
}

#[test]
fn a_broken_line_is_broken_round_a_closed_part_and_in_a_group() {
    for id in ["chen.derived-attribute", "bpmn.group", "c4.boundary", "object-relational.view"] {
        let accents = figure(id).accents;
        assert!(!accents.broken_areas.is_empty(), "{id}: {accents:?}");
    }
    assert!(!figure("uml-sequence.operand-separator").accents.broken_lines.is_empty());
    assert!(figure("chen.attribute").accents.broken_areas.is_empty());
}

/// Dots alone show no outline: a key and a hole in rows of dots are drawn whole, with the thin pen. A dotted circle is seen as one, and so is a line by itself.
#[test]
fn a_shape_in_rows_of_dots_is_drawn_whole_and_a_dotted_circle_is_not() {
    for name in ["tapered-key", "round-key", "threaded-hole-1", "threaded-hole-2", "through-hole"] {
        let accents = figure(&format!("me-springs-bearings.{name}")).accents;
        assert!(accents.broken_areas.is_empty() && accents.broken_lines.is_empty() && accents.pen == Pen::Thin, "{name}: {accents:?}");
    }
    // The two frames of a boundary are rows of marks a pen long.
    let boundary = figure("space-plan-resources.boundary");
    assert_eq!((boundary.areas.len(), &boundary.accents), (2, &Accents { pen: Pen::Thin, ..Accents::default() }));
    assert_eq!(figure("chen.derived-attribute").accents.broken_areas.len(), 1);
    // The spray's range is dotted, and the head in its middle, three points wide, is whole.
    assert_eq!(figure("irrigation.var-circ-spray-head").accents.broken_areas.len(), 1);
    assert_eq!(figure("bpmn.association").pattern, 3);
    // The bracket of an annotation fills its tile, and its leader is dotted.
    let annotation = figure("bpmn.text-annotation");
    let (_, (w, h)) = annotation.shown();
    assert!(w.max(h) < 0.5 && annotation.accents.broken_lines.len() == 1, "{w} by {h}: {:?}", annotation.accents);
}

/// Each dash is painted by itself in every frame, so a file with many long broken lines has the first of them broken and the rest whole.
#[test]
fn a_figure_breaks_no_more_line_than_a_tile_has_room_for() {
    let broken_of = |count: usize| {
        let (mut session, page, group) = grouped(count);
        let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
        for id in members_of(&scene, group).iter().map(|member| member.id) {
            session.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": "LinePattern", "formula": "2"})).unwrap();
        }
        let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
        figure_with_accents(&scene, &[scene.get(group).unwrap()], None, false).unwrap().accents.broken_areas.len()
    };
    assert_eq!(broken_of(4), 4);
    let broken = broken_of(40);
    assert!((8..20).contains(&broken), "{broken}");
}

#[test]
fn a_thick_ring_is_heavy_and_a_mesh_has_a_thin_pen() {
    assert_eq!(figure("bpmn.end-event").accents.pen, Pen::Heavy);
    assert_eq!(figure("bpmn.start-event").accents.pen, Pen::Plain);
    for id in ["rack-equipment.switch", "charting.grid", "calendar.year", "shop-floor-storage.roller-conveyor", "pictogram.man"] {
        assert_eq!(figure(id).accents.pen, Pen::Thin, "{id}");
    }
}

#[test]
fn letters_in_a_symbol_are_shown_and_a_name_beside_it_is_not() {
    assert_eq!(words("epc.xor"), ["XOR"]);
    assert_eq!((words("epc.or").len(), words("epc.and").len()), (1, 1));
    // AND is the page's V turned upside down, and OR is the V itself.
    let (or, and) = (figure("epc.or").accents.words.remove(0), figure("epc.and").accents.words.remove(0));
    assert_eq!((or.text.as_str(), and.text.as_str()), ("V", "V"));
    assert!(or.angle.abs() < 1.0e-6 && (and.angle.abs() - std::f64::consts::PI).abs() < 1.0e-6, "{} and {}", or.angle, and.angle);
    assert_eq!([1, 2, 3].map(|n| words(&format!("legend.priority-{n}"))), [["1"], ["2"], ["3"]]);
    // The reference of a part, and the name of a class, are none of the figure's.
    for id in ["ee-semiconductors.diode", "uml-class.class", "bpmn.task", "kubernetes.api"] {
        assert_eq!(words(id), Vec::<String>::new(), "{id}");
    }
}

#[test]
fn a_shape_that_draws_words_alone_shows_them_with_their_underline() {
    let link = figure("ui-controls.hyperlink");
    assert!(link.areas.is_empty() && link.lines.is_empty());
    let [word] = link.accents.words.as_slice() else { panic!("{:?}", link.accents) };
    assert!(word.underlined && word.text == "Hyperlink", "{word:?}");
    // A list of words: a line for each item, after its dot, one under the other.
    let list = figure("wireframe-web-text-and-annotations.bullet-list").accents.words;
    assert_eq!(list.len(), 4, "{list:?}");
    assert!(list.iter().all(|word| word.text.starts_with('\u{2022}')) && list.windows(2).all(|pair| pair[0].at.1 > pair[1].at.1), "{list:?}");
    // Words too small to read are none: the window draws the box of the shape.
    assert!(figure_of(MASTERS.iter().find(|m| m.id == "c4.title").unwrap()).is_none());
}

#[test]
fn of_two_sets_the_part_that_is_meant_is_tinted() {
    let (both, one) = (figure("venn.intersection-of-2-sets"), figure("venn.difference-of-2-sets"));
    assert_eq!((both.accents.tinted.len(), one.accents.tinted.len()), (1, 1), "{:?} {:?}", both.accents, one.accents);
    assert_ne!(both.areas[both.accents.tinted[0]].0, one.areas[one.accents.tinted[0]].0);
    // Of a union both sets are meant: the left one, the right one and the part they share.
    let union = figure("venn.union-of-2-sets");
    assert_eq!((union.accents.tinted.as_slice(), union.areas.len()), (&[0, 1, 2][..], 3), "{:?}", union.accents);
    // Two white sets have no tint.
    assert_eq!(figure("venn.2-sets-venn-diagram").accents.tinted, Vec::<usize>::new());
}

#[test]
fn an_end_that_is_a_master_is_drawn_as_the_page_draws_it() {
    let figure = figure("uml-class.composition");
    let [(diamond, _)] = figure.fills.as_slice() else { panic!("one solid mark: {:?}", figure.fills) };
    // Four corners and the first again: longer along the leg it ends than across it, and not the triangle that stands for a master.
    assert_eq!(diamond.len(), 5, "{diamond:?}");
    let [line] = figure.lines.as_slice() else { panic!("one line: {:?}", figure.lines) };
    let (tip, back) = (diamond[0], diamond[2]);
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
    let in_line =
        |leg: [(f64, f64); 2]| leg.iter().all(|p| near(p.0, tip.0) && near(p.0, back.0)) || leg.iter().all(|p| near(p.1, tip.1) && near(p.1, back.1));
    let last = line.len() - 1;
    assert!(in_line([line[0], line[1]]) || in_line([line[last - 1], line[last]]), "{line:?} {diamond:?}");
    assert!(distance(tip, back) > 0.2 && distance(tip, back) > 1.5 * distance(diamond[1], diamond[3]), "{diamond:?}");
}

#[test]
fn a_signal_line_has_the_marks_the_page_puts_along_it() {
    let (slashes, circles) = (figure("pe-instruments.pneumatic"), figure("pe-instruments.data"));
    assert!(slashes.lines.len() > 5, "{} lines", slashes.lines.len());
    assert!(circles.areas.len() + circles.lines.len() > 4, "{} areas and {} lines", circles.areas.len(), circles.lines.len());
    assert_eq!((slashes.accents.pen, circles.accents.pen), (Pen::Thin, Pen::Thin));
    // The page breaks these lines by white areas over them, and hides the line in a circle by one: a tile has the pieces that are left, and no outline of an area.
    let longest =
        |figure: &Figure| figure.lines.iter().map(|line| line.windows(2).map(|pair| distance(pair[0], pair[1])).sum::<f64>()).fold(0.0, f64::max);
    for name in ["electric-3", "electric-binary-2"] {
        let line = figure(&format!("pe-instruments.{name}"));
        assert!(line.areas.is_empty() && line.lines.len() > 8 && longest(&line) < 0.5, "{name}: {} areas, {}", line.areas.len(), longest(&line));
    }
    let middle = |ring: &[P]| crate::edit::geom::bounds_of(ring).map(|(lo, hi)| ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0)).unwrap();
    for (ring, _) in &circles.areas {
        let near = circles.lines.iter().flat_map(|line| line.windows(2)).map(|pair| {
            let (a, b, p) = (pair[0], pair[1], middle(ring));
            let along = ((p.0 - a.0) * (b.0 - a.0) + (p.1 - a.1) * (b.1 - a.1)) / distance(a, b).powi(2);
            let at = along.clamp(0.0, 1.0);
            distance(p, (a.0 + (b.0 - a.0) * at, a.1 + (b.1 - a.1) * at))
        });
        assert!(near.fold(f64::MAX, f64::min) > 0.5 * distance(ring[0], middle(ring)), "a line runs through a circle");
    }
    // A dot on the line is rings close together on the page.
    assert!(figure("pe-instruments.mechanical").areas.len() >= 4);
}

/// The dashes of a Kubernetes namespace are one filled ring, joined by bridges the page does not show, and the rules of a ruled column are one line walked out and back.
#[test]
fn a_stretch_a_path_walks_twice_is_no_bar_across_a_tile() {
    let dashes = figure("kubernetes.ns");
    let [(ring, pieces)] = dashes.accents.bridged.as_slice() else { panic!("{:?}", dashes.accents) };
    assert!(pieces.len() > 8, "{} dashes", pieces.len());
    let long = |path: &Vec<P>| path.windows(2).map(|w| crate::edit::geom::distance(w[0], w[1])).fold(0.0, f64::max);
    let longest = pieces.iter().map(long).fold(0.0, f64::max);
    assert!(
        longest < 0.1 && long(&dashes.areas[*ring].0) > longest,
        "a dash is {longest} long, and the longest bridge {}",
        long(&dashes.areas[*ring].0)
    );
    let rules = figure("title-blocks.5-ruled-column");
    let [(_, pieces)] = rules.accents.retraced.as_slice() else { panic!("{:?}", rules.accents) };
    assert_eq!(pieces.len(), 5, "{pieces:?}");
}

#[test]
fn a_plain_figure_has_no_accent() {
    let basic = super::super::builtin();
    let flowchart = MASTERS.iter().filter(|m| m.id.starts_with("process") || m.id.starts_with("decision"));
    let plain = basic.iter().filter(|s| s.kind == StencilKind::Normal && s.id == "basic").flat_map(|s| &s.masters).chain(flowchart);
    for master in plain.filter(|m| ["rectangle", "ellipse", "triangle", "process", "decision"].contains(&m.id.as_str())) {
        assert_eq!(figure_of(master).unwrap().accents, Accents::default(), "{}", master.id);
    }
}

#[test]
fn a_signal_line_has_its_marks_on_both_legs_of_its_tile() {
    // A drop goes down from its begin and then right to its end, so the upright leg is alone in the upper part of the tile and the level one in the right part. Marks widen a leg across itself.
    let names = ["signal", "pneumatic", "pneumatic-2", "pneumatic-binary", "electric", "electric-2", "electric-binary", "electric-binary-2"];
    let more = ["capillary-tube", "hydraulic", "hydraulic-2", "electromagnetic", "electromagnetic-2", "heated-cooled", "heat-trace", "mechanical-2"];
    let width = |values: Vec<f64>| values.iter().copied().fold(f64::NEG_INFINITY, f64::max) - values.iter().copied().fold(f64::INFINITY, f64::min);
    for name in names.into_iter().chain(more) {
        let figure = figure(&format!("pe-instruments.{name}"));
        let points: Vec<P> = figure.lines.iter().chain(figure.areas.iter().map(|area| &area.0)).flatten().copied().collect();
        let upright = width(points.iter().filter(|p| p.1 > 0.6 * figure.aspect.1).map(|p| p.0).collect());
        let level = width(points.iter().filter(|p| p.0 > 0.6 * figure.aspect.0).map(|p| p.1).collect());
        assert!(upright > 0.015 && level > 0.015, "{name}: its upright leg is {upright} wide and its level one {level}");
    }
}
