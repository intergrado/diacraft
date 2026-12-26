//! What stands beside the paste on another page: a duplicated page, a duplicate on the page, and the picture of a copy, of shapes that show pictures, objects and links.

use diacraft_testkit::embedded_documents::picture_part;

use super::*;
use crate::draw::copy::clip_picture::budget;

/// A page with a picture of the file, a linked picture, a linked object and an object, the last two in a group; a background page with an object of its own.
fn mixed() -> Desk {
    let bitmap = |id: u32, rel: &str| object(id, rel).replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="EnhMetaFile""#);
    let group = format!(
        r#"<Shape ID="10" Type="Group"><Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="4"/><Cell N="Height" V="4"/><Shapes>{}{}</Shapes></Shape>"#,
        object(11, "rId1"),
        object(12, "rId3")
    );
    let one = page_of(
        1,
        "One",
        &format!("{}{}{group}", bitmap(5, "rId5"), bitmap(6, "rId4")),
        &[("rId1", package_type(), "../embeddings/document1.docx"), ("rId5", format!("{OD}image"), "../media/image9.emf")],
    );
    let back = page_of(2, "Back", &object(9, "rId1"), &[("rId1", package_type(), "../embeddings/document2.docx")]).attrs(r#" Background="1""#);
    let parts = documents()
        .part_without_override(&picture_part(9), metafile(90))
        .rel_external(PAGE1, "rId3", &format!("{OD}oleObject"), PLAN)
        .rel_external(PAGE1, "rId4", &format!("{OD}image"), PHOTO);
    Desk::opened("mixed.vsdx", &VsdxBuilder::new().page(one).page(back).with(parts).build())
}

#[test]
fn a_duplicated_page_and_a_duplicate_on_the_page_lead_where_the_originals_do() {
    let (plan, photo) = (format!("oleObject {PLAN}"), format!("image {PHOTO}"));
    let all: [&str; 4] = [FIRST_LEAD, &plan, &photo, "image picture 90"];
    let mut desk = mixed();
    desk.save();
    desk.assert_leads("as opened", &[("One", &all), ("Back", &[SECOND_LEAD])]);
    let mut names = Vec::new();
    for page in [1, 2] {
        let copy = number(&desk.run("page.duplicate", json!({ "id": page })), "id");
        names.push(desk.s.document().unwrap().page(copy).unwrap().name.to_string());
    }
    // By Duplicate and by a drag with Ctrl, which is the same command with a distance.
    desk.run("shape.duplicate", json!({ "page": 1, "ids": [5, 6, 10] }));
    desk.run("shape.duplicate", json!({ "page": 2, "ids": [9], "dx": 1.0, "dy": 0.5 }));
    desk.save();
    let twice = [all, all].concat();
    desk.assert_leads("copied", &[("One", &twice), ("Back", &[SECOND_LEAD, SECOND_LEAD]), (&names[0], &all), (&names[1], &[SECOND_LEAD])]);
    assert_eq!((desk.holding(FIRST), desk.holding(SECOND)), (1, 1));
}

#[test]
fn a_selection_of_pictures_objects_and_links_goes_to_another_page_together() {
    let (plan, photo) = (format!("oleObject {PLAN}"), format!("image {PHOTO}"));
    let all: [&str; 4] = [FIRST_LEAD, &plan, &photo, "image picture 90"];
    for way in WAYS {
        let mut desk = mixed();
        let (made, answer) = desk.go(way, 1, &[5, 6, 10], 2);
        assert_eq!((made.len(), number(&answer, "created")), (3, 5), "{way:?}: {answer}");
        desk.save();
        let left: &[&str] = if way == Way::Move { &[] } else { &all };
        desk.assert_leads(&format!("{way:?}"), &[("One", left), ("Back", &[all.as_slice(), &[SECOND_LEAD]].concat())]);
    }
}

#[test]
fn the_picture_of_a_copy_shows_the_objects_among_its_shapes() {
    let mut desk = mixed();
    desk.run("edit.copy", json!({ "page": 1, "ids": [5, 6, 10] }));
    let picture = desk.s.clipboard_picture().expect("the copy has pictures");
    let budget = budget();
    let raster = picture.raster(&budget).unwrap();
    assert!(raster.width > 0 && raster.height > 0);
    let png = picture.png(&budget).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    let svg = String::from_utf8(picture.svg(&budget).unwrap()).unwrap();
    assert!(!svg.contains(PHOTO) && !svg.contains("Users/ann"), "a picture of a copy says no address");
}
