//! A built-in shape that looks solid is filled: it hides what lies behind it, with a theme and with none, and in a file that is saved and opened again (`stencil/master_parts/solid.rs`).

mod hidden_edges;

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_engine::formatting::look_of;
use diacraft_engine::stencil::all_masters;
use serde_json::json;

use crate::draw::group::group::render;
use crate::draw::shapes::edit::id_of;
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// Shapes of different kinds, each with a place on its body where it draws no line, in shares of its box: a block arrow of one dimension, a 3-D box, a symbol with solid marks, one of lines alone in a
/// group, one with a mark on its own figure, a fluid power symbol of one dimension, a sign, a body whose outlines cross, furniture drawn to a scale, a plain figure, a symbol whose menu hides its case, a
/// notation's actor, tables with their chairs.
const BODIES: [(&str, (f64, f64)); 14] = [
    ("arrows.block-single", (0.692, 0.508)),
    ("servers-3d.web-server", (0.708, 0.525)),
    ("ee-semiconductors.diode", (0.508, 0.275)),
    ("ee-composite-assemblies.amplifier", (0.392, 0.508)),
    ("ee-rotating-mechanical.armature", (0.508, 0.492)),
    ("me-fluid-power-equipment.accumulator", (0.258, 0.508)),
    ("symbols.coffee", (0.758, 0.758)),
    ("landmark-shapes.bus", (0.442, 0.392)),
    ("cubicles.straight-workstation", (0.275, 0.775)),
    ("drawing-tools.rectangle", (0.508, 0.408)),
    ("me-fluid-power-valves.coupling-connected", (0.492, 0.708)),
    ("uml-usecase.actor", (0.492, 0.875)),
    ("office-furniture.multi-chair-round-table", (0.5, 0.5)),
    ("office-furniture.multi-chair-rectangle", (0.45, 0.45)),
];

/// The shapes whose filled parts lie over each other, each with a place that two of them cover: a shape is filled where an odd number of its outlines lie.
const CROSSED: [(&str, (f64, f64)); 33] = [
    ("banners.double-folded-ribbon", (0.858, 0.507)),
    ("banners.single-folded-ribbon", (0.760, 0.430)),
    ("banners.up-ribbon", (0.834, 0.445)),
    ("calendar.celebration", (0.540, 0.695)),
    ("com-ole.open-folder", (0.390, 0.375)),
    ("data-flow.oval-process-offset", (0.500, 0.500)),
    ("detailed-network.smart-card-reader", (0.339, 0.385)),
    ("directional-map-3d.factory", (0.710, 0.546)),
    ("directional-map-3d.petrol-station-1", (0.759, 0.350)),
    ("directional-map-3d.petrol-station-2", (0.488, 0.350)),
    ("enterprise-application.component", (0.260, 0.250)),
    ("epc.component", (0.150, 0.325)),
    ("epc.process-path", (0.455, 0.470)),
    ("me-fluid-power-equipment.telescopic", (0.333, 0.500)),
    ("network-symbols.data", (0.299, 0.827)),
    ("office-furniture.private-office-chair", (0.813, 0.692)),
    ("orgchart-raised.multiple-shapes", (0.208, 0.506)),
    ("orgchart-round.multiple-shapes", (0.208, 0.506)),
    ("orgchart-shaded.multiple-shapes", (0.208, 0.506)),
    ("orgchart-side-bar.multiple-shapes", (0.208, 0.506)),
    ("orgchart-spacious.multiple-shapes", (0.208, 0.506)),
    ("orgchart-split.multiple-shapes", (0.208, 0.506)),
    ("orgchart-stack.multiple-shapes", (0.208, 0.506)),
    ("orgchart-tab.multiple-shapes", (0.208, 0.506)),
    ("orgchart-underline.multiple-shapes", (0.208, 0.506)),
    ("orgchart.multiple-shapes", (0.792, 0.32)),
    ("pe-valves-fittings.ball-valve", (0.582, 0.500)),
    ("ui-toolbars.copy", (0.500, 0.453)),
    ("ui-toolbars.open", (0.330, 0.350)),
    ("ui-toolbars.paste", (0.353, 0.840)),
    ("ui-toolbars.print", (0.300, 0.300)),
    ("wireframe-common-icons.unread-message", (0.783, 0.746)),
    ("workflow-objects.document-collection", (0.400, 0.208)),
];

/// The shapes of [`CROSSED`] that are too small for a place clear of their lines: they are drawn 2 in wide and high.
const SMALL: [&str; 4] = ["pe-valves-fittings.ball-valve", "ui-toolbars.paste", "ui-toolbars.print", "wireframe-common-icons.unread-message"];

