//! What a save keeps of an org chart. The positions (the marker, the Shape Data, the text that shows two of the fields), the links (the glue), the layout cells (the page's
//! `PlaceStyle`, a manager's `ShapePlaceStyle`) and the picture of a position are the model and ride in every format; each is checked in `.diacraft`, VSDX (the model writer and a save into
//! the file) and `.odg` (the model writer and a save into the file), by reading it back, and a save into another format is checked by the check after a save and loses no class.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group;
use diacraft_engine::draw::text_view;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::id_of;
use crate::io::across::across::png as shade;
use crate::support::native_common::{Dir, PINNED};
use crate::{blank_session, run};

/// A drawing of the six 0.2.5 single-shape positions (the old-six fixture; its executive, shape 1, holds a picture).
const OLD_SIX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/engine/it/draw/relayout/org_families/old-six.diacraft");

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

/// A small PNG.
fn png(dir: &Dir) -> String {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 16, 24);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[200u8; 16 * 24 * 4]).unwrap();
    dir.write("face.png", &out)
}

fn put(s: &mut Session, master: &str, at: (f64, f64)) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": at.0, "y": at.1})))
}

/// A chart of six positions: an executive, two managers, two positions under the first manager (which hangs them in a column), one under the second, a picture on the second manager when
/// `picture` (a picture and the text of a shape are not written together in an `.odg`, which says so in words), and names for two.
/// → the ids in the order made.
fn made(s: &mut Session, dir: &Dir, picture: bool) -> Vec<u32> {
    let centre = |s: &Session, id: u32| {
        let c = diacraft_engine::draw::shape_corners(s.document().unwrap(), 1, id).unwrap();
        (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
    };
    let boss = put(s, "executive", (4.25, 9.5));
    let at = centre(s, boss);
    let m1 = put(s, "manager", at);
    let at = centre(s, boss);
    let m2 = put(s, "manager", at);
    let at = centre(s, m1);
    let p1 = put(s, "position", at);
    let at = centre(s, m1);
    let p2 = put(s, "position", at);
    let at = centre(s, m2);
    let p3 = put(s, "assistant", at);
    run(s, "orgchart.arrange", json!({"id": m1, "arrangement": "vertical_right"}));
    run(s, "shapedata.set", json!({"id": boss, "row": "Name", "value": "Ann Lee"}));
    run(s, "shapedata.set", json!({"id": boss, "row": "Title", "value": "Chief"}));
    run(s, "shapedata.set", json!({"id": p3, "row": "Department", "value": "Sales"}));
    if picture {
        run(s, "orgchart.picture_set", json!({"id": m2, "path": png(dir)}));
    }
    vec![boss, m1, m2, p1, p2, p3]
}

/// What a save must keep: the chart as `orgchart.info` tells it, each position's text and Shape Data, and where the shapes are (to a hundredth of an inch).
fn facts(s: &mut Session) -> Value {
    let page = first_page(s);
    let ids: Vec<u32> = s.document().unwrap().page(page).unwrap().shapes.iter().map(|sh| sh.id).collect();
    let info = run(s, "orgchart.info", json!({"page": page, "ids": ids}));
    let doc = s.document().unwrap();
    let mut shapes = Vec::new();
    for sel in info["selected"].as_array().unwrap() {
        if sel["position"] != true {
            continue;
        }
        let id = u32::try_from(sel["id"].as_u64().unwrap()).unwrap();
        let view = text_view(doc, page, id).unwrap();
        let corners = diacraft_engine::draw::shape_corners(doc, page, id).unwrap();
        let at: Vec<f64> = [corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0]
            .iter()
            .map(|v| (v * 100.0).round() / 100.0)
            .collect();
        shapes.push(json!({"info": sel, "text": view.fields.iter().map(|f| f.text.clone()).collect::<Vec<_>>(), "at": at}));
    }
    for sh in &mut shapes {
        let id = sh["info"]["id"].as_u64().unwrap();
        let data = run(s, "shapedata.list", json!({"id": id, "page": page}));
        sh["data"] = data["fields"].as_array().unwrap().iter().map(|f| json!([f["row"], f["value"]])).collect();
    }
    json!({"positions": info["positions"], "links": info["links"], "layout": info["layout"], "shapes": shapes})
}

/// What an `.odg` save of the chart loses by the check after a save: **nothing**. The writer and the check agree on a connector's connection points,
/// its route, its line end, its label and its outline.
fn assert_nothing_differs(saved: &Value) {
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
}

#[test]
fn a_chart_is_kept_by_a_diacraft_save() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    made(&mut s, &dir, true);
    let want = facts(&mut s);
    assert_eq!(want["positions"], 6, "{want}");
    assert_eq!(want["links"], 5);
    let path = dir.path("chart.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    assert_eq!(facts(&mut back), want, ".diacraft");
    // The chart is still one: Re-Layout keeps it as it was.
    run(&mut back, "orgchart.relayout", json!({}));
    assert_eq!(facts(&mut back)["shapes"], want["shapes"], "Re-Layout of the reopened chart changes nothing");
}

#[test]
fn and_by_the_vsdx_writer_and_a_save_into_a_vsdx_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    made(&mut s, &dir, true);
    let want = facts(&mut s);
    let path = dir.path("chart.vsdx");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
    let mut back = opened(&path);
    assert_eq!(facts(&mut back), want, "VSDX from the model");
    // Change the chart in the file it came from and save into it.
    run(&mut back, "orgchart.layout", json!({"layout": "left_to_right"}));
    let into = facts(&mut back);
    run(&mut back, "file.save", json!({}));
    assert_eq!(facts(&mut opened(&path)), into, "VSDX saved into itself");
}

