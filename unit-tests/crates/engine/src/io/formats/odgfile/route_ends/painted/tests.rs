use diacraft_odg::RouteEnd;

use super::super::tests::{connector, ends, read, rect};

/// The shape every case starts from, in centimetres from the page's top left: its left, top, width and height.
const A: [f64; 4] = [3.0, 4.0, 4.0, 2.0];

/// How far what the shape `a` of a drawing paints reaches past its frame to the left, to the top, to the right and to the bottom, in thousandths of a centimetre.
fn reach(common: &str, styles: &str, a: &str) -> Option<[i64; 4]> {
    let glue = r#"draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3""#;
    let (doc, _) = read(common, styles, &[a, &rect("b", "bare", [12.0, 9.0, 4.0, 2.0], ""), &connector(glue)].concat());
    let RouteEnd::Glued(end) = ends(&doc)?[0] else { panic!("a free end") };
    let [left, bottom, right, top] = end.painted;
    let past = [A[0] - left * 2.54, A[1] - (29.7 - top * 2.54), right * 2.54 - (A[0] + A[2]), 29.7 - bottom * 2.54 - (A[1] + A[3])];
    Some(past.map(|by| (by * 1000.0).round() as i64))
}

/// [`reach`] for a rectangle with `inside` in it, on a style with `attrs`.
fn styled(common: &str, attrs: &str, inside: &str) -> Option<[i64; 4]> {
    let style = format!(r#"<style:style style:name="own" style:family="graphic"><style:graphic-properties {attrs}/></style:style>"#);
    reach(common, &style, &rect("a", "own", A, inside))
}

#[test]
fn a_line_takes_half_its_width_on_every_side() {
    assert_eq!(styled("", r#"draw:stroke="none" svg:stroke-width="0.5cm""#, ""), Some([0; 4]));
    assert_eq!(styled("", r#"draw:stroke="solid" svg:stroke-width="0.5cm""#, ""), Some([250; 4]));
    assert_eq!(styled("", r#"draw:stroke="solid" svg:stroke-width="0cm""#, ""), Some([1; 4]));
}

#[test]
fn a_line_whose_width_no_style_says_is_not_known() {
    let default = |attrs: &str| format!(r#"<style:default-style style:family="graphic"><style:graphic-properties {attrs}/></style:default-style>"#);
    assert_eq!(styled("", r#"draw:stroke="solid""#, ""), None);
    assert_eq!(styled(&default(r#"draw:fill="none""#), r#"draw:stroke="solid""#, ""), None);
    assert_eq!(styled(&default(r#"svg:stroke-width="0cm""#), r#"draw:stroke="solid""#, ""), Some([1; 4]));
    assert_eq!(styled(&default(r#"svg:stroke-width="0.2cm""#), r#"draw:stroke="solid""#, ""), Some([100; 4]));
}

#[test]
fn a_shadow_that_shows_is_painted_beside_the_shape() {
    let shadow = |shown: &str| {
        let attrs = format!(
            r##"draw:stroke="none" draw:fill="solid" draw:shadow="{shown}" draw:shadow-offset-x="0.3cm" draw:shadow-offset-y="0.2cm" draw:shadow-color="#808080""##
        );
        styled("", &attrs, "")
    };
    assert_eq!(shadow("visible"), Some([0, 0, 300, 200]));
    assert_eq!(shadow("hidden"), Some([0; 4]));
}

#[test]
fn words_that_stand_in_the_shape_paint_nothing_past_it_and_others_are_not_known() {
    let words = |text: &str| styled("", r#"draw:stroke="none" draw:auto-grow-height="false""#, &format!("<text:p>{text}</text:p>"));
    assert_eq!(words("one"), Some([0; 4]));
    assert_eq!(words(&"many words that do not stand in a box of four by two centimetres ".repeat(20)), None);
}

#[test]
fn a_turned_shape_takes_the_box_it_has_on_the_page() {
    // About its middle, (5, 5): the corners are at half of (4 cos 30° + 2 sin 30°, 4 sin 30° + 2 cos 30°) from it.
    let turned = rect("a", "bare", A, "")
        .replace(r#"svg:x="3cm" svg:y="4cm""#, r#"draw:transform="translate (-2cm -1cm) rotate (0.523598775598299) translate (5cm 5cm)""#);
    assert!(turned.contains("rotate"));
    assert_eq!(reach("", "", &turned), Some([232, 866, 232, 866]));
}

#[test]
fn a_group_paints_what_its_members_do() {
    let members = [rect("m", "bare", [3.0, 4.0, 1.0, 1.0], ""), rect("n", "bare", [5.0, 5.0, 2.0, 1.0], "")].concat();
    let group = format!(r#"<draw:g draw:name="a" xml:id="a" draw:id="a">{members}</draw:g>"#);
    assert_eq!(reach("", "", &group), Some([0; 4]));
    let arrow = r#"<style:style style:name="arrow" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.1cm" draw:marker-end="Arrow" draw:marker-end-width="0.4cm"/></style:style>"#;
    let marker = r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#;
    let line = r#"<draw:line draw:style-name="arrow" svg:x1="4cm" svg:y1="4.5cm" svg:x2="6cm" svg:y2="4.5cm"/>"#;
    let with_line = format!(r#"<draw:g draw:name="a" xml:id="a" draw:id="a">{members}{line}</draw:g>"#);
    assert_eq!(reach(marker, arrow, &with_line), None, "an arrowhead");
}
