//! A lane of which another program wrote some cells as inherited (`F="Inh"`): the open leaves it an instance of its master, so that it keeps what the master says, and a save writes those cells as they
//! were.

use diacraft_doc::FormulaSlot;
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package, PackageWriter};
use serde_json::{Value as Json, json};

use super::masters::file;
use super::{flowchart, picture, reopened, save_as};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::odg_build::Dir;

/// The page's part in a saved package.
const PAGE: &str = "pages/page1.xml";

/// A new flowchart of two lanes saved as `lanes.vsdx`: its folder, the path, the drawing it was saved from, and the two lanes.
fn saved() -> (Dir, String, Session, [u32; 2]) {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    let (mut s, parts) = flowchart("us", "horizontal");
    save_as(&mut s, &path);
    (dir, path, s, [parts[3], parts[4]])
}

/// Writes the file at `path` again with the element of the shape `id` of its page, up to its members, as `change` makes it.
fn rewrite_shape(path: &str, id: u32, change: impl Fn(&str) -> String) {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let mut zip = PackageWriter::new(package.content_types_bytes()).unwrap();
    for name in package.parts() {
        let mut part = package.part(name).unwrap().to_vec();
        if name.ends_with(PAGE) {
            let text = String::from_utf8(part).unwrap();
            let start = text.find(&format!("<Shape ID=\"{id}\" ")).unwrap();
            let end = start + text[start..].find("<Shapes>").unwrap();
            part = format!("{}{}{}", &text[..start], change(&text[start..end]), &text[end..]).into_bytes();
        }
        zip.add_with(name, &part, Some(false)).unwrap();
    }
    std::fs::write(path, zip.finish().unwrap()).unwrap();
}

/// The element of a shape with its cell `name` written `F="Inh"`, with the value it has when `keep`.
fn inherit(shape: &str, name: &str, keep: bool) -> String {
    let start = shape.find(&format!("<Cell N=\"{name}\" ")).unwrap();
    let end = start + shape[start..].find("/>").unwrap() + "/>".len();
    let held = shape[start..end].split_once(" V=\"").and_then(|(_, rest)| rest.split_once('"')).filter(|_| keep);
    let value = held.map_or_else(String::new, |(value, _)| format!(" V=\"{value}\""));
    format!("{}<Cell N=\"{name}\"{value} F=\"Inh\"/>{}", &shape[..start], &shape[end..])
}

/// Writes the cells `names` of the shape `id` in the file as another program may: `F="Inh"`, with their values when `keep`.
fn inherit_cells(path: &str, id: u32, names: &[&str], keep: bool) {
    rewrite_shape(path, id, |shape| names.iter().fold(shape.to_owned(), |shape, name| inherit(&shape, name, keep)));
}

