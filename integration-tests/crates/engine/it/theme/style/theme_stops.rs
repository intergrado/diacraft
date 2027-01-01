//! **A gradient's themed rows on a shape with no theme**, in the commands: the rows a shape inherits from the style
//! `Theme` are no stops when the page selects no theme, in the Format Shape pane and in the SVG, PDF, `.odg` and draw.io files saved. Under a theme they
//! are the theme's.

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value as Json, json};

use crate::support::odg_build::part_of;
use crate::{blank_session, run};

pub(crate) const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-theme-stops-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The style `Theme`: the page's scheme, fill entry 4 (three gradient stops) under a theme, and ten themed rows in each gradient section.
pub(crate) fn theme_style() -> StyleBuilder {
    let mut style = FIVE.iter().fold(StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)), |s, n| s.cell(n, "65534"));
    style =
        style.cell("QuickStyleFillColor", "2").cell("QuickStyleFillMatrix", "4").cell("QuickStyleLineColor", "2").cell("QuickStyleLineMatrix", "5");
    for section in ["FillGradient", "LineGradient"] {
        for ix in 0..10 {
            for name in ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"] {
                let addr = CellAddr::in_row(section, None, RowKey::Ix(ix), name);
                style = style.set(addr, Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed"))));
            }
        }
    }
    style
}

/// These stops of its own `(row, colour, position)` in `section`.
pub(crate) fn stops(sb: ShapeBuilder, section: &str, rows: &[(u32, &str, f64)]) -> ShapeBuilder {
    rows.iter().fold(sb, |sb, (ix, colour, position)| {
        let key = RowKey::Ix(*ix);
        sb.row_cell(section, None, key.clone(), "GradientStopColor", colour)
            .row_cell(section, None, key.clone(), "GradientStopColorTrans", "0")
            .row_cell(section, None, key, "GradientStopPosition", &position.to_string())
    })
}

/// A 2 by 2 inch square at `(x, 1)` that follows the style, filled with a gradient along x.
pub(crate) fn square(id: u32, x: &str) -> ShapeBuilder {
    let shape = [("PinX", x), ("PinY", "1"), ("Width", "2"), ("Height", "2"), ("LocPinX", "0"), ("LocPinY", "0"), ("FillPattern", "1")]
        .iter()
        .fold(ShapeBuilder::new(id).links(Some(1), Some(1), Some(0)), |sb, (n, v)| sb.cell(n, v));
    let shape = [("FillGradientEnabled", "1"), ("FillGradientDir", "0"), ("FillGradientAngle", "0")].iter().fold(shape, |sb, (n, v)| sb.cell(n, v));
    [("MoveTo", 0.0, 0.0), ("LineTo", 2.0, 0.0), ("LineTo", 2.0, 2.0), ("LineTo", 0.0, 2.0), ("LineTo", 0.0, 0.0)].iter().enumerate().fold(
        shape,
        |sb, (ix, (kind, x, y))| {
            let key = RowKey::Ix(ix as u32);
            sb.row_type("Geometry", Some(0), key.clone(), kind).row_cell("Geometry", Some(0), key.clone(), "X", &f64::to_string(x)).row_cell(
                "Geometry",
                Some(0),
                key,
                "Y",
                &f64::to_string(y),
            )
        },
    )
}

/// Shape 1 has two stops of its own, white and blue, and a gradient outline with two of its own, red and blue; shape 2 has one row of its own, the
/// second, in blue. The page's scheme cells are `scheme`, with none when `scheme` is empty, and the file holds a theme part.
fn drawing(scheme: &str) -> Document {
    let first = stops(square(1, "1"), "FillGradient", &[(0, "#FFFFFF", 0.0), (1, "#0000FF", 1.0)])
        .cell("LineWeight", "0.1")
        .cell("LineGradientEnabled", "1")
        .cell("LineGradientDir", "0")
        .cell("LineGradientAngle", "0");
    let first = stops(first, "LineGradient", &[(0, "#FF0000", 0.0), (1, "#0000FF", 1.0)]);
    let second = stops(square(2, "4"), "FillGradient", &[(1, "#0000FF", 1.0)]).cell("LinePattern", "0");
    let mut sheet = [("PageWidth", "8.5"), ("PageHeight", "11"), ("PageScale", "1"), ("DrawingScale", "1")]
        .iter()
        .fold(PageBuilder::new(), |p, (n, v)| p.cell(n, v));
    if !scheme.is_empty() {
        sheet = FIVE.iter().fold(sheet, |p, n| p.cell(n, scheme));
    }
    let root = DocBuilder::new().root(|r| {
        [
            ("FillPattern", "1"),
            ("FillForegnd", "#ffffff"),
            ("FillBkgnd", "#000000"),
            ("LinePattern", "1"),
            ("LineColor", "#000000"),
            ("LineWeight", "0.01"),
        ]
        .iter()
        .fold(r, |r, (n, v)| r.cell(n, v))
    });
    let mut doc = root.style(1, theme_style()).page(1, sheet.shape(first).shape(second)).build();
    doc.themes.push(ThemeXml::default().part());
    doc
}

