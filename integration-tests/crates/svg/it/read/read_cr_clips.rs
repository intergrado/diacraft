//! A clip that cuts is refused, never dropped (CodeRabbit s3-07 #4, #5, #7, #12, #13, #16). The reader drops a clip only when the one rectangle it
//! holds is shown and reaches round all that the element paints.

use diacraft_svg::read::{Feature, ReadError};

use crate::read_support::*;

fn square(body: &str) -> String {
    drawing(4.0, 4.0, body)
}

/// The body is refused for its clip alone.
#[track_caller]
fn clip_kept(body: &str) {
    match refused(&square(body)) {
        ReadError::Unsupported { features } => assert_eq!(features, [Feature::ClipPath], "{body}"),
        other => panic!("{body}: {other:?}"),
    }
}

/// The body reads: the clip changes nothing.
#[track_caller]
fn clip_dropped(body: &str) {
    let s = ok(&square(body));
    assert!(!s.ids.is_empty(), "{body}");
}

#[test]
fn an_object_box_clip_of_the_unit_square_cuts_a_stroke_and_is_kept() {
    let rect = |stroke: &str, clip: &str| {
        format!(
            "<clipPath id=\"c\" clipPathUnits=\"objectBoundingBox\">{clip}</clipPath>\
             <rect x=\"50\" y=\"50\" width=\"100\" height=\"100\"{stroke} clip-path=\"url(#c)\"/>"
        )
    };
    let line = " stroke=\"black\" stroke-width=\"10\"";
    let unit = "<rect width=\"1\" height=\"1\"/>";
    clip_kept(&rect(line, unit));
    // The control: with no stroke nothing is painted past the box.
    clip_dropped(&rect("", unit));
    // A tenth of the box round it holds the stroke's five units, and two hundredths do not.
    clip_dropped(&rect(line, "<rect x=\"-0.1\" y=\"-0.1\" width=\"1.2\" height=\"1.2\"/>"));
    clip_kept(&rect(line, "<rect x=\"-0.02\" y=\"-0.02\" width=\"1.04\" height=\"1.04\"/>"));
    // The box of a group is its members'.
    let group = |clip: &str| {
        format!(
            "<clipPath id=\"c\" clipPathUnits=\"objectBoundingBox\">{clip}</clipPath>\
             <g clip-path=\"url(#c)\"><rect x=\"50\" y=\"50\" width=\"20\" height=\"20\"/><rect x=\"130\" y=\"130\" width=\"20\" height=\"20\"/></g>"
        )
    };
    clip_dropped(&group(unit));
    clip_kept(&group("<rect width=\"0.9\" height=\"1\"/>"));
}

#[test]
fn a_square_cap_that_passes_the_clip_is_kept() {
    let line = |ends: &str, cap: &str, clip: &str| {
        format!(
            "<clipPath id=\"c\">{clip}</clipPath><line {ends} stroke=\"black\" stroke-width=\"10\" stroke-linecap=\"{cap}\" clip-path=\"url(#c)\"/>"
        )
    };
    let diagonal = "x1=\"20\" y1=\"20\" x2=\"80\" y2=\"80\"";
    // 14 to 86 holds the line's own box and five units round it, and not the corners of its square caps (12.9 to 87.1).
    let near = "<rect x=\"14\" y=\"14\" width=\"72\" height=\"72\"/>";
    clip_kept(&line(diagonal, "square", near));
    clip_dropped(&line(diagonal, "butt", near));
    clip_dropped(&line(diagonal, "square", "<rect x=\"12\" y=\"12\" width=\"76\" height=\"76\"/>"));
    // Along an axis the caps reach half the width past each end and to each side, and no more.
    clip_dropped(&line("x1=\"20\" y1=\"50\" x2=\"80\" y2=\"50\"", "square", "<rect x=\"15\" y=\"45\" width=\"70\" height=\"10\"/>"));
    clip_kept(&line("x1=\"20\" y1=\"50\" x2=\"80\" y2=\"50\"", "square", "<rect x=\"17\" y=\"45\" width=\"66\" height=\"10\"/>"));
}

