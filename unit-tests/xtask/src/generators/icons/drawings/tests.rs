//! The drawings of the repository and the text they become.

use std::path::PathBuf;

use super::part::Part;
use super::*;

/// Every drawing of the repository, read.
fn drawings() -> Vec<(String, Drawing)> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join(DRAWINGS);
    let mut out = Vec::new();
    for stencil in names(&folder, MAX_STENCILS).unwrap() {
        for file in names(&folder.join(&stencil), MAX_FILES).unwrap() {
            let bytes = std::fs::read(folder.join(&stencil).join(&file)).unwrap();
            out.push((file.clone(), file::read(&bytes).unwrap_or_else(|e| panic!("{file}: {e}"))));
        }
    }
    assert!(!out.is_empty());
    out
}

fn places(layers: &[Layer<'_>]) -> Vec<(usize, usize)> {
    layers.iter().enumerate().flat_map(|(at, layer)| layer.parts.iter().map(move |part| (part.at, at))).collect()
}

/// The layers hold every path of the file once, and two paths that share a place are drawn in the order of the file.
#[test]
fn the_layers_of_every_drawing_hold_each_path_once_and_keep_the_order_that_shows() {
    let mut wrong = Vec::new();
    for (name, drawing) in drawings() {
        let layers = layers::of(&drawing);
        let order = places(&layers);
        let mut held: Vec<usize> = order.iter().map(|(at, _)| *at).collect();
        held.sort_unstable();
        assert_eq!(held, (0..drawing.parts.len()).collect::<Vec<_>>(), "{name}");
        let turn = |part: &Part| order.iter().position(|(at, _)| *at == part.at);
        for (at, later) in drawing.parts.iter().enumerate() {
            for earlier in drawing.parts.iter().take(at).filter(|earlier| later.meets(earlier)) {
                if turn(earlier) > turn(later) {
                    wrong.push(format!("{name}: path {} is drawn under path {}", later.at, earlier.at));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// In one layer no two filled paths overlap (the even-odd rule would leave a hole), and none hides a line under it.
#[test]
fn no_layer_of_a_drawing_holds_two_fills_that_overlap() {
    for (name, drawing) in drawings() {
        for layer in layers::of(&drawing) {
            for (at, later) in layer.parts.iter().enumerate().filter(|(_, part)| part.fills()) {
                for earlier in layer.parts.iter().take(at) {
                    assert!(!(earlier.fills() && later.overlaps(earlier)), "{name}: paths {} and {}", earlier.at, later.at);
                    assert!(!later.hides_line(earlier), "{name}: path {} hides a line of path {}", later.at, earlier.at);
                }
            }
        }
    }
}

#[test]
fn a_drawing_becomes_an_entry_with_its_paths_in_shares_of_the_box() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 50 100" data-goes="Picture" data-line="drawn">
        <path class="outline" d="M 0 0 H 50 V 100 H 0 Z" fill="white" stroke="black" stroke-width="2"/>
        <path class="solid" d="M 10 10 C 20 10 20 20 10 20 Z" fill="black" stroke="none"/>
        <text x="1" y="2">words of the master</text>
    </svg>"#;
    let text = written("a.b", "x/a.b.svg", &file::read(svg.as_bytes()).unwrap());
    assert_eq!(
        text,
        r#"    // `x/a.b.svg`
    Drawing {
        id: "a.b",
        goes: Goes::Member("Picture"),
        weight: Some(0.02),
        layers: &[
            Layer {
                fill: Some(Ink::Fill),
                line: Some(Stroke { ink: Ink::Line, width: 1.0, dashed: false }),
                paths: &[
                    DrawnPath { at: 0, fill: true, line: true, runs: &[
                        IconPath { start: (0.0, 1.0), segs: &[Line(1.0, 1.0), Line(1.0, 0.0), Line(0.0, 0.0), Line(0.0, 1.0)] },
                    ] },
                ],
            },
            Layer {
                fill: Some(Ink::Line),
                line: None,
                paths: &[
                    DrawnPath { at: 1, fill: true, line: false, runs: &[
                        IconPath { start: (0.2, 0.9), segs: &[Cubic(0.4, 0.9, 0.4, 0.8, 0.2, 0.8), Line(0.2, 0.9)] },
                    ] },
                ],
            },
        ],
    },
"#
    );
}

#[test]
fn a_number_is_written_with_a_point_and_no_needless_digits() {
    for (n, text) in [(0.0, "0.0"), (-0.000_000_1, "0.0"), (1.0, "1.0"), (0.123_456_7, "0.123457"), (-0.25, "-0.25"), (12.0, "12.0")] {
        assert_eq!(number(n), text);
    }
}

#[test]
fn a_root_with_no_folder_of_drawings_has_none() {
    let root = std::env::temp_dir().join("no-such-root-of-drawings");
    assert!(import(&root).unwrap().is_none());
}

#[test]
fn each_run_of_a_filled_path_is_a_section_of_its_own_and_the_runs_of_a_line_are_one() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" data-square="Width 5 10">
        <path class="outline" d="M 0 0 H 4 V 4 Z M 6 6 H 9 V 9 Z" fill="white" stroke="black"/>
        <path class="line" d="M 0 9 H 4 M 0 10 H 4" fill="none" stroke="black"/>
    </svg>"#;
    let text = written("a.b", "x/a.b.svg", &file::read(svg.as_bytes()).unwrap());
    assert!(text.contains("goes: Goes::Square { side: \"Width\", at: (0.5, 0.0) },"), "{text}");
    let sections: Vec<&str> = text.lines().map(str::trim).filter(|line| line.starts_with("DrawnPath")).collect();
    let (filled, open) = ("DrawnPath { at: 0, fill: true, line: true, runs: &[", "DrawnPath { at: 1, fill: false, line: true, runs: &[");
    assert_eq!(sections, [filled, filled, open]);
    assert_eq!(text.matches("IconPath").count(), 4);
}
