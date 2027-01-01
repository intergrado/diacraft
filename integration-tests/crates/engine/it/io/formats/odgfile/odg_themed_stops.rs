//! **A gradient of a themed shape through `.odg`**: a row of the style `Theme` that the theme gives no color is
//! no stop of the shape, so the file holds no stop of it, and the gradient that the session shows is the one the file shows when it is opened again.
//! A drawing that comes from a `.vsdx` file has more than one style named `Theme`, so the copy the writer makes has no link to the style that
//! gives the rows.

use diacraft_doc::{Document, RowKey, Sheet};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value as Json, json};

use crate::support::odg_build::{Dir, Drawing, rect};
use crate::theme::style::theme_stops::{FIVE, square, stops, theme_style};
use crate::{blank_session, run};

/// One rectangle that follows the second style named `Theme`, filled and outlined with a gradient. The style holds ten themed rows of stops in each
/// gradient section, and the theme answers its fill with entry `matrix[0]` (1 is a solid, 4 a gradient of three stops) and its line with entry
/// `matrix[1]` (1 is a solid, 5 a gradient of two stops). The page's scheme cells are `scheme`, with none when `scheme` is empty. With `own` the shape
/// holds two stops of its own in each gradient.
fn drawing(scheme: &str, matrix: [&str; 2], own: bool) -> Document {
    let mut shape = square(1, "1")
        .cell("FillForegnd", "#aabbee")
        .cell("FillBkgnd", "#333333")
        .cell("LineColor", "#ff0000")
        .cell("LineWeight", "0.1")
        .cell("LineGradientEnabled", "1")
        .cell("LineGradientDir", "0")
        .cell("LineGradientAngle", "0");
    if own {
        for section in ["FillGradient", "LineGradient"] {
            shape = stops(shape, section, &[(0, "#00FF00", 0.0), (1, "#0000FF", 1.0)]);
        }
    }
    build(scheme, matrix, shape)
}

fn build(scheme: &str, [fill, line]: [&str; 2], shape: ShapeBuilder) -> Document {
    let mut sheet = [("PageWidth", "8.5"), ("PageHeight", "11"), ("PageScale", "1"), ("DrawingScale", "1")]
        .iter()
        .fold(PageBuilder::new(), |p, (n, v)| p.cell(n, v));
    if !scheme.is_empty() {
        sheet = FIVE.iter().fold(sheet, |p, n| p.cell(n, scheme));
    }
    let root = DocBuilder::new().root(|r| {
        let r = [
            ("FillPattern", "1"),
            ("FillForegnd", "#ffffff"),
            ("FillBkgnd", "#000000"),
            ("LinePattern", "1"),
            ("LineColor", "#000000"),
            ("LineWeight", "0.01"),
        ]
        .iter()
        .fold(r, |r, (n, v)| r.cell(n, v));
        [("GradientStopColor", "#ffffff"), ("GradientStopColorTrans", "0"), ("GradientStopPosition", "0")]
            .iter()
            .fold(r, |r, (n, v)| r.row_cell("FillGradient", None, RowKey::Ix(0), n, v))
    });
    // The first style named `Theme` is not the one the shape follows, as in a drawing from a `.vsdx` file.
    let followed = theme_style().cell("QuickStyleFillMatrix", fill).cell("QuickStyleLineMatrix", line);
    let mut doc = root.style(6, theme_style()).style(1, followed).page(1, sheet.shape(shape)).build();
    doc.themes.push(ThemeXml::default().part());
    doc
}

fn session(doc: Document) -> Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

/// The stops of the fill's gradient and of the line's, as `shape.formatting` gives them for shape 1.
fn gradients(s: &mut Session) -> [Json; 2] {
    let look = run(s, "shape.formatting", json!({"ids": [1], "page": 1}))["shapes"][0].clone();
    [look["gradient"]["stops"].clone(), look["line_gradient"]["stops"].clone()]
}

fn colors(stops: &Json) -> Vec<String> {
    stops.as_array().into_iter().flatten().map(|stop| stop["color"].as_str().unwrap().to_ascii_lowercase()).collect()
}

