//! The settings of a draw.io library shape through an open and a save (M-KEEP):
//! they are in the saved file while the shape goes back by its library name, and are counted when it does not.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::import::{Imported, words};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, named, opened, saved, user};
use crate::io::formats::drawiofile::drawio_save_group_1d::counted;
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::io::formats::drawiofile::figures::edits::make_the_box;
use crate::io::formats::drawiofile::figures::round_trip::first_shape;
use crate::{check_session, run};

const LOST: &str = "drawio_write_params_dropped";

const LAYERED: &str = "shape=mxgraph.basic.layered_rect;dx=10;outlineConnect=0;";

/// A shape of each way a library shape opens, with settings that DiaCraft does not draw: a stand-in, a master, a master of parts, a figure turned by `direction`, a wireframe's box, a block
/// arrow with a shaft of its own, a turned one and one that stays a box.
const SHAPES: [&str; 8] = [
    LAYERED,
    "shape=mxgraph.basic.rect;fillColor2=none;size=20;indent=5;rectStyle=snip;",
    "shape=mxgraph.basic.isocube;isoAngle=15;",
    "shape=mxgraph.flowchart.start_1;direction=south;pointerEvents=1;",
    "shape=mxgraph.mockup.containers.browserWindow;mainText=https://example.com;strokeColor2=#008cff;strokeColor3=#c4c4c4;",
    "shape=mxgraph.arrows2.arrow;dy=0.4;dx=25;notch=0;",
    "shape=mxgraph.arrows2.twoWayArrow;direction=south;dy=0.3;dx=18;",
    "shape=mxgraph.arrows2.calloutArrow;direction=west;dy=10;dx=20;notch=10;arrowHead=12;",
];

fn cells(styles: &[&str]) -> Vec<u8> {
    let cells: Vec<String> = styles
        .iter()
        .zip(0u32..)
        .map(|(style, i)| lab(&format!("c{i}"), style, "", f64::from(i % 4) * 200.0, f64::from(i / 4) * 200.0, 120.0, 80.0))
        .collect();
    file_of(&cells.concat())
}

/// Holds the save of `doc` to every key and value of [`SHAPES`], each said once, and gives the file.
#[track_caller]
fn assert_whole(doc: &Document, what: &str) -> String {
    let all = named(doc);
    assert_eq!(all.len(), SHAPES.len(), "{what}");
    assert_eq!(counted(doc, LOST), 0, "{what}");
    let xml = saved(doc);
    for (shape, style) in all.iter().zip(SHAPES) {
        let id = format!("s{}", shape.id);
        let written = style_of(&xml, &id);
        for (key, value) in style.split(';').filter_map(|pair| pair.split_once('=')) {
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{what}, {style} {key}: {written}");
            let said = written.split(';').filter(|pair| pair.split_once('=').is_some_and(|(k, _)| k == key)).count();
            assert_eq!(said, 1, "{what}, {style} {key}: {written}");
        }
    }
    xml
}

#[test]
fn a_library_shape_opened_and_saved_has_the_settings_of_its_file() {
    let (mut s, dir, _) = opened("settings.drawio", &cells(&SHAPES));
    let doc = s.document().unwrap();
    let rows = |doc: &Document| named(doc).iter().map(|shape| user(shape, "drawio_params")).collect::<Vec<_>>();
    let first = rows(doc);
    assert_eq!(first[0].as_deref(), Some("dx=10;outlineConnect=0"));
    let mut xml = assert_whole(doc, "opened");
    for round in 1..=2 {
        let back = reopen(&xml);
        assert_eq!(rows(&back), first, "round {round}");
        xml = assert_whole(&back, &format!("saved as .drawio and opened, round {round}"));
    }
    assert_eq!(check_session(&s), Ok(()));
    for kind in ["vsdx", "diacraft"] {
        let path = dir.path(&format!("settings.{kind}"));
        run(&mut s, "file.save_as", json!({"path": path, "force": true}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        assert_whole(again.document().unwrap(), &format!("saved as .{kind} and opened"));
    }
}

/// The card of an open says a shape with a setting that is not kept, and does not count those that are.
#[test]
fn the_card_says_only_the_settings_that_are_not_kept() {
    let said = |styles: &[&str]| {
        let (_s, _dir, result) = opened("card.drawio", &cells(styles));
        words(&Imported::from_json(&result["imported"]).expect("what the open noted"))
    };
    let whole = said(&[LAYERED]);
    assert!(!whole.iter().any(|line| line.contains("setting")), "{whole:?}");
    let bad = "shape=mxgraph.basic.layered_rect;dx=&lt;b&gt;;dy=1;";
    let one = said(&[LAYERED, bad]);
    assert!(one.contains(&"1 shape keeps only part of the settings of its library shape.".to_owned()), "{one:?}");
    let two = said(&[bad, bad]);
    assert!(two.contains(&"2 shapes keep only part of the settings of their library shape.".to_owned()), "{two:?}");
}

/// The row's text is a part of the drawing, which anyone may have written: only a setting that an open would keep, and that the save does not say itself, is written.
#[test]
fn an_edited_row_writes_nothing_but_settings() {
    for (style, row, want) in [
        (LAYERED, "a=1;shape=x;html=<b>", "a=1"),
        (LAYERED, "a=1;link=https://example.com;fontSource=https://example.com;fillColor=red", "a=1"),
        ("shape=mxgraph.bpmn.event;outline=end;symbol=terminate2;dx=10;", "outline=a b;symbol=x;a=1", "a=1"),
    ] {
        let (mut s, _dir, _) = opened("row.drawio", &cells(&[style]));
        let (id, page) = first_shape(&s);
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "User.drawio_params", "formula": format!("\"{row}\"")}));
        let doc = s.document().unwrap();
        let (xml, cell) = (saved(doc), format!("s{id}"));
        let written = style_of(&xml, &cell);
        assert!(written.split(';').any(|pair| pair == want), "{row}: {written}");
        for (key, value) in style.split(';').filter_map(|pair| pair.split_once('=')).filter(|(key, _)| !matches!(*key, "dx" | "outlineConnect")) {
            assert_eq!(key_of(&xml, &cell, key).as_deref(), Some(value), "{row}: {written}");
        }
        for bad in ["shape=x", "<b>", "&lt;", "link=", "fontSource=", "outline=a b", "symbol=x", "fillColor=red", "dx="] {
            assert!(!written.contains(bad), "{row} wrote {bad}: {written}");
        }
    }
}