#[test]
fn and_by_an_odg_written_from_the_model_and_a_save_into_an_odg_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    made(&mut s, &dir, false);
    let want = facts(&mut s);
    let path = dir.path("chart.odg");
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_nothing_differs(&saved);
    let mut back = opened(&path);
    assert_eq!(facts(&mut back), want, ".odg from the model");
    // A layout glues the connectors anew, which a save into an `.odg` writes: the file holds the chart as it is, and so does Save As `.diacraft`.
    run(&mut back, "orgchart.layout", json!({"layout": "hanging_left"}));
    let into = facts(&mut back);
    run(&mut back, "file.save", json!({}));
    assert_eq!(facts(&mut opened(&path)), into, "the chart saved into the .odg it came from");
    let native = dir.path("hung.diacraft");
    run(&mut back, "file.save_as", json!({ "path": native }));
    assert_eq!(facts(&mut opened(&native)), into, "Save As .diacraft");
}

#[test]
fn a_chart_saved_across_formats_is_checked_and_loses_no_class() {
    // The trip .diacraft -> VSDX -> .odg keeps every class the check compares (user cells, shape data, pictures, text).
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    made(&mut s, &dir, false);
    let native = dir.path("chart.diacraft");
    run(&mut s, "file.save_as", json!({ "path": native }));
    let mut from_native = opened(&native);
    for ext in ["vsdx", "odg"] {
        let saved = run(&mut from_native, "file.save_as", json!({ "path": dir.path(&format!("across.{ext}")) }));
        if ext == "odg" {
            assert_nothing_differs(&saved);
        } else {
            assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{ext}: {saved}");
        }
        let want = facts(&mut opened(&native));
        assert_eq!(facts(&mut opened(&dir.path(&format!("across.{ext}")))), want, "{ext}");
    }
}

#[test]
fn an_odg_holds_a_group_positions_picture_and_a_single_shapes_with_its_words() {
    // A group position's picture is on its frame member, which holds no text. The single shape holds its picture and its text in one shape, whose words
    // are in the picture's `draw:image`.
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    made(&mut s, &dir, true);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("pic.odg") }));
    assert_nothing_differs(&saved);
    // The single form: the 0.2.5 drawing (the old-six fixture), whose executive (shape 1) holds a picture.
    let mut old = blank_session();
    old.pin_clock(Some(PINNED));
    run(&mut old, "file.open", json!({ "path": OLD_SIX }));
    let saved = run(&mut old, "file.save_as", json!({ "path": dir.path("old.odg") }));
    assert_nothing_differs(&saved);
    run(&mut old, "orgchart.picture_delete", json!({"id": 1}));
    let saved = run(&mut old, "file.save", json!({}));
    assert_nothing_differs(&saved);
}

// ------------------------------------------------------------------------------------------------- a picture exchanged in a `.vsdx` that was opened

