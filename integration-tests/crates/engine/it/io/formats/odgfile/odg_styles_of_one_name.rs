//! **A drawing that states a style sheet's name twice is saved as an `.odg` after it was saved as a VSDX file.** Each of the two is a style sheet of its own, and what DiaCraft's data holds of one is given to that one.
//!
//! The drawing is composed, opened, saved as a VSDX file, and that file is opened, saved as an `.odg`, read again and compared with what was opened, saved a second time with no change and saved after
//! an edit ([`Trip::same`]).

use serde_json::json;

use super::odg_from_vsdx::Trip;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, rect, rect_on};

/// The letters of the automatic colour, black or white by what they stand on.
const WINDOW: &str = r#"style:use-window-font-color="true""#;
/// Red letters.
const RED: &str = r##"fo:color="#ff0000""##;

/// A common style `name` of the family `family` with the letters `letters`; a graphic one has a fill of its own.
fn style(name: &str, family: &str, letters: &str) -> String {
    let fill = if family == "graphic" { r##"<style:graphic-properties draw:fill="solid" draw:fill-color="#eeeeee"/>"## } else { "" };
    format!(r#"<style:style style:name="{name}" style:family="{family}">{fill}<style:text-properties {letters}/></style:style>"#)
}

/// The drawing of the common styles `styles` with a box that follows the style `Twice` and one that does not. The boxes name no paragraph style of their own, so that only the common styles are compared.
fn drawing(styles: &str) -> Vec<u8> {
    let boxes = [rect_on("Twice", "A", (2.0, 2.0, 5.0, 3.0), "A"), rect("B", (9.0, 2.0, 5.0, 3.0), "B")].concat();
    Drawing::new().common(styles).page(&boxes.replace(r#" draw:text-style-name="P1""#, "")).bytes()
}

/// The drawing saved as a VSDX file, which is what a person does who saves it as one and opens that.
fn as_vsdx(odg: &[u8]) -> Vec<u8> {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", odg);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.vsdx") }));
    dir.read("a.vsdx")
}

/// The VSDX file made of the drawing of `styles` is opened and saved as an `.odg` that holds it.
#[track_caller]
fn saved_as_odg_again(styles: &str) {
    Trip::of(&as_vsdx(&drawing(styles))).same();
}

/// A style of the automatic colour stated once, twice and three times.
#[test]
fn a_graphic_style_with_the_automatic_colour_stated_once_twice_or_three_times_is_saved() {
    for times in [1, 2, 3] {
        saved_as_odg_again(&style("Twice", "graphic", WINDOW).repeat(times));
    }
}

/// The two statements have different colours, one of them the automatic one, in each order.
#[test]
fn a_style_stated_twice_with_two_colours_one_of_them_automatic_is_saved() {
    for (first, second) in [(RED, WINDOW), (WINDOW, RED)] {
        saved_as_odg_again(&[style("Twice", "graphic", first), style("Twice", "graphic", second)].concat());
    }
}

/// A paragraph style stated twice in the same way.
#[test]
fn a_paragraph_style_with_the_automatic_colour_stated_twice_is_saved() {
    saved_as_odg_again(&[style("Twice", "graphic", WINDOW), style("Calm", "paragraph", WINDOW).repeat(2)].concat());
}

/// A graphic style and a paragraph style of one name, in each order. A name is a style's own only within its family, so such a file is as it should be, and the reader makes a style sheet of each.
#[test]
fn a_graphic_and_a_paragraph_style_of_one_name_are_saved() {
    let (graphic, paragraph) = (style("Twice", "graphic", WINDOW), style("Twice", "paragraph", WINDOW));
    for styles in [[&graphic, &paragraph], [&paragraph, &graphic]] {
        saved_as_odg_again(&[styles[0].as_str(), styles[1].as_str()].concat());
    }
}
