//! The outline of a `curlyBracket`: an open line, never filled.

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, same_points, vtx, warning};

/// The curly bracket of draw.io's palette, as it writes it: rounded, its label on the left. The points the tests below hold are adapted from draw.io's
/// `CurlyBracketShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and `docs/provenance.md`.
const LEFT_BRACKET: &str =
    "shape=curlyBracket;whiteSpace=wrap;html=1;rounded=1;labelPosition=left;verticalLabelPosition=middle;align=right;verticalAlign=middle;";

#[test]
fn m_geo_r1_a_curly_bracket_is_an_open_line_with_its_point_at_the_middle_and_no_fill() {
    let read = read_cells(&vtx("2", "1", &format!("{LEFT_BRACKET}fillColor=#FF0000;"), 0.0, 0.0, 20.0, 120.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    let shape = only(&read);
    let s = S(&shape);
    let g = s.geo();
    assert_eq!(g.len(), 1);
    // From the top right to the stem at `size` (half the width by default), down to the middle, out to the point on the left and back, down, and to the bottom
    // right: the line goes back over itself at the point, and does not end where it began.
    same_points(
        &g[0].draw(),
        &[(1.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5), (0.5, 0.5), (0.5, 1.0), (1.0, 1.0)],
        "the bracket opens to the right",
    );
    assert!(g[0].flag("NoFill") && !g[0].flag("NoLine"), "draw.io never fills a bracket, whatever its fill colour");
    close(s.n("Rounding"), 0.1, "rounded as a polygon: half the default arc size of 20 px");
    let read = read_cells(&vtx("2", "1", "shape=curlyBracket;size=0.25", 0.0, 0.0, 40.0, 100.0));
    let shape = only(&read);
    let s = S(&shape);
    same_points(
        &s.geo()[0].draw(),
        &[(1.0, 0.0), (0.25, 0.0), (0.25, 0.5), (0.0, 0.5), (0.25, 0.5), (0.25, 1.0), (1.0, 1.0)],
        "size is a share of the width",
    );
    assert!(!s.has("Rounding"), "not rounded unless it says so");
    // `size` is held to 0 to 1, and a value that is no finite number is the default; `fixedSize` does not make it px.
    for (style, stem) in [("size=2", 1.0), ("size=-1", 0.0), ("size=NaN", 0.5), ("size=1e999", 0.5), ("size=10;fixedSize=1", 1.0)] {
        let read = read_cells(&vtx("2", "1", &format!("shape=curlyBracket;{style}"), 0.0, 0.0, 40.0, 100.0));
        close(S(&only(&read)).geo()[0].draw()[1].0, stem, style);
    }
}

#[test]
fn m_geo_r1_a_right_curly_bracket_is_the_left_one_mirrored_and_a_direction_turns_it() {
    // The palette's right bracket is the left one with `flipH`: the flip is the shape's, the rows are the left bracket's.
    let read = read_cells(&vtx(
        "2",
        "1",
        "shape=curlyBracket;whiteSpace=wrap;html=1;rounded=1;flipH=1;labelPosition=right;verticalLabelPosition=middle;align=left;verticalAlign=middle;",
        0.0,
        0.0,
        20.0,
        120.0,
    ));
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!(s.o("FlipX"), Some(1.0));
    same_points(&s.geo()[0].draw()[3..4], &[(0.0, 0.5)], "the point, before the flip");
    // Turned south, the bracket opens down: its point is at the top middle.
    let read = read_cells(&vtx("2", "1", "shape=curlyBracket;direction=south", 0.0, 0.0, 120.0, 20.0));
    let shape = only(&read);
    same_points(
        &S(&shape).geo()[0].draw(),
        &[(1.0, 1.0), (1.0, 0.5), (0.5, 0.5), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5), (0.0, 1.0)],
        "a bracket turned south",
    );
}