/// A picture of `bytes` in the file `name` of `dir` → the file's path and the bytes.
fn picture_file(dir: &Dir, name: &str, bytes: Vec<u8>) -> (String, Vec<u8>) {
    (dir.write(name, &bytes), bytes)
}

/// A JPEG of which only the head is read.
fn jpeg() -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0];
    out.extend_from_slice(&[0xFF, 0xC0, 0, 17, 8, 0, 24, 0, 16, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1, 0xFF, 0xD9]);
    out
}

fn set(s: &mut Session, id: u32, file: &(String, Vec<u8>)) {
    let page = first_page(s);
    run(s, "orgchart.picture_set", json!({"id": id, "page": page, "path": file.0}));
}

/// The bytes of the picture that position `id` of the first page shows: its `frame` member's for a position that is a group.
fn on_card(s: &Session, id: u32) -> Option<Vec<u8>> {
    let page = first_page(s);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id)?;
    let holder = org_group::parts(doc, &at).frame().and_then(|member| doc.shape(&member.at)).or_else(|| doc.shape(&at))?;
    holder.foreign.as_ref()?.picture.as_ref().map(|media| media.bytes.to_vec())
}

/// The pictures of the package at `path`, in the order of their bytes.
pub(crate) fn media_of(path: &str) -> Vec<Vec<u8>> {
    let package = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let mut out: Vec<Vec<u8>> = package.parts().filter(|name| name.contains("/media/")).map(|name| package.part(name).unwrap().to_vec()).collect();
    out.sort();
    out
}

pub(crate) fn sorted(mut of: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    of.sort();
    of
}

/// Saves into the file the drawing stands on, and holds the check after the save to no difference.
#[track_caller]
pub(crate) fn saved_clean(s: &mut Session) {
    let saved = run(s, "file.save", json!({}));
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
}

/// A chart with no picture but those `on` gives, `(place in [`made`]'s order, picture)`, saved as the `.vsdx` at `path` → the session and the ids.
fn charted(dir: &Dir, path: &str, on: &[(usize, &(String, Vec<u8>))]) -> (Session, Vec<u32>) {
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    let ids = made(&mut s, dir, false);
    for (place, file) in on {
        set(&mut s, ids[*place], file);
    }
    run(&mut s, "file.save_as", json!({ "path": path }));
    (s, ids)
}

