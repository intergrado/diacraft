//! **The walk of a property ends at the default style of its family**, for the second fill colour of an extrusion's sides and for the mirrors of a picture as for every other
//! property.

use diacraft_doc::Shape;

use crate::read::shapes::shown_picture::{packaged, png};
use crate::support::drawing::{Drawing, cell, shape};

/// A graphic style that states a second fill colour, `default` for the default style, else the common style `Base`.
fn second_colour(default: bool, colour: &str) -> String {
    let (element, name) = if default { ("default-style", String::new()) } else { ("style", r#" style:name="Base""#.to_owned()) };
    format!(r#"<style:{element}{name} style:family="graphic"><style:graphic-properties draw:secondary-fill-color="{colour}"/></style:{element}>"#)
}

/// The colour of the sides of an extruded shape whose own style, of `parent`, states none, in a drawing whose common styles are `common`.
fn sides(common: &str, parent: &str) -> Option<String> {
    let own = format!(
        r##"<style:style style:name="gr1" style:family="graphic"{parent}><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4"/></style:style>"##
    );
    let shape_of_it = concat!(
        r#"<draw:custom-shape draw:style-name="gr1" svg:x="2cm" svg:y="5cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" "#,
        r#"draw:extrusion="true" draw:extrusion-color="true"/></draw:custom-shape>"#
    );
    let doc = Drawing::a4().common(common).auto(&own).page(shape_of_it).read().0;
    let colour = cell(shape(&doc, 0, 0), "BevelDepthColor").and_then(|c| c.value.as_ref());
    colour.map(|v| v.text().to_ascii_lowercase())
}

#[test]
fn the_colour_of_the_sides_comes_from_the_default_graphic_style_where_no_nearer_style_states_one() {
    let base = r#" style:parent-style-name="Base""#;
    assert_eq!(sides(&second_colour(true, "#808080"), "").as_deref(), Some("#808080"), "the default style");
    assert_eq!(sides(&second_colour(false, "#102030"), base).as_deref(), Some("#102030"), "a parent");
    let both = second_colour(true, "#808080") + &second_colour(false, "#102030");
    assert_eq!(sides(&both, base).as_deref(), Some("#102030"), "the parent before the default");
    assert_eq!(sides("", "").as_deref(), Some("#3465a4"), "none says: the fill's");
}

fn flip_x(shape: &Shape) -> Option<f64> {
    cell(shape, "FlipX").and_then(|c| c.value.as_ref()?.number())
}

#[test]
fn a_picture_takes_the_mirror_of_the_default_graphic_style() {
    let mirrored = r#"<style:default-style style:family="graphic"><style:graphic-properties style:mirror="horizontal"/></style:default-style>"#;
    let own = r#"<style:style style:name="gr1" style:family="graphic"/>"#;
    let frame = |common: &str| {
        let mut drawing = packaged(&[png()]).common(common).auto(own);
        drawing.pages = drawing.pages.replacen("<draw:frame ", r#"<draw:frame draw:style-name="gr1" "#, 1);
        drawing.read().0
    };
    assert_eq!(flip_x(shape(&frame(mirrored), 0, 0)), Some(1.0), "mirrored by the default style");
    assert_eq!(flip_x(shape(&frame(""), 0, 0)), None, "a picture that no style mirrors");
}
