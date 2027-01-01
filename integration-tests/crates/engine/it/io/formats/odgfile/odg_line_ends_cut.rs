//! **The ends of a line of an OpenDocument drawing cut it along its whole path**, over corners and pieces, and a line shorter than its ends is not drawn at all, as the program that wrote the
//! drawing does. The same lines in another drawing are cut on their last part alone. Both are read from a file.

use diacraft_doc::LineMeasure;
use diacraft_engine::Session;
use diacraft_render::{Renderer, View};
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, P1, open_bytes_in};

const PPI: f64 = 200.0;

const MARKER: &str = r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="m10 0-10 30h20z"/>"#;

/// A black line 1 cm wide that ends in an arrow 1.6 cm wide.
const THICK: &str = r##"draw:stroke="solid" svg:stroke-width="1cm" svg:stroke-color="#000000" draw:marker-end="Arrow" draw:marker-end-width="1.6cm" draw:fill="none""##;

/// A polyline whose last piece, 0.4 cm up, is shorter than its arrow; a curve whose last piece, 0.57 cm at 45 degrees, is; and a line of 0.8 cm under a longer arrow.
fn drawing() -> Vec<u8> {
    let mut drawing = Drawing::new().common(MARKER);
    drawing.auto = format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties {THICK}/></style:style>{P1}"#);
    let polyline = r#"<draw:polyline draw:style-name="gr1" draw:layer="layout" svg:x="2cm" svg:y="9.6cm" svg:width="8cm" svg:height="0.4cm" svg:viewBox="0 0 8000 400" draw:points="0,400 8000,400 8000,0"/>"#;
    let curve = r#"<draw:path draw:style-name="gr1" draw:layer="layout" svg:x="2cm" svg:y="13.6cm" svg:width="6.4cm" svg:height="0.4cm" svg:viewBox="0 0 6400 400" svg:d="M0 400C2000 400 4000 400 6000 400 6130 270 6270 130 6400 0"/>"#;
    let short = r#"<draw:line draw:style-name="gr1" draw:layer="layout" svg:x1="2cm" svg:y1="18cm" svg:x2="2.8cm" svg:y2="18cm"/>"#;
    drawing.page(&format!("{polyline}{curve}{short}")).bytes()
}

/// For each line, whether it is seen at a place beside its arrow a little behind the tip, in centimetres from the left and the top of the A4 page: the line is wider there than the arrow.
fn seen_under_the_arrows(s: &Session) -> [bool; 3] {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let picture = Renderer::new().render(doc, page, &View::fit_page(doc, page, PPI).unwrap());
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the page, not negative")]
    let dark = |(x, y): (f64, f64)| {
        let at = ((y / 2.54 * PPI).round() as usize * picture.width as usize + (x / 2.54 * PPI).round() as usize) * 4;
        picture.rgba_premul.get(at).is_some_and(|red| *red < 128)
    };
    [(10.25, 9.9), (8.506, 13.918), (2.6, 17.7)].map(dark)
}

#[test]
fn the_ends_of_an_odg_cut_the_whole_path_and_those_of_another_drawing_the_last_part_alone() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &drawing());
    assert_eq!(seen_under_the_arrows(&s), [false; 3], "cut back over the corner, over the joint of the curve, and the short line gone whole");
    // The same drawing as one that no other program wrote, through a `.vsdx`.
    s.edit("test: a drawing of no other program", |doc| {
        doc.line_measure = LineMeasure::Size;
        Ok(())
    })
    .unwrap();
    run(&mut s, "file.save_as", json!({"path": dir.path("a.vsdx")}));
    let mut vsdx = Session::isolated();
    run(&mut vsdx, "file.open", json!({"path": dir.path("a.vsdx")}));
    assert_eq!(seen_under_the_arrows(&vsdx), [true; 3], "a last piece shorter than the stop is drawn whole, under the arrow");
}
