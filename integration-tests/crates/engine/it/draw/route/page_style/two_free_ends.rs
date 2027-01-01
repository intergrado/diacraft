//! **A right-angle line between two free places**: a long level one steps down, a long upright one to the right, one that is nearly so has its short leg first, and any other has one
//! bend. Every other style, and a line with an end on a shape, runs as `free_ends.rs` has it.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use super::flow_turns::{assert_none, drawing, joined, off, point};
use super::turns::{RIGHT, SIZE, blank, boxed, flowing};
use crate::draw::connect::connectors::connect_style::control_points_on_page;
use crate::draw::shapes::edit::{doc, drop_shape, geometry, id_of, num};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// How a group is turned: by the command, or by a quarter on a plan drawn 1 to 48 whose file keeps nine places of the angle, so that the ends of a level line are some billionths apart in the group.
#[derive(Clone, Copy, Debug)]
enum Turn {
    By(u32),
    Rounded(&'static str),
}

type P = (f64, f64);

fn place((x, y): P) -> Value {
    json!({"x": x, "y": y})
}

/// What is wrong with the line from `b` to `e` on a page routed by `routing`, that is to run along `want`.
fn on_page(what: &str, routing: Value, b: P, e: P, want: &[P]) -> Option<String> {
    let mut s = drawing(routing);
    let line = joined(&mut s, place(b), place(e));
    off(&format!("{what}, from {b:?} to {e:?}"), &mut s, line, want)
}

/// [`on_page`] where the page `has_scheme`, a color scheme.
fn on_themed_page(what: &str, routing: Value, has_scheme: bool, b: P, e: P, want: &[P]) -> Option<String> {
    let mut s = drawing(routing);
    if has_scheme {
        scheme(&mut s, 59);
    }
    let line = joined(&mut s, place(b), place(e));
    off(&format!("{what}, with a scheme {has_scheme}, from {b:?} to {e:?}"), &mut s, line, want)
}

/// Gives the page the color scheme `code`.
fn scheme(s: &mut Session, code: u32) {
    run(s, "sheet.set_cell", json!({"page": 1, "cell": "ColorSchemeIndex", "formula": code.to_string()}));
}

#[test]
fn a_long_level_line_steps_down_and_a_long_upright_one_to_the_right() {
    let mut wrong = Vec::new();
    for (b, e) in [((3.0, 6.0), (5.0, 6.0)), ((5.0, 6.0), (3.0, 6.0)), ((3.0, 6.0), (3.63, 6.0))] {
        wrong.push(on_page("level", blank(), b, e, &[b, (b.0, 5.8125), (e.0, 5.8125), e]));
    }
    for (b, e) in [((3.0, 6.0), (3.0, 8.0)), ((3.0, 8.0), (3.0, 6.0)), ((3.0, 6.0), (3.0, 6.63))] {
        wrong.push(on_page("upright", blank(), b, e, &[b, (3.1875, b.1), (3.1875, e.1), e]));
    }
    // As long as the average shape size and the space between shapes together, and shorter.
    for e in [(3.625, 6.0), (3.25, 6.0), (3.0, 6.625), (3.0, 5.5)] {
        wrong.push(on_page("short", blank(), (3.0, 6.0), e, &[(3.0, 6.0), e]));
    }
    assert_none(wrong);
}

#[test]
fn a_line_that_is_no_level_or_upright_one_has_one_bend() {
    let b = (3.0, 6.0);
    let mut wrong = Vec::new();
    let mut bend = |(x, y): P, has_scheme: bool, is_level_first: bool| {
        let e = (b.0 + x, b.1 + y);
        let corner = if is_level_first { (e.0, b.1) } else { (b.0, e.1) };
        wrong.push(on_themed_page("a bend", blank(), has_scheme, b, e, &[b, corner, e]));
    };
    // Nearly level and nearly upright: the short leg first on a page that has a color scheme, and the long one on any other.
    for (off, is_level) in [((2.0, 0.117), true), ((2.0, -0.02), true), ((0.117, 2.0), false), ((-0.02, -2.0), false)] {
        bend(off, true, !is_level);
        bend(off, false, is_level);
    }
    for (x, y, is_level_first) in [
        // A little more off the line.
        (2.0, 0.118, true),
        (-2.0, -0.118, true),
        (0.118, 2.0, false),
        // Across first where the line is long across alone.
        (0.63, 0.3, true),
        (0.62, 0.3, false),
        (2.0, 0.62, true),
        (2.0, 0.63, false),
        (-2.0, 2.0, false),
        (0.3, 0.1, false),
    ] {
        bend((x, y), false, is_level_first);
        bend((x, y), true, is_level_first);
    }
    assert_none(wrong);
}

#[test]
fn the_lengths_are_those_of_the_page() {
    let with = |between: P, size: P| {
        let mut routing = blank();
        routing["between_shapes"] = place(between);
        routing["shape_size"] = place(size);
        routing
    };
    let (b, level) = ((3.0, 6.0), (5.0, 6.0));
    let mut wrong = vec![
        on_page("half of the space up and down", with((0.3, 0.6), (0.25, 0.25)), b, level, &[b, (3.0, 5.7), (5.0, 5.7), level]),
        on_themed_page("a small space", with((0.375, 0.2), (0.25, 0.25)), false, b, level, &[b, (3.0, 5.9), (5.0, 5.9), level]),
        on_themed_page("no less than 0.176 in", with((0.375, 0.2), (0.25, 0.25)), true, b, level, &[b, (3.0, 5.824), (5.0, 5.824), level]),
        on_page("half of the space across", with((0.6, 0.3), (0.25, 0.25)), b, (3.0, 8.0), &[b, (3.3, 6.0), (3.3, 8.0), (3.0, 8.0)]),
        on_page("shapes of 2 in", with((0.375, 0.375), (2.0, 2.0)), b, level, &[b, level]),
    ];
    // One drawn 1 to 4 has the same line on paper.
    let mut s = drawing(blank());
    scheme(&mut s, 59);
    run(&mut s, "page.scale", json!({"paper": 1, "drawing": 4, "paper_unit": "in", "drawing_unit": "in"}));
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 0.375, "y": 0.375}, "shape_size": {"x": 0.25, "y": 0.25}}));
    for (e, want) in [
        ((5.0, 6.0), vec![b, (3.0, 5.8125), (5.0, 5.8125), (5.0, 6.0)]),
        ((3.62, 6.0), vec![b, (3.62, 6.0)]),
        ((3.63, 6.0), vec![b, (3.0, 5.8125), (3.63, 5.8125), (3.63, 6.0)]),
        ((5.0, 6.11), vec![b, (3.0, 6.11), (5.0, 6.11)]),
        ((5.0, 6.12), vec![b, (5.0, 6.0), (5.0, 6.12)]),
    ] {
        let line = joined(&mut s, place(b), place(e));
        wrong.push(off(&format!("at 1 to 4, to {e:?}"), &mut s, line, &want));
    }
    assert_none(wrong);
}