#[test]
fn a_turned_object_box_rectangle_that_does_not_cover_the_box_is_kept() {
    let turned = |rect: &str, turn: &str| {
        format!(
            "<clipPath id=\"c\" clipPathUnits=\"objectBoundingBox\"><rect {rect} transform=\"{turn}\"/></clipPath>\
             <rect x=\"10\" y=\"10\" width=\"100\" height=\"100\" clip-path=\"url(#c)\"/>"
        )
    };
    // A diamond whose box covers the unit square covers none of its corners.
    clip_kept(&turned("width=\"1\" height=\"1\"", "rotate(45 0.5 0.5)"));
    // A quarter turn is the same square, and a large enough diamond covers it.
    clip_dropped(&turned("width=\"1\" height=\"1\"", "rotate(90 0.5 0.5)"));
    clip_dropped(&turned("x=\"-1\" y=\"-1\" width=\"3\" height=\"3\"", "rotate(45 0.5 0.5)"));
}

#[test]
fn a_bow_tie_through_the_corners_is_no_rectangle_and_is_kept() {
    let path = |units: &str, d: &str| {
        format!("<clipPath id=\"c\"{units}><path d=\"{d}\"/></clipPath><rect x=\"10\" y=\"10\" width=\"50\" height=\"50\" clip-path=\"url(#c)\"/>")
    };
    let boxed = " clipPathUnits=\"objectBoundingBox\"";
    clip_kept(&path("", "M0 0 L400 400 L0 400 L400 0 Z"));
    clip_kept(&path(boxed, "M0 0 L1 1 L0 1 L1 0 Z"));
    // Two open edges through the four corners are no rectangle either.
    clip_kept(&path("", "M0 0 L400 0 M400 400 L0 400 Z"));
    clip_dropped(&path("", "M0 0 H400 V400 H0 Z"));
    clip_dropped(&path("", "M400 0 L400 400 L0 400 L0 0 L400 0"));
    clip_dropped(&path(boxed, "M0 0 V1 H1 V0 z"));
}

#[test]
fn a_hidden_rectangle_does_not_clip_and_is_kept() {
    let hidden = |on_clip: &str, on_rect: &str, style: &str| {
        format!(
            "<style>{style}</style><clipPath id=\"c\" {on_clip}><rect width=\"400\" height=\"400\" {on_rect}/></clipPath>\
             <rect x=\"10\" y=\"10\" width=\"50\" height=\"50\" clip-path=\"url(#c)\"/>"
        )
    };
    clip_kept(&hidden("", "display=\"none\"", ""));
    clip_kept(&hidden("", "style=\"display:none\"", ""));
    clip_kept(&hidden("", "class=\"h\"", ".h{display:none}"));
    clip_kept(&hidden("", "visibility=\"hidden\"", ""));
    clip_kept(&hidden("visibility=\"hidden\"", "", ""));
    clip_dropped(&hidden("", "display=\"inline\"", ""));
    clip_dropped(&hidden("visibility=\"hidden\"", "visibility=\"visible\"", ""));
    clip_dropped(&hidden("", "visibility=\"hidden\" style=\"visibility:visible\"", ""));
}

#[test]
fn a_clip_of_a_copy_is_taken_in_the_copys_own_place() {
    let copy = |clip: &str| {
        format!(
            "<defs><rect id=\"r\" width=\"10\" height=\"10\"/></defs><clipPath id=\"c\">{clip}</clipPath>\
             <use href=\"#r\" x=\"100\" y=\"100\" clip-path=\"url(#c)\"/>"
        )
    };
    // The clip is taken after the copy's x and y: 0 to 20 of the copy holds the square.
    clip_dropped(&copy("<rect width=\"20\" height=\"20\"/>"));
    clip_kept(&copy("<rect x=\"100\" y=\"100\" width=\"20\" height=\"20\"/>"));
}
