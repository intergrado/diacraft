//! **A line that is set back to its style, or whose pattern comes to no number, is saved, and the file draws it as the drawing did**. A file can say the stroke of a
//! line and its dash in three places: in the shape's own style, in the one above it and in the default style.

use serde_json::json;

use crate::io::formats::odgfile::odg_unnamed_cap::{DASH, Step, copies, ellipse, ids_in, lines_shown, saved_if_changed};
use crate::support::odg_build::{Drawing, P1, rect_on};

/// For each thing that a line's own style can say, a test for each that the style above it can say: one of them makes up to 45 saves.
macro_rules! lines_whose_own_style {
    ($($name:ident: $own:expr;)*) => {$(
        mod $name {
            use super::{SAID, every_edit_is_saved};

            #[test]
            fn is_saved_under_a_style_that_says_nothing() {
                every_edit_is_saved($own, SAID[0]);
            }

            #[test]
            fn is_saved_under_a_style_that_says_none() {
                every_edit_is_saved($own, SAID[1]);
            }

            #[test]
            fn is_saved_under_a_style_that_says_a_whole_line() {
                every_edit_is_saved($own, SAID[2]);
            }

            #[test]
            fn is_saved_under_a_style_that_says_a_dash_with_no_name() {
                every_edit_is_saved($own, SAID[3]);
            }

            #[test]
            fn is_saved_under_a_style_that_names_a_dash() {
                every_edit_is_saved($own, SAID[4]);
            }
        }
    )*};
}

lines_whose_own_style! {
    a_line_whose_own_style_names_a_dash_alone: r#"draw:stroke-dash="Dash""#;
    a_line_whose_own_style_says_a_stroke_alone: SAID[3];
    a_line_whose_own_style_says_a_dash_and_its_name: SAID[4];
    a_line_whose_own_style_says_nothing: SAID[0];
}

/// What a style can say of a line: nothing, none, a whole one, a dash with no name, and a dash.
const SAID: [&str; 5] =
    ["", r#"draw:stroke="none""#, r#"draw:stroke="solid""#, r#"draw:stroke="dash""#, r#"draw:stroke="dash" draw:stroke-dash="Dash""#];

/// A box and a line whose own style says `own` beside the name of a dash, and which stand under `above` and `default`.
fn drawing(own: &str, above: &str, default: &str) -> Vec<u8> {
    let properties = |said: &str| format!(r##"<style:graphic-properties {said} svg:stroke-color="#3465a4"/>"##);
    let mut drawing = Drawing::new().common(&format!(
        r#"{DASH}<style:default-style style:family="graphic">{}</style:default-style><style:style style:name="standard" style:family="graphic">{}</style:style>"#,
        properties(default),
        properties(&format!(r#"{above} svg:stroke-width="0.05cm""#)),
    ));
    drawing.auto =
        format!(r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard">{}</style:style>{P1}"#, properties(own));
    let line = r#"<draw:line draw:style-name="gr1" draw:layer="layout" svg:x1="2cm" svg:y1="8cm" svg:x2="8cm" svg:y2="8cm"/>"#;
    drawing.page(&format!("{}{line}", rect_on("gr1", "Box", (2.0, 2.0, 4.0, 2.0), ""))).bytes()
}

/// A copy, and a shape in the place of the box, are made of the file that the first edit was saved in. (Each save asks for the cells, for what the file said and for the lines that are drawn.)
#[track_caller]
fn every_edit_is_saved(own: &str, above: &str) {
    let mut saves = 0;
    for default in SAID {
        let start = drawing(own, above, default);
        let shapes = ids_in(&start);
        let odd = |formula: &str| -> Vec<Step> {
            shapes.iter().map(|id| ("sheet.set_cell", json!({ "id": id, "cell": "LinePattern", "formula": formula }))).collect()
        };
        for first in [vec![("shape.format", json!({ "ids": shapes, "line": "default" }))], odd("NA()"), odd("THEMEVAL()")] {
            let Some((between, _)) = saved_if_changed(&start, &first) else { continue };
            let (_, mut copied) = saved_if_changed(&between, &[copies(&ids_in(&between))]).unwrap();
            let drawn = lines_shown(&mut copied);
            let (of_the_shapes, of_the_copies) = drawn.split_at(drawn.len() / 2);
            assert_eq!(of_the_copies, of_the_shapes, "own {own:?}, above {above:?}, default {default:?}: {first:?}");
            saved_if_changed(&between, &[ellipse(ids_in(&between)[0])]).unwrap();
            saves += 1;
        }
    }
    assert!(saves >= 10, "{saves}");
}