/// A page that holds no average shape size and no space between shapes has 0.25 in and 0.375 in on paper at every scale of the drawing.
#[test]
fn a_page_that_holds_no_lengths_has_the_usual_ones_on_paper_at_every_scale() {
    let mut wrong = Vec::new();
    for drawing_units in [0.05, 1.0, 4.0, 48.0] {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": drawing_units, "paper_unit": "in", "drawing_unit": "in"}));
        let says = run(&mut s, "page.routing", json!({}));
        assert_eq!((says["held"]["between_shapes"].as_bool(), says["held"]["shape_size"].as_bool()), (Some(false), Some(false)), "{says}");
        assert_eq!(says["between_shapes"], json!({"x": 0.375, "y": 0.375}), "1 to {drawing_units}");
        assert_eq!(says["shape_size"], json!({"x": 0.25, "y": 0.25}), "1 to {drawing_units}");
        let b = (3.0, 6.0);
        for (e, want) in [((3.62, 6.0), vec![b, (3.62, 6.0)]), ((3.63, 6.0), vec![b, (3.0, 5.8125), (3.63, 5.8125), (3.63, 6.0)])] {
            let line = joined(&mut s, place(b), place(e));
            wrong.push(off(&format!("1 to {drawing_units}, to {e:?}"), &mut s, line, &want));
        }
    }
    assert_none(wrong);
}