/// The rows of the gradient sections of the shape's own sheet that hold a place and no color.
fn colorless_rows(sheet: &Sheet) -> Vec<String> {
    let mut found = Vec::new();
    for section in sheet.sections.iter().filter(|s| ["FillGradient", "LineGradient"].contains(&s.name.as_str())) {
        for row in section.rows.iter().filter(|row| !row.del) {
            if row.cells.contains_key("GradientStopPosition") && !row.cells.contains_key("GradientStopColor") {
                found.push(format!("{} row {:?}", section.name.as_str(), row.ix));
            }
        }
    }
    found
}

/// Saves the drawing as `name`, opens it, and holds the gradients and the rows to the session's; then moves the shape, saves again and holds them
/// once more.
fn keeps_its_gradients(doc: Document, name: &str) {
    let dir = Dir::new();
    let mut s = session(doc);
    let before = gradients(&mut s);
    run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": dir.path(name)}));
    assert_eq!(gradients(&mut opened), before, "{name}: opened again");
    let rows = colorless_rows(&opened.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().sheet);
    assert!(rows.is_empty(), "{name}: {rows:?}");
    run(&mut opened, "shape.move", json!({"ids": [1], "page": 1, "dx": 0.5, "dy": 0.25}));
    run(&mut opened, "file.save", json!({}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path(name)}));
    assert_eq!(gradients(&mut again), before, "{name}: saved again");
}

#[test]
fn a_gradient_the_theme_gives_no_stops_is_the_same_after_odg() {
    // Fill and line entry 1 are solids: no stop has a color, the fill's gradient runs between its two colors and the line's is of its one color.
    let doc = drawing("40", ["1", "1"], false);
    let mut s = session(doc.clone());
    let [fill, line] = gradients(&mut s);
    assert_eq!((colors(&fill), colors(&line)), (vec!["#aabbee".to_owned(), "#333333".to_owned()], vec!["#ff0000".to_owned(); 2]));
    keeps_its_gradients(doc, "a.odg");
}

#[test]
fn a_gradient_on_a_shape_with_no_theme_is_the_same_after_odg() {
    keeps_its_gradients(drawing("", ["1", "5"], false), "a.odg");
}

#[test]
fn a_gradient_the_theme_gives_stops_keeps_them_after_odg() {
    let doc = drawing("40", ["4", "5"], false);
    let [fill, line] = gradients(&mut session(doc.clone()));
    assert_eq!((colors(&fill).len(), colors(&line).len()), (3, 2), "the theme's stops: {fill} {line}");
    keeps_its_gradients(doc, "a.odg");
}

#[test]
fn stops_of_the_shapes_own_beside_themed_rows_stay_after_odg() {
    keeps_its_gradients(drawing("40", ["1", "5"], true), "a.odg");
}

/// The command that switches a gradient on writes no stop on a shape that has rows from the style: the file has to hold that the rows are none.
#[test]
fn a_gradient_switched_on_by_the_command_is_the_same_after_odg() {
    let shape = square(1, "1").cell("FillGradientEnabled", "0").cell("FillForegnd", "#aabbee").cell("FillBkgnd", "#333333");
    let mut s = session(build("40", ["1", "5"], shape));
    run(&mut s, "shape.gradient", json!({"ids": [1], "page": 1, "on": true}));
    let switched = s.document().unwrap().clone();
    keeps_its_gradients(switched, "a.odg");
}

/// A flat `.fodg` is written by Save alone, into a drawing opened from one, and that Save takes no theme: the gradient here is the command's own.
#[test]
fn a_gradient_switched_on_in_a_flat_drawing_is_the_same_after_a_save() {
    let dir = Dir::new();
    let path = dir.write("a.fodg", &Drawing::new().page(&rect("A", (2.0, 3.0, 4.0, 2.0), "")).flat_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let fill = |s: &mut Session| run(s, "shape.formatting", json!({"ids": [1]}))["shapes"][0]["gradient"]["stops"].clone();
    run(&mut s, "shape.gradient", json!({"ids": [1], "on": true}));
    let before = fill(&mut s);
    assert_eq!(colors(&before).len(), 2, "{before}");
    for moved in [false, true] {
        if moved {
            run(&mut s, "shape.move", json!({"ids": [1], "dx": 0.5, "dy": 0.25}));
        }
        run(&mut s, "file.save", json!({}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path": path}));
        assert_eq!(fill(&mut opened), before, "moved: {moved}");
    }
}
