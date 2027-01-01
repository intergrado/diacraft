//! The outline of a `umlLifeline`: its head, its stem and what the style changes of them.

use crate::model::figures::rows::formulas;
use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, same_points, vtx, warning};

/// The points the tests of the lifeline hold are adapted from draw.io's `UmlLifeline` and `UmlActorShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph
/// Holdings Ltd): see `NOTICE` and `docs/provenance.md`.
#[test]
fn m_geo_r1_a_lifeline_is_a_head_whose_px_are_lengths_over_a_stem_to_the_foot_of_its_box() {
    let lifeline = |style: &str| read_cells(&vtx("2", "1", &format!("shape=umlLifeline;{style}"), 0.0, 0.0, 100.0, 300.0));
    // draw.io's palette: a head 40 px high.
    let read = lifeline("perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;");
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 2);
    let head = 40.0 / 300.0;
    same_points(&g[0].draw(), &[(0.0, 0.0), (1.0, 0.0), (1.0, head), (0.0, head), (0.0, 0.0)], "the head");
    same_points(&g[1].draw(), &[(0.5, head), (0.5, 1.0)], "the stem");
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine") && g[1].flag("NoFill") && !g[1].flag("NoLine"), "the stem is a line");
    assert_eq!(formulas(&g[0])[2], ("Width".to_owned(), "MAX(Height-0.4,0)".to_owned()), "a length, held to the box");
    // The head's height is the style's, held to the box; a value that is no finite number is the default.
    for (style, want) in [("size=60.5", 60.5), ("size=900", 300.0), ("size=-5", 0.0), ("size=NaN", 40.0), ("size=x", 40.0)] {
        let read = lifeline(style);
        let g = S(&only(&read)).geo();
        let at = want / 300.0;
        same_points(&g[0].draw()[1..3], &[(1.0, 0.0), (1.0, at)], style);
        same_points(&g[1].draw(), &[(0.5, at), (0.5, 1.0)], style);
    }
}

#[test]
fn m_geo_r1_a_mirrored_lifeline_has_its_head_at_its_foot_too() {
    let drawn = |style: &str| {
        let read = read_cells(&vtx("2", "1", &format!("shape=umlLifeline;lifelineMirror=1;{style}"), 0.0, 0.0, 100.0, 300.0));
        let g = S(&only(&read)).geo();
        assert_eq!(g.len(), 3, "{style}");
        assert!(!g[0].flag("NoFill") && !g[1].flag("NoFill") && g[2].flag("NoFill"), "{style}");
        (g[0].draw(), g[1].draw(), g[2].draw())
    };
    let (top, foot) = (30.0 / 300.0, 270.0 / 300.0);
    let (head, again, stem) = drawn("size=30");
    same_points(&head, &[(0.0, 0.0), (1.0, 0.0), (1.0, top), (0.0, top), (0.0, 0.0)], "the head");
    same_points(&again, &[(0.0, foot), (1.0, foot), (1.0, 1.0), (0.0, 1.0), (0.0, foot)], "the foot");
    same_points(&stem, &[(0.5, top), (0.5, foot)], "the stem between them");
    // The two are held to half the box each, so that they never lie over each other.
    let (head, again, stem) = drawn("size=200");
    same_points(&head[2..3], &[(1.0, 0.5)], "half the box");
    same_points(&again[..1], &[(0.0, 0.5)], "and the other half");
    same_points(&stem, &[(0.5, 0.5), (0.5, 0.5)], "no stem is left, and its rows are the same");
}

#[test]
fn m_geo_r1_the_head_of_a_lifeline_is_an_actor_or_a_rounded_box_as_its_style_says() {
    // draw.io's actor lifeline, 20 by 300 px: the stick figure in the head, with no box about it.
    let actor = read_cells(&vtx("2", "1", "shape=umlLifeline;participant=umlActor;size=40;", 0.0, 0.0, 20.0, 300.0));
    assert_eq!(warning(&actor, "drawio_shape_approximated").0, 0);
    assert_eq!(warning(&actor, "drawio_style_keys_ignored"), (0, Vec::new()));
    let shape = only(&actor);
    let g = S(&shape).geo();
    assert_eq!(g.iter().map(|g| g.kinds().len()).collect::<Vec<_>>(), [1, 10, 2], "the face, the body and the stem");
    assert_eq!(g[0].kinds(), ["Ellipse"]);
    let face = &g[0].rows()[0].cells;
    for (cell, want) in [("X", 0.1), ("Y", 2.95), ("A", 0.15), ("B", 2.95), ("C", 0.1), ("D", 3.0)] {
        close(face[cell], want, cell);
    }
    let y = |share: f64| share * 40.0 / 300.0;
    let (neck, arms, hip) = (y(0.25), y(1.0 / 3.0), y(2.0 / 3.0));
    same_points(
        &g[1].draw(),
        &[(0.5, neck), (0.5, hip), (0.5, arms), (0.0, arms), (0.5, arms), (1.0, arms), (0.5, hip), (0.0, y(1.0)), (0.5, hip), (1.0, y(1.0))],
        "the body, the arms and the legs",
    );
    assert!(!g[0].flag("NoFill") && g[1].flag("NoFill") && g[2].flag("NoFill"));
    same_points(&g[2].draw(), &[(0.5, y(1.0)), (0.5, 1.0)], "the stem");
    // Another participant of draw.io's is not drawn: the head is the box, and the shape is counted as approximated.
    let other = read_cells(&vtx("2", "1", "shape=umlLifeline;participant=umlBoundary;", 0.0, 0.0, 50.0, 300.0));
    assert_eq!(warning(&other, "drawio_shape_approximated").0, 1);
    assert_eq!(warning(&other, "drawio_library_shape_drawn").0, 0);
    let shape = only(&other);
    assert_eq!(S(&shape).geo().len(), 2, "a head and its stem");
    assert_eq!(S(&shape).user().get("drawio_library_values").map(String::as_str), Some("participant=umlBoundary"), "kept for the save");
    // `rounded=1` rounds the head alone, by its own sides: 15 % of 40 px, and half the `arcSize` in px when it is absolute.
    for (style, radius) in [("", 6.0), ("arcSize=50;", 20.0), ("arcSize=24;absoluteArcSize=1;", 12.0), ("arcSize=900;absoluteArcSize=1;", 20.0)] {
        let read = read_cells(&vtx("2", "1", &format!("shape=umlLifeline;rounded=1;{style}"), 0.0, 0.0, 100.0, 300.0));
        let shape = only(&read);
        assert!(!S(&shape).has("Rounding"), "{style}");
        let g = S(&shape).geo();
        let (arc, line) = ("EllipticalArcTo", "LineTo");
        assert_eq!(g[0].kinds(), ["MoveTo", arc, line, arc, line, arc, line, arc, line], "{style}");
        let (x, r) = (radius / 100.0, radius / 300.0);
        let head = 40.0 / 300.0;
        let want = [(0.0, r), (x, 0.0), (1.0 - x, 0.0), (1.0, r), (1.0, head - r), (1.0 - x, head), (x, head), (0.0, head - r), (0.0, r)];
        same_points(&g[0].draw(), &want, style);
    }
}
