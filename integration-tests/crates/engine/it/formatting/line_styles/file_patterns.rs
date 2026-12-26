//! The line patterns of a file another program wrote: masters with the `PatternFlags` 1, 33 and 49, which follow the line's
//! weight, are drawn by them, and a save keeps them. The package is made up in the form such files have.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::run;
use crate::stencil::signal_lines::pixels;
use crate::support::native_common::Dir;

const BLACK: [u8; 3] = [0, 0, 0];
const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

/// The pattern masters: name, `PatternFlags` and what the piece holds. `Half` is a level stroke over the first half of the piece, and `Dot` a red square in its middle.
const PATTERNS: [(&str, u32, &str); 3] = [("Half bent", 1, HALF), ("Half stretched", 33, HALF), ("Dot on top", 49, DOT)];

const HALF: &str = r##"<Cell N="FillPattern" V="0"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineCap" V="1"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0.03125"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="0.25"/><Cell N="Y" V="0.03125"/></Row></Section>"##;

const DOT: &str = r##"<Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#FF0000"/><Cell N="LinePattern" V="0"/>
<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0.21875"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="0.28125"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="0.28125"/><Cell N="Y" V="0.0625"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="0.21875"/><Cell N="Y" V="0.0625"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0.21875"/><Cell N="Y" V="0"/></Row></Section>"##;

/// The cells of a box `w` by `h` inches with its middle at (`x`, `y`).
fn placed((x, y): (f64, f64), (w, h): (f64, f64)) -> String {
    let cells = [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)];
    cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect()
}

/// A level line from x 1 to x 5 at `y` that draws with the master `name`, `weight` inches thick.
fn line(id: u32, y: f64, weight: f64, name: &str) -> String {
    let look = format!(
        r##"<Cell N="LinePattern" V="254" F="USE(&quot;{name}&quot;)"/><Cell N="LineWeight" V="{weight}"/><Cell N="LineColor" V="#000000"/><Cell N="LineCap" V="1"/>"##
    );
    let rows = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="0"/></Row></Section>"#;
    shape(id, &format!("{}{look}{rows}", placed((3.0, y), (4.0, 0.0))))
}

/// The height on the page of the line of pattern `k`, the thick one or the one half as thick.
fn height(k: usize, thick: bool) -> f64 {
    [[9.0, 8.5], [7.0, 6.5], [5.0, 4.5]][k][usize::from(!thick)]
}

/// A drawing with each pattern on a line as thick as its piece is high, a sixteenth of an inch, and on one half as thick. A piece is half an inch long.
fn package() -> Vec<u8> {
    let page = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let mut builder = VsdxBuilder::new();
    let mut lines = String::new();
    for ((k, (name, flags, piece)), id) in PATTERNS.iter().enumerate().zip(1u32..) {
        let mut master = MasterSpec::new(id, name)
            .attrs(&format!(r#" UniqueID="{{0000{id:04}-0000-4000-8000-000000000000}}" PatternFlags="{flags}""#))
            .shapes(&shape(5, &format!("{}{piece}", placed((0.25, 0.03125), (0.5, 0.0625)))));
        master.sheet = Some(r#"<Cell N="PageWidth" V="0.5"/><Cell N="PageHeight" V="0.0625"/>"#.to_owned());
        builder = builder.master(master);
        lines += &line(2 * id - 1, height(k, true), 0.0625, name);
        lines += &line(2 * id, height(k, false), 0.03125, name);
    }
    builder.page(PageSpec::new(1, "P").sheet(page).shapes(&lines)).build()
}

/// Holds the page of `s` to the rules: a piece has the length its height gives it on the line, but for the one that covers all of the line.
fn assert_drawn(s: &Session, what: &str) {
    let at = pixels(s.document().unwrap());
    for (thick, copies) in [(true, 8), (false, 16)] {
        let share = 4.0 / f64::from(copies);
        let y = height(0, thick);
        for copy in 0..copies {
            let from = 1.0 + share * f64::from(copy);
            assert_eq!(at(from + 0.25 * share, y), BLACK, "{what}: dash {copy} of {copies}");
            assert_eq!(at(from + 0.75 * share, y), WHITE, "{what}: the gap after dash {copy} of {copies}");
        }
        let y = height(1, thick);
        assert_eq!([1.1, 2.0, 2.9].map(|x| at(x, y)), [BLACK; 3], "{what}: the one dash over half of the line");
        assert_eq!([3.1, 4.0, 4.9].map(|x| at(x, y)), [WHITE; 3], "{what}: and its gap over the other");
        let y = height(2, thick);
        for copy in 0..copies {
            let from = 1.0 + share * f64::from(copy);
            assert_eq!(at(from + 0.5 * share, y), RED, "{what}: dot {copy} of {copies}");
            assert_eq!(at(from + 0.1 * share, y), BLACK, "{what}: the line before dot {copy} of {copies}");
        }
    }
}

#[test]
fn a_files_patterns_follow_the_weight_of_their_lines_by_their_flags_and_a_save_keeps_them() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("patterns.vsdx", &package())}));
    assert_drawn(&s, "opened");
    let path = dir.path("again.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    assert_drawn(&back, "saved and opened again");
    let flags: Vec<Option<u32>> = back.document().unwrap().masters.iter().map(|m| m.pattern_flags).collect();
    assert_eq!(flags, [Some(1), Some(33), Some(49)]);
}