/// On a metric page they are 5 mm and 7.5 mm.
#[test]
fn a_metric_page_that_holds_no_lengths_has_metric_ones_on_paper_at_every_scale() {
    const MM: f64 = 1.0 / 25.4;
    let mut wrong = Vec::new();
    for drawing_units in [0.05, 1.0, 50.0] {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": drawing_units, "paper_unit": "mm", "drawing_unit": "mm"}));
        let says = run(&mut s, "page.routing", json!({}));
        for (key, mm) in [("between_shapes", 7.5), ("shape_size", 5.0)] {
            for axis in ["x", "y"] {
                let told = says[key][axis].as_f64().unwrap();
                assert!((told - mm * MM).abs() < 1.0e-8, "1 to {drawing_units}: {key} is {says}");
            }
        }
        let b = (80.0 * MM, 150.0 * MM);
        let to = |mm: f64| (b.0 + mm * MM, b.1);
        let down = b.1 - 3.75 * MM;
        for (e, want) in [(to(12.4), vec![b, to(12.4)]), (to(12.6), vec![b, (b.0, down), (to(12.6).0, down), to(12.6)])] {
            let line = joined(&mut s, place(b), place(e));
            wrong.push(off(&format!("1 to {drawing_units}, to {e:?}"), &mut s, line, &want));
        }
    }
    assert_none(wrong);
}

/// A level line of 25.4 mm steps by half the space between shapes, and by no less than 0.176 in on a page that has a color scheme, as the page of a template with a theme does. A theme
/// chosen for a blank page is one, and with it taken away the half counts again.
#[test]
fn on_a_page_with_a_color_scheme_a_step_has_a_least_length() {
    const MM: f64 = 1.0 / 25.4;
    let (b, e) = ((50.0 * MM, 150.0 * MM), (75.4 * MM, 150.0 * MM));
    let step = |mm: f64| [b, (b.0, b.1 - mm * MM), (e.0, e.1 - mm * MM), e];
    let mut wrong = Vec::new();
    for (what, new, mm) in [
        ("a blank metric page", json!({"units": "metric"}), 3.75),
        ("a metric Basic Diagram", json!({"units": "metric", "template": "basic_diagram"}), 0.176 * 25.4),
        ("a blank US page", json!({"units": "us"}), 0.1875 * 25.4),
    ] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", new);
        let line = joined(&mut s, place(b), place(e));
        wrong.push(off(what, &mut s, line, &step(mm)));
    }
    // Which numbers are a scheme, and the two lines that are 50 mm long and nearly level.
    for (code, is_scheme) in [(0, false), (1, true), (59, true), (60, true), (61, false), (65, false), (100, false), (1001, true), (1101, true)] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "metric"}));
        scheme(&mut s, code);
        let line = joined(&mut s, place(b), place(e));
        wrong.push(off(&format!("scheme {code}"), &mut s, line, &step(if is_scheme { 0.176 * 25.4 } else { 3.75 })));
        for (lower, is_short_first) in [(2.6, is_scheme), (3.1, false)] {
            let e = (100.0 * MM, (150.0 - lower) * MM);
            let line = joined(&mut s, place(b), place(e));
            let corner = if is_short_first { (b.0, e.1) } else { (e.0, b.1) };
            wrong.push(off(&format!("scheme {code}, {lower} mm lower"), &mut s, line, &[b, corner, e]));
        }
    }
    // A page added like the one on view has its scheme too, as Insert Page adds it.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric", "template": "basic_diagram"}));
    let page = run(&mut s, "page.add", json!({"like": 1}))["id"].clone();
    let line = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": place(b), "to": place(e)})));
    let points = run(&mut s, "connector.path", json!({"page": page, "id": line}))["points"].clone();
    let down = b.1 - points[1][1].as_f64().unwrap();
    assert!((down - 0.176).abs() < 1.0e-6, "on the page that was added: {points}");
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    for (theme, mm) in [("tidepool", 0.176 * 25.4), ("none", 3.75)] {
        run(&mut s, "theme.apply", json!({"theme": theme}));
        let line = joined(&mut s, place(b), place(e));
        wrong.push(off(theme, &mut s, line, &step(mm)));
    }
    assert_none(wrong);
}

