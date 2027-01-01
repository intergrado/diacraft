//! In a file a part of a flowchart with lanes, or of a pool, names no style of its own where its master's shape names it (
//! and vector). In the drawing it has no master and names `No Style` itself, and gets those links back when the file is read.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Links, Shape, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::masters::file;
use super::{drawing_parts, flowchart, picture, reopened, save_as};
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::{Dir, part_of};
use crate::{blank_session, run};

const NO_STYLE: Links = Links { line: Some(0), fill: Some(0), text: Some(0) };

/// Makes one of the drawings: the session, and the `ID`s of its parts.
type Drawing = fn() -> (Session, Vec<u32>);

/// A new drawing with a BPMN pool of two lanes. → the session, and the `ID`s of its parts.
fn pool() -> (Session, Vec<u32>) {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0, "snap": false}));
    let lane = structure(&mut s)["lanes"][0]["id"].clone();
    run(&mut s, "swimlane.insert", json!({"lane": lane}));
    let parts = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    (s, parts)
}

/// The links of the shapes `ids` of the first page, in their order.
fn links(d: &Document, ids: &[u32]) -> Vec<Links> {
    let page = d.page(1).unwrap();
    ids.iter().map(|id| page.shapes.iter().find(|shape| shape.id == *id).unwrap().sheet.links).collect()
}

/// The links of the shapes of the masters, which are all that the file of one of these drawings holds.
fn master_links(d: &Document) -> Vec<Links> {
    d.masters.iter().map(|master| master.shapes.get(0).unwrap().sheet.links).collect()
}

/// The file at `path` written again with `change` made to each of its `parts`, as another program, or an earlier DiaCraft, left them.
fn rewritten(path: &str, parts: &[u32], change: impl Fn(u32, &mut Shape)) -> Vec<u8> {
    let mut d = file(path);
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for id in parts {
        let at = page.shapes.iter().position(|shape| shape.id == *id).unwrap();
        change(*id, Arc::make_mut(page.shapes.get_mut(at).unwrap()));
    }
    diacraft_vsdx::write(&d, None).unwrap()
}

/// Gives the shape the three links to `No Style`, as a file of an earlier build holds them.
fn name_no_style(_id: u32, shape: &mut Shape) {
    Arc::make_mut(&mut shape.sheet).links = NO_STYLE;
}

/// No part in the file names a style, each master's shape names `No Style`, and the file opens as the drawing it was.
#[test]
fn in_the_file_no_part_names_a_style_and_each_master_shape_names_no_style() {
    let dir = Dir::new();
    let drawings: [(&str, Drawing); 3] =
        [("horizontal flowchart", || flowchart("us", "horizontal")), ("vertical flowchart", || flowchart("metric", "vertical")), ("pool", pool)];
    for (what, drawing) in drawings {
        let (mut s, parts) = drawing();
        assert_eq!(links(doc(&s), &parts), vec![NO_STYLE; parts.len()], "{what}: the drawing");
        let was = picture(&mut s, &dir);
        let path = dir.path("lanes.vsdx");
        save_as(&mut s, &path);
        let held = file(&path);
        assert!(held.page(1).unwrap().shapes.iter().all(|shape| shape.master.is_some()), "{what}: every part is an instance");
        assert_eq!(links(&held, &parts), vec![Links::default(); parts.len()], "{what}: the parts in the file");
        assert_eq!(master_links(&held), vec![NO_STYLE; held.masters.len()], "{what}: the masters' shapes");
        assert_eq!(links(doc(&s), &parts), vec![NO_STYLE; parts.len()], "{what}: the drawing that was saved");
        let mut back = reopened(&path);
        assert!(doc(&back).page(1).unwrap().shapes.iter().all(|shape| shape.master.is_none()), "{what}");
        assert_eq!(links(doc(&back), &parts), vec![NO_STYLE; parts.len()], "{what}: the file opened");
        assert!(picture(&mut back, &dir) == was, "{what}: the picture is as before the save");
        // Saved once more with no change, the file is as it was.
        let once = drawing_parts(&std::fs::read(&path).unwrap());
        run(&mut back, "file.save", json!({"force": true}));
        assert!(drawing_parts(&std::fs::read(&path).unwrap()) == once, "{what}: a second save");
    }
}

/// What the reference application leaves of such a file when it saves it: a lane keeps its `FillPattern` and names no style.
#[test]
fn a_file_whose_lanes_hold_a_fill_and_name_no_style_opens_with_filled_lanes() {
    let dir = Dir::new();
    let (mut s, parts) = pool();
    let path = dir.path("lanes.vsdx");
    save_as(&mut s, &path);
    let lanes: Vec<u32> =
        structure(&mut s)["lanes"].as_array().unwrap().iter().map(|lane| u32::try_from(lane["id"].as_u64().unwrap()).unwrap()).collect();
    let filled = rewritten(&path, &parts, |id, shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.links = Links::default();
        if lanes.contains(&id) {
            sheet.cells.put("FillPattern", Cell::constant(Value::from_text("1")));
        }
    });
    let back = reopened(&dir.write("theirs.vsdx", &filled));
    assert_eq!(links(doc(&back), &parts), vec![NO_STYLE; parts.len()]);
    let page = doc(&back).page(1).unwrap();
    for lane in &lanes {
        let shape = page.shapes.iter().find(|shape| shape.id == *lane).unwrap();
        assert_eq!(shape.sheet.cell("FillPattern").and_then(|cell| cell.value.as_ref()).map(|value| value.text()), Some("1"), "lane {lane}");
        assert!(shape.master.is_none(), "lane {lane}");
    }
}

