//! An embedded object, a linked one and a linked picture pasted into another drawing, by the shapes format of the clipboard: the document comes once, under a name that is free there, and the drawing
//! saves it in each format. A control comes as its picture, and a web page is given pictures alone.

use diacraft_engine::ClipboardOffer;
use diacraft_native::fragment;
use diacraft_testkit::embedded_documents::{document_part, picture_part};

use super::*;
use crate::draw::copy::clip_shapes::fragment_of;
use crate::support::odg_build;

impl Desk {
    /// The shapes `ids` of page `page` of this drawing pasted on page `to` of `other`: the `ID`s that they have there.
    #[track_caller]
    fn paste_into(&mut self, page: u32, ids: &[u32], other: &mut Desk, to: u32) -> Vec<u32> {
        ids_of(&self.answer_of(page, ids, other, to))
    }

    /// The answer of that paste.
    #[track_caller]
    fn answer_of(&mut self, page: u32, ids: &[u32], other: &mut Desk, to: u32) -> Value {
        self.run("edit.copy", json!({ "page": page, "ids": ids }));
        other.receive(&fragment_of(&self.s));
        let answer = other.run("edit.paste", json!({ "page": to }));
        check_session(&other.s).unwrap();
        answer
    }

    fn receive(&mut self, bytes: &[u8]) {
        self.s.receive_clipboard(ClipboardOffer::Shapes(bytes)).expect("the shapes are read");
    }
}

/// A new drawing of one page, `Page-1`, saved as `name`.
fn blank(name: &str) -> Desk {
    let mut desk = Desk { dir: Dir::new(), s: Session::isolated(), name: String::new() };
    desk.run("file.new", json!({}));
    desk.save_as(name);
    desk
}

/// The `ID` of the first page of the drawing, and its name.
fn first_of(desk: &Desk) -> (u32, String) {
    let page = desk.s.document().unwrap().pages.iter().next().unwrap();
    (page.id, page.name.to_string())
}

/// A drawing whose page shows a document of its own, `text`, in a part with the name of the first document, and with the picture of the first document when `pictured`.
fn with_a_document(text: &str, pictured: bool) -> Desk {
    let types = [("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"), ("emf", "image/x-emf")];
    let kinds = types.into_iter().fold(Pkg::new(), |parts, (extension, kind)| parts.default_type(extension, kind));
    let mut parts = kinds.part_without_override(&document_part(1), document(text));
    if pictured {
        parts = parts.part_without_override(&picture_part(7), metafile(50));
        parts = parts.rel(&document_part(1), "rId1", &format!("{OD}image"), "../media/image7.emf");
    }
    let page = page_of(1, "Own", &object(5, "rId1"), &[("rId1", package_type(), "../embeddings/document1.docx")]);
    Desk::opened("own.vsdx", &VsdxBuilder::new().page(page).with(parts).build())
}

#[test]
fn an_object_pasted_into_a_drawing_of_each_format_is_there_with_its_document() {
    for name in ["new.vsdx", "new.diacraft", "new.odg"] {
        let (mut from, mut to) = (two_pages(), blank(name));
        let (page, title) = first_of(&to);
        assert_eq!(from.paste_into(1, &[5, 6, 7], &mut to, page).len(), 3, "{name}");
        // A second paste of the first brings no second document.
        assert_eq!(from.paste_into(1, &[5], &mut to, page).len(), 1, "{name}");
        to.save();
        to.assert_in_each_format(&[(&title, &[FIRST_LEAD, FIRST_LEAD, SECOND_LEAD])]);
    }
}

#[test]
fn a_paste_that_brings_documents_says_once_that_they_came_whole() {
    let (mut from, mut to) = (two_pages(), blank("new.vsdx"));
    let (page, _) = first_of(&to);
    for (ids, notes) in [
        (&[5, 7][..], json!(["the copied object brought its whole document along, not only its picture"])),
        (&[5, 6], json!(["the copied objects brought their whole documents along, not only their pictures"])),
        (&[7], Value::Null),
    ] {
        assert_eq!(from.answer_of(1, ids, &mut to, page)["notes"], notes, "{ids:?}");
    }
    // On another page of its own drawing nothing new comes, and nothing is said.
    assert!(from.go(Way::Paste, 1, &[5], 2).1.get("notes").is_none());
}

#[test]
fn an_undo_takes_the_document_from_the_other_drawing_and_a_redo_brings_it_with_a_save_between() {
    for name in ["new.vsdx", "new.diacraft", "new.odg"] {
        let (mut from, mut to) = (two_pages(), blank(name));
        let (page, title) = first_of(&to);
        let before = to.s.document().unwrap().pages.clone();
        from.paste_into(1, &[5], &mut to, page);
        to.save();
        assert_eq!(to.holding(FIRST), 1, "{name}");
        to.run("edit.undo", json!({}));
        assert!(to.s.document().unwrap().pages == before, "{name}: the pages are as they were");
        to.save();
        assert_eq!(to.holding(FIRST), 0, "{name}");
        to.run("edit.redo", json!({}));
        to.save();
        to.assert_in_each_format(&[(&title, &[FIRST_LEAD])]);
    }
}

