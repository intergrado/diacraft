//! The settings of a draw.io library shape that the reader does not read, kept beside it for a save (M-KEEP), and the two ovals of the flowchart library
//! under a `direction`.

use std::sync::Arc;

use diacraft_doc::{Section, Shape};
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx, warning};

const PARAMS: &str = "drawio_params";
const NOT_KEPT: &str = "drawio_params_not_kept";
const IGNORED: &str = "drawio_style_keys_ignored";
const APPROXIMATED: &str = "drawio_shape_approximated";
const DRAWN: &str = "drawio_library_shape_drawn";

/// A drawing of one shape of 100 by 60 px, `style` as an attribute of a file holds it.
fn one(style: &str) -> Read {
    read_cells(&vtx("a", "1", style, 0.0, 0.0, 100.0, 60.0))
}

/// The text of the row that the only shape of `read` keeps its settings in.
fn params(read: &Read) -> Option<String> {
    S(&only(read)).user().remove(PARAMS)
}

fn geometry(shape: &Shape) -> Vec<Arc<Section>> {
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").cloned().collect()
}

#[test]
fn a_library_shape_keeps_its_settings_and_they_are_no_ignored_keys() {
    let read = one("shape=mxgraph.basic.layered_rect;dx=10;outlineConnect=0;fillColor=#dae8fc;");
    assert_eq!(params(&read).as_deref(), Some("dx=10;outlineConnect=0"));
    assert_eq!(warning(&read, IGNORED), (0, Vec::new()), "the open loses nothing of them");
    assert_eq!(warning(&read, NOT_KEPT), (0, Vec::new()));
    // A stand-in, a master and a figure; the same keys on a shape of no library are ignored.
    for name in ["mxgraph.mockup.containers.window", "mxgraph.basic.star", "mxgraph.flowchart.start_1"] {
        let read = one(&format!("shape={name};mainText=Main menu;strokeColor2=none;size=20;"));
        assert_eq!(params(&read).as_deref(), Some("mainText=Main menu;strokeColor2=none;size=20"), "{name}");
        assert_eq!(warning(&read, IGNORED), (0, Vec::new()), "{name}");
    }
    let plain = one("shape=process;dx=10;outlineConnect=0;");
    assert_eq!(params(&plain), None);
    assert_eq!(warning(&plain, IGNORED), (2, vec!["dx 1".to_owned(), "outlineConnect 1".to_owned()]));
}

/// A container of a cloud library is a group, which keeps its settings as any other shape of a library.
#[test]
fn a_library_group_keeps_its_settings() {
    let style = "shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_vpc;container=1;outlineConnect=0;recursiveResize=0;";
    let read = read_cells(&[vtx("g", "1", style, 0.0, 0.0, 200.0, 100.0), vtx("m", "g", "", 10.0, 10.0, 40.0, 30.0)].concat());
    assert_eq!(params(&read).as_deref(), Some("outlineConnect=0;recursiveResize=0"));
    assert_eq!(warning(&read, IGNORED), (0, Vec::new()));
}

#[test]
fn a_setting_that_may_not_stand_in_a_style_is_not_kept_and_the_shape_is_counted_once() {
    let read = one("shape=mxgraph.basic.layered_rect;dx=&lt;b&gt;;dy=a&quot;b;1x=2;dz=3;");
    assert_eq!(params(&read).as_deref(), Some("dz=3"));
    assert_eq!(warning(&read, NOT_KEPT), (1, vec!["P: a".to_owned()]));
    assert_eq!(warning(&read, IGNORED), (3, vec!["1x 1".to_owned(), "dx 1".to_owned(), "dy 1".to_owned()]), "they are lost, and are said to be");
    // The forty-first.
    let many: String = (0..41).map(|i| format!("k{i}=1;")).collect();
    let read = one(&format!("shape=mxgraph.basic.layered_rect;{many}"));
    assert_eq!(params(&read).map(|text| text.split(';').count()), Some(40));
    assert_eq!(warning(&read, NOT_KEPT).0, 1);
    assert_eq!(warning(&read, IGNORED), (1, vec!["k40 1".to_owned()]));
}

#[test]
fn a_link_and_a_picture_are_never_settings() {
    let read = one("shape=mxgraph.basic.layered_rect;link=https://example.com;image=data:image/png,AAAA;dx=1;");
    let shape = &top(&read)[0];
    assert_eq!(S(shape).user().get(PARAMS).map(String::as_str), Some("dx=1"));
    assert_eq!(warning(&read, NOT_KEPT).0, 1, "the link is lost");
    let picture = one("shape=mxgraph.basic.layered_rect;image=data:image/png,AAAA;dx=1;");
    assert_eq!(warning(&picture, NOT_KEPT).0, 0, "a picture is the picture's");
}