/// A part that follows a theme names the theme's style, in the file as in the drawing.
#[test]
fn a_part_that_follows_a_theme_names_the_themes_style_in_the_file() {
    let dir = Dir::new();
    let (mut s, parts) = pool();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": 1, "scope": "all"}));
    let drawn = links(doc(&s), &parts);
    assert!(drawn.iter().any(|links| *links != NO_STYLE), "the theme links the pool: {drawn:?}");
    let path = dir.path("themed.vsdx");
    save_as(&mut s, &path);
    let named = |link: Option<u32>| link.filter(|id| *id != 0);
    let in_file: Vec<Links> = drawn.iter().map(|l| Links { line: named(l.line), fill: named(l.fill), text: named(l.text) }).collect();
    assert_eq!(links(&file(&path), &parts), in_file);
    assert_eq!(links(doc(&reopened(&path)), &parts), drawn);
}

/// A file of DiaCraft 0.3.0, whose parts have the three attributes: saved with no change it keeps them, and saved after a change it has none, looks the same and loses nothing.
#[test]
fn a_file_that_names_the_styles_keeps_its_bytes_until_the_drawing_changes_and_then_names_none() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    let new = dir.path("new.vsdx");
    save_as(&mut s, &new);
    let path = dir.write("old.vsdx", &rewritten(&new, &parts, name_no_style));
    assert_eq!(links(&file(&path), &parts), vec![NO_STYLE; parts.len()], "the file as made");
    let before = drawing_parts(&std::fs::read(&path).unwrap());
    let mut s = reopened(&path);
    assert!(!s.is_dirty());
    run(&mut s, "file.save", json!({"force": true}));
    assert!(drawing_parts(&std::fs::read(&path).unwrap()) == before, "a save with no change");
    run(&mut s, "shape.set_text", json!({"id": parts[3], "text": "Sales"}));
    let was = picture(&mut s, &dir);
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["done"], json!(true), "{saved}");
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    assert_eq!(links(&file(&path), &parts), vec![Links::default(); parts.len()], "the file after a change");
    assert_eq!(links(doc(&s), &parts), vec![NO_STYLE; parts.len()], "the drawing does not change");
    let mut back = reopened(&path);
    assert_eq!(links(doc(&back), &parts), vec![NO_STYLE; parts.len()]);
    assert!(picture(&mut back, &dir) == was, "the file opens as the drawing was saved");
}

/// A part that another program left with fewer cells than its master stays an instance, and keeps the links its file gave it.
#[test]
fn a_part_that_stays_an_instance_keeps_the_links_of_its_file() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    let new = dir.path("new.vsdx");
    save_as(&mut s, &new);
    let lane = parts[3];
    let less = rewritten(&new, &parts, |id, shape| {
        name_no_style(id, shape);
        if id == lane {
            Arc::make_mut(&mut shape.sheet).cells.remove("LineWeight");
        }
    });
    let path = dir.write("less.vsdx", &less);
    let mut s = reopened(&path);
    run(&mut s, "shape.set_text", json!({"id": parts[4], "text": "Stock"}));
    run(&mut s, "file.save", json!({}));
    let held = file(&path);
    let want: Vec<Links> = parts.iter().map(|id| if *id == lane { NO_STYLE } else { Links::default() }).collect();
    assert_eq!(links(&held, &parts), want);
}

/// An `.odg` drawing has no masters of these: it is the same from a file that names the styles and from one that names none, but for a part that stays an instance, whose own link goes before its master.
#[test]
fn an_odg_drawing_is_the_same_from_a_file_that_names_the_styles_and_from_one_that_names_none() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    let new = dir.path("new.vsdx");
    save_as(&mut s, &new);
    let lane = parts[3];
    for stays in [false, true] {
        let odg = |name: &str, named: bool| {
            let bytes = rewritten(&new, &parts, |id, shape| {
                if named {
                    name_no_style(id, shape);
                } else {
                    Arc::make_mut(&mut shape.sheet).links = Links::default();
                }
                if stays && id == lane {
                    Arc::make_mut(&mut shape.sheet).cells.remove("LineWeight");
                }
            });
            let mut s = reopened(&dir.write(&format!("{name}.vsdx"), &bytes));
            let path = dir.path(&format!("{name}.odg"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let bytes = std::fs::read(&path).unwrap();
            (part_of(&bytes, "content.xml"), part_of(&bytes, "styles.xml"))
        };
        // (A part that stays an instance reads No Style, which it names, before its master's weight.)
        assert_eq!(odg("named", true) == odg("plain", false), !stays, "a part that stays an instance: {stays}");
    }
}