fn session(scheme: &str) -> Session {
    let mut s = blank_session();
    let doc = drawing(scheme);
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

/// The colours of the stops that `shape.formatting` gives under `key` for shape `id`.
fn pane_stops(s: &mut Session, id: u32, key: &str) -> Vec<String> {
    let look: Json = run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone();
    look[key]["stops"]
        .as_array()
        .map(|list| list.iter().map(|stop| stop["color"].as_str().unwrap().to_ascii_lowercase()).collect())
        .unwrap_or_default()
}

/// The colours of the shading functions of a PDF, from their `/C0` and `/C1` entries, as bytes.
fn pdf_colours(bytes: &[u8]) -> Vec<[u8; 3]> {
    let text = String::from_utf8_lossy(bytes);
    let mut out = Vec::new();
    for key in ["/C0", "/C1"] {
        for part in text.split(key).skip(1) {
            let Some((_, list)) = part.split_once('[') else { continue };
            let Some((list, _)) = list.split_once(']') else { continue };
            let values: Vec<f64> = list.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            if let [r, g, b] = values[..] {
                out.push([r, g, b].map(|v| (v * 255.0).round() as u8));
            }
        }
    }
    out
}

#[test]
fn the_pane_lists_the_stops_of_the_shapes_own_and_no_black_ones() {
    let mut s = session("");
    assert_eq!(pane_stops(&mut s, 1, "gradient"), ["#ffffff", "#0000ff"]);
    assert_eq!(pane_stops(&mut s, 1, "line_gradient"), ["#ff0000", "#0000ff"]);
    assert_eq!(pane_stops(&mut s, 2, "gradient"), ["#0000ff"]);
}

#[test]
fn under_a_theme_the_pane_lists_the_themes_rows_as_before() {
    let mut s = session("40");
    let stops = pane_stops(&mut s, 1, "gradient");
    assert_eq!(stops.len(), 3, "two of its own and the theme's third: {stops:?}");
}

#[test]
fn the_svg_and_pdf_files_hold_no_black_stop() {
    let dir = Dir::new();
    let mut s = session("");
    run(&mut s, "file.export", json!({"path": dir.path("p.svg")}));
    let svg = std::fs::read_to_string(dir.path("p.svg")).unwrap().to_ascii_lowercase();
    let colours: Vec<&str> = svg.split("stop-color=\"").skip(1).map(|part| &part[..7]).collect();
    assert!(colours.contains(&"#ffffff") && colours.contains(&"#ff0000"), "{colours:?}");
    assert!(colours.iter().all(|c| ["#ffffff", "#0000ff", "#ff0000"].contains(c)), "{colours:?}");
    run(&mut s, "file.export", json!({"path": dir.path("p.pdf")}));
    let colours = pdf_colours(&std::fs::read(dir.path("p.pdf")).unwrap());
    assert!(colours.contains(&[255, 255, 255]) && colours.contains(&[0, 0, 255]), "{colours:?}");
    assert!(colours.iter().all(|c| [[255, 255, 255], [0, 0, 255], [255, 0, 0]].contains(c)), "{colours:?}");
}

#[test]
fn the_odg_and_drawio_files_hold_no_black_stop() {
    let dir = Dir::new();
    let mut s = session("");
    run(&mut s, "file.export", json!({"path": dir.path("p.drawio")}));
    let drawio = std::fs::read_to_string(dir.path("p.drawio")).unwrap();
    assert!(drawio.contains("gradientColor=#0000FF"), "{drawio}");
    assert!(!drawio.contains("fillColor=#000000") && !drawio.contains("gradientColor=#000000"), "{drawio}");
    run(&mut s, "file.save_as", json!({"path": dir.path("p.odg")}));
    let styles = part_of(&std::fs::read(dir.path("p.odg")).unwrap(), "styles.xml");
    assert!(styles.contains("start-color=\"#ffffff\""), "{styles}");
    for black in ["start-color=\"#000000\"", "end-color=\"#000000\"", "color-value=\"#000000\""] {
        assert!(!styles.contains(black), "{black} in {styles}");
    }
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": dir.path("p.odg")}));
    assert_eq!(pane_stops(&mut opened, 1, "gradient"), ["#ffffff", "#0000ff"], "after .odg");
}