/// Each shape of a style takes its keys out of the count, and the cells of another style with the same key do not.
#[test]
fn the_count_of_ignored_keys_leaves_out_what_each_shape_keeps() {
    let kept = "shape=mxgraph.basic.layered_rect;dx=10;no-key=2;";
    let cells = [
        vtx("a", "1", kept, 0.0, 0.0, 50.0, 50.0),
        vtx("b", "1", kept, 100.0, 0.0, 50.0, 50.0),
        vtx("c", "1", kept, 200.0, 0.0, 50.0, 50.0),
        vtx("d", "1", "shape=process;dx=10;", 300.0, 0.0, 50.0, 50.0),
    ];
    let read = read_cells(&cells.concat());
    assert_eq!(warning(&read, IGNORED), (4, vec!["no-key 3".to_owned(), "dx 1".to_owned()]));
    // The report names the shapes in no order that it promises: the last of a page is made first.
    let (count, mut cases) = warning(&read, NOT_KEPT);
    cases.sort();
    assert_eq!((count, cases), (3, vec!["P: a".to_owned(), "P: b".to_owned(), "P: c".to_owned()]));
    // A key past the names that the count holds apart is taken out of the sum.
    let others: String = (0..64).map(|i| format!("no-key{i}=1;")).collect();
    let read = one(&format!("shape=mxgraph.basic.layered_rect;{others}dx=1;"));
    assert_eq!(params(&read).as_deref(), Some("dx=1"));
    assert_eq!(warning(&read, IGNORED).0, 64);
}

/// A value that another row holds is not kept a second time.
#[test]
fn a_block_arrow_and_a_bpmn_shape_keep_no_key_twice() {
    for (style, values, kept) in [
        ("shape=mxgraph.arrows2.arrow;dy=0.4;dx=40;notch=0;direction=south;", ("drawio_arrow_values", "direction=south;dy=0.4;notch=0"), "dx=40"),
        ("shape=mxgraph.arrows2.bendArrow;dy=15;dx=38;notch=0;arrowHead=55;", ("drawio_arrow_values", "dy=15;notch=0"), "dx=38;arrowHead=55"),
        (
            "shape=mxgraph.bpmn.task2;taskMarker=user;outlineConnect=0;isLoopStandard=1;",
            ("drawio_library_values", "taskMarker=user;isLoopStandard=1"),
            "outlineConnect=0",
        ),
    ] {
        let read = one(style);
        let user = S(&only(&read)).user();
        assert_eq!(user.get(values.0).map(String::as_str), Some(values.1), "{style}");
        assert_eq!(user.get(PARAMS).map(String::as_str), Some(kept), "{style}");
        assert_eq!(warning(&read, NOT_KEPT).0, 0, "{style}");
    }
}

/// A style of more than a mebibyte of keys costs a walk of its text and a row of forty.
#[test]
fn a_hostile_style_of_a_mebibyte_of_keys_stays_within_the_row_and_the_budget() {
    let n = 130_000;
    let style = format!("shape=mxgraph.basic.layered_rect;{}", (0..n).map(|i| format!("k{i}=1;")).collect::<String>());
    assert!(style.len() > 1 << 20);
    let read = one(&style);
    let text = params(&read).expect("the first keys");
    assert!(text.starts_with("k0=1;k1=1;") && text.split(';').count() == 40 && text.len() <= 2_000, "{} bytes", text.len());
    assert_eq!(warning(&read, NOT_KEPT).0, 1);
    assert_eq!(warning(&read, IGNORED).0, n - 40);
    assert!(read.report.work.style_bytes <= 4 * style.len() as u64, "{} bytes walked", read.report.work.style_bytes);
    assert!(read.report.model_bytes < 256 << 10, "{} bytes held", read.report.model_bytes);
    // A value of a mebibyte.
    let long = one(&format!("shape=mxgraph.basic.layered_rect;dx={};dy=1;", "x".repeat(1 << 20)));
    assert_eq!(params(&long).as_deref(), Some("dy=1"));
}

/// A turn changes nothing in an ellipse, so the oval and the circle are drawn for every `direction`, which is kept for the save.
#[test]
fn dlib_v37_a_start_shape_with_a_direction_is_the_ellipse() {
    let plain = geometry(&only(&one("shape=ellipse;")));
    for name in ["start_1", "start_2"] {
        for direction in ["east", "south", "west", "north"] {
            let what = format!("{name} {direction}");
            let read = one(&format!("shape=mxgraph.flowchart.{name};direction={direction};"));
            let shape = only(&read);
            assert_eq!(geometry(&shape), plain, "{what}");
            let user = S(&shape).user();
            assert_eq!(user.get("drawio_shape"), Some(&format!("mxgraph.flowchart.{name}")), "{what}");
            assert_eq!(user.get("drawio_direction").map(String::as_str), (direction != "east").then_some(direction), "{what}");
            assert_eq!(warning(&read, APPROXIMATED), (0, Vec::new()), "{what}");
            assert_eq!(warning(&read, DRAWN), (1, vec![format!("mxgraph.flowchart.{name} 1")]), "{what}");
        }
    }
}
