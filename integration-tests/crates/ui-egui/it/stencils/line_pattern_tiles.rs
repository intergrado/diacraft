//! The tiles of the line patterns of Custom Line Patterns in the Shapes window show the line itself: each of the 24 is told apart by where its marks begin and end, and a pattern of twice the length has
//! marks twice as long.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::epaint::Shape;
use egui::{Rect, vec2};
use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, run_command};

const WIDE: [f32; 2] = [1280.0, 1600.0];

/// The line types of Custom Line Patterns as their masters are named; each has a form at half its length (`2`) and one at double (`X2`).
const LINE_TYPES: [&str; 8] = ["Border", "Center", "Dashdot", "Dashed", "Divide", "Dot", "Hidden", "Phantom"];

/// Where each mark of a tile begins and where it ends, in points from the tile's left edge. A dot begins where it ends.
type Marks = Vec<(f32, f32)>;

/// The three forms of a line type, from the shortest repeat to the longest.
fn forms(line: &str) -> [String; 3] {
    [format!("{line}2"), line.to_owned(), format!("{line}X2")]
}

/// A window whose Shapes window shows Custom Line Patterns with all its tiles in view.
fn window_with_the_line_patterns() -> Window {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "stencil.open", json!({"id": "line-patterns"}));
    w.rest();
    w
}

/// The lines and dots the last frame painted within `tile`.
fn painted(shape: &Shape, tile: Rect, out: &mut Marks) {
    let from_left = |x: f32| x - tile.left();
    match shape {
        Shape::LineSegment { points: [a, b], .. } if tile.contains(*a) && tile.contains(*b) => {
            out.push((from_left(a.x.min(b.x)), from_left(a.x.max(b.x))))
        }
        Shape::Path(path) if !path.points.is_empty() && path.points.iter().all(|p| tile.contains(*p)) => {
            let left = path.points.iter().map(|p| p.x).fold(f32::MAX, f32::min);
            let right = path.points.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            out.push((from_left(left), from_left(right)));
        }
        Shape::Circle(circle) if tile.contains(circle.center) => out.push((from_left(circle.center.x), from_left(circle.center.x))),
        Shape::Vec(inner) => inner.iter().for_each(|shape| painted(shape, tile, out)),
        _ => {}
    }
}

/// The marks of the tile of the master `name`, from left to right.
fn marks(w: &Window, name: &str) -> Marks {
    let tile = w.state().element(&format!("shapes.tile.{name}")).unwrap_or_else(|| panic!("the tile of {name} is not drawn")).rect;
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        painted(&clipped.shape, tile, &mut out);
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(!out.is_empty(), "the tile of {name} draws no mark");
    out
}

/// Whether two tiles look alike: as many marks, each within a point of the other's at both ends.
fn alike(one: &Marks, other: &Marks) -> bool {
    one.len() == other.len() && one.iter().zip(other).all(|(a, b)| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0)
}

#[test]
fn no_two_tiles_of_the_24_line_patterns_draw_marks_that_look_alike() {
    let w = window_with_the_line_patterns();
    let tiles: Vec<(String, Marks)> = LINE_TYPES.iter().flat_map(|line| forms(line)).map(|name| (name.clone(), marks(&w, &name))).collect();
    assert_eq!(tiles.len(), 24);
    let mut wrong = Vec::new();
    for (k, (name, drawn)) in tiles.iter().enumerate() {
        let same = tiles.iter().skip(k + 1).filter(|(_, others)| alike(drawn, others));
        wrong.extend(same.map(|(other, _)| format!("{name} and {other}: {drawn:?}")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The length of the first mark, which begins the line; for a dot, the way to the dot after it.
fn length(marks: &Marks, name: &str) -> f32 {
    let (from, to) = marks[0];
    if to - from > 0.5 {
        return to - from;
    }
    marks.get(1).map_or_else(|| panic!("{name} shows one dot only"), |next| next.0 - from)
}

#[test]
fn a_pattern_of_twice_the_length_has_marks_twice_as_long_on_its_tile() {
    let w = window_with_the_line_patterns();
    let mut wrong = Vec::new();
    for line in LINE_TYPES {
        let [half, plain, double] = forms(line).map(|name| length(&marks(&w, &name), &name));
        for (times, what) in [(plain / half, "the plain form over the short one"), (double / plain, "the long form over the plain one")] {
            if !(1.75..=2.25).contains(&times) {
                wrong.push(format!("{line}: {what} is {times:.2} times ({half:.1}, {plain:.1}, {double:.1} points)"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Pictures of the Shapes window with the line patterns, and of Date Block 1 on the page, in light and dark and at one and two pixels to a point, written to the folder `LINE_TILES_PNG` names, for a
/// person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the line pattern tiles to LINE_TILES_PNG, for a person to look at"]
fn a_look_at_the_line_pattern_tiles() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LINE_TILES_PNG").expect("LINE_TILES_PNG names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (scale, theme) in [(1.0, "light"), (1.0, "dark"), (2.0, "light"), (2.0, "dark")] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = egui_kittest::Harness::builder()
            .with_size(vec2(1280.0, 1400.0))
            .with_pixels_per_point(scale)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        run_command(&mut w, "stencil.open", json!({"id": "line-patterns"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-{scale}x-line-patterns.png")), paint(&w, &textures));
        // The signal lines of Instruments, two of which are line patterns of dashes.
        run_command(&mut w, "stencil.open", json!({"id": "pe-instruments"}));
        run_command(&mut w, "window.shapeFilter", json!({"query": "PID"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-{scale}x-signal-lines.png")), paint(&w, &textures));
        run_command(&mut w, "window.shapeFilter", json!({"query": ""}));
        run_command(&mut w, "stencil.open", json!({"id": "line-patterns"}));
        run_command(&mut w, "shape.drop", json!({"master": "banners.date-block-1", "page": 1, "x": 5.5, "y": 4.25}));
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        w.rest();
        save_png(&dir.join(format!("{theme}-{scale}x-date-block.png")), paint(&w, &textures));
    }
}
