//! What the report of an open says of the shapes draw.io draws itself: no line about shape libraries, the stem that is drawn solid, and
//! the style keys that a shape does not read.

use diacraft_mxfile::Read;
use diacraft_mxfile::style::Key;

use crate::model::mapping_vectors::shapes_model::{read_cells, vtx, warning};

const DRAWN: &str = "drawio_library_shape_drawn";
const APPROXIMATED: &str = "drawio_shape_approximated";
const IGNORED: &str = "drawio_style_keys_ignored";
const STEM: &str = "drawio_lifeline_stem_plain";

const NAMES: [&str; 10] = ["cloud", "singleArrow", "doubleArrow", "curlyBracket", "module", "folder", "cube", "umlFrame", "callout", "umlLifeline"];

/// A page of one shape for each style, 100 by 60 px each.
fn page(styles: &[&str]) -> Read {
    let cells: Vec<String> =
        styles.iter().enumerate().map(|(i, style)| vtx(&format!("c{i}"), "1", style, 0.0, 80.0 * i as f64, 100.0, 60.0)).collect();
    read_cells(&cells.concat())
}

/// How often a lifeline of `more`, 100 by 300 px, is counted for its stem.
fn stems(more: &str) -> u64 {
    warning(&read_cells(&vtx("a", "1", &format!("shape=umlLifeline;{more}"), 0.0, 0.0, 100.0, 300.0)), STEM).0
}

#[test]
fn v133_the_ten_outlines_are_in_no_line_about_shape_libraries() {
    let styles: Vec<String> =
        NAMES.iter().map(|name| if *name == "umlLifeline" { format!("shape={name};lifelineDashed=0;") } else { format!("shape={name};") }).collect();
    let mut styles: Vec<&str> = styles.iter().map(String::as_str).collect();
    let read = page(&styles);
    for class in [DRAWN, APPROXIMATED, IGNORED, STEM] {
        assert_eq!(warning(&read, class).0, 0, "{class}: {:?}", warning(&read, class).1);
    }
    styles.extend(["shape=umlActor;", "shape=wire;"]);
    let read = page(&styles);
    assert_eq!(warning(&read, DRAWN), (1, vec!["umlActor 1".to_owned()]));
    assert_eq!(warning(&read, APPROXIMATED), (1, vec!["wire 1".to_owned()]));
}

#[test]
fn v133_a_key_of_one_of_the_ten_is_ignored_on_any_other_shape() {
    let ignored = |style: &str| warning(&page(&[style]), IGNORED).1;
    assert_eq!(ignored("rounded=0;tabWidth=40;position=0.2;width=30;"), ["position 1", "tabWidth 1", "width 1"]);
    assert_eq!(ignored("shape=folder;tabWidth=40;position=0.2;"), ["position 1"]);
    assert_eq!(ignored("shape=cube;size=10;darkOpacity=0.05;"), ["darkOpacity 1"]);
    // The shape may be named after its keys, and by a style of its own.
    assert_eq!(ignored("tabWidth=40;arrowWidth=0.2;shape=folder;"), ["arrowWidth 1"]);
    assert_eq!(ignored("position=0.2;shape=callout;shape=cube;"), ["position 1"], "the last shape is the shape");
    // A connector reads the width of the outline it is drawn by (S-R44), and one that is drawn as a line reads none.
    let edge = "<mxCell id=\"e\" style=\"shape=link;width=9;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"0\" y=\"0\" as=\"sourcePoint\"/><mxPoint x=\"90\" y=\"0\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    assert_eq!(warning(&read_cells(edge), IGNORED).1, Vec::<String>::new());
    assert_eq!(warning(&read_cells(&edge.replace("shape=link;", "shape=pipe;")), IGNORED).1, ["width 1"]);
    assert_eq!(warning(&read_cells(&edge.replace("width=9;", "width=9;endWidth=4;")), IGNORED).1, ["endWidth 1"], "a link has no heads");
}

#[test]
fn a_key_that_a_shape_does_not_read_is_no_bad_value_there() {
    let bad = |style: &str| warning(&page(&[style]), "drawio_style_bad_value").0;
    assert_eq!(bad("rounded=0;tabWidth=wide;position=nan;"), 0);
    assert_eq!(bad("shape=folder;tabWidth=wide;position=nan;"), 1);
}

#[test]
fn v110_a_stem_that_draw_io_draws_otherwise_is_counted_once() {
    for (more, count) in [
        ("", 1),
        ("lifelineDashed=1;", 1),
        ("lifelineDashed=0;", 0),
        ("lifelineDashed=0;lifelineColor=#ff0000;", 1),
        ("lifelineColor=#ff0000;", 1),
        ("lifelineDashed=0;lifelineColor=#336699;strokeColor=#336699;", 0),
        ("dashed=1;", 0),
        ("dashed=1;lifelineColor=#ff0000;", 1),
        // No stem is left, and no line to draw one with.
        ("size=900;", 0),
        ("size=200;lifelineMirror=1;", 0),
        ("strokeColor=none;", 0),
        ("strokeColor=none;lifelineColor=#ff0000;", 1),
    ] {
        assert_eq!(stems(more), count, "{more}");
    }
    let two = page(&["shape=umlLifeline;", "shape=umlLifeline;lifelineColor=red;"]);
    let (count, mut cases) = warning(&two, STEM);
    cases.sort();
    assert_eq!((count, cases), (2, vec!["P: c0".to_owned(), "P: c1".to_owned()]));
}

#[test]
fn v110_a_head_that_is_not_drawn_is_approximated_under_the_name_of_the_lifeline() {
    let read = page(&["shape=umlLifeline;lifelineDashed=0;participant=umlBoundary;"]);
    assert_eq!(warning(&read, APPROXIMATED), (1, vec!["umlLifeline 1".to_owned()]));
    assert_eq!(warning(&page(&["shape=umlLifeline;lifelineDashed=0;participant=umlActor;"]), APPROXIMATED).0, 0);
}

#[test]
fn the_keys_that_a_few_shapes_read_are_these() {
    let mut own: Vec<&str> = Key::ALL.iter().filter(|key| key.shapes().is_some()).map(|key| key.name()).collect();
    own.sort();
    assert_eq!(
        own.join(" "),
        "arrowSize arrowWidth base boundedLbl double dx dy endWidth folderSymbol height inset isoAngle jettyHeight jettyWidth labelInHeader lifelineColor lifelineDashed lifelineMirror \
         line lineShape participant position position2 rSize startWidth swimlaneCorners tabHeight tabPosition tabWidth umlStateConnection umlStateSymbol wallThickness width"
    );
    // `anchorPointDirection`, `legacyAnchorPoints` and the stencil's own flips are among those beyond the table (S-R30).
    assert_eq!(Key::ALL.len(), 93 + 32 + own.len(), "with those of the mapping spec's table and the thirty-two beyond it that every cell reads");
}
