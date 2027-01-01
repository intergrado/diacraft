//! `draw:fit-to-contour="true"` on a shape that is no text frame: the words wrap at the box of the shape, stand at its top whatever the vertical alignment says, and keep no margin at the sides.

use diacraft_doc::Shape;

use crate::support::drawing::{Drawing, cell, formula, num, shape};

const STYLES: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:fill="none" draw:textarea-vertical-align="middle" draw:fit-to-contour="true"/></style:style><style:style style:name="gr2" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:fill="none" draw:textarea-vertical-align="middle"/></style:style>"##;

const WORDS: &str = "<text:p>Words that are much longer than the box of the shape they stand in is wide</text:p>";

fn shapes() -> diacraft_doc::Document {
    let body: String = [("rect", "gr1"), ("ellipse", "gr1"), ("custom-shape", "gr1"), ("rect", "gr2")]
        .iter()
        .enumerate()
        .map(|(i, (kind, style))| {
            let geometry = if *kind == "custom-shape" { r#"<draw:enhanced-geometry draw:type="rectangle" svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/>"# } else { "" };
            format!(
                r#"<draw:{kind} draw:style-name="{style}" svg:width="4cm" svg:height="3cm" svg:x="{}cm" svg:y="1cm">{WORDS}{geometry}</draw:{kind}>"#,
                1 + 5 * i
            )
        })
        .collect();
    Drawing::a4().auto(STYLES).page(&body).read().0
}

fn side(s: &Shape, name: &str) -> f64 {
    num(cell(s, name))
}

#[test]
fn words_of_a_contour_shape_wrap_at_its_box_and_stand_at_its_top() {
    let doc = shapes();
    for at in 0..3 {
        let s = shape(&doc, 0, at);
        assert_eq!((side(s, "VerticalAlign"), side(s, "LeftMargin"), side(s, "RightMargin")), (0.0, 0.0, 0.0), "{at}");
        assert_eq!(formula(cell(s, "TxtWidth")), None, "{at}");
    }
}

#[test]
fn words_of_a_shape_without_the_contour_stay_as_they_were() {
    let doc = shapes();
    let s = shape(&doc, 0, 3);
    assert_eq!(side(s, "VerticalAlign"), 1.0);
    assert!(formula(cell(s, "TxtWidth")).is_some_and(|f| f.contains("TEXTWIDTH")));
}