/// What lies behind each shape.
const BEHIND: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// The shapes of [`BODIES`] whose fill a theme leaves white, as their specs have it (M13).
const WHITE_UNDER_A_THEME: [&str; 4] =
    ["drawing-tools.rectangle", "me-fluid-power-equipment.accumulator", "me-fluid-power-valves.coupling-connected", "symbols.coffee"];

/// A page with a blue rectangle and `master` on it. → the session and the shape.
fn on_blue(master: &str, theme: Option<&str>) -> (Session, u32) {
    let mut s = blank_session();
    if let Some(theme) = theme {
        run(&mut s, "theme.apply", json!({"theme": theme}));
    }
    let behind = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [7.0, 7.0]]})));
    run(&mut s, "shape.format", json!({"ids": [behind], "fill": "#0000ff"}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 4.0})));
    (s, id)
}

/// The colour of the page at the place `at` of the shape `id`, in shares of its box.
fn colour(s: &Session, id: u32, at: (f64, f64)) -> [u8; 4] {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let corners = shape_corners(doc, page, id).unwrap();
    let along = |a: f64, b: f64, c: f64| a + at.0 * (b - a) + at.1 * (c - a);
    let (x, y) = (along(corners[0].0, corners[1].0, corners[3].0), along(corners[0].1, corners[1].1, corners[3].1));
    let picture = render(s);
    // `render` draws at 100 pixels to the inch.
    let pixel = |inches: f64| format!("{:.0}", (inches * 100.0).floor()).parse::<usize>().unwrap();
    let (column, row) = (pixel(x), picture.height as usize - 1 - pixel(y));
    *picture.rgba_premul.as_chunks::<4>().0.get(row * picture.width as usize + column).unwrap()
}

#[test]
fn a_shape_that_looks_solid_hides_what_lies_behind_it() {
    let seen: Vec<_> = BODIES
        .iter()
        .filter_map(|(master, at)| {
            let (s, id) = on_blue(master, None);
            let found = colour(&s, id, *at);
            (found != WHITE).then(|| format!("{master}: {found:?}"))
        })
        .collect();
    assert!(seen.is_empty(), "white with no theme, the shape behind is {BEHIND:?}:\n{}", seen.join("\n"));
}

#[test]
fn a_place_that_two_filled_parts_of_a_shape_cover_hides_what_lies_behind_it() {
    let mut seen = Vec::new();
    for theme in [None, Some("tidepool")] {
        for (master, at) in CROSSED {
            let (mut s, id) = on_blue(master, theme);
            if SMALL.contains(&master) {
                run(&mut s, "shape.size", json!({"ids": [id], "width": 2.0, "height": 2.0, "page": 1}));
            }
            if colour(&s, id, at) == BEHIND {
                seen.push(format!("{master} under {theme:?}"));
            }
        }
    }
    assert!(seen.is_empty(), "the shape behind shows through {} of them:\n{}", seen.len(), seen.join("\n"));
}

