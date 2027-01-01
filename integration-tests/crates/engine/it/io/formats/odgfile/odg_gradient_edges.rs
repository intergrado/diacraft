//! A radial gradient from the middle of an edge in an `.odg`: direction 4 starts at the middle of the top
//! edge and 5 at the middle of the bottom edge. The number in a definition's name says where its markup paints (`4` the bottom edge, `100%`;
//! `5` the top edge, `0%`), as the files of 0.3.0 have it. A file of 0.3.0 holds the number a second time in DiaCraft's data, which wins over
//! the markup; with the data taken off, the markup is read.

use diacraft_engine::Session;
use diacraft_render::View;
use serde_json::{Value, json};

use crate::formatting::shape_cells::format::{local, number, px, render};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, rect_on};

/// The definition a file of 0.3.0 holds for a black to white gradient of its number 4: at `100%`, the bottom edge.
const OLD_NAME: &str = "DiaCraft_20_gradient_20_4_20_0_20_000000p0_20_ffffffp1000";

const OLD_DEFINITION: &str = r##"<draw:gradient draw:name="DiaCraft_20_gradient_20_4_20_0_20_000000p0_20_ffffffp1000" draw:display-name="DiaCraft gradient 4 0 000000p0 ffffffp1000" draw:style="radial" draw:cx="50%" draw:cy="100%" draw:start-color="#a1a1a1" draw:end-color="#000000" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="0deg" draw:border="0%"/>"##;

/// The data a file of 0.3.0 holds for that shape: its cell and the two stops.
const OLD_DATA: &str = r##" xmlns:diacraft="urn:app.diacraft:extension" diacraft:version="1" diacraft:id="1" diacraft:cells="&lt;Sheet>&lt;Cell N=&quot;FillGradientDir&quot; V=&quot;4&quot;/>&lt;/Sheet>" diacraft:s-FillGradient="&lt;Sheet>&lt;Section N=&quot;FillGradient&quot;>&lt;Row IX=&quot;0&quot;>&lt;Cell N=&quot;GradientStopColor&quot; V=&quot;#000000&quot; F=&quot;RGB(0,0,0)&quot;/>&lt;Cell N=&quot;GradientStopColorTrans&quot; V=&quot;0&quot;/>&lt;Cell N=&quot;GradientStopPosition&quot; V=&quot;0&quot;/>&lt;/Row>&lt;Row IX=&quot;1&quot;>&lt;Cell N=&quot;GradientStopColor&quot; V=&quot;#ffffff&quot; F=&quot;RGB(255,255,255)&quot;/>&lt;Cell N=&quot;GradientStopColorTrans&quot; V=&quot;0&quot;/>&lt;Cell N=&quot;GradientStopPosition&quot; V=&quot;1&quot;/>&lt;/Row>&lt;/Section>&lt;/Sheet>""##;

/// The boxes of the composed file, in centimetres from the page's top left: each 4 by 2.
const FIRST: (f64, f64, f64, f64) = (2.0, 2.0, 4.0, 2.0);
const SECOND: (f64, f64, f64, f64) = (8.0, 2.0, 4.0, 2.0);

/// A drawing as 0.3.0 wrote it: a box `s0` on the definition, with DiaCraft's data when `data`, and a solid box `other`.
fn old_file(data: bool) -> Drawing {
    let data = if data { OLD_DATA } else { "" };
    let mut d = Drawing::new().common(OLD_DEFINITION);
    d.auto.push_str(&format!(
        r#"<style:style style:name="f0" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="gradient" draw:fill-gradient-name="{OLD_NAME}"{data}/></style:style>"#
    ));
    d.page(&(rect_on("f0", "s0", FIRST, "") + &rect_on("gr2", "other", SECOND, "")))
}

/// The grey at (`x`, `y`) centimetres from the top left of the A4 page.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the picture's dimensions are small and the places are inside the page"
)]
fn grey(s: &Session, x: f64, y: f64) -> u8 {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let view = View::fit_page(doc, page, 96.0).unwrap();
    let pic = crate::support::untimed::renderer().render(doc, page, &view);
    let (w, h) = (pic.width as usize, pic.height as usize);
    let at = (((y / 29.7) * h as f64) as usize * w + ((x / 21.0) * w as f64) as usize) * 4;
    pic.rgba_premul[at]
}

/// Whether the box at `frame` starts black at its `top` edge (white end at the other), or at its bottom edge.
fn starts(s: &Session, (x, y, w, h): (f64, f64, f64, f64), top: bool) -> bool {
    let (upper, lower) = (grey(s, x + w / 2.0, y + 0.1 * h), grey(s, x + w / 2.0, y + 0.9 * h));
    let (near, far) = if top { (upper, lower) } else { (lower, upper) };
    near < 80 && far > 130
}

fn direction_of(s: &Session, name: &str) -> f64 {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|x| x.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"));
    number(shape.sheet.cell("FillGradientDir").unwrap_or_else(|| panic!("no FillGradientDir on {name}")))
}

/// The text of a part of the package at `path`.
fn part_of(path: &str, name: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_odg::package::Package::read(&bytes, &diacraft_odg::Limits::default()).unwrap();
    String::from_utf8_lossy(package.part(name).unwrap()).into_owned()
}

/// The definitions of `styles.xml`, each as the text of its opening tag.
fn definitions(path: &str) -> Vec<String> {
    part_of(path, "styles.xml")
        .split("<draw:gradient ")
        .skip(1)
        .map(|rest| rest.split('>').next().unwrap_or_default().trim_end_matches('/').to_owned())
        .collect()
}

