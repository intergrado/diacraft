//! **A themed `.odg` that is opened again takes another theme and is saved.** A shape that stands on a style sheet based on the `Theme` style, as a drawing of another program has it, has a plain fill under one
//! theme and a gradient under the next: DiaCraft's data says of both files what their markup gives.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, cell_u, shape_with};
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use super::odg_theme_look::{shown, with_the_look};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::content_of;

/// The themes of this sweep. Of the four variants of each, one or more give a plain fill and another a gradient.
const THEMES: [&str; 4] = ["tidepool", "fernwood", "cinderglow", "inkstone"];

/// The cells that the `Theme` style takes from the theme.
const THEMED: [&str; 42] = [
    "FillBkgnd",
    "FillForegnd",
    "FillForegndTrans",
    "FillPattern",
    "ShapeShdwBlur",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwScaleFactor",
    "ShapeShdwType",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShdwPattern",
    "FillGradientAngle",
    "FillGradientDir",
    "FillGradientEnabled",
    "RotateGradientWithShape",
    "BeginArrow",
    "BeginArrowSize",
    "EndArrow",
    "EndArrowSize",
    "LineCap",
    "LineColor",
    "LineColorTrans",
    "LinePattern",
    "LineWeight",
    "Rounding",
    "GlowColor",
    "GlowColorTrans",
    "GlowSize",
    "ReflectionBlur",
    "ReflectionDist",
    "ReflectionSize",
    "ReflectionTrans",
    "SoftEdgesSize",
    "BevelContourColor",
    "BevelContourSize",
    "BevelLightingAngle",
    "BevelLightingType",
    "BevelMaterialType",
    "BevelTopHeight",
    "BevelTopType",
    "BevelTopWidth",
];
/// The cells of the Quick Style that the `Theme` style hands down, which are 100.
const QUICK: [&str; 7] = [
    "QuickStyleEffectsMatrix",
    "QuickStyleFillColor",
    "QuickStyleFillMatrix",
    "QuickStyleFontMatrix",
    "QuickStyleLineColor",
    "QuickStyleLineMatrix",
    "QuickStyleShadowColor",
];
/// The cells that say which schemes a shape follows, which are 65534 for those of the page.
const SCHEMES: [&str; 8] = [
    "ColorSchemeIndex",
    "ConnectorSchemeIndex",
    "EffectSchemeIndex",
    "EmbellishmentIndex",
    "FontSchemeIndex",
    "ThemeIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
];

