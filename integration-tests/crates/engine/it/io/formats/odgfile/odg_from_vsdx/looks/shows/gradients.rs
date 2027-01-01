//! The gradients of a drawing in the markup of the file: the ones a shape's own cells do not say whole, which are its fill pattern's, its master's, its style's, and rows that leave a place or a colour out.

use std::f64::consts::{FRAC_PI_2, PI};

use diacraft_doc::Document;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::{Value, json};

use super::super::super::{Trip, cells, drawing, lines, page, root_style, shape};
use super::{pattern, sized};
use crate::run;
use crate::support::odg_build::content_of;

const RED: &str = "ff0000";
const YELLOW: &str = "ffff00";

/// The links of a shape on the root style, which an instance has none of: they would go before its master.
const ON_THE_ROOT: &str = r#" LineStyle="0" FillStyle="0" TextStyle="0""#;

/// A box 2 by 2 with the cells and the sections `more`.
fn filled(more: &str) -> String {
    sized(1, (2.0, 2.0), &format!("{more}{}", lines(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)])))
}

/// The two colours of a fill, red and yellow.
fn colours() -> String {
    format!(r##"<Cell N="FillForegnd" V="#{RED}"/><Cell N="FillBkgnd" V="#{YELLOW}"/>"##)
}

/// The rows of a gradient, each the text of its cells.
fn rows(rows: &[String]) -> String {
    let rows: String = rows.iter().enumerate().map(|(ix, cells)| format!(r#"<Row IX="{ix}">{cells}</Row>"#)).collect();
    format!(r#"<Section N="FillGradient">{rows}</Section>"#)
}

/// The cells of a row of the colour `rgb`, and of the place `at` when it says one.
fn stop(rgb: &str, at: Option<f64>) -> String {
    let place = at.map(|at| format!(r#"<Cell N="GradientStopPosition" V="{at}"/>"#)).unwrap_or_default();
    format!(r##"<Cell N="GradientStopColor" V="#{rgb}"/>{place}"##)
}

/// The cells that turn a gradient on, of the layout `dir` and the angle `angle`.
fn turned_on(dir: f64, angle: f64) -> String {
    cells(&[("FillPattern", 1.0, ""), ("FillGradientEnabled", 1.0, ""), ("FillGradientDir", dir, ""), ("FillGradientAngle", angle, "")])
}

/// The gradient the first style of the content names, `None` for a fill that is none.
fn named(content: &str) -> Option<String> {
    let said = |name: &str| Some(content.split_once(&format!(" {name}=\""))?.1.split('"').next()?.to_owned());
    (said("draw:fill")? == "gradient")
        .then(|| said("draw:fill-gradient-name"))
        .flatten()
        .and_then(|name| Some(name.strip_prefix("DiaCraft_20_gradient_20_")?.to_owned()))
}

/// The content of the file and the drawing it holds after the command is run on it and it is saved, the file put back.
fn after(trip: &Trip, command: &str, params: Value) -> (String, Document) {
    let read = trip.holds_after(command, params.clone());
    let bytes = trip.bytes();
    let mut s = trip.open();
    run(&mut s, command, params);
    run(&mut s, "file.save", json!({}));
    let content = content_of(&trip.bytes());
    trip.dir.write("b.odg", &bytes);
    (content, read)
}

/// **A fill pattern of 25 to 40 is written as the gradient it is**, the one that the same layout, angle and stops of a shape's own rows name, and is the shape's pattern again.
#[test]
fn each_fill_pattern_that_is_a_gradient_is_written_as_one() {
    let table: [(f64, f64, f64); 16] = [
        (25.0, 0.0, 0.0),
        (26.0, 0.0, PI),
        (27.0, 0.0, PI),
        (28.0, 0.0, FRAC_PI_2),
        (29.0, 0.0, FRAC_PI_2),
        (30.0, 0.0, 3.0 * FRAC_PI_2),
        (31.0, 12.0, 0.0),
        (32.0, 11.0, 0.0),
        (33.0, 9.0, 0.0),
        (34.0, 8.0, 0.0),
        (35.0, 10.0, 0.0),
        (36.0, 7.0, 0.0),
        (37.0, 6.0, 0.0),
        (38.0, 2.0, 0.0),
        (39.0, 1.0, 0.0),
        (40.0, 3.0, 0.0),
    ];
    for (number, dir, angle) in table {
        let trip = Trip::of(&drawing(&filled(&format!("{}{}", cells(&[("FillPattern", number, "")]), colours()))));
        let stops = if matches!(number, 26.0 | 29.0) {
            vec![stop(YELLOW, Some(0.0)), stop(RED, Some(0.5)), stop(YELLOW, Some(1.0))]
        } else {
            vec![stop(RED, Some(0.0)), stop(YELLOW, Some(1.0))]
        };
        let same = Trip::of(&drawing(&filled(&format!("{}{}{}", turned_on(dir, angle), colours(), rows(&stops)))));
        let name = named(&content_of(&trip.bytes()));
        assert!(name.is_some(), "{number}: {}", content_of(&trip.bytes()));
        assert_eq!(name, named(&content_of(&same.bytes())), "{number}");
        assert_eq!(pattern(&trip.after(), "FillPattern"), Some(number));
        trip.same();
    }
}

/// The stops as they are drawn: one with no place is at the start, one with no colour is left out, a gradient of no stops is the two colours of the fill, and one of one stop is that colour.
#[test]
fn a_gradient_whose_rows_leave_something_out_is_written_as_it_is_drawn() {
    let (red, yellow) = (stop(RED, None), stop(YELLOW, Some(1.0)));
    let bare = r#"<Cell N="GradientStopPosition" V="0.5"/><Cell N="GradientStopColorTrans" V="0"/>"#.to_owned();
    let (whole, start) = (format!("0_20_0_20_{RED}p0_20_{YELLOW}p1000"), format!("0_20_0_20_{RED}p0_20_{RED}p1000"));
    for (stops, name) in [
        (rows(&[red.clone(), yellow.clone()]), &whole),
        (rows(&[yellow.clone(), red.clone()]), &whole),
        (rows(&[stop(RED, Some(0.0)), yellow, bare.clone(), bare]), &whole),
        (String::new(), &whole),
        (rows(&[red]), &start),
    ] {
        let trip = Trip::of(&drawing(&filled(&format!("{}{}{stops}", turned_on(0.0, FRAC_PI_2), colours()))));
        assert_eq!(named(&content_of(&trip.bytes())).as_ref(), Some(name), "{stops}");
        trip.same();
    }
}

/// The box of `master` 1, on the page with the cells `more`.
fn instance(more: &str) -> String {
    let frame = cells(&[("PinX", 4.0, ""), ("PinY", 5.0, ""), ("Width", 2.0, ""), ("Height", 2.0, ""), ("LocPinX", 1.0, ""), ("LocPinY", 1.0, "")]);
    shape(1, r#"Type="Shape" Master="1""#, &format!("{frame}{more}")).replace(ON_THE_ROOT, "")
}

/// **A gradient of the master or of the style is written for each shape that shows it**, and stays the master's or the style's when the file is read again.
#[test]
fn a_gradient_a_shape_takes_from_its_master_or_style_is_written() {
    let gradient = format!("{}{}{}", turned_on(0.0, 0.5), colours(), rows(&[stop(RED, Some(0.0)), stop(YELLOW, Some(1.0))]));
    let given = Trip::of(&drawing(&filled(&gradient)));
    let name = named(&content_of(&given.bytes()));
    assert!(name.is_some());
    let master = |more: &str| {
        let spec = MasterSpec::new(1, "Box").shapes(&filled(&gradient).replace(r#"ID="1""#, r#"ID="5""#));
        Trip::of(&VsdxBuilder::new().styles(&root_style("")).master(spec).page(page("", &instance(more))).build())
    };
    let of_master = master("");
    // The root style has a fill of its own: the gradient's cells stand in place of it.
    let plain = r##"<Cell N="FillForegnd" V="#ffffff"/><Cell N="FillPattern" V="1"/>"##;
    let of_style = Trip::of(&VsdxBuilder::new().styles(&root_style("").replace(plain, &gradient)).page(page("", &filled(""))).build());
    for trip in [&of_master, &of_style] {
        assert_eq!(named(&content_of(&trip.bytes())), name);
        assert_eq!(pattern(&trip.after(), "FillGradientEnabled"), Some(1.0));
        trip.same();
        // The angle is the box's: the gradient follows a new size.
        let wide = json!({ "id": 1, "x": 4.0, "y": 5.0, "width": 4.0, "height": 1.0 });
        let (resized, _) = after(trip, "shape.resize", wide.clone());
        assert!(named(&resized).is_some() && named(&resized) != name, "{resized}");
        assert_eq!(named(&resized), named(&after(&given, "shape.resize", wide).0));
    }
    // A shape that turns its master's off is one colour.
    let off = master(&cells(&[("FillGradientEnabled", 0.0, "")]));
    assert_eq!(named(&content_of(&off.bytes())), None);
    off.same();
}

/// **An edit of a pattern's gradient changes the file's**: another colour, another pattern, a plain fill, none, and a plain fill that becomes one.
#[test]
fn an_edit_of_a_fill_pattern_changes_the_gradient_of_the_file() {
    let of = |number: f64| Trip::of(&drawing(&filled(&format!("{}{}", cells(&[("FillPattern", number, "")]), colours()))));
    let set = |cell: &str, value: &str| json!({ "id": 1, "page": 1, "cell": cell, "formula": value });
    let trip = of(28.0);
    let blue = after(&trip, "sheet.set_cell", set("FillForegnd", "RGB(18,52,86)"));
    assert_eq!(named(&blue.0), Some(format!("0_20_0_20_123456p0_20_{YELLOW}p1000")));
    assert_eq!(pattern(&blue.1, "FillPattern"), Some(28.0));
    let other = after(&trip, "sheet.set_cell", set("FillPattern", "25"));
    assert_eq!(named(&other.0), Some(format!("0_20_900_20_{RED}p0_20_{YELLOW}p1000")));
    for (plain, kind) in [("1", "solid"), ("0", "none")] {
        let said = after(&trip, "sheet.set_cell", set("FillPattern", plain));
        assert!(said.0.contains(&format!(r#"draw:fill="{kind}""#)) && named(&said.0).is_none(), "{plain}: {}", said.0);
    }
    let made = after(&of(1.0), "sheet.set_cell", set("FillPattern", "28"));
    assert_eq!(named(&made.0), Some(format!("0_20_0_20_{RED}p0_20_{YELLOW}p1000")));
    // An edit of something else leaves the gradient as it is.
    let line = after(&trip, "sheet.set_cell", set("LineWeight", "0.05"));
    assert_eq!(named(&line.0), named(&content_of(&trip.bytes())));
}

/// **A fill another program gave the shape stands**: the pattern and the master's gradient that DiaCraft's data says are taken out.
#[test]
fn a_plain_fill_of_another_program_takes_the_gradient_off() {
    let of_pattern = Trip::of(&drawing(&filled(&format!("{}{}", cells(&[("FillPattern", 28.0, "")]), colours()))));
    let content = content_of(&of_pattern.bytes());
    let name = format!(r#" draw:fill-gradient-name="DiaCraft_20_gradient_20_{}""#, named(&content).unwrap());
    let plain = content.replace(&name, "").replace(r#"draw:fill="gradient""#, r#"draw:fill="solid""#);
    assert_ne!(plain, content);
    let read = of_pattern.with_part("content.xml", plain);
    assert_eq!(pattern(&read, "FillPattern"), Some(1.0));
    assert_eq!(pattern(&read, "FillGradientEnabled").unwrap_or(0.0), 0.0);
}

/// The outlines of the one-dimensional shapes here, 2 inches long: a line, a connector that a router draws, and a bar that fills, each with its route cells.
fn along_a_line() -> [(&'static str, String, String); 3] {
    let line = lines(&[(0.0, 0.25), (2.0, 0.25)]);
    let route = cells(&[("ShapeRouteStyle", 1.0, ""), ("ConLineRouteExt", 1.0, "")]);
    let bar = lines(&[(0.0, 0.0), (2.0, 0.0), (2.0, 0.5), (0.0, 0.5), (0.0, 0.0)]);
    [("a line", String::new(), line.clone()), ("a connector", route, line), ("a bar", String::new(), bar)]
}

/// The drawing of a one-dimensional shape that says nothing of its fill, on a master that says `of_master`.
fn on_a_master(route: &str, outline: &str, of_master: &str) -> Vec<u8> {
    let frame = cells(&[
        ("PinX", 5.0, ""),
        ("PinY", 6.0, ""),
        ("Width", 2.0, ""),
        ("Height", 0.5, ""),
        ("LocPinX", 1.0, ""),
        ("LocPinY", 0.25, ""),
        ("BeginX", 4.0, ""),
        ("BeginY", 6.0, ""),
        ("EndX", 6.0, ""),
        ("EndY", 6.0, ""),
    ]);
    let master = MasterSpec::new(1, "Link").shapes(&shape(6, r#"Type="Shape""#, &format!("{frame}{route}{of_master}{outline}")));
    let instance = shape(1, r#"Type="Shape" Master="1""#, &format!("{frame}{outline}")).replace(ON_THE_ROOT, "");
    VsdxBuilder::new().styles(&root_style("")).master(master).page(page("", &instance)).build()
}

/// The drawing of a box that says nothing of its fill, on a master that says `of_master`.
fn boxed(of_master: &str) -> Vec<u8> {
    let spec = MasterSpec::new(1, "Box").shapes(&filled(of_master).replace(r#"ID="1""#, r#"ID="5""#));
    VsdxBuilder::new().styles(&root_style("")).master(spec).page(page("", &instance(""))).build()
}

/// **A line, a connector and a bar whose master turns the gradient off**, by a formula or by a plain 0, are saved, in a new file and into it again, and take the switch from the master as before. So
/// is a box, and a shape whose master has no fill.
#[test]
fn a_gradient_that_a_master_turns_off_stays_off() {
    let off = |formula: &str| cells(&[("FillGradientEnabled", 0.0, formula)]);
    let stops = rows(&[stop(RED, Some(0.0)), stop(YELLOW, Some(1.0))]);
    let of_rows = format!("{}{}{}{stops}", cells(&[("FillPattern", 1.0, ""), ("FillGradientDir", 0.0, "")]), off("GUARD(FALSE)"), colours());
    let no_fill = format!("{}{}", cells(&[("FillPattern", 0.0, "")]), off("GUARD(FALSE)"));
    for of_master in [off("GUARD(FALSE)"), off(""), of_rows, no_fill] {
        let along = along_a_line().map(|(what, route, outline)| (what, on_a_master(&route, &outline, &of_master)));
        for (what, drawing) in along.into_iter().chain([("a box", boxed(&of_master))]) {
            let trip = Trip::try_of(&drawing).unwrap_or_else(|words| panic!("{what} of {of_master}: {words}"));
            assert_eq!(named(&content_of(&trip.bytes())), None, "{what} of {of_master}");
            assert_eq!(pattern(&trip.after(), "FillGradientEnabled"), Some(0.0), "{what} of {of_master}");
            trip.same();
        }
    }
}

/// **A gradient of the master gives way too to a fill of another program**, for a bar and for a box, whether its rows or its pattern make it.
#[test]
fn a_plain_fill_of_another_program_takes_the_masters_gradient_off() {
    let of_rows = format!("{}{}{}", turned_on(0.0, 0.5), colours(), rows(&[stop(RED, Some(0.0)), stop(YELLOW, Some(1.0))]));
    let of_pattern = |formula: &str| format!("{}{}", cells(&[("FillPattern", 28.0, formula)]), colours());
    let [_, _, (_, route, outline)] = along_a_line();
    for of_master in [of_rows, of_pattern(""), of_pattern("GUARD(28)")] {
        for (what, drawing) in [("a bar", on_a_master(&route, &outline, &of_master)), ("a box", boxed(&of_master))] {
            let trip = Trip::of(&drawing);
            let content = content_of(&trip.bytes());
            let name = format!(r#" draw:fill-gradient-name="DiaCraft_20_gradient_20_{}""#, named(&content).unwrap_or_else(|| panic!("{content}")));
            trip.same();
            let read = trip.with_part("content.xml", content.replace(&name, "").replace(r#"draw:fill="gradient""#, r#"draw:fill="solid""#));
            assert_eq!(pattern(&read, "FillPattern"), Some(1.0), "{what} of {of_master}");
            assert_eq!(pattern(&read, "FillGradientEnabled").unwrap_or(0.0), 0.0, "{what} of {of_master}");
        }
    }
}