/// A connector with a flowchart's style of its own, that runs down, is straight where it lies level or upright, on a page of right angles too. Aside of that it goes along the flow, and
/// the leg across stands half the space between shapes from the begin.
#[test]
fn a_line_with_a_flowchart_style_of_its_own_takes_no_step() {
    const MM: f64 = 1.0 / 25.4;
    let on_paper = |(x, y): P| (x * MM, y * MM);
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let flow = json!({"page": 1, "stencil": "bpmn", "master": "bpmn.sequence-flow", "x": 90.0 * MM, "y": 150.0 * MM});
    let flow = id_of(&run(&mut s, "shape.drop", flow));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": flow, "cell": "ShapeRouteStyle", "formula": "5"}));
    let mut wrong = vec![off("set on a level line", &mut s, flow, &[(77.3, 150.0), (102.7, 150.0)].map(on_paper))];
    run(&mut s, "shape.move", json!({"ids": [flow], "dx": 0.0, "dy": -10.0 * MM}));
    wrong.push(off("moved", &mut s, flow, &[(77.3, 140.0), (102.7, 140.0)].map(on_paper)));
    for (what, end, want) in [
        ("longer", (127.3, 140.0), vec![(77.3, 140.0), (127.3, 140.0)]),
        ("upright", (77.3, 110.0), vec![(77.3, 140.0), (77.3, 110.0)]),
        ("its end 10 mm to the right", (87.3, 110.0), vec![(77.3, 140.0), (77.3, 136.25), (87.3, 136.25), (87.3, 110.0)]),
        ("its end 10 mm to the left", (67.3, 110.0), vec![(77.3, 140.0), (77.3, 136.25), (67.3, 136.25), (67.3, 110.0)]),
    ] {
        run(&mut s, "connector.reconnect", json!({"id": flow, "end": "end", "target": place(on_paper(end))}));
        let want: Vec<P> = want.into_iter().map(on_paper).collect();
        wrong.push(off(what, &mut s, flow, &want));
    }
    assert_none(wrong);
}

#[test]
fn a_line_of_another_style_and_one_with_an_end_on_a_shape_stay_straight() {
    let (b, level, upright) = ((3.0, 6.0), (5.0, 6.0), (3.0, 8.0));
    let mut wrong = Vec::new();
    let mut tree = blank();
    tree["style"] = json!("tree");
    tree["direction"] = json!("top_to_bottom");
    let mut simple = tree.clone();
    simple["style"] = json!("simple");
    for (what, routing) in [
        ("a flowchart down", flowing("top_to_bottom", 0.375)),
        ("a flowchart across", flowing("left_to_right", 0.375)),
        ("a tree", tree),
        ("a simple style", simple),
    ] {
        wrong.push(on_page(what, routing.clone(), b, level, &[b, level]));
        wrong.push(on_page(what, routing, b, upright, &[b, upright]));
    }
    let mut s = drawing(blank());
    let shape = boxed(&mut s, (6.0, 6.0), SIZE);
    let line = joined(&mut s, place(b), json!({"id": shape}));
    wrong.push(off("to a shape level with it", &mut s, line, &[b, (5.5, 6.0)]));
    assert_none(wrong);
}

/// A file's line is drawn as the file has it, straight here since the page was one of larger shapes when it was made, until it or an end of it moves. In an `.odg` drawing it is LibreOffice's, which
/// stays straight.
#[test]
fn a_line_of_a_file_keeps_its_path_until_it_moves_and_in_an_odg_for_good() {
    let (b, e) = ((3.0, 6.0), (5.0, 6.0));
    let sized = |s: &mut Session, size: f64| run(s, "page.set_routing", json!({"shape_size": {"x": size, "y": size}}));
    let mut wrong = Vec::new();
    for extension in ["vsdx", "diacraft", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("line.{extension}"));
        let mut s = drawing(blank());
        sized(&mut s, 2.0);
        let line = joined(&mut s, place(b), place(e));
        sized(&mut s, 0.25);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        wrong.push(off(&format!("{extension}, opened"), &mut s, line, &[b, e]));
        let steps = |b: P, e: P| if extension == "odg" { vec![b, e] } else { vec![b, (b.0, 5.8125), (e.0, 5.8125), e] };
        run(&mut s, "shape.move", json!({"ids": [line], "dx": 1.0, "dy": 0.0}));
        wrong.push(off(&format!("{extension}, moved"), &mut s, line, &steps((4.0, 6.0), (6.0, 6.0))));
        run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": place((5.5, 6.0))}));
        wrong.push(off(&format!("{extension}, its end moved"), &mut s, line, &steps((4.0, 6.0), (5.5, 6.0))));
    }
    assert_none(wrong);
}

