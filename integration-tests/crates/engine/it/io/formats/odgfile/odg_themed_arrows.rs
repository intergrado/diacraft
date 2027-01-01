//! **A drawing whose line ends or their sizes are the theme's is saved as an `.odg`.** Such a cell holds the word `Themed`, which is no number: the markup says no marker for it, or says a marker of
//! the middle size, and the cell is DiaCraft's data.
//!
//! Every drawing is composed from the format's own specification, saved and read again. Where the file holds the whole drawing it is compared with the drawing, saved a second time with no change and
//! saved after an edit ([`Trip::same`]). **A line, a connector and a size beside an end that is not drawn still lose some of these cells before the file is written**, and the check after the save says
//! so: of those drawings only the save and what stays are asked.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_testkit::package::VsdxBuilder;
use diacraft_testkit::theme::ThemeXml;
use serde_json::json;

use super::odg_from_vsdx::{Trip, cells, page, root_style};
use crate::run;
use crate::support::odg_build::{Dir, content_of, open_bytes_in, read_back};

/// The outline of a line: from the start of the frame to its end.
const STROKE: &str = concat!(
    r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
    r#"<Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row></Section>"#
);

/// A cell that takes its value from the theme: it holds the word `Themed` and the formula that asks the theme.
fn themed(name: &str) -> String {
    format!(r#"<Cell N="{name}" V="Themed" F="THEMEVAL()"/>"#)
}

/// A rectangle whose outline is drawn by rows of shares of its frame, with the cells `own` and a text.
fn rectangle(own: &str) -> String {
    let frame = cells(&[
        ("PinX", 3.0, ""),
        ("PinY", 5.0, ""),
        ("Width", 2.0, ""),
        ("Height", 1.0, ""),
        ("LocPinX", 1.0, "Width*0.5"),
        ("LocPinY", 0.5, "Height*0.5"),
    ]);
    let rows: String = [("RelMoveTo", 0, 0), ("RelLineTo", 1, 0), ("RelLineTo", 1, 1), ("RelLineTo", 0, 1), ("RelLineTo", 0, 0)]
        .iter()
        .enumerate()
        .map(|(i, &(kind, x, y))| format!(r#"<Row T="{kind}" IX="{}">{}</Row>"#, i + 1, cells(&[("X", f64::from(x), ""), ("Y", f64::from(y), "")])))
        .collect();
    format!(
        r#"<Shape ID="1" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{frame}{own}<Section N="Geometry" IX="0">{rows}</Section><Text>words</Text></Shape>"#
    )
}

/// The drawing of `shape` on one page, under a theme.
fn drawing(shape: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).theme(ThemeXml::default().xml().as_bytes()).page(page("", shape)).build()
}

/// The value and the formula that the cell of the shape at `path` of the first page resolves to.
fn held(doc: &Document, path: &[u32], name: &str) -> (Option<String>, Option<String>) {
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: path.to_vec() });
    let Some(found) = Resolver::new(doc).resolve(&at, &CellAddr::direct(name)) else { return (None, None) };
    let value = found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    (value, found.formula.cell.and_then(|cell| cell.formula.text()).map(str::to_owned))
}

/// The cells `names` of the shape at `path` ask the theme in `doc` as they did in `before`.
#[track_caller]
fn asks_the_theme(before: &Document, doc: &Document, path: &[u32], names: &[&str]) {
    for name in names {
        assert_eq!(held(doc, path, name), held(before, path, name), "{name}");
        assert_eq!(held(doc, path, name).1.as_deref(), Some("THEMEVAL()"), "{name} asks the theme still");
    }
}

/// The saved file is opened, the shape `id` moved and the file saved into itself, which must not be refused. The drawing the file then reads as.
#[track_caller]
fn moved_and_saved(trip: &Trip, id: u32) -> Document {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "c.odg", &trip.bytes());
    run(&mut s, "shape.move", json!({ "page": 1, "ids": [id], "dx": 0.5, "dy": 0.25 }));
    run(&mut s, "file.save", json!({}));
    read_back(&dir.read("c.odg")).0
}

/// The drawing is saved, and read again it is the drawing, the cells `names` among it as they were.
#[track_caller]
fn saved_and_the_same(bytes: &[u8], names: &[&str]) -> Trip {
    let trip = Trip::of(bytes);
    asks_the_theme(&trip.before, &trip.after(), &[0], names);
    trip.same();
    trip
}

