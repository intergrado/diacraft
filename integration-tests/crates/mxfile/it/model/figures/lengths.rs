//! The measures that draw.io keeps in px are lengths: formulas of the box whose values are what the calculator gives, at any size.

use diacraft_mxfile::library::Figure;
use proptest::prelude::*;

use crate::model::mapping_vectors::shapes_model::{model, read_xml, vtx};
use crate::model::text_vectors::oracle;

/// Styles of the ten shapes with their measures, their corners and what turns or mirrors them.
const STYLES: [&str; 18] = [
    "shape=cloud",
    "shape=singleArrow;arrowWidth=0.45;arrowSize=0.35",
    "shape=doubleArrow",
    "shape=curlyBracket;size=0.3",
    "shape=module",
    "shape=module;jettyWidth=300;jettyHeight=44.4",
    "shape=folder;boundedLbl=1",
    "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;rounded=1;boundedLbl=1;labelInHeader=1",
    "shape=folder;folderSymbol=triangle;rounded=1;arcSize=12;absoluteArcSize=1",
    "shape=cube;boundedLbl=1",
    "shape=cube;size=77.7",
    "shape=umlFrame;fillColor=#ffffff;swimlaneFillColor=#ffffff",
    "shape=callout",
    "shape=callout;rounded=1;position=0.95;base=70;size=12",
    "shape=umlLifeline",
    "shape=umlLifeline;rounded=1;lifelineMirror=1;size=66.6",
    "shape=umlLifeline;rounded=1;arcSize=30;absoluteArcSize=1",
    "shape=umlLifeline;participant=umlActor;lifelineMirror=1",
];

/// A side in px: nothing, small, and up to 1,000 inches.
fn side() -> impl Strategy<Value = f64> {
    prop_oneof![Just(0.0), 0.0f64..60.0, 0.0f64..2000.0, 0.0f64..100_000.0]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    /// Every formula cell of such a shape, its outline's and its text block's, holds what the calculator gives.
    #[test]
    fn the_value_of_a_length_is_what_its_formula_gives(
        at in 0..STYLES.len(),
        turn in prop_oneof![Just(""), Just(";direction=south"), Just(";direction=west"), Just(";direction=north")],
        (w, h) in (side(), side()),
    ) {
        let style = format!("{}{turn};html=1;whiteSpace=wrap", STYLES[at]);
        let labelled = vtx("a", "1", &style, 10.0, 10.0, w, h).replacen("value=\"\"", "value=\"Label\"", 1);
        let read = read_xml(&model("pageWidth=\"850\" pageHeight=\"1100\"", &labelled));
        let (differed, unsupported) = oracle(&read.doc);
        prop_assert!(differed.is_empty() && unsupported.is_empty(), "{} {}x{}: {:?} {:?}", style, w, h, differed, unsupported);
    }
}

/// The places of the rows of a figure rebuilt in a box of `w` by `h` px, in px from the box's lower left corner.
fn places(name: &str, kept: Option<&str>, (w, h): (f64, f64)) -> Vec<Vec<(f64, f64)>> {
    let sections = Figure { shape: name, kept, ..Figure::default() }.built(w / 100.0, h / 100.0).expect("a figure").sections;
    let number = |row: &diacraft_doc::Row, cell: &str| {
        row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN)
    };
    sections.iter().map(|s| s.rows.iter().map(|row| (number(row, "X") * 100.0, number(row, "Y") * 100.0)).collect()).collect()
}

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 0.01, "{what}: {got} is not {want}");
}

#[test]
fn v132_a_measure_in_px_stays_as_it_is_when_the_box_grows_and_a_share_grows_with_it() {
    // The palette's folder at twice its size: a tab of 40 by 14 px still.
    let folder = &places("folder", Some("tabWidth=40;tabHeight=14;tabPosition=left"), (140.0, 100.0))[0];
    close(folder[2].0, 40.0, "the tab's width");
    close(100.0 - folder[0].1, 14.0, "the tab's height");
    // A lifeline 600 px high has a head of 40.
    let lifeline = places("umlLifeline", None, (100.0, 600.0));
    close(600.0 - lifeline[0][2].1, 40.0, "the head");
    // The head of an arrow is a share of its width.
    let arrow = &places("singleArrow", None, (200.0, 60.0))[0];
    close(200.0 - arrow[1].0, 40.0, "the arrow's head");
    // A module that was too low for its jetties has them where a taller one has them.
    let module = &places("module", None, (100.0, 50.0))[0];
    for (row, want) in [(10, 40.0), (9, 30.0), (6, 20.0), (5, 10.0)] {
        close(module[row].1, want, "a jetty");
    }
}
