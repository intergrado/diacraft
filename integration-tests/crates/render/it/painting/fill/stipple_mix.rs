//! The one colour of a stipple, and of a hatch with too many lines in view, by the opacity of the ground: the colour of a ground that nobody sees
//! takes no part in it. The marks are blue and the ground is red or nothing, over the white page.

use diacraft_color::Rgba;
use diacraft_render::{Limits, Renderer, View};
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

const MARKS: &str = "#336699";
const GROUND: &str = "#ff0000";

/// The stipples and the share of the marks in each.
const STIPPLES: [(&str, f64); 8] = [("8", 0.85), ("9", 0.5), ("10", 0.35), ("11", 0.2), ("12", 0.1), ("17", 0.5), ("18", 0.6), ("24", 0.5)];

fn filled(width: f64, number: &str, ground_trans: &str) -> ShapeBuilder {
    rect(1, 0.0, 0.0, width, 2.0)
        .cell("LinePattern", "0")
        .cell("FillPattern", number)
        .cell("FillForegnd", MARKS)
        .cell("FillBkgnd", GROUND)
        .cell("FillBkgndTrans", ground_trans)
}

/// The pixel in the middle of the fill of `shape`, 2 by 2 inches at the lower left of the page.
fn middle(shape: ShapeBuilder) -> [u8; 4] {
    draw(&one_page(vec![shape])).at(1.0, 1.0)
}

/// The pixel in the middle of a fill 400 inches wide of pattern 7, which has more lines than a hatch draws and is painted as one tint. The marks cover 0.12 of it.
fn tinted(ground_trans: &str) -> [u8; 4] {
    let doc = base().page(1, page(400.0, 2.0).shape(filled(400.0, "7", ground_trans))).build();
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    let view = View::fit_page(&doc, 1, 40.0).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    let page_h = f64::from(view.height) / 40.0;
    Pic { r, ppi: 40.0, page_h }.at(200.0, 1.0)
}

fn assert_pixel(got: [u8; 4], want: [u8; 3], what: &str) {
    assert!(got[3] > 250 && want.iter().zip(got).all(|(want, got)| want.abs_diff(got) <= 2), "{what}: {got:?}, not {want:?}");
}

#[test]
fn a_stipple_over_an_empty_ground_keeps_the_colour_of_its_marks() {
    // A fifth of the blue over the white page.
    assert_pixel(middle(filled(2.0, "11", "1")), [214, 224, 235], "pattern 11");
}

#[test]
fn a_stipple_over_a_half_clear_ground_counts_the_ground_by_half() {
    assert_pixel(middle(filled(2.0, "11", "0.5")), [214, 122, 133], "pattern 11");
}

#[test]
fn a_tint_of_too_many_lines_over_an_empty_ground_keeps_the_colour_of_its_marks() {
    assert_pixel(tinted("1"), [230, 236, 243], "pattern 7");
}

#[test]
fn a_tint_of_too_many_lines_over_a_half_clear_ground_counts_the_ground_by_half() {
    assert_pixel(tinted("0.5"), [230, 124, 131], "pattern 7");
}

#[test]
fn over_a_solid_ground_every_stipple_and_a_tint_mix_the_two_colours_by_their_shares() {
    let colour = |hex: &str| Rgba::from_hex(hex).expect("a colour");
    let mixed = |share: f64| {
        let Rgba { r, g, b, .. } = colour(GROUND).lerp(colour(MARKS), share);
        [r, g, b]
    };
    for (number, share) in STIPPLES {
        assert_pixel(middle(filled(2.0, number, "0")), mixed(share), &format!("pattern {number}"));
    }
    assert_pixel(tinted("0"), mixed(0.12), "pattern 7");
}

/// Marks that let more through than their ground keep the colour and the opacity of the mix of the two, as over any ground that is as solid as the marks.
#[test]
fn half_clear_marks_over_a_solid_ground_are_mixed_as_solid_ones() {
    assert_pixel(middle(filled(2.0, "11", "0").cell("FillForegndTrans", "0.5")), [218, 43, 53], "pattern 11");
}