/// A long level line of a `.vsdx` that no command made: with a path of one leg it keeps it, and with none it draws nothing, when the file is opened and when another shape moves.
#[test]
fn a_loose_level_line_of_a_vsdx_gets_no_step_from_the_opening() {
    let ends = r#"<Cell N="BeginX" V="2"/><Cell N="BeginY" V="6"/><Cell N="EndX" V="7"/><Cell N="EndY" V="6"/><Cell N="PinX" V="4.5"/><Cell N="PinY" V="6"/>
<Cell N="Width" V="5"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="2.5"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="0"/><Cell N="ObjType" V="2"/>"#;
    let leg = r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="5"/><Cell N="Y" V="0"/></Row></Section>"#;
    let other = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#;
    let shapes = [shape(1, &format!("{ends}{leg}")), shape(2, ends), shape(3, other)].concat();
    let dir = Dir::new();
    let path = dir.path("lines.vsdx");
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes)).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let rows = |s: &Session| [1, 2].map(|id| geometry(doc(s), id).len());
    assert_eq!(rows(&s), [2, 0], "opened");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [3], "dx": 1.0, "dy": 0.0}));
    assert_eq!(rows(&s), [2, 0], "another shape moved");
}

/// A step that DiaCraft drew is in the `.odg` and is there after the opening. Once the line changes it is one of an `.odg` drawing, which LibreOffice routes straight.
#[test]
fn a_step_saved_in_an_odg_stays_until_the_line_changes() {
    let (b, e) = ((3.0, 6.0), (5.0, 6.0));
    let dir = Dir::new();
    let path = dir.path("step.odg");
    let mut s = drawing(blank());
    let line = joined(&mut s, place(b), place(e));
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let opened = off("opened", &mut s, line, &[b, (3.0, 5.8125), (5.0, 5.8125), e]);
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 1.0, "dy": 0.0}));
    assert_none([opened, off("moved", &mut s, line, &[(4.0, 6.0), (6.0, 6.0)])]);
}

#[test]
fn a_connector_dropped_from_a_stencil_has_one_bend_and_steps_when_an_end_is_dragged_level() {
    let mut s = drawing(blank());
    let line = drop_shape(&mut s, "connectors.dynamic-connector", 4.0, 4.0);
    let bend = off("dropped", &mut s, line, &[(3.5, 4.5), (3.5, 3.5), (4.5, 3.5)]);
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": place((5.0, 4.5))}));
    let dragged = off("dragged level", &mut s, line, &[(3.5, 4.5), (3.5, 4.3125), (5.0, 4.3125), (5.0, 4.5)]);
    // The org chart's connector holds the org chart style, so it runs as that style does and not as this page's.
    let mut s = drawing(blank());
    let of_the_chart = drop_shape(&mut s, "orgchart.dynamic-connector", 4.0, 4.0);
    let styled = off("the org chart's, dropped", &mut s, of_the_chart, &[(3.5, 4.5), (3.5, 3.6875), (4.5, 3.6875), (4.5, 3.5)]);
    assert_none([bend, dragged, styled]);
}

