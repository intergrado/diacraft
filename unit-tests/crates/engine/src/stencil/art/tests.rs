//! The drawings on the built masters: each master paints the paths of its drawing, each once, in their layers, and every file is one listed master's.

mod form;

use std::collections::BTreeSet;

use diacraft_doc::{Cell, FormulaSlot, Master, Section, Shape, Value};

use super::*;
use crate::stencil::meta::{Pattern, Units};
use crate::stencil::{MAX_ROWS, MAX_SECTIONS, build_master_in, find_any, stencils};

/// Two places of the box this close are one: the data has six decimals.
const SAME: f64 = 1e-5;

/// A `Geometry` section that paints something: the ids of what paints it, and its places.
#[derive(Debug)]
struct Painted {
    shape: String,
    fill: Option<String>,
    line: Option<String>,
    places: Vec<At>,
}

/// A place of the box, in shares of it.
type At = (f64, f64);

fn built(id: &str) -> Master {
    build_master_in(find_any(id).unwrap_or_else(|| panic!("no master {id}")), 1, Units::Us)
}

fn number(cell: Option<&Cell>) -> Option<f64> {
    cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

fn formula(shape: &Shape, name: &str) -> String {
    match shape.sheet.cell(name).map(|cell| (&cell.formula, &cell.value)) {
        Some((FormulaSlot::Local(formula), _)) => formula.source.to_string(),
        Some((_, Some(value))) => value.text().to_owned(),
        _ => "-".to_owned(),
    }
}

/// A colour of a drawing as its cells write it.
fn formula_of_colour(colour: u32) -> String {
    let [_, r, g, b] = colour.to_be_bytes();
    format!("RGB({r},{g},{b})")
}

/// The places of `section` in shares of the box, where its rows are relative ones.
fn places(section: &Section) -> Vec<At> {
    let mut out = Vec::new();
    for row in section.rows.iter() {
        assert!(row.row_type.as_deref().is_some_and(|kind| kind.starts_with("Rel")), "a row that does not follow the box: {:?}", row.row_type);
        let at = |x: &str, y: &str| Some((number(row.cells.get(x))?, number(row.cells.get(y))?));
        out.extend(["AB", "CD", "XY"].iter().filter_map(|pair| at(&pair[..1], &pair[1..])));
    }
    out
}

/// What `shape` paints itself.
fn painted_by(shape: &Shape, out: &mut Vec<Painted>) {
    let shows = |pattern: &str| number(shape.sheet.cell(pattern)) != Some(0.0);
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
        let is_set = |flag: &str| number(section.cells.get(flag)) == Some(1.0);
        let own_line = |fill: String| if fill == "LineColor" { formula(shape, "LineColor") } else { fill };
        let fill = (!is_set("NoFill") && shows("FillPattern")).then(|| own_line(formula(shape, "FillForegnd")));
        let line = (!is_set("NoLine") && shows("LinePattern")).then(|| formula(shape, "LineColor"));
        if fill.is_some() || line.is_some() {
            out.push(Painted { shape: shape.name.as_deref().unwrap_or_default().to_owned(), fill, line, places: places(section) });
        }
    }
}

/// The host of `drawing` in `top` and the members that belong to it, in the order they are drawn.
fn host_and_members<'a>(drawing: &Drawing, top: &'a Shape) -> (&'a Shape, Vec<&'a Shape>) {
    let host = match drawing.goes {
        Goes::Member(name) => top.children.iter().find(|member| member.name.as_deref() == Some(name)).map(|member| &**member).unwrap(),
        _ => top,
    };
    let members = top
        .children
        .iter()
        .map(|member| &**member)
        .filter(|member| member.name.as_deref().is_some_and(|name| name.starts_with("Drawing ")))
        .collect();
    (host, members)
}

/// Where a piece of a path ends.
fn end_of(seg: &IconSeg) -> At {
    match *seg {
        IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y) => (x, y),
    }
}