/// A text of its own with no line and no fill, whose line ends and their sizes are the theme's, as a drawing under a theme has one.
#[test]
fn a_text_whose_line_ends_are_the_themes_is_saved() {
    let guard = |name: &str, formula: &str| format!(r#"<Cell N="{name}" V="0" F="{formula}"/>"#);
    let ends = ["BeginArrow", "EndArrow", "BeginArrowSize", "EndArrowSize"];
    let look: String = ends.iter().map(|name| themed(name)).collect::<String>()
        + &guard("LinePattern", "THEMEGUARD(0)")
        + &guard("FillPattern", "THEMEGUARD(0)")
        + &guard("LineGradientEnabled", "THEMEGUARD(FALSE)")
        + &guard("FillGradientEnabled", "THEMEGUARD(FALSE)")
        + &cells(&["QuickStyleLineMatrix", "QuickStyleFillMatrix", "QuickStyleEffectsMatrix", "QuickStyleFontMatrix"].map(|name| (name, 1.0, "")));
    let trip = Trip::of(&drawing(&rectangle(&look)));
    asks_the_theme(&trip.before, &trip.after(), &[0], &["BeginArrow", "EndArrow"]);
    asks_the_theme(&trip.before, &moved_and_saved(&trip, 1), &[0], &["BeginArrow", "EndArrow"]);
}

/// A line end that is the theme's beside one of a number with a size of its own.
#[test]
fn a_line_end_of_the_theme_beside_one_of_a_number_is_saved() {
    let own = themed("BeginArrow") + &cells(&[("EndArrow", 4.0, ""), ("EndArrowSize", 3.0, "")]);
    let trip = saved_and_the_same(&drawing(&rectangle(&own)), &["BeginArrow"]);
    assert!(content_of(&trip.bytes()).contains("draw:marker-end=\""), "the end of a number is drawn");
}

/// A size that is the theme's beside a line end of a number: the file draws the marker at the middle size, and the size stays the theme's.
#[test]
fn a_size_of_the_theme_beside_a_line_end_of_a_number_is_saved() {
    let own = cells(&[("BeginArrow", 4.0, ""), ("EndArrow", 4.0, "")]) + &themed("BeginArrowSize") + &themed("EndArrowSize");
    let trip = saved_and_the_same(&drawing(&rectangle(&own)), &["BeginArrowSize", "EndArrowSize"]);
    assert!(content_of(&trip.bytes()).contains("draw:marker-start=\""), "the ends are drawn");
}

/// The cells of a line from the point `from` to the point `to`, with its ends of the theme.
fn themed_line(from: (f64, f64), to: (f64, f64), more: &str) -> String {
    let (w, x, y) = (to.0 - from.0, f64::midpoint(from.0, to.0), f64::midpoint(from.1, to.1));
    cells(&[
        ("BeginX", from.0, ""),
        ("BeginY", from.1, ""),
        ("EndX", to.0, ""),
        ("EndY", to.1, ""),
        ("PinX", x, "(BeginX+EndX)/2"),
        ("PinY", y, "(BeginY+EndY)/2"),
        ("Width", w, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", 0.0, ""),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
        ("Angle", 0.0, "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ]) + more
        + &themed("BeginArrow")
        + &themed("EndArrow")
        + &themed("BeginArrowSize")
        + &themed("EndArrowSize")
}

/// The drawing of `shapes` and `connects` on one page, under a theme when `themed_drawing`.
fn page_of(shapes: &str, connects: &str, themed_drawing: bool) -> Vec<u8> {
    let builder = VsdxBuilder::new().styles(&root_style("")).page(page("", shapes).connects(connects));
    if themed_drawing { builder.theme(ThemeXml::default().xml().as_bytes()).build() } else { builder.build() }
}

/// A line whose two ends and their sizes are the theme's, in a drawing with a theme and in one without: it is saved, and saved again after a move, and its sizes ask the theme still.
#[test]
fn a_line_whose_ends_are_the_themes_is_saved() {
    let shape = format!(
        r#"<Shape ID="1" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{STROKE}</Shape>"#,
        themed_line((1.0, 5.0), (4.0, 5.0), "")
    );
    for themed_drawing in [true, false] {
        let trip = Trip::of(&page_of(&shape, "", themed_drawing));
        asks_the_theme(&trip.before, &trip.after(), &[0], &["BeginArrowSize", "EndArrowSize"]);
        asks_the_theme(&trip.before, &moved_and_saved(&trip, 1), &[0], &["BeginArrowSize", "EndArrowSize"]);
    }
}

/// A connector glued to two boxes whose ends are the theme's, in a drawing with a theme and in one without: it is saved, and saved again after a move.
#[test]
fn a_connector_whose_ends_are_the_themes_is_saved() {
    let boxed = |id: u32, x: f64| {
        rectangle("").replace(r#"ID="1""#, &format!(r#"ID="{id}""#)).replace(r#"<Cell N="PinX" V="3"/>"#, &format!(r#"<Cell N="PinX" V="{x}"/>"#))
    };
    let connector = format!(
        r#"<Shape ID="3" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{STROKE}</Shape>"#,
        themed_line((3.0, 5.0), (6.0, 5.0), &cells(&[("ObjType", 2.0, "")]))
    );
    let connects = concat!(
        r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="PinX" ToPart="3"/>"#,
        r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>"#
    );
    let shapes = [boxed(1, 3.0), boxed(2, 6.0), connector].concat();
    for themed_drawing in [true, false] {
        let trip = Trip::of(&page_of(&shapes, connects, themed_drawing));
        moved_and_saved(&trip, 3);
    }
}

/// A member of a group whose line ends are the theme's: it is saved, and saved again after a move, and its ends ask the theme still.
#[test]
fn a_member_of_a_group_whose_line_ends_are_the_themes_is_saved() {
    let own = ["BeginArrow", "EndArrow", "BeginArrowSize", "EndArrowSize"].map(themed).concat();
    let frame = cells(&[
        ("PinX", 3.0, ""),
        ("PinY", 5.0, ""),
        ("Width", 2.0, ""),
        ("Height", 1.0, ""),
        ("LocPinX", 1.0, "Width*0.5"),
        ("LocPinY", 0.5, "Height*0.5"),
    ]);
    let group =
        format!(r#"<Shape ID="9" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{frame}<Shapes>{}</Shapes></Shape>"#, rectangle(&own));
    for themed_drawing in [true, false] {
        let trip = Trip::of(&page_of(&group, "", themed_drawing));
        asks_the_theme(&trip.before, &trip.after(), &[0, 0], &["BeginArrow", "EndArrow"]);
        asks_the_theme(&trip.before, &moved_and_saved(&trip, 9), &[0, 0], &["BeginArrow", "EndArrow"]);
    }
}