#[test]
fn a_changed_picture_is_written_by_a_save_into_an_opened_vsdx_file() {
    let dir = Dir::new();
    let (first, second) = (picture_file(&dir, "a.png", shade(40)), picture_file(&dir, "b.png", shade(90)));
    let path = dir.path("chart.vsdx");
    let (_, ids) = charted(&dir, &path, &[(2, &first)]);
    let mut back = opened(&path);
    set(&mut back, ids[2], &second);
    let want = facts(&mut back);
    saved_clean(&mut back);
    let mut again = opened(&path);
    assert_eq!(on_card(&again, ids[2]), Some(second.1.clone()), "the card shows the second picture");
    assert_eq!(media_of(&path), [second.1], "the first picture is not in the file");
    assert_eq!(facts(&mut again), want, "the chart, its words, links and places are as they were");
    // With no edit the Save after it leaves the file's bytes.
    let bytes = std::fs::read(&path).unwrap();
    run(&mut again, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn a_second_picture_after_a_save_with_no_reopening_is_written() {
    let dir = Dir::new();
    let pictures = [30, 60, 120].map(|n| picture_file(&dir, &format!("{n}.png"), shade(n)));
    let path = dir.path("chart.vsdx");
    let (mut s, ids) = charted(&dir, &path, &[(2, &pictures[0])]);
    for next in &pictures[1..] {
        set(&mut s, ids[2], next);
        saved_clean(&mut s);
        assert_eq!(on_card(&opened(&path), ids[2]), Some(next.1.clone()));
        assert_eq!(media_of(&path), std::slice::from_ref(&next.1));
    }
}

#[test]
fn a_picture_deleted_and_another_inserted_with_no_save_between_is_written() {
    let dir = Dir::new();
    let (first, second) = (picture_file(&dir, "a.png", shade(40)), picture_file(&dir, "b.png", shade(90)));
    let path = dir.path("chart.vsdx");
    let (_, ids) = charted(&dir, &path, &[(2, &first)]);
    let mut back = opened(&path);
    run(&mut back, "orgchart.picture_delete", json!({"id": ids[2]}));
    set(&mut back, ids[2], &second);
    saved_clean(&mut back);
    assert_eq!(on_card(&opened(&path), ids[2]), Some(second.1.clone()));
    assert_eq!(media_of(&path), [second.1]);
}

#[test]
fn a_picture_changed_on_a_position_that_is_one_shape_is_written() {
    // The 0.2.5 form (the old-six fixture): its executive, shape 1, holds its picture itself; the made chart's positions are groups of a family, whose `frame` member holds it.
    let dir = Dir::new();
    let path = dir.path("old.vsdx");
    let mut old = blank_session();
    old.pin_clock(Some(PINNED));
    run(&mut old, "file.open", json!({ "path": OLD_SIX }));
    run(&mut old, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    let before = on_card(&back, 1).expect("the fixture's picture");
    let second = picture_file(&dir, "b.png", shade(90));
    set(&mut back, 1, &second);
    saved_clean(&mut back);
    assert_eq!(on_card(&opened(&path), 1), Some(second.1.clone()));
    assert!(!media_of(&path).contains(&before), "the first picture is not in the file");
}

#[test]
fn two_cards_that_show_one_picture_keep_it_for_the_other_when_one_gets_another() {
    let dir = Dir::new();
    let (shared, other) = (picture_file(&dir, "a.png", shade(40)), picture_file(&dir, "b.png", shade(90)));
    let path = dir.path("chart.vsdx");
    let (_, ids) = charted(&dir, &path, &[(1, &shared), (2, &shared)]);
    let mut back = opened(&path);
    set(&mut back, ids[2], &other);
    saved_clean(&mut back);
    let again = opened(&path);
    assert_eq!((on_card(&again, ids[1]), on_card(&again, ids[2])), (Some(shared.1.clone()), Some(other.1.clone())));
    assert_eq!(media_of(&path), sorted(vec![shared.1, other.1]));
}

#[test]
fn two_cards_that_get_one_new_picture_share_it_and_the_old_ones_leave_the_file() {
    let dir = Dir::new();
    let [one, two, next] = [40, 60, 90].map(|n| picture_file(&dir, &format!("{n}.png"), shade(n)));
    let path = dir.path("chart.vsdx");
    let (_, ids) = charted(&dir, &path, &[(1, &one), (2, &two)]);
    let mut back = opened(&path);
    set(&mut back, ids[1], &next);
    set(&mut back, ids[2], &next);
    saved_clean(&mut back);
    let again = opened(&path);
    assert_eq!((on_card(&again, ids[1]), on_card(&again, ids[2])), (Some(next.1.clone()), Some(next.1.clone())));
    assert_eq!(media_of(&path), [next.1]);
}

#[test]
fn a_picture_of_another_type_takes_the_place_of_a_png() {
    let gif = b"GIF89a\x10\x00\x18\x00\x80\x00\x00\xff\x00\x00\xff\xff\xff,\x00\x00\x00\x00\x10\x00\x18\x00\x00\x02\x02D\x01\x00;".to_vec();
    for (name, bytes) in [("b.jpg", jpeg()), ("b.gif", gif)] {
        let dir = Dir::new();
        let (first, second) = (picture_file(&dir, "a.png", shade(40)), picture_file(&dir, name, bytes));
        let path = dir.path("chart.vsdx");
        let (_, ids) = charted(&dir, &path, &[(2, &first)]);
        let mut back = opened(&path);
        set(&mut back, ids[2], &second);
        saved_clean(&mut back);
        assert_eq!(on_card(&opened(&path), ids[2]), Some(second.1.clone()), "{name}");
        assert!(!media_of(&path).contains(&first.1), "{name}: the first picture is not in the file");
    }
}

#[test]
fn photos_renewed_in_a_folder_and_put_on_again_are_written() {
    let dir = Dir::new();
    let photos = Dir::new();
    let path = dir.path("chart.vsdx");
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    let ids = made(&mut s, &dir, false);
    run(&mut s, "shapedata.set", json!({"id": ids[1], "row": "Name", "value": "Bo Li"}));
    let folder = photos.path("");
    let renew = |shades: [u8; 2]| {
        photos.write("Ann Lee.png", &shade(shades[0]));
        photos.write("Bo Li.png", &shade(shades[1]));
    };
    renew([30, 60]);
    run(&mut s, "orgchart.pictures_from_folder", json!({ "folder": folder }));
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    // One photo renewed stops nothing, and both renewed neither.
    for shades in [[90, 60], [120, 150]] {
        renew(shades);
        run(&mut back, "orgchart.pictures_from_folder", json!({ "folder": folder }));
        saved_clean(&mut back);
        let again = opened(&path);
        assert_eq!((on_card(&again, ids[0]), on_card(&again, ids[1])), (Some(shade(shades[0])), Some(shade(shades[1]))), "{shades:?}");
        assert_eq!(media_of(&path), sorted(vec![shade(shades[0]), shade(shades[1])]), "{shades:?}");
    }
}

#[test]
fn an_undo_and_a_redo_of_a_change_of_picture_after_a_save_are_written() {
    let dir = Dir::new();
    let (first, second) = (picture_file(&dir, "a.png", shade(40)), picture_file(&dir, "b.png", shade(90)));
    let path = dir.path("chart.vsdx");
    let (_, ids) = charted(&dir, &path, &[(2, &first)]);
    let mut back = opened(&path);
    set(&mut back, ids[2], &second);
    saved_clean(&mut back);
    for (command, shown) in [("edit.undo", &first), ("edit.redo", &second), ("edit.undo", &first)] {
        run(&mut back, command, json!({}));
        saved_clean(&mut back);
        assert_eq!(on_card(&opened(&path), ids[2]), Some(shown.1.clone()), "{command}");
        assert_eq!(media_of(&path), std::slice::from_ref(&shown.1), "{command}");
    }
}

#[test]
fn a_picture_changed_on_a_position_of_a_background_page_is_written() {
    let dir = Dir::new();
    let (first, second) = (picture_file(&dir, "a.png", shade(40)), picture_file(&dir, "b.png", shade(90)));
    let path = dir.path("behind.vsdx");
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    let behind = id_of(&run(&mut s, "page.add", json!({"background": true, "name": "Behind"})));
    let card = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": behind, "x": 4.0, "y": 4.0})));
    run(&mut s, "orgchart.picture_set", json!({"id": card, "page": behind, "path": first.0}));
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    run(&mut back, "orgchart.picture_set", json!({"id": card, "page": behind, "path": second.0}));
    saved_clean(&mut back);
    assert_eq!(media_of(&path), [second.1]);
}

/// A `.vsdx` as another program may make it: one position by the rows the reference gives its own, with a picture, an attribute and an element DiaCraft does not know.
fn a_position_of_another_program(picture: &[u8]) -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#;
    let rows = r#"<Section N="User"><Row N="msvReplaceClass"><Cell N="Value" V="visOrgChart" U="STR"/></Row><Row N="ShapeType"><Cell N="Value" V="1"/></Row></Section>"#;
    let data = r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData>"#;
    let shape = format!(r#"<Shape ID="1" Type="Foreign" Odd="kept">{cells}{rows}{data}<Extra>a note</Extra></Shape>"#);
    let page = PageSpec::new(1, "P1").shapes(&shape).rel("rId1", &format!("{OD}image"), "../media/image1.png");
    VsdxBuilder::new().page(page).with(Pkg::new().part("/visio/media/image1.png", "image/png", picture)).build()
}

#[test]
fn a_picture_changed_in_a_file_another_program_made_is_written_and_what_dia_craft_does_not_know_stays() {
    let dir = Dir::new();
    let first = shade(40);
    let second = picture_file(&dir, "b.png", shade(90));
    let path = dir.write("theirs.vsdx", &a_position_of_another_program(&first));
    let mut s = opened(&path);
    set(&mut s, 1, &second);
    saved_clean(&mut s);
    assert_eq!(on_card(&opened(&path), 1), Some(second.1.clone()));
    assert_eq!(media_of(&path), [second.1]);
    let package = Package::read(&std::fs::read(&path).unwrap(), &Limits::default()).unwrap();
    let page = String::from_utf8(package.part("/visio/pages/page1.xml").unwrap().to_vec()).unwrap();
    assert!(page.contains(r#"Odd="kept""#) && page.contains("<Extra>a note</Extra>"), "{page}");
}
