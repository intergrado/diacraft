//! A position's photo is saved into an `.odg` that was opened: the position stays a position with its lines glued, and a photo put in, exchanged and taken off comes back. A photo that was exchanged
//! or taken off is no longer in the package. A flat `.fodg` holds no position (`docs/commands/file.md`: it keeps none of a group's own data and no link to a
//! master), so a drawing opened from one keeps its chart in another file.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group;
use serde_json::{Value, json};

use crate::draw::shapes::edit::id_of;
use crate::support::native_common::{Dir, PINNED};
use crate::support::odg_build::Drawing;
use crate::support::odg_build::{part_bytes, part_names};
use crate::{blank_session, run};

/// A PNG of one colour, `width` by `height` pixels, written as `name`: its path and its bytes.
fn photo(dir: &Dir, name: &str, width: u32, height: u32) -> (String, Vec<u8>) {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&vec![180u8; (width * height * 4) as usize]).unwrap();
    (dir.write(name, &bytes), bytes)
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

/// An executive and a manager under them on the first page → the manager's `ID`.
fn chart(s: &mut Session) -> u32 {
    let page = first_page(s);
    let boss = id_of(&run(s, "shape.drop", json!({"master": "orgchart.executive", "page": page, "x": 4.25, "y": 9.5})));
    let corners = diacraft_engine::draw::shape_corners(s.document().unwrap(), page, boss).unwrap();
    let (x, y) = (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0);
    id_of(&run(s, "shape.drop", json!({"master": "orgchart.manager", "page": page, "x": x, "y": y})))
}

/// The manager is still a position under the executive, with the line glued at both ends, and shows the photo `wanted` or none.
fn assert_position(s: &mut Session, manager: u32, wanted: Option<&[u8]>, when: &str) {
    let page = first_page(s);
    let told: Value = run(s, "orgchart.info", json!({"page": page, "ids": [manager]}));
    assert_eq!((told["positions"].clone(), told["links"].clone()), (json!(2), json!(1)), "{when}: {told}");
    let selected = &told["selected"][0];
    assert_eq!((selected["position"].clone(), selected["kind"].clone()), (json!(true), json!("Manager")), "{when}: {told}");
    assert_eq!(selected["picture"]["has"], json!(wanted.is_some()), "{when}: {told}");
    let doc = s.document().unwrap();
    assert_eq!(doc.page(page).unwrap().connects.len(), 2, "{when}: the line is glued at both ends");
    let at = doc.find_shape(Owner::Page(page), manager).unwrap();
    let held = org_group::parts(doc, &at).frame().and_then(|frame| doc.shape(&frame.at)).and_then(|frame| frame.foreign.as_deref());
    let picture = held.and_then(|data| data.picture.as_deref()).map(|media| &media.bytes[..]);
    assert_eq!(picture, wanted, "{when}: the photo of the frame");
}

/// Saves the drawing into the file it was opened from, which must find nothing that differs, and opens it again.
fn saved_and_reopened(mut s: Session, path: &str) -> Session {
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!((saved["checked"]["done"].as_bool(), saved["checked"]["classes"].clone()), (Some(true), json!([])), "{saved}");
    opened(path)
}

#[test]
fn a_photo_of_a_position_is_saved_into_an_opened_odg() {
    let dir = Dir::new();
    let path = dir.path("chart.odg");
    let mut made = blank_session();
    made.pin_clock(Some(PINNED));
    let manager = chart(&mut made);
    run(&mut made, "file.save_as", json!({ "path": path }));
    let (first, first_bytes) = photo(&dir, "first.png", 40, 60);
    let (second, second_bytes) = photo(&dir, "second.png", 60, 30);
    let mut s = opened(&path);
    assert_position(&mut s, manager, None, "opened");
    for (step, file, wanted) in [
        ("a photo put in", Some(&first), Some(&first_bytes)),
        ("another photo", Some(&second), Some(&second_bytes)),
        ("the photo taken off", None, None),
    ] {
        match file {
            Some(file) => run(&mut s, "orgchart.picture_set", json!({"id": manager, "path": file})),
            None => run(&mut s, "orgchart.picture_delete", json!({"id": manager})),
        };
        s = saved_and_reopened(s, &path);
        assert_position(&mut s, manager, wanted.map(Vec::as_slice), step);
        // The entry of a photo that went is out of the package, as the picture of a deleted shape is.
        let package = dir.read("chart.odg");
        for photo in [&first_bytes, &second_bytes] {
            let holds = |name: &String| part_bytes(&package, name).as_ref() == Some(photo);
            let holding: Vec<String> = part_names(&package).into_iter().filter(holds).collect();
            assert_eq!(!holding.is_empty(), wanted == Some(photo), "{step}: a photo is in {holding:?}");
        }
    }
}

/// A chart drawn in a drawing opened from a flat `.fodg`: Save refuses it in words and leaves the file as it was, and a Save As to an `.odg` holds the position with its photo.
#[test]
fn a_position_with_a_photo_in_a_flat_drawing_is_refused_by_save_and_kept_by_a_save_as_odg() {
    let dir = Dir::new();
    let flat = Drawing::new().page("").flat_bytes();
    let mut s = opened(&dir.write("chart.fodg", &flat));
    let manager = chart(&mut s);
    let (file, bytes) = photo(&dir, "photo.png", 40, 60);
    run(&mut s, "orgchart.picture_set", json!({"id": manager, "path": file}));
    assert_position(&mut s, manager, Some(&bytes), "before a save");
    let words = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(words.contains("a drawing opened from a flat file is saved only as a flat file by Save"), "{words}");
    assert_eq!(dir.read("chart.fodg"), flat, "the flat file is as it was");
    let package = dir.path("chart.odg");
    run(&mut s, "file.save_as", json!({ "path": package }));
    assert_position(&mut opened(&package), manager, Some(&bytes), "saved as an .odg");
}
