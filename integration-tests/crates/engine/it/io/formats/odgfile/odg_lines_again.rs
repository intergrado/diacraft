//! **Lines and words of a drawing of another program that is saved as `.odg` and changed**, by a theme and by a person, in the session that saved the file and in one that opens it: every save is made, and the file
//! holds what the drawing does.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, cell_u, shape_with};
use serde_json::{Value, json};

use super::odg_theme_look::{shown, with_the_look};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The point of a connection row of the first shape, as a glued end names it.
const POINT: &str = "PAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1))";

/// Saves the drawing into its file, with the look of the theme and with nothing lost, and opens that.
fn saved(s: &mut Session, path: &str, what: &str) -> Session {
    let said = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
    with_the_look(&said);
    opened(path)
}

fn theme(theme: &str, variant: u32) -> Value {
    json!({ "theme": theme, "variant": variant })
}

/// What the cell `cell` of the shape `id` says, its formula first.
fn said(s: &mut Session, id: u32, cell: &str) -> (Value, Value) {
    let cell = run(s, "sheet.cell", json!({ "page": 1, "id": id, "cell": cell }));
    (cell["formula"].clone(), cell["origin"].clone())
}

// ---- line ends -------------------------------------------------------------------------------------------------------------------------------------

/// A line of two inches at the height `y` on the style sheet `on`, with a Quick Style that a theme gives line ends of another size, and the size of its end as a cell that it inherits.
fn a_line(id: u32, y: f64, on: u32, arrow: &str) -> String {
    let inches = |name: &str, value: f64| cell_u(name, &value.to_string(), "IN");
    let ends = [("BeginX", 1.0), ("BeginY", y), ("EndX", 3.0), ("EndY", y)].map(|(name, value)| inches(name, value)).concat();
    let frame =
        [("PinX", 2.0), ("PinY", y), ("Width", 2.0), ("Height", 0.0), ("LocPinX", 1.0), ("LocPinY", 0.0)].map(|(name, value)| inches(name, value));
    let quick = cell("QuickStyleLineColor", "1") + &cell("QuickStyleLineMatrix", "4") + &cell("QuickStyleVariation", "2");
    let row = |kind: &str, ix: u32, x: &str| format!(r#"<Row T="{kind}" IX="{ix}">{}{}</Row>"#, cell("X", x), cell("Y", "0"));
    let path = format!(r#"<Section N="Geometry" IX="0">{}{}{}</Section>"#, cell("NoFill", "1"), row("MoveTo", 1, "0"), row("LineTo", 2, "2"));
    let inner = format!(r#"{}{ends}{quick}{arrow}<Cell N="EndArrowSize" V="2" F="Inh"/>{path}"#, frame.concat());
    shape_with(id, &format!(r#" NameU="Line.{id}" Name="Line.{id}" Type="Shape" LineStyle="{on}" FillStyle="{on}" TextStyle="{on}""#), &inner)
}

/// **The size of an end that draws no arrow is in no markup**: a theme that gives the line another size there changes nothing that the file says of it.
#[test]
fn a_line_with_no_arrow_takes_a_theme_that_gives_its_ends_another_size() {
    let arrows = ["", r#"<Cell N="EndArrow" V="0"/>"#, r#"<Cell N="EndArrow" V="0" F="Inh"/>"#, r#"<Cell N="EndArrow" V="4"/>"#];
    let lines: String = (1u32..)
        .zip(arrows.iter().flat_map(|arrow| [(0, arrow), (1, arrow)]))
        .map(|(id, (on, arrow))| a_line(id, f64::from(id), on, arrow))
        .collect();
    let enabled = ["EnableLineProps", "EnableFillProps", "EnableTextProps"].map(|name| cell(name, "1")).concat();
    let sheet = format!(r#"<StyleSheet ID="1" NameU="Plain" Name="Plain" LineStyle="0" FillStyle="0" TextStyle="0">{enabled}</StyleSheet>"#);
    let size = cell_u("PageWidth", "8.5", "IN") + &cell_u("PageHeight", "11", "IN");
    let drawing = VsdxBuilder::new().more_styles(&sheet).page(PageSpec::new(1, "Lines").sheet(&size).shapes(&lines)).build();
    let dir = Dir::new();
    let path = dir.path("a.odg");
    for before in [None, Some(theme("tidepool", 1))] {
        let mut s = opened(&dir.write("a.vsdx", &drawing));
        if let Some(before) = &before {
            run(&mut s, "theme.apply", before.clone());
        }
        run(&mut s, "file.save_as", json!({ "path": path }));
        for (at, (name, variant)) in [("fernwood", 3), ("inkstone", 1), ("cinderglow", 2)].into_iter().enumerate() {
            let what = format!("themed before: {}, {name} {variant}", before.is_some());
            run(&mut s, "theme.apply", theme(name, variant));
            let mut back = saved(&mut s, &path, &what);
            let ends = |s: &mut Session| {
                let look = shown(s);
                look.as_array().unwrap().iter().map(|line| [line["end_arrow"].clone(), line["end_arrow_size"].clone()]).collect::<Vec<_>>()
            };
            assert_eq!(ends(&mut back), ends(&mut s), "{what}: opened again");
            // The first theme is of the session that made the file, and each after it of one that opened it.
            s = if at == 0 { back } else { opened(&path) };
        }
    }
}

// ---- a line that is glued by a formula --------------------------------------------------------------------------------------------------------------

/// What a person does to such a line, and to the shape it is glued to.
fn changes() -> [(&'static str, &'static str, Value); 7] {
    [
        ("a theme", "theme.apply", theme("fernwood", 3)),
        ("the line moved", "shape.move", json!({ "page": 1, "ids": [2], "dx": 0.5, "dy": 0.5 })),
        ("the box moved", "shape.move", json!({ "page": 1, "ids": [1], "dx": 0.5, "dy": 0.5 })),
        ("a color", "shape.format", json!({ "page": 1, "ids": [2], "line": "#ff0000" })),
        ("words", "shape.set_text", json!({ "page": 1, "id": 2, "text": "on the line" })),
        ("the other end", "sheet.set_cell", json!({ "page": 1, "id": 2, "cell": "EndX", "formula": "6 in" })),
        ("no change", "shape.format", json!({ "page": 1, "ids": [1], "line": "#00ff00" })),
    ]
}

/// **A line with no route that is glued by a formula of its own is a connector in the file and a line in the drawing**: any change of it is saved, in the session that made the file and in one that opened it, and it
/// holds the formula and no route still.
#[test]
fn a_line_glued_by_a_formula_is_changed_and_saved() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": 3.0, "y": 6.0 }));
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "line", "points": [[4.0, 5.0], [7.0, 3.0]] }));
    let writes = ["BeginX", "BeginY"].map(|cell| json!({ "cell": cell, "formula": POINT, "force": true }));
    run(&mut s, "sheet.set_cells", json!({ "page": 1, "id": 2, "writes": writes }));
    let vsdx = dir.path("a.vsdx");
    run(&mut s, "file.save_as", json!({ "path": vsdx }));
    for (what, command, params) in changes() {
        for opened_again in [false, true] {
            let what = format!("{what}, opened again: {opened_again}");
            let path = dir.path("a.odg");
            let mut s = opened(&vsdx);
            run(&mut s, "file.save_as", json!({ "path": path }));
            if opened_again {
                s = opened(&path);
            }
            run(&mut s, command, params.clone());
            let mut back = saved(&mut s, &path, &what);
            for cell in ["BeginX", "BeginY", "EndX", "EndY", "ShapeRouteStyle"] {
                assert_eq!(said(&mut back, 2, cell), said(&mut s, 2, cell), "{what}: {cell}");
            }
            assert_eq!(shown(&mut back), shown(&mut s), "{what}: the look");
            // Another change of the file that was opened.
            run(&mut back, "theme.apply", theme("inkstone", 1));
            saved(&mut back, &path, &format!("{what}, then another theme"));
        }
    }
}

// ---- a text of nothing but line breaks ---------------------------------------------------------------------------------------------------------------

/// **A text of nothing but line breaks is in DiaCraft's data, and the markup has one empty paragraph for it.** A theme that gives its bullets another font writes none of the text's own, and a row that a person
/// changes rides with the text.
#[test]
fn a_text_of_nothing_but_line_breaks_takes_a_theme() {
    let frame = [("PinX", 3.0), ("PinY", 6.0), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)];
    let frame = frame.map(|(name, value)| cell_u(name, &value.to_string(), "IN")).concat();
    let size = cell_u("PageWidth", "8.5", "IN") + &cell_u("PageHeight", "11", "IN");
    for text in ["\n", "\n\n"] {
        let row = r#"<Section N="Paragraph"><Row IX="0"><Cell N="BulletFont" V="Themed" F="THEMEVAL()"/></Row></Section>"#;
        let shape = shape_with(1, r#" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0""#, &format!("{frame}{row}<Text>{text}</Text>"));
        let drawing = VsdxBuilder::new().page(PageSpec::new(1, "Text").sheet(&size).shapes(&shape)).build();
        let dir = Dir::new();
        let path = dir.path("a.odg");
        let mut s = opened(&dir.write("a.vsdx", &drawing));
        run(&mut s, "file.save_as", json!({ "path": path }));
        for (what, command, params) in [
            ("a theme", "theme.apply", theme("fernwood", 3)),
            ("another theme", "theme.apply", theme("inkstone", 1)),
            ("the words to the left", "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "Para.HorzAlign", "formula": "0" })),
        ] {
            let what = format!("{text:?}, {what}");
            run(&mut s, command, params);
            let mut back = saved(&mut s, &path, &what);
            for cell in ["Para.BulletFont", "Para.HorzAlign"] {
                assert_eq!(said(&mut back, 1, cell), said(&mut s, 1, cell), "{what}: {cell}");
            }
            let words = |s: &Session| s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().text.clone();
            assert_eq!(words(&back), words(&s), "{what}: the text");
            s = back;
        }
    }
}