/// A point that stands deep inside its shape is a point as any other, so the line has one end on a shape. It is straight at any length, and just off it the long leg comes first.
#[test]
fn a_line_from_a_point_deep_inside_a_shape_is_not_between_two_free_places() {
    let mut s = drawing(blank());
    let shape = boxed(&mut s, (4.0, 6.0), (2.0, 1.0));
    run(&mut s, "sheet.add_row", json!({"page": 1, "id": shape, "section": "Connections"}));
    for (cell, share) in [("Connections.X5", "Width*0.5"), ("Connections.Y5", "Height*0.5")] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": cell, "formula": share}));
    }
    let wrong = [
        (4, (7.0, 6.0), vec![(4.0, 6.0), (7.0, 6.0)]),
        (4, (7.0, 5.95), vec![(4.0, 6.0), (7.0, 6.0), (7.0, 5.95)]),
        (4, (4.0, 3.0), vec![(4.0, 6.0), (4.0, 3.0)]),
        (RIGHT, (8.0, 6.0), vec![(5.0, 6.0), (8.0, 6.0)]),
        (RIGHT, (8.0, 5.95), vec![(5.0, 6.0), (8.0, 6.0), (8.0, 5.95)]),
    ]
    .map(|(number, e, want)| {
        let line = joined(&mut s, point(shape, number), place(e));
        let wrong = off(&format!("from point {number} to {e:?}"), &mut s, line, &want);
        run(&mut s, "shape.delete", json!({"ids": [line]}));
        wrong
    });
    assert_none(wrong);
}

#[test]
fn a_shape_in_the_way_of_the_step_or_the_bend_sends_the_line_the_other_way_round() {
    let mut s = drawing(blank());
    // Boxes whose near sides stand 0.1 in under the one line and to the right of the other.
    for at in [(4.0, 5.65), (6.35, 3.0), (3.0, 9.0)] {
        let id = boxed(&mut s, at, (0.5, 0.5));
        run(&mut s, "shape.set_behavior", json!({"page": 1, "ids": [id], "placement": "route_around"}));
    }
    let (level, upright) = (joined(&mut s, place((3.0, 6.0)), place((5.0, 6.0))), joined(&mut s, place((6.0, 2.0)), place((6.0, 4.0))));
    // A bend that would go across first, through the third box.
    let bend = joined(&mut s, place((2.0, 9.0)), place((4.0, 9.5)));
    assert_none([
        off("a bend", &mut s, bend, &[(2.0, 9.0), (2.0, 9.5), (4.0, 9.5)]),
        off("level", &mut s, level, &[(3.0, 6.0), (3.0, 6.1875), (5.0, 6.1875), (5.0, 6.0)]),
        off("upright", &mut s, upright, &[(6.0, 2.0), (5.8125, 2.0), (5.8125, 4.0), (6.0, 4.0)]),
    ]);
}

#[test]
fn the_words_stand_on_the_middle_leg_and_a_curve_goes_through_the_same_places() {
    let mut s = drawing(blank());
    let line = joined(&mut s, place((3.0, 6.0)), place((5.0, 6.0)));
    run(&mut s, "shape.set_text", json!({"id": line, "text": "yes"}));
    let cell = |name: &str| num(doc(&s), line, name);
    let label = (cell("PinX") + cell("TxtPinX") - cell("LocPinX"), cell("PinY") + cell("TxtPinY") - cell("LocPinY"));
    assert!((label.0 - 4.0).abs() < 1.0e-6 && (label.1 - 5.8125).abs() < 1.0e-6, "the words stand at {label:?}");
    let mut routing = blank();
    routing["appearance"] = json!("curved");
    let mut s = drawing(routing);
    let line = joined(&mut s, place((3.0, 6.0)), place((5.0, 6.0)));
    let control = control_points_on_page(doc(&s), line);
    let between = &control[1..control.len() - 1];
    assert!(!between.is_empty() && between.iter().all(|p| (p.1 - 5.8125).abs() < 1.0e-6), "{control:?}");
}