#[test]
fn a_drawing_of_no_vsdx_file_that_loses_the_last_object_it_was_given_holds_nothing_of_one_again() {
    let held = |desk: &Desk| Desk::opened("plain.diacraft", &desk.bytes()).s.document().unwrap().vsdx.clone();
    // A new drawing holds the settings of its window; one read from the .odg of another program holds nothing of a VSDX file.
    let (mut from, mut to) = (two_pages(), Desk::opened("plain.odg", &odg_build::Drawing::new().page("").bytes()));
    to.save_as("plain.diacraft");
    assert_eq!(held(&to), None);
    let (page, _) = first_of(&to);
    let made = from.paste_into(1, &[5], &mut to, page);
    to.save();
    assert_eq!(held(&to).unwrap().rels.len(), 1);
    to.run("shape.delete", json!({ "page": page, "ids": made }));
    to.save();
    assert_eq!((held(&to), to.holding(FIRST)), (None, 0));
}

#[test]
fn a_document_takes_a_free_name_beside_another_and_the_drawing_s_own_when_it_is_the_same() {
    // The drawing's part of that name holds the second document.
    let (mut from, mut to) = (two_pages(), with_a_document(SECOND, true));
    from.paste_into(1, &[5], &mut to, 1);
    to.save();
    to.assert_leads("another document", &[("Own", &["package SECOND, picture 50", FIRST_LEAD])]);
    // It holds the first, with the same picture: there is one part of it still.
    let mut to = with_a_document(FIRST, true);
    from.paste_into(1, &[5], &mut to, 1);
    to.save();
    to.assert_leads("the same document", &[("Own", &[FIRST_LEAD, FIRST_LEAD])]);
    assert_eq!(to.holding(FIRST), 1);
    // It holds the first with no picture: the shape that comes keeps its own, by a part of its own.
    let mut to = with_a_document(FIRST, false);
    from.paste_into(1, &[5], &mut to, 1);
    to.save();
    to.assert_leads("the same document with no picture", &[("Own", &["package FIRST", FIRST_LEAD])]);
    // Pasted again, it finds the one that came with its picture.
    from.paste_into(1, &[5], &mut to, 1);
    to.save();
    to.assert_leads("pasted again", &[("Own", &["package FIRST", FIRST_LEAD, FIRST_LEAD])]);
    assert_eq!(to.holding(FIRST), 2);
}

#[test]
fn a_page_with_no_part_takes_the_objects_of_two_drawings() {
    let (mut one, mut two, mut to) = (two_pages(), two_pages(), blank("new.vsdx"));
    let new = number(&to.run("page.add", json!({ "name": "New" })), "id");
    one.paste_into(1, &[5], &mut to, new);
    // The `Id`s of the two copies are the same, and lead to two documents.
    two.paste_into(2, &[9], &mut to, new);
    for _ in 0..3 {
        to.run("edit.paste", json!({ "page": new }));
    }
    to.save();
    assert_eq!(rows_of(&to.bytes(), PAGE2).len(), 2, "a row for each document");
    to.assert_in_each_format(&[("New", &[FIRST_LEAD, SECOND_LEAD, SECOND_LEAD, SECOND_LEAD, SECOND_LEAD])]);
}

#[test]
fn a_linked_object_and_a_linked_picture_keep_their_address_in_the_other_drawing() {
    let picture = object(8, "rId4").replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="Bitmap""#);
    let one = page_of(1, "One", &format!("{}{picture}", object(5, "rId3")), &[]);
    let parts = Pkg::new().rel_external(PAGE1, "rId3", &format!("{OD}oleObject"), PLAN).rel_external(PAGE1, "rId4", &format!("{OD}image"), PHOTO);
    let mut from = Desk::opened("links.vsdx", &VsdxBuilder::new().page(one).with(parts).build());
    let mut to = blank("new.vsdx");
    let (page, title) = first_of(&to);
    from.paste_into(1, &[5, 8], &mut to, page);
    let (plan, photo) = (format!("oleObject {PLAN}"), format!("image {PHOTO}"));
    to.save();
    to.assert_leads("saved", &[(&title, &[&plan, &photo])]);
    to.save_as("links.diacraft");
    let mut again = Desk::opened("links.diacraft", &to.bytes());
    again.save_as("back.vsdx");
    again.assert_leads("by a .diacraft", &[(&title, &[&plan, &photo])]);
    // A web page is told no address, and a linked picture is nothing without its own.
    from.run("edit.copy", json!({ "page": 1, "ids": [5, 8] }));
    assert!(fragment::for_web_page(&fragment_of(&from.s)).is_err());
}