/// Replace Shape gives the shape another outline, and with it no setting of the old one.
#[test]
fn a_replaced_library_shape_loses_its_settings_and_is_counted() {
    for style in [LAYERED, "shape=mxgraph.basic.star;a=1;"] {
        let (mut s, _dir, _) = opened("replaced.drawio", &cells(&[style]));
        let id = named(s.document().unwrap())[0].id;
        let made = run(&mut s, "shape.change", json!({"ids": [id], "master": "ellipse"}));
        let now = u32::try_from(made["changed"][0].as_u64().unwrap()).unwrap();
        let doc = s.document().unwrap();
        let written = style_of(&saved(doc), &format!("s{now}"));
        assert!(!["mxgraph", "dx=", "outlineConnect=", "a=1"].iter().any(|bad| written.contains(bad)), "{written}");
        assert_eq!(counted(doc, LOST), 1, "{style}");
    }
}

/// A figure is still its library shape only while its outline is the figure's: the oval made a rectangle is a rectangle in draw.io too.
#[test]
fn an_oval_made_a_rectangle_is_written_as_the_rectangle() {
    for turned in ["", "direction=south;"] {
        let (mut s, _dir, _) = opened("oval.drawio", &cells(&[&format!("shape=mxgraph.flowchart.start_1;outlineConnect=0;{turned}")]));
        let (id, _) = first_shape(&s);
        make_the_box(&mut s);
        let doc = s.document().unwrap();
        let written = style_of(&saved(doc), &format!("s{id}"));
        assert!(written.contains("rounded=0"), "{written}");
        assert!(!["mxgraph", "outlineConnect", "direction"].iter().any(|bad| written.contains(bad)), "{written}");
        assert_eq!(counted(doc, LOST), 1, "{written}");
    }
}

/// A `start_1` that holds a member opens as a stand-in, whose outline is the box: that box is still the library shape.
#[test]
fn a_group_of_a_figures_name_goes_back_by_it() {
    let member = "<mxCell id=\"m\" value=\"\" style=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"10\" y=\"10\" width=\"20\" height=\"20\" as=\"geometry\"/></mxCell>";
    let group = lab("g", "shape=mxgraph.flowchart.start_1;outlineConnect=0;", "", 100.0, 100.0, 100.0, 60.0);
    let doc = reopen(&String::from_utf8(file_of(&[group, member.to_owned()].concat())).unwrap());
    let written = style_of(&saved(&doc), &format!("s{}", named(&doc)[0].id));
    assert!(written.contains("shape=mxgraph.flowchart.start_1;") && written.contains("outlineConnect=0;"), "{written}");
    assert_eq!(counted(&doc, LOST), 0);
}

/// A group that draws in front of its members is two cells, and the settings are with the name on the one that is drawn.
#[test]
fn the_settings_of_a_group_with_a_front_cell_are_on_that_cell() {
    let member = "<mxCell id=\"m\" value=\"\" style=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"10\" y=\"10\" width=\"20\" height=\"20\" as=\"geometry\"/></mxCell>";
    let group = lab("g", "shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.group_vpc;outlineConnect=0;fillColor=#ffffff;", "", 100.0, 100.0, 100.0, 60.0);
    let (mut s, _dir, _) = opened("front.drawio", &file_of(&[group, member.to_owned()].concat()));
    let (id, page) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "DisplayMode", "formula": "2"}));
    let xml = saved(s.document().unwrap());
    let front = format!("s{id}_front");
    assert_eq!(key_of(&xml, &front, "shape").as_deref(), Some("mxgraph.aws4.group"), "{}", style_of(&xml, &front));
    assert_eq!(key_of(&xml, &front, "outlineConnect").as_deref(), Some("0"), "{}", style_of(&xml, &front));
    let own = style_of(&xml, &format!("s{id}"));
    assert!(!own.contains("outlineConnect"), "{own}");
}