/// The places of a path as its rows hold them.
fn drawn_places(path: &DrawnPath) -> Vec<At> {
    let mut out = Vec::new();
    for run in path.runs {
        out.push(run.start);
        for seg in run.segs {
            match *seg {
                IconSeg::Line(x, y) => out.push((x, y)),
                IconSeg::Quad(a, b, x, y) => out.extend([(a, b), (x, y)]),
                IconSeg::Cubic(a, b, c, d, x, y) => out.extend([(a, b), (c, d), (x, y)]),
            }
        }
        if path.fill && !matches!(run.segs.last(), Some(IconSeg::Line(..))) {
            out.push(run.start);
        }
    }
    out
}

fn placed_by_the_function() -> impl Iterator<Item = &'static Drawing> {
    DRAWINGS.iter().filter(|drawing| drawing.goes != Goes::Family)
}

#[test]
fn every_file_of_the_folder_is_the_one_drawing_of_a_master_its_stencil_lists() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/stencil-art");
    let mut files = BTreeSet::new();
    for stencil in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap()) {
        let id = stencil.file_name().into_string().unwrap();
        let spec = stencils().iter().find(|spec| spec.id == id).unwrap_or_else(|| panic!("no stencil {id}"));
        for file in std::fs::read_dir(stencil.path()).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()) {
            let master = file.strip_suffix(".svg").unwrap_or_else(|| panic!("{file} is no drawing"));
            assert!(spec.masters().iter().any(|held| held.id == master), "{id} holds no master {master}");
            assert!(files.insert(master.to_owned()), "{master} has two drawings");
        }
    }
    let data: BTreeSet<String> = DRAWINGS.iter().map(|drawing| drawing.id.to_owned()).collect();
    assert_eq!(data.len(), DRAWINGS.len(), "a master is drawn once");
    assert_eq!(data, files, "the data holds each file: run `cargo xtask icons`");
    assert!(DRAWINGS.windows(2).all(|pair| pair[0].id < pair[1].id), "in the order of the ids, which the search wants");
}

/// The piece of a line pattern holds its marks at the lengths and the places a line shows them, some of them outside its box: a drawing fitted into the box would move them.
#[test]
fn no_piece_of_a_line_pattern_has_a_drawing() {
    let is_line = |id: &str| matches!(find_any(id).and_then(|master| master.pattern()), Some(Pattern::Line { .. }));
    let drawn: Vec<&str> = DRAWINGS.iter().map(|drawing| drawing.id).filter(|id| is_line(id)).collect();
    assert!(drawn.is_empty(), "{drawn:?}");
}

/// How many outlines the table of the bodies adds to the figure of the master `id`.
fn outlines_of_the_table(id: &str) -> usize {
    let table = include_str!("../../../../../../crates/engine/src/stencil/master_parts/solid/bodies.tsv");
    let line = table.lines().find(|line| line.split('\t').next() == Some(id));
    line.and_then(|line| line.split('\t').nth(2)).map_or(0, |body| body.matches('M').count())
}