#[test]
fn a_solid_shape_takes_the_fill_of_a_theme_or_stays_white() {
    let theme = Some("tidepool");
    let (s, id) = on_blue("rectangle", theme);
    let themed = colour(&s, id, (0.25, 0.25));
    assert!(themed != WHITE && themed != BEHIND, "the theme fills a rectangle with {themed:?}");
    let (mut seen, mut wrong) = (Vec::new(), Vec::new());
    for (master, at) in BODIES {
        let (s, id) = on_blue(master, theme);
        let found = colour(&s, id, at);
        seen.push(format!("{master}: {found:?}"));
        let right = match master {
            // A block arrow reads the theme's list of connectors, whose plain fill is another colour.
            "arrows.block-single" => found != BEHIND && found != WHITE,
            _ if WHITE_UNDER_A_THEME.contains(&master) => found == WHITE,
            _ => found == themed,
        };
        if !right {
            wrong.push(master);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?} are not right beside the rectangle's {themed:?}:\n{}", seen.join("\n"));
}

/// How many of `count` places on the line from `from` to `to`, in shares of the shape's box, have another colour than the first.
fn changes(s: &Session, id: u32, from: (f64, f64), to: (f64, f64), count: u32) -> usize {
    let at = |step: u32| f64::from(step) / f64::from(count);
    let places = (0..count).map(|step| (from.0 + (to.0 - from.0) * at(step), from.1 + (to.1 - from.1) * at(step)));
    let first = colour(s, id, from);
    places.filter(|place| colour(s, id, *place) != first).count()
}

/// The marks on a body are seen under a theme: the arrow of a pressure gauge, the valves of a coupling, and the words of a date block that its own box holds.
#[test]
fn what_a_symbol_draws_on_its_body_is_seen() {
    for theme in [None, Some("tidepool"), Some("cinderglow")] {
        for (master, from, to) in [
            ("me-fluid-power-valves.coupling-connected", (0.25, 0.55), (0.75, 0.55)),
            ("me-fluid-power-equipment.energy-source-1", (0.15, 0.5), (0.45, 0.5)),
            ("banners.date-block-1", (0.37, 0.5), (0.95, 0.5)),
        ] {
            let (s, id) = on_blue(master, theme);
            let marks = changes(&s, id, from, to, 120);
            assert!(marks > 0, "{master} under {theme:?} is of one colour from {from:?} to {to:?}");
        }
    }
}

/// A theme that rounds corners rounds the body behind a symbol and the outline over it alike: else the outline has open corners, or the body stands out of it. A round body has no corner to round: only a
/// path of straight lines alone is rounded.
#[test]
fn a_body_behind_is_as_round_as_its_outline_under_a_theme() {
    let mut s = blank_session();
    let (mut looked, mut uneven) = (0, Vec::new());
    for (at, spec) in all_masters().filter(|spec| spec.id.starts_with("ee-")).enumerate() {
        // (A new drawing for each few: the time of a drop grows with the shapes on the page.)
        if at % 20 == 0 {
            s = blank_session();
            run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
        }
        let id = id_of(&run(&mut s, "shape.drop", json!({"master": spec.id, "page": 1, "x": 4.0, "y": 4.0})));
        let doc = s.document().unwrap();
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
        let master = doc.master(shape.master.unwrap()).unwrap().shapes.get(0).unwrap();
        let Some(body) = master.children.iter().next().filter(|member| member.name.as_deref() == Some("Body")) else { continue };
        let kinds = body.sheet.sections.iter().flat_map(|section| section.rows.iter()).filter_map(|row| row.row_type.as_deref());
        if kinds.into_iter().any(|kind| !matches!(kind, "MoveTo" | "LineTo" | "RelMoveTo" | "RelLineTo")) {
            continue;
        }
        let members: Vec<u32> = shape.children.iter().map(|member| member.id).collect();
        // The outline is the member over the body, or the group's own figure where the body is its one member.
        let outline = members.get(1).copied().unwrap_or(id);
        let looks = look_of(doc, 1, &[members[0], outline]).unwrap();
        let rounding = |of: u32| looks.iter().find(|look| look.id == of).unwrap().rounding;
        looked += 1;
        if (rounding(members[0]) - rounding(outline)).abs() > 1e-9 {
            uneven.push(format!("{}: body {}, outline {}", spec.id, rounding(members[0]), rounding(outline)));
        }
    }
    assert!(looked > 10, "{looked} symbols with a square body behind");
    assert!(uneven.is_empty(), "{}", uneven.join("\n"));
}

#[test]
fn a_solid_shape_is_solid_in_a_file_opened_again() {
    let dir = Dir::new();
    let mut wrong = Vec::new();
    for (master, at) in BODIES {
        for ending in ["vsdx", "odg", "diacraft"] {
            let (mut s, _) = on_blue(master, None);
            let path = dir.path(&format!("{master}.{ending}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let s = opened(&path);
            let last = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
            let found = colour(&s, last, at);
            if found != WHITE {
                wrong.push(format!("{master} in .{ending}: {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The menu of a coupling hides its case. Then its valves are the bodies, and the space between them is open.
#[test]
fn a_coupling_with_no_case_is_solid_in_its_valves_alone() {
    let (mut s, id) = on_blue("me-fluid-power-valves.coupling-connected", None);
    let between = (0.492, 0.708);
    assert_eq!(colour(&s, id, between), WHITE, "in the case");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "User.NotEnclosed", "formula": "1"}));
    assert_eq!(colour(&s, id, between), BEHIND, "the case is hidden");
    let doc = s.document().unwrap();
    let corners = shape_corners(doc, 1, id).unwrap();
    assert!(corners[1].0 > corners[0].0, "it lies level: {corners:?}");
    let solid = (0..200).map(|step| colour(&s, id, (f64::from(step) / 200.0, 0.55))).filter(|found| *found == WHITE).count();
    assert!(solid > 5, "the valves are filled: {solid} of 200 places");
}