#[test]
fn a_control_comes_as_its_picture_and_without_a_picture_not_at_all() {
    let shape = object(8, "rId3").replace(r#"ObjectType="2""#, r#"ObjectType="1024""#);
    let kind = "http://schemas.microsoft.com/office/2006/relationships/activeXControlBinary";
    let part = format!("{DIR}/activeX/activeX1.bin");
    let control =
        || documents().rel(PAGE1, "rId3", kind, "../activeX/activeX1.bin").part(&part, "application/vnd.ms-office.activeX", document(CONTROL));
    let mut from = with_one_more(&shape, control().rel(&part, "rId1", &format!("{OD}image"), "../media/image2.emf"));
    let mut to = blank("new.vsdx");
    let (page, title) = first_of(&to);
    from.paste_into(1, &[8], &mut to, page);
    to.save();
    assert_eq!(to.holding(CONTROL), 0);
    to.assert_leads("a control", &[(&title, &["image picture 60"])]);
    let mut from = with_one_more(&shape, control());
    from.run("edit.copy", json!({ "page": 1, "ids": [8] }));
    assert!(from.s.clipboard_fragment().unwrap().unwrap().not_carried.is_some());
}

#[test]
fn a_web_page_is_given_the_picture_of_an_object_and_not_its_document() {
    let mut from = two_pages();
    from.run("edit.copy", json!({ "page": 1, "ids": [5, 7] }));
    let whole = fragment_of(&from.s);
    let web = fragment::for_web_page(&whole).unwrap();
    let read = |bytes: &[u8]| fragment::decode(bytes, &fragment::limits()).unwrap().document;
    assert_eq!((read(&whole).parts.len(), read(&web).parts.len()), (1, 0));
    let mut to = blank("new.vsdx");
    let (page, title) = first_of(&to);
    to.receive(&web);
    to.run("edit.paste", json!({ "page": page }));
    to.save();
    to.assert_leads("from a web page's copy", &[(&title, &["image picture 50"])]);
    assert_eq!(to.holding(FIRST), 0);
}

#[test]
fn a_drawing_in_another_tab_takes_the_copy_with_its_documents() {
    let (mut from, mut to) = (two_pages(), blank("new.vsdx"));
    let (page, title) = first_of(&to);
    from.run("edit.copy", json!({ "page": 1, "ids": [5, 6] }));
    assert!(to.s.take_copy_from(&from.s).unwrap(), "the copy is taken");
    to.run("edit.paste", json!({ "page": page }));
    check_session(&to.s).unwrap();
    to.assert_in_each_format(&[(&title, &[FIRST_LEAD, SECOND_LEAD])]);
}

#[test]
fn documents_that_pass_the_size_of_the_shapes_format_stay_and_the_copy_says_so() {
    let part = format!("{DIR}/embeddings/large.bin");
    let large = Pkg::new().part(&part, "application/vnd.openxmlformats-officedocument.oleObject", super::heavy::large());
    let large = large.rel(&part, "rId1", &format!("{OD}image"), "../media/image2.emf");
    let rows = [("rId1", format!("{OD}oleObject"), "../embeddings/large.bin"), ("rId2", package_type(), "../embeddings/document2.docx")];
    let page = page_of(1, "One", &format!("{}{}", object(5, "rId1"), object(6, "rId2")), &rows);
    let built = VsdxBuilder::new().page(page).page(PageSpec::new(2, "Two").shapes("")).with(documents()).with(large).pkg().stored().build();
    let (mut from, mut to) = (Desk::opened("large.vsdx", &built), blank("new.vsdx"));
    let (page, title) = first_of(&to);
    let answer = from.answer_of(1, &[5, 6], &mut to, page);
    assert!(answer.get("notes").is_none(), "no document came: {answer}");
    let copied = from.s.clipboard_fragment().unwrap().unwrap();
    assert_eq!(copied.not_carried, None);
    assert_eq!(copied.pictures_alone.as_deref(), Some("the documents of the objects pass 64 MiB, so another drawing gets the pictures they show"));
    to.save();
    to.assert_leads("pictures alone", &[(&title, &["image picture 60", "image picture 60"])]);
    // A copy of what fits says nothing of it, and in the drawing itself the large one goes along.
    from.run("edit.copy", json!({ "page": 1, "ids": [6] }));
    assert_eq!(from.s.clipboard_fragment().unwrap().unwrap().pictures_alone, None);
    from.go(Way::Paste, 1, &[5], 2);
    assert_eq!(from.s.document().unwrap().parts.iter().filter(|part| part.bytes.len() > fragment::MAX_BYTES).count(), 1);
}

#[test]
fn a_master_made_of_a_copy_from_another_drawing_shows_the_picture() {
    let (mut from, mut to) = (two_pages(), blank("new.vsdx"));
    from.run("edit.copy", json!({ "page": 1, "ids": [5] }));
    to.receive(&fragment_of(&from.s));
    to.run("master.paste", json!({}));
    to.save();
    assert_eq!(to.holding(FIRST), 0);
}