/// The line of a group of a box and a connector between two free places, turned and flipped or not, whose ends are then put at `b` and `e` of the page, which has a color
/// scheme or none.
fn in_a_group((units, has_scheme): (&str, bool), (turn, is_flipped): (Turn, bool), b: P, e: P) -> Vec<P> {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    run(&mut s, "page.auto_size", json!({"on": false}));
    if matches!(turn, Turn::Rounded(_)) {
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": 48, "paper_unit": "in", "drawing_unit": "in"}));
    }
    let mut routing = blank();
    routing["shape_size"] = place((0.25, 0.25));
    routing["split"] = json!(false);
    run(&mut s, "page.set_routing", routing);
    if has_scheme {
        scheme(&mut s, 59);
    }
    // Places that are whole numbers of millimetres, so that no half of a size is a whole number of the ninth place of an inch.
    let shape = boxed(&mut s, (133.0 / 25.4, 71.0 / 25.4), (37.0 / 25.4, 23.0 / 25.4));
    let line = joined(&mut s, place((2.0, 2.0)), place((3.0, 3.5)));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [shape, line]})));
    if is_flipped {
        run(&mut s, "shape.flip", json!({"ids": [group], "axis": "horizontal"}));
    }
    match turn {
        Turn::By(0) => {}
        Turn::By(degrees) => drop(run(&mut s, "shape.rotate", json!({"ids": [group], "by": degrees}))),
        Turn::Rounded(radians) => drop(run(&mut s, "sheet.set_cell", json!({"page": 1, "id": group, "cell": "Angle", "formula": radians}))),
    }
    for (end, at) in [("begin", b), ("end", e)] {
        run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": end, "target": place(at)}));
    }
    assert_eq!(check_session(&s), Ok(()), "{units}, {turn:?}");
    let path = run(&mut s, "connector.path", json!({"page": 1, "id": line}));
    path["points"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect()
}

#[test]
fn in_a_group_turned_by_a_quarter_a_line_steps_and_bends_as_on_the_page() {
    let mut wrong = Vec::new();
    for (units, has_scheme) in [("us", true), ("metric", true), ("us", false)] {
        let turns = [Turn::By(0), Turn::By(90), Turn::By(180), Turn::By(270), Turn::Rounded("1.570796327 rad"), Turn::Rounded("-1.570796327 rad")];
        for pose in turns.into_iter().flat_map(|turn| [(turn, false), (turn, true)]) {
            for (b, e, corners) in [
                ((3.1, 6.3), (6.4, 6.3), vec![(3.1, 6.1125), (6.4, 6.1125)]),
                ((3.7, 7.1), (3.7, 4.2), vec![(3.8875, 7.1), (3.8875, 4.2)]),
                ((3.1, 6.3), (3.6, 6.3), vec![]),
                ((3.1, 6.3), (6.4, 6.4), vec![if has_scheme { (3.1, 6.4) } else { (6.4, 6.3) }]),
                ((3.1, 6.3), (6.4, 6.8), vec![(6.4, 6.3)]),
                ((3.1, 6.3), (6.4, 4.1), vec![(3.1, 4.1)]),
            ] {
                let want: Vec<P> = [vec![b], corners, vec![e]].concat();
                let got = in_a_group((units, has_scheme), pose, b, e);
                let is_same = got.len() == want.len() && got.iter().zip(&want).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-6 && (p.1 - q.1).abs() < 1.0e-6);
                wrong.push((!is_same).then(|| format!("{units}, a scheme {has_scheme}, {pose:?}: the line is {got:?}, want {want:?}")));
            }
        }
    }
    assert_none(wrong);
}

#[test]
fn in_a_group_turned_by_an_eighth_a_line_along_either_axis_of_the_group_steps_and_none_runs_back() {
    for degrees in [45, 135, 225, 315] {
        for (sin, cos) in [(0.0, 1.0), (1.0, 0.0), (0.5_f64.sqrt(), 0.5_f64.sqrt()), (-(0.5_f64.sqrt()), 0.5_f64.sqrt())] {
            // Level and upright on the page, and along the two axes of the group.
            let (b, e) = ((4.0, 6.0), (4.0 + 2.0 * cos, 6.0 + 2.0 * sin));
            let path = in_a_group(("us", false), (Turn::By(degrees), false), b, e);
            let legs: Vec<P> = path.windows(2).map(|leg| (leg[1].0 - leg[0].0, leg[1].1 - leg[0].1)).collect();
            assert!(legs.iter().all(|leg| leg.0.hypot(leg.1) > 1.0e-3), "turned by {degrees}, to {e:?}: {path:?}");
            assert!(legs.windows(2).all(|two| (two[0].0 * two[1].0 + two[0].1 * two[1].1).abs() < 1.0e-6), "turned by {degrees}, to {e:?}: {path:?}");
            // A line that is level or upright on the page is aslant in the group, and has one bend there.
            let is_along_an_axis = sin != 0.0 && cos != 0.0;
            assert_eq!(path.len(), if is_along_an_axis { 4 } else { 3 }, "turned by {degrees}, to {e:?}: {path:?}");
        }
    }
}