/// The `Theme` style, the style sheet `Normal` that is based on it, and `Boxes`, which is based on that.
fn sheets() -> String {
    let sheet = |id: u32, name: &str, on: u32, said: &str| {
        let enabled = ["EnableLineProps", "EnableFillProps", "EnableTextProps"].map(|name| cell(name, "1")).concat();
        format!(
            r#"<StyleSheet ID="{id}" NameU="{name}" Name="{name}" LineStyle="{on}" FillStyle="{on}" TextStyle="{on}">{enabled}{said}</StyleSheet>"#
        )
    };
    let themed: String = THEMED.iter().map(|name| format!(r#"<Cell N="{name}" V="Themed" F="THEMEVAL()"/>"#)).collect();
    let stop = |ix: u32| {
        let cells = ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"]
            .map(|name| format!(r#"<Cell N="{name}" V="Themed" F="THEMEVAL()"/>"#));
        format!(r#"<Row IX="{ix}">{}</Row>"#, cells.concat())
    };
    let stops = format!(r#"<Section N="FillGradient">{}</Section>"#, (0..10).map(stop).collect::<String>());
    let quick = QUICK.map(|name| cell(name, "100")).concat() + &SCHEMES.map(|name| cell(name, "65534")).concat();
    sheet(1, "Theme", 0, &(themed + &quick + &stops)) + &sheet(3, "Normal", 1, "") + &sheet(5, "Boxes", 3, "")
}

/// A box on the style sheet `on` with its middle at `x` and `y`, and the cells `own` of its own.
fn a_box(id: u32, on: u32, (x, y): (f64, f64), own: &str) -> String {
    let inches = |name: &str, value: f64| cell_u(name, &value.to_string(), "IN");
    let frame =
        [inches("PinX", x), inches("PinY", y), inches("Width", 1.5), inches("Height", 1.0), inches("LocPinX", 0.75), inches("LocPinY", 0.5)].concat();
    let corners = [(0, 0), (1, 0), (1, 1), (0, 1), (0, 0)];
    let row = |(at, (x, y)): (usize, (i32, i32))| {
        let kind = if at == 0 { "RelMoveTo" } else { "RelLineTo" };
        format!(r#"<Row T="{kind}" IX="{}">{}{}</Row>"#, at + 1, cell("X", &x.to_string()), cell("Y", &y.to_string()))
    };
    let outline: String = corners.into_iter().enumerate().map(row).collect();
    let inner = format!(r#"{frame}{own}<Section N="Geometry" IX="0">{outline}</Section>"#);
    shape_with(id, &format!(r#" NameU="Box.{id}" Name="Box.{id}" Type="Shape" LineStyle="{on}" FillStyle="{on}" TextStyle="{on}""#), &inner)
}

/// A drawing of boxes, on the page and in a group, that follow the theme through their style sheets, and of boxes with a pattern or a switch of their own.
fn drawing() -> Vec<u8> {
    let member = a_box(7, 3, (1.0, 1.0), "");
    let frame = [("PinX", 6.0), ("PinY", 2.0), ("Width", 2.0), ("Height", 2.0), ("LocPinX", 1.0), ("LocPinY", 1.0)]
        .map(|(name, value)| cell_u(name, &value.to_string(), "IN"))
        .concat();
    let group = shape_with(
        8,
        r#" NameU="Group.8" Name="Group.8" Type="Group" LineStyle="3" FillStyle="3" TextStyle="3""#,
        &format!("{frame}<Shapes>{member}</Shapes>"),
    );
    let shapes = [
        a_box(1, 3, (1.5, 9.0), ""),
        a_box(2, 5, (4.0, 9.0), ""),
        a_box(3, 3, (6.5, 9.0), &cell("FillPattern", "10")),
        a_box(4, 0, (1.5, 6.0), &cell("FillPattern", "10")),
        a_box(5, 0, (4.0, 6.0), &(cell("FillPattern", "10") + &cell("FillGradientEnabled", "0"))),
        a_box(6, 0, (6.5, 6.0), &cell("FillPattern", "33")),
        group,
    ];
    let size = cell_u("PageWidth", "8.5", "IN") + &cell_u("PageHeight", "11", "IN");
    VsdxBuilder::new().more_styles(&sheets()).page(PageSpec::new(1, "Themed").sheet(&size).shapes(&shapes.concat())).build()
}

/// What the drawing shows of every shape, but for which cells come from a theme: a file says no link to a style sheet based on the `Theme` style, and has the look of one as the shape's own.
fn look(s: &mut Session) -> Value {
    let mut look = shown(s);
    for shape in look.as_array_mut().unwrap() {
        shape.as_object_mut().unwrap().retain(|name, _| !name.ends_with("_theme"));
    }
    look
}

/// Saves the drawing into its file, and asserts that the save said the look of the theme, that its check found no loss and that the file read again looks as the drawing does.
fn saved(s: &mut Session, path: &str, what: &str) -> Session {
    let said = run(s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
    with_the_look(&said);
    let mut back = opened(path);
    assert_eq!(look(&mut back), look(s), "{what}: opened again");
    back
}

fn theme((theme, variant): (&str, u32)) -> Value {
    json!({ "theme": theme, "variant": variant })
}

/// The drawing of `from` saved as the `.odg` `path`, given the theme `first` and saved again; and that file opened. A drawing that is `themed` before its first save has the look of its style sheets from a theme,
/// and else as values that no theme changes.
fn begun(from: &str, path: &str, themed: bool, first: (&str, u32)) -> Session {
    let mut s = opened(from);
    if themed {
        run(&mut s, "theme.apply", theme(("tidepool", 1)));
    }
    run(&mut s, "file.save_as", json!({ "path": path }));
    run(&mut s, "theme.apply", theme(first));
    saved(&mut s, path, &format!("{first:?}, themed before: {themed}"))
}

/// **Every theme in the place of every other**, each with its four variants: the drawing is saved with the one, opened again, given the other and saved, and opened a third time with what it shows.
fn a_drawing_opened_again_takes_any_other_theme(part: Part) {
    let looks: Vec<(&str, u32)> = THEMES.into_iter().flat_map(|theme| (0..4).map(move |variant| (theme, variant))).collect();
    let dir = Dir::new();
    let from = dir.write("a.vsdx", &drawing());
    for (first, themed) in part.of(looks.clone()).flat_map(|first| [(first, false), (first, true)]) {
        begun(&from, &dir.path("first.odg"), themed, first);
        let bytes = dir.read("first.odg");
        for second in looks.iter().copied().filter(|second| *second != first) {
            let path = dir.write("second.odg", &bytes);
            let mut s = opened(&path);
            run(&mut s, "theme.apply", theme(second));
            saved(&mut s, &path, &format!("{first:?}, themed before: {themed}, then {second:?}"));
        }
    }
}
diacraft_testkit_base::in_parts!(a_drawing_opened_again_takes_any_other_theme: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8);

/// A shape that holds nothing of its fill holds nothing of it after both themes, so that it goes on following them.
#[test]
fn a_shape_that_follows_its_theme_holds_no_switch_of_a_gradient_after_two_themes() {
    let dir = Dir::new();
    let path = dir.path("a.odg");
    let mut back = begun(&dir.write("a.vsdx", &drawing()), &path, true, ("fernwood", 3));
    run(&mut back, "theme.apply", theme(("inkstone", 1)));
    let again = saved(&mut back, &path, "the second theme");
    let page = again.document().unwrap().pages.get(0).unwrap();
    for id in [1, 2] {
        let shape = page.shapes.iter().find(|shape| shape.id == id).unwrap();
        assert!(shape.sheet.cell("FillGradientEnabled").is_none(), "shape {id}: {:?}", shape.sheet.cell("FillGradientEnabled"));
    }
}

/// **A gradient of the shape's own in the place of each pattern of lines or dots**, set on the file opened again: the file has the gradient, and the pattern that the shape holds beside it.
#[test]
fn a_shape_with_a_pattern_opened_again_takes_a_gradient() {
    let stops = json!([{ "position": 0, "color": "#ff0000" }, { "position": 1, "color": "#0000ff" }]);
    for pattern in 2..=24 {
        let dir = Dir::new();
        let path = dir.path("a.odg");
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [5.0, 4.0]] }));
        run(&mut s, "shape.format", json!({ "page": 1, "ids": [1], "fill_pattern": pattern }));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut s = opened(&path);
        run(&mut s, "shape.gradient", json!({ "page": 1, "ids": [1], "on": true, "kind": "linear", "stops": stops }));
        let back = saved(&mut s, &path, &format!("pattern {pattern}"));
        let content = content_of(&dir.read("a.odg"));
        assert!(content.contains("draw:fill=\"gradient\""), "pattern {pattern}: {content}");
        let shape = back.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap();
        let number = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
        let of_the_drawing = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().sheet.cell("FillPattern").cloned();
        assert_eq!(number("FillPattern"), of_the_drawing.and_then(|cell| cell.value?.number()), "pattern {pattern}");
        assert_eq!(number("FillGradientEnabled"), Some(1.0), "pattern {pattern}");
    }
}

/// **Every template**: a drawing made from it takes a theme and is saved, is opened again, takes another and is saved.
fn a_drawing_of_every_template_opened_again_takes_another_theme(part: Part) {
    let list = run(&mut Session::isolated(), "template.list", json!({}));
    let ids: Vec<String> = list["templates"].as_array().unwrap().iter().map(|template| template["id"].as_str().unwrap().to_owned()).collect();
    assert!(ids.len() > 90, "{} templates", ids.len());
    let dir = Dir::new();
    let path = dir.path("a.odg");
    for id in part.of(ids) {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": id }));
        run(&mut s, "file.save_as", json!({ "path": path }));
        run(&mut s, "theme.apply", theme(("fernwood", 3)));
        run(&mut s, "file.save", json!({}));
        let mut s = opened(&path);
        run(&mut s, "theme.apply", theme(("inkstone", 1)));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{id}: {said}");
        with_the_look(&said);
        std::fs::remove_file(&path).unwrap();
    }
}
diacraft_testkit_base::in_parts!(
    a_drawing_of_every_template_opened_again_takes_another_theme:
        part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8, part_9, part_10
);
