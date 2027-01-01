//! **An outline whose view box counts in the frame is not told as a loss.** Such an outline (a side of the view box is 0) is written again from the cells by every save of the drawing's model
//! (another size of the frame would draw the kept element otherwise), so the check after the save compares the cells and not the path of the element.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Passthrough, RawAttrs, RawNode, Value};
use serde_json::json;

use crate::run;
use crate::support::native_common::pinned;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in};

const NO_SIZE: &str = "0 0 0 0";

/// Two glue points of the element's own, in the units of its view box, with the ways their lines leave.
const GLUE: &str = r#"draw:glue-points="2000 0 4000 1000" draw:glue-point-leaving-directions="270 0""#;

/// A shape with a path and a text area that name formulas the element does not define, the view box `view` (of no size, `0 0 0 0`, or of one) and the further attributes `more`.
fn framed(view: &str, more: &str) -> Vec<u8> {
    let shape = format!(
        r#"<draw:custom-shape draw:style-name="gr1" svg:x="2cm" svg:y="7cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry {more} svg:viewBox="{view}" draw:text-areas="0 0 ?f3 ?f2" draw:type="ooxml-rect" draw:enhanced-path="M 0 0 L ?f3 0 ?f3 ?f2 0 ?f2 Z N"/></draw:custom-shape>"#
    );
    Drawing::new().page(&shape).bytes()
}

/// The drawing saved as a file of the kind `kind`, opened, and saved as an `.odg` with `plant` changing the file that is read back: what the check found.
fn saved_by_way_of((view, more): (&str, &str), kind: &str, plant: impl FnMut(&mut Document) + 'static) -> serde_json::Value {
    let dir = Dir::new();
    let name = format!("a.{kind}");
    run(&mut open_bytes_in(&dir, "a.odg", &framed(view, more)), "file.save_as", json!({ "path": dir.path(&name) }));
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.path(&name) }));
    let said = diacraft_engine::check::seams::with_tamper(plant, || run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") })));
    said["checked"].clone()
}

#[test]
fn an_outline_that_counts_in_the_frame_is_not_told_as_lost() {
    for kind in ["vsdx", "diacraft"] {
        let checked = saved_by_way_of((NO_SIZE, ""), kind, |_| {});
        assert_eq!(checked["classes"], json!([]), "{kind}: {checked}");
    }
}

/// The cells of the outline are compared all the same: a file read back that draws another line is told.
#[test]
fn another_outline_in_the_file_read_back_is_still_told() {
    let plant = |file: &mut Document| {
        let page = Arc::make_mut(file.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        for section in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|section| section.name.as_str() == "Geometry") {
            if let Some(row) = Arc::make_mut(section).rows.get_mut(1) {
                Arc::make_mut(row).cells.insert(CellName::new("X"), Cell::constant(Value::from_number(0.5).unwrap()));
            }
        }
    };
    let checked = saved_by_way_of((NO_SIZE, ""), "vsdx", plant);
    let classes: Vec<&str> = checked["classes"].as_array().unwrap().iter().map(|class| class["class"].as_str().unwrap()).collect();
    assert!(classes.contains(&"geometry"), "{checked}");
}

/// Puts `value` in the attribute `name` of the geometry element that the first shape keeps.
fn put_in_the_element(file: &mut Document, name: &str, value: &str) {
    let page = Arc::make_mut(file.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let kept = &mut shape.ext.make_mut().odf.kept.kept;
    let changed = kept.iter().map(|placed| {
        let mut placed = placed.clone();
        if let RawNode::Element(el) = &mut placed.node
            && el.name.as_ref() == "draw:enhanced-geometry"
        {
            let attrs = el.attrs.iter().map(|(of, held)| (of, if of == name { value } else { held }));
            el.attrs = RawAttrs::from_pairs(attrs.collect::<Vec<_>>());
        }
        placed
    });
    *kept = Passthrough::from_nodes(changed.collect());
}

/// The classes that the check found.
fn classes(checked: &serde_json::Value) -> Vec<&str> {
    checked["classes"].as_array().unwrap().iter().map(|class| class["class"].as_str().unwrap()).collect()
}

/// The same element with a view box of a size is one that the save keeps, and a file that holds another path or other glue points is told.
#[test]
fn another_path_of_an_element_with_a_box_of_a_size_is_still_told() {
    for (name, value) in [("draw:enhanced-path", "M 0 0 L 100 0 Z N"), ("draw:glue-points", "0 0 21600 21600")] {
        let shape = ("0 0 21600 21600", r#"draw:glue-points="10800 0 21600 10800""#);
        let checked = saved_by_way_of(shape, "vsdx", move |file| put_in_the_element(file, name, value));
        assert!(!classes(&checked).is_empty(), "{name}: {checked}");
    }
}

/// The glue points of such an outline are in its `Connection` rows, which every save of the model writes again in its own box, so the two files say them in other numbers.
#[test]
fn glue_points_of_an_outline_that_counts_in_the_frame_are_not_told_as_lost() {
    for kind in ["vsdx", "diacraft"] {
        let checked = saved_by_way_of((NO_SIZE, GLUE), kind, |_| {});
        assert_eq!(checked["classes"], json!([]), "{kind}: {checked}");
    }
}

/// Changes the `Connection` rows of the first shape of the file that is read back.
fn change_the_rows(file: &mut Document, change: impl Fn(&mut diacraft_doc::Rows)) {
    let page = Arc::make_mut(file.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let mut found = false;
    for section in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|section| section.name.as_str() == "Connection") {
        change(&mut Arc::make_mut(section).rows);
        found = true;
    }
    assert!(found, "the shape of the file has glue points");
}

/// The rows are compared all the same: a file read back that lacks a glue point, or holds one a quarter of a millimetre off, is told.
#[test]
fn a_glue_point_lost_or_moved_in_such_an_outline_is_still_told() {
    let lost = |file: &mut Document| {
        change_the_rows(file, |rows| {
            rows.pop().unwrap();
        });
    };
    let moved = |file: &mut Document| {
        change_the_rows(file, |rows| {
            let row = Arc::make_mut(rows.last_mut().unwrap());
            let mut x = row.cells.get("X").unwrap().clone();
            let at = x.value.as_ref().and_then(Value::number).unwrap();
            x.value = Value::from_number(at + 0.01);
            row.cells.put("X", x);
        });
    };
    let checked = saved_by_way_of((NO_SIZE, GLUE), "vsdx", lost);
    assert_eq!(classes(&checked), ["connections", "formulas"], "lost: {checked}");
    let checked = saved_by_way_of((NO_SIZE, GLUE), "vsdx", moved);
    assert_eq!(classes(&checked), ["connections"], "moved: {checked}");
}
