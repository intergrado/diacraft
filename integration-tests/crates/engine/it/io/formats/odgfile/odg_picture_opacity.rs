//! A see-through picture of an `.odg`: `Transparency` typed on a picture's sheet is saved as the frame's `draw:image-opacity`, and the file opened again holds it.

use diacraft_engine::Session;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, part_of};

const PNG: [u8; 9] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 7];

#[test]
fn a_transparency_set_on_a_picture_is_saved_as_the_frames_image_opacity() {
    let page = r#"<draw:frame draw:name="p" svg:x="2cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><draw:image xlink:href="Pictures/p0.png"/></draw:frame>"#;
    let drawing = Drawing::new().page(page).file("Pictures/p0.png", &PNG);
    let dir = Dir::new();
    let path = dir.write("a.odg", &drawing.bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    run(&mut s, "sheet.set_cell", json!({ "page": 0, "id": 1, "cell": "Transparency", "formula": "25%" }));
    let typed = run(&mut s, "sheet.cell", json!({ "page": 0, "id": 1, "cell": "Transparency" }));
    run(&mut s, "file.save", json!({}));
    let content = part_of(&dir.read("a.odg"), "content.xml");
    assert!(content.contains(r#"draw:image-opacity="75%""#), "{content}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let cell = run(&mut back, "sheet.cell", json!({ "page": 0, "id": 1, "cell": "Transparency" }));
    assert!(typed["shown"].as_str().is_some_and(|shown| shown.starts_with("25")), "{typed}");
    assert_eq!((&cell["shown"], &cell["formula"]), (&typed["shown"], &typed["formula"]), "{cell}");
}