#[test]
fn a_drawn_master_paints_each_path_of_its_drawing_once_and_nothing_else() {
    let mut wrong = Vec::new();
    for drawing in placed_by_the_function() {
        let master = built(drawing.id);
        let top = master.shapes.get(0).unwrap();
        let (host, members) = host_and_members(drawing, top);
        let mut painted = Vec::new();
        painted_by(host, &mut painted);
        members.iter().for_each(|member| painted_by(member, &mut painted));
        // An open path that closes on the figure under it, such as a sign board on a roof, has a body of its own, which is no path of the drawing (`master_parts/solid.rs`).
        let mut bodies = outlines_of_the_table(drawing.id);
        painted.retain(|found| {
            let body = bodies > 0 && found.fill.is_some() && found.line.is_none();
            bodies -= usize::from(body);
            !body
        });
        let own = Own::of(host);
        let wanted: Vec<(&Layer, &DrawnPath)> = drawing.layers.iter().flat_map(|layer| layer.paths.iter().map(move |path| (layer, path))).collect();
        if painted.len() != wanted.len() {
            wrong.push(format!("{}: {} sections for {} paths", drawing.id, painted.len(), wanted.len()));
            continue;
        }
        for (found, (layer, path)) in painted.iter().zip(wanted) {
            let filled = path.fill && own.fill_of(layer).is_some();
            let places = drawn_places(path);
            let same = |(a, b): (&At, &At)| (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME;
            if found.places.len() != places.len() || !found.places.iter().zip(&places).all(same) {
                wrong.push(format!("{}: path {} on {} has other places", drawing.id, path.at, found.shape));
            }
            // What a member paints with, said as the cell of the host or the colour it reads.
            let ink = |ink: Ink| match own.named(ink) {
                Ink::Fill => format!("Sheet.{}!FillForegnd", host.id),
                Ink::Line => format!("Sheet.{}!LineColor", host.id),
                Ink::Colour(colour) => formula_of_colour(colour),
            };
            let inks = (own.fill_of(layer).filter(|_| filled).map(ink), layer.line.filter(|_| path.line).map(|stroke| ink(stroke.ink)));
            if found.shape.starts_with("Drawing ") && (&found.fill, &found.line) != (&inks.0, &inks.1) {
                wrong.push(format!(
                    "{}: path {} on {} has the inks {:?} {:?}, not {inks:?}",
                    drawing.id, path.at, found.shape, found.fill, found.line
                ));
            }
            if (found.fill.is_some(), found.line.is_some()) != (filled, path.line) {
                wrong.push(format!("{}: path {} on {} is painted {:?} {:?}", drawing.id, path.at, found.shape, found.fill, found.line));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_member_of_a_drawing_reads_the_paints_of_its_host_or_holds_the_drawings_own() {
    for drawing in placed_by_the_function() {
        let master = built(drawing.id);
        let top = master.shapes.get(0).unwrap();
        let (host, members) = host_and_members(drawing, top);
        for member in members {
            let fill = formula(member, "FillForegnd");
            let (host_fill, host_line) = (format!("Sheet.{}!FillForegnd", host.id), format!("Sheet.{}!LineColor", host.id));
            let own_colour = |text: &str| text.starts_with("RGB(");
            assert!(
                fill == "-" || fill == host_fill || fill == host_line || fill == "LineColor" || own_colour(&fill),
                "{}: a fill of {fill}",
                drawing.id
            );
            let line = formula(member, "LineColor");
            assert!(line == host_line || own_colour(&line), "{}: a line of {line}", drawing.id);
            // A format given to the shape leaves a colour of the drawing's own.
            let kept = number(member.sheet.cell("LockFromGroupFormat")) == Some(1.0);
            assert_eq!(kept, own_colour(&fill) || own_colour(&line), "{}", drawing.id);
            let (width, height, at) = if let Goes::Square { side, at } = drawing.goes { (side, side, at) } else { ("Width", "Height", (0.5, 0.5)) };
            for (cell, of) in [("PinX", "Width*0.5"), ("PinY", "Height*0.5"), ("Width", width), ("Height", height)] {
                assert_eq!(
                    formula(member, cell),
                    format!("GUARD(Sheet.5!{of})"),
                    "{}: the member has the box of the shape, or its square",
                    drawing.id
                );
            }
            for (cell, side, share) in [("LocPinX", "Width", at.0), ("LocPinY", "Height", at.1)] {
                assert_eq!(formula(member, cell), format!("{side}*{}", number_text(share)), "{}", drawing.id);
            }
        }
        if !matches!(drawing.goes, Goes::Member(_)) && top.kind == ShapeType::Group {
            let has_figure = top.sheet.sections.iter().any(|section| section.name.as_str() == "Geometry");
            assert!(!has_figure, "{}: the drawing is on members, all of it", drawing.id);
            assert_ne!(number(top.sheet.cell("DisplayMode")), Some(1.0), "{}: the words of the shape lie behind its picture", drawing.id);
        }
    }
}

#[test]
fn a_shape_that_its_drawing_makes_a_group_is_one_piece_for_the_pointer() {
    let mut groups = 0;
    for drawing in placed_by_the_function() {
        let master = built(drawing.id);
        let top = master.shapes.get(0).unwrap();
        let drawn = |member: &std::sync::Arc<Shape>| member.name.as_deref().is_some_and(|name| name.starts_with("Drawing "));
        if top.kind == ShapeType::Group && top.children.iter().all(drawn) {
            groups += 1;
            assert_eq!(number(top.sheet.cell("SelectMode")), Some(0.0), "{}: a second click takes a part out of the picture", drawing.id);
        }
    }
    assert!(groups > 50, "{groups} masters are groups of their drawing alone");
}

#[test]
fn a_drawing_on_a_square_reaches_past_a_narrow_box_and_keeps_its_form_when_the_box_is_made_wider() {
    let squares: Vec<&Drawing> = DRAWINGS.iter().filter(|drawing| matches!(drawing.goes, Goes::Square { .. })).collect();
    assert_eq!(
        squares.iter().map(|drawing| drawing.id).collect::<Vec<_>>(),
        ["garden-accessories-classic.chain-link-gate", "office-accessories-classic.coat-rack", "office-accessories.coat-rack"]
    );
    for drawing in squares {
        let master = built(drawing.id);
        let top = master.shapes.get(0).unwrap();
        assert!(!top.sheet.sections.iter().any(|section| section.name.as_str() == "Geometry"), "{}: the narrow box draws nothing itself", drawing.id);
        let cell = |shape: &Shape, name: &str| number(shape.sheet.cell(name)).unwrap();
        let (width, height) = (cell(top, "Width"), cell(top, "Height"));
        for member in &top.children {
            let (w, h) = (cell(member, "Width"), cell(member, "Height"));
            assert!((w - h).abs() < SAME && (w - width.max(height)).abs() < SAME, "{}: {w} by {h} on a box {width} by {height}", drawing.id);
        }
    }
}

#[test]
fn the_operational_amplifier_has_the_two_points_of_the_reference_at_its_input_and_output_and_none_at_its_two_input_leads() {
    let master = built("ee-analog-digital-logic.operational-amplifier");
    let top = master.shapes.get(0).unwrap();
    let cell = |name: &str| number(top.sheet.cell(name)).unwrap();
    let section = top.sheet.sections.iter().find(|section| section.name.as_str() == "Connection").unwrap();
    let share = |name: &str, side: f64, row: &diacraft_doc::Row| number(row.cells.get(name)).unwrap() / side;
    let points: Vec<At> = section.rows.iter().map(|row| (share("X", cell("Width"), row), share("Y", cell("Height"), row))).collect();
    let is_at = |(a, b): (&At, &At)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
    // The reference has these two alone.
    let wanted = [(0.0, 0.5), (1.0, 0.5)];
    assert!(points.len() == wanted.len() && points.iter().zip(&wanted).all(is_at), "{points:?}");
    let leads: Vec<At> = of("ee-analog-digital-logic.operational-amplifier")
        .unwrap()
        .layers
        .iter()
        .flat_map(|layer| layer.paths)
        .filter(|path| !path.fill)
        .flat_map(|path| path.runs)
        .flat_map(|run| std::iter::once(run.start).chain(run.segs.iter().map(end_of)))
        .filter(|at| at.0 < SAME || at.0 > 1.0 - SAME)
        .collect();
    assert_eq!(leads.len(), 3, "{leads:?}");
    let glued: Vec<&At> = leads.iter().filter(|lead| points.iter().any(|point| is_at((point, lead)))).collect();
    assert_eq!(glued.len(), 1, "a point stands at the end of the output lead alone: {glued:?}");
}

/// A drawing is made as it is seen on the page. A master that drops turned or mirrored turns its drawing with it, so the file of such a one is made for that.
#[test]
fn a_drawn_master_drops_upright_but_those_whose_file_is_made_for_their_turn() {
    let is_turned = |drawing: &&Drawing| {
        let master = built(drawing.id);
        let top = master.shapes.get(0).unwrap();
        let cell = |name: &str| number(top.sheet.cell(name)).unwrap_or(0.0);
        ["Angle", "FlipX", "FlipY"].iter().any(|name| cell(name) != 0.0) || cell("Width") < 0.0 || cell("Height") < 0.0
    };
    let turned: Vec<&str> = DRAWINGS.iter().filter(is_turned).map(|drawing| drawing.id).collect();
    assert_eq!(
        turned,
        [
            "annotations.reference-callout-1",
            "arrows.flexible",
            "charting.graph-scale",
            "dimensioning-engineering.ordinate-multi-vertical",
            "ee-fundamental-items-classic.step-function",
            "ee-switches-relays-classic.change-over-contact",
            "ee-switches-relays-classic.mercury-switch-2",
            "ee-switches-relays-classic.two-way-contact",
            "me-fluid-power-equipment.air-compressor",
            "me-fluid-power-equipment.pressure-gauge",
            "me-fluid-power-equipment.pump-motor-1",
            "me-fluid-power-equipment.pump-motor-2",
            "me-fluid-power-equipment.vented-reservoir",
            "memory-objects.range-label",
            "process-steps.bending-arrow",
        ]
    );
}

/// The road menu writes the shape's line. The arms of a roundabout are that line, and its ring is an area with a hole, which no menu item changes.
#[test]
fn the_road_menu_sets_the_arms_of_a_roundabout_and_not_its_ring() {
    let master = built("road-shapes.roundabout");
    let top = master.shapes.get(0).unwrap();
    let mut painted = Vec::new();
    top.children.iter().for_each(|member| painted_by(member, &mut painted));
    let (arms, ring): (Vec<Painted>, Vec<Painted>) = painted.into_iter().partition(|section| section.line.is_some());
    let across = |section: &Painted| {
        let along = section.places.iter().map(|at| at.0);
        along.clone().fold(f64::MIN, f64::max) - along.fold(f64::MAX, f64::min)
    };
    assert!(arms.len() == 1 && arms[0].fill.is_none() && (across(&arms[0]) - 1.0).abs() < SAME, "{arms:?}");
    let widths: Vec<f64> = ring.iter().map(across).collect();
    assert!(ring.len() == 2 && (widths[0] - 0.72).abs() < 1e-3 && (widths[1] - 0.42).abs() < 1e-3, "the ring and its hole: {widths:?}");
    let arms = top.children.iter().find(|member| member.name.as_deref() == Some(arms[0].shape.as_str())).unwrap();
    for cell in ["LineWeight", "LineCap"] {
        assert_eq!(formula(arms, cell), format!("Sheet.5!{cell}"));
    }
}

#[test]
fn a_drawn_master_is_within_the_caps_and_its_members_have_ids_of_their_own() {
    for drawing in DRAWINGS {
        let master = built(drawing.id);
        let top = master.shapes.get(0).unwrap();
        let geometry =
            |shape: &Shape| shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.rows.len()).collect::<Vec<_>>();
        let rows: Vec<usize> = std::iter::once(geometry(top)).chain(top.children.iter().map(|member| geometry(member))).flatten().collect();
        assert!(rows.len() < MAX_SECTIONS && rows.iter().sum::<usize>() < MAX_ROWS, "{}: at a cap", drawing.id);
        let ids: BTreeSet<u32> = std::iter::once(top.id).chain(top.children.iter().map(|member| member.id)).collect();
        assert_eq!(ids.len(), top.children.len() + 1, "{}: two shapes of one id", drawing.id);
    }
}