/// The `draw:cy` of the definition whose name says the number `n`.
fn centre_of_number(path: &str, n: u8) -> Vec<String> {
    let name = format!("DiaCraft_20_gradient_20_{n}_20_");
    definitions(path)
        .iter()
        .filter(|d| d.contains(&format!("draw:name=\"{name}")))
        .map(|d| d.split("draw:cy=\"").nth(1).and_then(|c| c.split('"').next()).unwrap_or_default().to_owned())
        .collect()
}

/// The style of `content.xml` called `name`, as its text.
fn style_text(path: &str, name: &str) -> String {
    let content = part_of(path, "content.xml");
    let start = content.find(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}"));
    let end = content[start..].find("</style:style>").unwrap() + "</style:style>".len();
    content[start..start + end].to_owned()
}

fn black_to_white() -> Value {
    json!([{"position": 0, "color": "#000000"}, {"position": 1, "color": "#FFFFFF"}])
}

#[test]
fn a_file_of_0_3_0_with_the_data_reads_4_and_starts_at_the_top_and_a_save_with_no_edit_keeps_its_bytes() {
    let dir = Dir::new();
    let bytes = old_file(true).bytes();
    let mut s = open_bytes_in(&dir, "old.odg", &bytes);
    assert_eq!(direction_of(&s, "s0"), 4.0);
    assert!(starts(&s, FIRST, true), "4 starts at the top edge");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("old.odg") == bytes, "a save with no edit writes the same bytes");
}

#[test]
fn an_edit_of_another_shape_leaves_the_old_style_and_definition_and_an_edit_of_the_gradient_writes_the_top_edge() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "old.odg", &old_file(true).bytes());
    let other = id_of(s.document().unwrap(), 0, "other");
    run(&mut s, "shape.move", json!({"ids": [other], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    let path = dir.path("old.odg");
    assert!(style_text(&path, "f0").contains(OLD_NAME), "the style still names the definition");
    assert!(definitions(&path).iter().any(|d| d.contains(OLD_NAME) && d.contains("draw:cy=\"100%\"")), "{:?}", definitions(&path));

    let first = id_of(s.document().unwrap(), 0, "s0");
    let stops = json!([{"position": 0, "color": "#000000"}, {"position": 0.5, "color": "#808080"}, {"position": 1, "color": "#FFFFFF"}]);
    run(&mut s, "shape.gradient", json!({"ids": [first], "stops": stops}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(centre_of_number(&path, 5), ["0%"], "the edited gradient is written at the top edge: {:?}", definitions(&path));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(direction_of(&back, "s0"), 4.0);
    assert!(starts(&back, FIRST, true), "and it starts at the top edge");
}

#[test]
fn a_file_of_0_3_0_without_the_data_is_read_by_its_markup_and_5_starts_at_the_bottom() {
    let dir = Dir::new();
    let s = open_bytes_in(&dir, "bare.odg", &old_file(false).bytes());
    assert_eq!(direction_of(&s, "s0"), 5.0);
    assert!(starts(&s, FIRST, false), "the picture starts at the bottom edge");
}

#[test]
fn a_new_gradient_of_4_beside_the_old_one_takes_a_definition_of_its_own_and_both_come_back_with_4() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "old.odg", &old_file(true).bytes());
    let other = id_of(s.document().unwrap(), 0, "other");
    run(&mut s, "shape.gradient", json!({"ids": [other], "direction": 4, "stops": black_to_white()}));
    run(&mut s, "file.save", json!({}));
    let path = dir.path("old.odg");
    assert_eq!(centre_of_number(&path, 4), ["100%"], "the old definition stays: {:?}", definitions(&path));
    assert_eq!(centre_of_number(&path, 5), ["0%"], "the new one is at the top edge: {:?}", definitions(&path));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    for (name, frame) in [("s0", FIRST), ("other", SECOND)] {
        assert_eq!(direction_of(&back, name), 4.0, "{name}");
        assert!(starts(&back, frame, true), "{name} starts at the top edge");
    }
}

/// The grey a little inside the middle of the top edge and of the bottom edge of the 2 by 1 inch box about (4, 4.5) of the landscape page.
fn box_edges(s: &Session) -> (u8, u8) {
    let r = render(s);
    (px(&r, 4.0, 4.95)[0], px(&r, 4.0, 4.05)[0])
}

#[test]
fn a_shape_of_4_is_saved_at_the_top_edge_and_one_of_5_at_the_bottom_edge_and_each_comes_back_as_it_was() {
    // The number in the name is the one a file of 0.3.0 has for the same markup: 5 at `0%` and 4 at `100%`.
    for (cell, named, cy) in [(4_u8, 5_u8, "0%"), (5, 4, "100%")] {
        let mut s = crate::blank_session();
        let id = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.5}))["id"].as_u64().unwrap();
        run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": 3.0, "y": 4.0, "width": 2.0, "height": 1.0}));
        run(&mut s, "shape.gradient", json!({"ids": [id], "direction": cell, "stops": black_to_white()}));
        let id = u32::try_from(id).unwrap();
        let (top, bottom) = box_edges(&s);
        assert_eq!(top < bottom, cell == 4, "{cell}: the top edge {top}, the bottom edge {bottom}");
        let want = render(&s).rgba_premul;

        let dir = Dir::new();
        let path = dir.path("new.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let written = definitions(&path);
        assert_eq!(written.len(), 1, "{cell}: {written:?}");
        assert!(written[0].contains(&format!("draw:name=\"DiaCraft_20_gradient_20_{named}_20_")), "{cell}: {written:?}");
        assert!(written[0].contains(&format!("draw:cy=\"{cy}\"")), "{cell}: {written:?}");

        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!(number(&local(back.document().unwrap(), id, "FillGradientDir").unwrap()), f64::from(cell));
        let got = render(&back).rgba_premul;
        let worst = want.iter().zip(&got).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or_default();
        assert!(worst < 3, "{cell}: the pictures differ by up to {worst}");
    }
}
