//! A cropped picture through the session: `file.open` of a drawing with `fo:clip`, `file.save_as` to `.vsdx` and back, and a resize
//! after the open.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::pictures::pictures::real_png;
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, content_of, id_of};

/// The box of the picture of 96 by 48 pixels cut by `rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)`, as shares of the frame: width, left edge, height, lower edge.
const BOX: [(&str, &str, f64); 4] =
    [("ImgWidth", "Width", 1.459770), ("ImgOffsetX", "Width", -0.172414), ("ImgHeight", "Height", 1.309278), ("ImgOffsetY", "Height", -0.206186)];

/// A drawing whose one picture, `Pic`, is cut on each side, in a frame 8 by 4 cm.
fn drawing() -> Vec<u8> {
    let mut d = Drawing::new().file("Pictures/p.png", &real_png(96, 48));
    d.auto.push_str(
        r#"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" fo:clip="rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)"/></style:style>"#,
    );
    d.page(
        r#"<draw:frame draw:style-name="gr9" draw:layer="layout" draw:name="Pic" svg:x="2cm" svg:y="2cm" svg:width="8cm" svg:height="4cm"><draw:image xlink:href="Pictures/p.png" xlink:type="simple"/></draw:frame>"#,
    )
    .bytes()
}

/// The four cells of the shape `Pic` are the shares of its frame, as formulas.
#[track_caller]
fn assert_cropped(s: &Session, what: &str) {
    let doc = s.document().unwrap();
    let id = id_of(doc, 0, "Pic");
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    for (name, of, share) in BOX {
        let value = number(name).unwrap_or_else(|| panic!("{what}: no {name}"));
        assert!((value - number(of).unwrap() * share).abs() < 1e-5, "{what}: {name} is {value}");
        assert_eq!(shape.sheet.cell(name).and_then(|c| c.formula.text()), Some(format!("{of}*{share}").as_str()), "{what}: {name}");
    }
}

/// The four lengths of the one `fo:clip` in the drawing's content, in centimeters.
#[track_caller]
fn clip_in_cm(content: &str) -> [f64; 4] {
    let from = content.find("fo:clip=\"rect(").unwrap_or_else(|| panic!("no fo:clip: {content}")) + "fo:clip=\"rect(".len();
    let said = &content[from..from + content[from..].find(')').unwrap()];
    let lengths: Vec<f64> = said
        .split(", ")
        .map(|length| {
            let (number, to_cm) = [("cm", 1.0), ("mm", 0.1), ("in", 2.54), ("pt", 2.54 / 72.0)]
                .iter()
                .find_map(|(unit, factor)| length.strip_suffix(unit).map(|n| (n, *factor)))
                .unwrap_or_else(|| panic!("{said}"));
            number.parse::<f64>().unwrap() * to_cm
        })
        .collect();
    lengths.try_into().unwrap_or_else(|_| panic!("{said}"))
}

#[track_caller]
fn assert_clip(content: &str) {
    for (got, wanted) in clip_in_cm(content).into_iter().zip([0.1, 0.5, 0.2, 0.3]) {
        assert!((got - wanted).abs() < 0.001, "{got} is not {wanted}: {content}");
    }
}

#[test]
fn a_cropped_picture_keeps_its_crop_through_a_vsdx_and_back() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing());
    let mut s = opened(&dir.path("a.odg"));
    assert_cropped(&s, "opened");
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.vsdx") }));
    let mut vsdx = opened(&dir.path("b.vsdx"));
    assert_cropped(&vsdx, "from the .vsdx");
    run(&mut vsdx, "file.save_as", json!({ "path": dir.path("c.odg") }));
    let content = content_of(&dir.read("c.odg"));
    assert_clip(&content);
    for name in ["ImgWidth", "ImgOffsetX", "ImgHeight", "ImgOffsetY"] {
        assert!(!content.contains(name), "the attribute says the box: {name}: {content}");
    }
    assert_cropped(&opened(&dir.path("c.odg")), "from the .odg");
}

#[test]
fn a_picture_resized_after_the_open_keeps_its_crop() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing());
    let mut s = opened(&dir.path("a.odg"));
    let id = id_of(s.document().unwrap(), 0, "Pic");
    run(&mut s, "shape.resize", json!({ "id": id, "x": 1.0, "y": 1.0, "width": 16.0 / 2.54, "height": 4.0 / 2.54 }));
    assert_cropped(&s, "resized");
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:width="16cm""#), "{content}");
    assert_clip(&content);
    assert_cropped(&opened(&dir.path("a.odg")), "read again");
}