/// Every part of the package at `path`, by its name. A save writes the container anew, so it is the parts that stay.
fn parts_of(path: &str) -> Vec<(String, Vec<u8>)> {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// The formula and the value of a cell of the shape, as the ShapeSheet shows them.
fn cell(s: &mut Session, id: u32, name: &str) -> (Json, Json) {
    let out = run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": name}));
    (out["formula"].clone(), out["value"].clone())
}

fn number(s: &mut Session, id: u32, name: &str) -> f64 {
    cell(s, id, name).1.as_f64().unwrap()
}

#[test]
fn a_lane_with_cells_inherited_and_no_value_keeps_its_masters_formula_and_value() {
    let (_dir, path, mut made, [lane, _]) = saved();
    let names = ["FillForegnd", "LineWeight", "TxtAngle"];
    let was = names.map(|name| cell(&mut made, lane, name));
    inherit_cells(&path, lane, &names, false);
    let mut back = reopened(&path);
    for (name, was) in names.into_iter().zip(was) {
        assert_eq!(cell(&mut back, lane, name), was, "{name}");
    }
}

#[test]
fn a_lane_with_its_fill_inherited_has_the_masters_formula_and_takes_a_theme() {
    let (_dir, path, mut made, [lane, other]) = saved();
    let was = cell(&mut made, lane, "FillForegnd");
    inherit_cells(&path, lane, &["FillForegnd"], true);
    let mut back = reopened(&path);
    assert_eq!(cell(&mut back, lane, "FillForegnd"), was);
    run(&mut back, "theme.apply", json!({"theme": "tidepool", "page": 1}));
    let themed = cell(&mut back, other, "FillForegnd");
    assert_ne!(themed.1, was.1, "the theme changes the fill of a lane");
    assert_eq!(cell(&mut back, lane, "FillForegnd"), themed);
}

#[test]
fn a_lane_with_its_titles_box_inherited_keeps_the_title_in_the_middle_when_it_is_made_thicker() {
    let (_dir, path, _made, [lane, _]) = saved();
    inherit_cells(&path, lane, &["TxtWidth", "TxtPinY"], true);
    let mut back = reopened(&path);
    run(&mut back, "swimlane.resize", json!({"id": lane, "size": 3}));
    assert!((number(&mut back, lane, "TxtWidth") - 3.0).abs() < 1e-6, "{:?}", cell(&mut back, lane, "TxtWidth"));
    assert!((number(&mut back, lane, "TxtPinY") - 1.5).abs() < 1e-6, "{:?}", cell(&mut back, lane, "TxtPinY"));
}

#[test]
fn a_lane_with_its_pin_inherited_keeps_the_masters_formulas() {
    let (_dir, path, mut made, [lane, _]) = saved();
    let names = ["LocPinX", "LocPinY"];
    let was = names.map(|name| cell(&mut made, lane, name));
    inherit_cells(&path, lane, &names, true);
    let mut back = reopened(&path);
    for (name, was) in names.into_iter().zip(was) {
        assert_eq!(cell(&mut back, lane, name), was, "{name}");
    }
}

#[test]
fn a_lane_with_a_row_of_no_type_keeps_the_type_of_its_masters_row_and_its_outline() {
    let (dir, path, mut made, [lane, _]) = saved();
    let was = picture(&mut made, &dir);
    rewrite_shape(&path, lane, |shape| {
        let typed = "<Row T=\"LineTo\" IX=\"3\">";
        assert!(shape.contains(typed), "{shape}");
        shape.replace(typed, "<Row IX=\"3\">")
    });
    let mut back = reopened(&path);
    assert!(picture(&mut back, &dir) == was, "the lane shows what it showed");
}

/// A save writes the cells as the file had them, with the master beside them, and the drawing that is opened again shows what the master says.
#[test]
fn a_save_keeps_the_cells_inherited_and_the_master_and_the_drawing_opens_the_same() {
    let (dir, path, mut made, [lane, _]) = saved();
    let names = ["FillForegnd", "LineWeight", "TxtAngle"];
    let was = names.map(|name| cell(&mut made, lane, name));
    inherit_cells(&path, lane, &names, false);
    let written = parts_of(&path);
    let mut back = reopened(&path);
    run(&mut back, "file.save", json!({}));
    assert!(parts_of(&path) == written, "a save with no edit writes every part as the file had it");
    run(&mut back, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 2.0}));
    run(&mut back, "file.save", json!({}));
    let held = file(&path);
    let shape = held.page(1).unwrap().shapes.iter().find(|shape| shape.id == lane).unwrap();
    assert!(shape.master.is_some_and(|id| held.master(id).is_some()), "the lane is an instance of a master that the file holds");
    for name in names {
        assert_eq!(shape.sheet.cell(name).unwrap().formula, FormulaSlot::Inherit, "{name}");
    }
    let mut again = reopened(&path);
    for (name, was) in names.into_iter().zip(was) {
        assert_eq!(cell(&mut again, lane, name), was, "{name}");
    }
    assert!(picture(&mut again, &dir) == picture(&mut back, &dir), "the drawing is the same");
}

/// What DiaCraft writes has every cell its parts need, so an edit of the lanes' look leaves no master in the drawing that is opened.
#[test]
fn a_drawing_of_ours_with_a_theme_a_format_a_style_and_a_turned_label_opens_with_no_master() {
    let dir = Dir::new();
    for orientation in ["horizontal", "vertical"] {
        let (mut s, parts) = flowchart("us", orientation);
        let [first, second] = [parts[3], parts[4]];
        run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": 1}));
        run(&mut s, "shape.quick_style", json!({"ids": [first], "row": 2, "column": 3}));
        run(&mut s, "shape.format", json!({"ids": [second], "fill": "#ff0000", "weight": 0.03}));
        run(&mut s, "swimlane.style", json!({"id": parts[0], "style": "side-fill-2"}));
        run(&mut s, "swimlane.rotate_label", json!({"ids": [first]}));
        let path = dir.path(&format!("{orientation}.vsdx"));
        save_as(&mut s, &path);
        let held_none = |session: &Session| {
            let d = doc(session);
            d.masters.is_empty() && d.page(1).unwrap().shapes.iter().all(|shape| shape.master.is_none())
        };
        let mut back = reopened(&path);
        assert!(held_none(&back), "{orientation}: opened");
        run(&mut back, "theme.apply", json!({"theme": "fernwood", "page": 1}));
        run(&mut back, "file.save", json!({}));
        assert!(held_none(&reopened(&path)), "{orientation}: themed again, saved and opened");
    }
}
