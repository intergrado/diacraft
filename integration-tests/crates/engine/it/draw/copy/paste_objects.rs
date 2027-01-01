//! **An embedded object goes to another page of its drawing** (`docs/commands/clipboard.md` "Objects"), by a paste, a copy and a move to a page's tab: its document, its
//! picture and its type go along, and the file holds the document once. A linked object and a linked picture keep their address. A shape with something of its page that DiaCraft does not know is
//! left out of a paste, which says so, and refuses a move.
//!
//! What a shape leads to is read in the package that was saved: the row that its `ForeignData` names, the type of the row, and what is at its target.

mod beside;
mod heavy;
mod other_drawing;

use std::collections::BTreeMap;

use diacraft_doc::{Document, RawNode, Shape};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::embedded_documents::{FIRST, SECOND, document, documents, metafile, object, package_type, rectangle};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder};
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

const PAGE1: &str = "/visio/pages/page1.xml";
const PAGE2: &str = "/visio/pages/page2.xml";

/// The bytes of a control.
const CONTROL: &str = "CONTROL-SECRET";
/// Where a linked object and a linked picture are.
const PLAN: &str = "file:///C:/Users/ann/plan.docx";
const PHOTO: &str = "https://example.org/photo.png";

const WAYS: [Way; 3] = [Way::Paste, Way::Copy, Way::Move];

const FIRST_LEAD: &str = "package FIRST, picture 50";
const SECOND_LEAD: &str = "package SECOND, picture 60";

/// The ways a shape goes to another page of its drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Paste,
    /// A copy to the page's tab.
    Copy,
    /// A move to the page's tab.
    Move,
}

/// A session with a file of its own on the disk.
struct Desk {
    dir: Dir,
    s: Session,
    name: String,
}

impl Desk {
    /// The file `name` with the bytes `bytes`, opened.
    fn opened(name: &str, bytes: &[u8]) -> Desk {
        let dir = Dir::new();
        let path = dir.write(name, bytes);
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        Desk { dir, s, name: name.to_owned() }
    }

    fn run(&mut self, id: &str, params: Value) -> Value {
        run(&mut self.s, id, params)
    }

    /// The words that refuse the command, which changes nothing.
    #[track_caller]
    fn refused(&mut self, id: &str, params: Value) -> String {
        let before = snapshot(&self.s);
        let refused = self.s.execute(id, &params).expect_err("it is refused");
        assert!(snapshot(&self.s) == before, "a refusal changes nothing");
        refused.to_string()
    }

    /// The shapes `ids` of page `from` to page `to`: the `ID`s that they have there, and the answer.
    #[track_caller]
    fn go(&mut self, way: Way, from: u32, ids: &[u32], to: u32) -> (Vec<u32>, Value) {
        let answer = match way {
            Way::Paste => {
                self.run("edit.copy", json!({ "page": from, "ids": ids }));
                self.run("edit.paste", json!({ "page": to }))
            }
            Way::Copy | Way::Move => self.run("shape.transfer_page", json!({ "page": from, "to": to, "ids": ids, "copy": way == Way::Copy })),
        };
        check_session(&self.s).unwrap();
        (ids_of(&answer), answer)
    }

    /// `file.save`, after which the drawing is clean.
    #[track_caller]
    fn save(&mut self) {
        self.run("file.save", json!({}));
        assert!(!self.s.is_dirty(), "the drawing is clean after a save");
    }

    /// `file.save_as` to `name`, which the drawing's file is from then on.
    #[track_caller]
    fn save_as(&mut self, name: &str) {
        let path = self.dir.path(name);
        self.run("file.save_as", json!({ "path": path }));
        name.clone_into(&mut self.name);
        assert!(!self.s.is_dirty(), "the drawing is clean after a save");
    }

    fn bytes(&self) -> Vec<u8> {
        self.dir.read(&self.name)
    }

    /// How many entries of the file, inflated, hold `text`.
    fn holding(&self, text: &str) -> usize {
        use diacraft_container::zip::Archive;
        let bytes = self.bytes();
        let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
        let mut found = 0;
        for at in 0..archive.entries().len() {
            let Ok(data) = archive.inflate(at, &mut diacraft_container::Work::default()) else { continue };
            found += usize::from(data.windows(text.len()).any(|window| window == text.as_bytes()));
        }
        found
    }

    /// Asserts that the drawing leads as `wanted` says in the file it is saved to, in each format, opened there again and written as a `.vsdx`; that a second save writes the same bytes; and that each
    /// file holds each document that a shape leads to once.
    #[track_caller]
    fn assert_in_each_format(&mut self, wanted: &[(&str, &[&str])]) {
        self.save();
        let bytes = self.bytes();
        self.save();
        assert!(self.bytes() == bytes, "a second save with no edit writes the same bytes");
        for name in ["now.vsdx", "now.vsdm", "now.diacraft", "now.odg"] {
            self.save_as(name);
            let mut again = Desk::opened(name, &self.bytes());
            for (text, short) in [(FIRST, "FIRST"), (SECOND, "SECOND"), (CONTROL, "CONTROL")] {
                let shown = wanted.iter().any(|(_, shapes)| shapes.iter().any(|lead| lead.contains(short)));
                assert_eq!(again.holding(text), usize::from(shown), "{text} in {name}");
            }
            if !name.starts_with("now.vsd") {
                again.save_as("back.vsdx");
            }
            if name == "now.odg" {
                again.assert_documents(name, wanted);
            } else {
                again.assert_leads(name, wanted);
            }
            assert!(!again.s.is_dirty());
        }
    }

    /// Asserts what the shapes of each page named lead to in the file, which is a VSDX package.
    #[track_caller]
    fn assert_leads(&self, what: &str, wanted: &[(&str, &[&str])]) {
        self.assert_led(what, wanted, |lead| lead);
    }

    /// [`Desk::assert_leads`] for a file made from an `.odg`, where a document that is no compound file has no row to its picture: which document each shape leads to is compared, and not the picture.
    #[track_caller]
    fn assert_documents(&self, what: &str, wanted: &[(&str, &[&str])]) {
        self.assert_led(what, wanted, |lead| lead.split_once(", picture").map_or(lead, |(document, _)| document));
    }

    /// Asserts that `part_of` says the same of what the shapes lead to and of what is wanted.
    #[track_caller]
    fn assert_led(&self, what: &str, wanted: &[(&str, &[&str])], part_of: fn(&str) -> &str) {
        for (page, shapes) in wanted {
            let led = leads(&self.bytes(), page);
            let mut led: Vec<&str> = led.iter().map(|lead| part_of(lead)).collect();
            led.sort_unstable();
            let mut shapes: Vec<&str> = shapes.iter().map(|lead| part_of(lead)).collect();
            shapes.sort_unstable();
            assert_eq!(led, shapes, "{what}: the page {page}");
        }
    }
}

fn ids_of(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

fn number(answer: &Value, key: &str) -> u32 {
    u32::try_from(answer[key].as_u64().unwrap()).unwrap()
}

/// The relationship id that a shape names: that of its `ForeignData`, read or kept as it was written.
fn named_by(shape: &Shape) -> Option<String> {
    let kept = || {
        shape.passthrough.iter().find_map(|placed| match &placed.node {
            RawNode::Element(data) if &*data.name == "ForeignData" => data.children.iter().find_map(|child| match child {
                RawNode::Element(rel) if &*rel.name == "Rel" => rel.attrs.get("r:id").map(str::to_owned),
                _ => None,
            }),
            _ => None,
        })
    };
    shape.foreign.as_ref().map_or_else(kept, |foreign| foreign.rel_id.as_deref().map(str::to_owned))
}

/// In words, which of the parts of these tests `bytes` are.
fn known(bytes: &[u8]) -> String {
    let texts = [(FIRST, "FIRST"), (SECOND, "SECOND"), (CONTROL, "CONTROL")];
    let documents = texts.into_iter().find(|(text, _)| bytes == document(text)).map(|(_, short)| short.to_owned());
    let pictures = || [50, 60, 90].into_iter().find(|wide| bytes == metafile(*wide)).map(|wide| format!("picture {wide}"));
    documents.or_else(pictures).unwrap_or_else(|| format!("{} bytes", bytes.len()))
}

/// What each shape of the page `name` that shows something leads to in the package `bytes`, in words: the last word of the type of its row, what is there, and the picture that stands for it.
fn leads(bytes: &[u8], name: &str) -> Vec<String> {
    let desk = Desk::opened("read.vsdx", bytes);
    let doc: &Document = desk.s.document().unwrap();
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let page = doc.pages.iter().find(|page| &*page.name == name).unwrap_or_else(|| panic!("no page {name}"));
    let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
    let mut found = Vec::new();
    for (shape, _) in page.shapes.walk().filter(|(shape, _)| shape.foreign.is_some() || named_by(shape).is_some()) {
        let Some(row) = named_by(shape).and_then(|id| rels.get(&id).cloned()) else {
            found.push(format!("shape {} names no row", shape.id));
            continue;
        };
        let kind = row.ty.rsplit('/').next().unwrap_or_default().to_owned();
        let Some(target) = row.target.as_deref() else {
            found.push(format!("{kind} {}", row.target_raw));
            continue;
        };
        let part = package.part(target).unwrap_or_else(|| panic!("no part {target}"));
        let pictures = package.rels(target).map(|rels| rels.items).unwrap_or_default();
        let stands = pictures.iter().filter_map(|row| Some(known(package.part(row.target.as_deref()?)?))).map(|picture| format!(", {picture}"));
        found.push(format!("{kind} {}{}", known(part), stands.collect::<String>()));
        // The picture that a shape shows is the one that its object leads to.
        if let Some(media) = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()) {
            assert!(found.last().unwrap().contains(&known(&media.bytes)), "shape {} shows {}, and leads to {found:?}", shape.id, known(&media.bytes));
        }
    }
    found
}

/// The rows that the part `part` of the package has to anything but a master and a page, by their `Id`.
fn rows_of(bytes: &[u8], part: &str) -> BTreeMap<String, String> {
    let rels = Package::read(bytes, &Limits::default()).unwrap().rels(part).unwrap();
    let shown = rels.items.iter().filter(|row| !["master", "page"].iter().any(|word| row.ty.ends_with(word)));
    shown.map(|row| (row.id.clone(), row.target_raw.clone())).collect()
}

/// A page of the file, with the rows `rows` of its part to the parts of the package: the `Id`, the type and the target.
fn page_of(id: u32, name: &str, shapes: &str, rows: &[(&str, String, &str)]) -> PageSpec {
    let page = PageSpec::new(id, name).shapes(shapes);
    rows.iter().fold(page, |page, (id, kind, target)| page.rel(id, kind, target))
}

/// The objects 5 and 6 of the first page, and its rectangle.
fn first_page() -> PageSpec {
    let shapes = format!("{}{}{}", object(5, "rId1"), object(6, "rId2"), rectangle(7));
    page_of(1, "One", &shapes, &[("rId1", package_type(), "../embeddings/document1.docx"), ("rId2", package_type(), "../embeddings/document2.docx")])
}

/// The second page, whose `rId1` leads to the second document.
fn second_page() -> PageSpec {
    page_of(2, "Two", &object(9, "rId1"), &[("rId1", package_type(), "../embeddings/document2.docx")])
}

/// Two pages: the first shows both documents, and the `rId1` of the second leads to the other document than the `rId1` of the first.
fn two_pages() -> Desk {
    Desk::opened("two.vsdx", &VsdxBuilder::new().page(first_page()).page(second_page()).with(documents()).build())
}

/// The first page with one more shape, `ID` 8, of the markup `shape`, beside an empty second page, with the parts and rows `more`.
fn with_one_more(shape: &str, more: Pkg) -> Desk {
    let shapes = format!("{}{}{shape}", object(5, "rId1"), rectangle(7));
    let page = page_of(1, "One", &shapes, &[("rId1", package_type(), "../embeddings/document1.docx")]);
    let empty = PageSpec::new(2, "Two").shapes("");
    Desk::opened("more.vsdx", &VsdxBuilder::new().page(page).page(empty).with(more).build())
}

// ---- what goes along --------------------------------------------------------------------------------------------------------------

#[test]
fn an_object_goes_to_another_page_by_every_way_with_its_own_document_in_each_format() {
    for way in WAYS {
        let mut desk = two_pages();
        let (made, answer) = desk.go(way, 1, &[5, 7], 2);
        assert_eq!((made.len(), number(&answer, "created")), (2, 2), "{way:?}: {answer}");
        assert!(answer.get("notes").is_none(), "{way:?}: {answer}");
        let left: &[&str] = if way == Way::Move { &[SECOND_LEAD] } else { &[FIRST_LEAD, SECOND_LEAD] };
        desk.assert_in_each_format(&[("One", left), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
    }
}

#[test]
fn an_object_goes_to_another_page_of_a_drawing_that_was_opened_from_each_format() {
    for name in ["now.vsdm", "now.diacraft", "now.odg"] {
        for way in WAYS {
            let mut before = two_pages();
            before.save_as(name);
            let mut desk = Desk::opened(name, &before.bytes());
            let pages: Vec<(u32, Vec<u32>)> =
                desk.s.document().unwrap().pages.iter().map(|page| (page.id, page.shapes.iter().map(|shape| shape.id).collect())).collect();
            // The first shape of the first page shows the first document.
            desk.go(way, pages[0].0, &pages[0].1[..1], pages[1].0);
            desk.save();
            let mut again = Desk::opened(name, &desk.bytes());
            again.save_as("back.vsdx");
            let left: &[&str] = if way == Way::Move { &[SECOND_LEAD] } else { &[FIRST_LEAD, SECOND_LEAD] };
            let (what, wanted): (String, [(&str, &[&str]); 2]) = (format!("{name}, {way:?}"), [("One", left), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
            if name == "now.odg" {
                again.assert_documents(&what, &wanted);
            } else {
                again.assert_leads(&what, &wanted);
            }
        }
    }
}

#[test]
fn undo_takes_the_object_back_and_redo_brings_it_again_with_a_save_between() {
    for way in WAYS {
        let mut desk = two_pages();
        let before = desk.s.document().unwrap().pages.clone();
        desk.go(way, 1, &[5], 2);
        desk.save();
        desk.run("edit.undo", json!({}));
        assert!(desk.s.document().unwrap().pages == before, "{way:?}: the pages are as they were");
        desk.save();
        desk.assert_leads("after the undo", &[("One", &[FIRST_LEAD, SECOND_LEAD]), ("Two", &[SECOND_LEAD])]);
        assert_eq!(rows_of(&desk.bytes(), PAGE2).len(), 1, "{way:?}");
        desk.run("edit.redo", json!({}));
        desk.save();
        let left: &[&str] = if way == Way::Move { &[SECOND_LEAD] } else { &[FIRST_LEAD, SECOND_LEAD] };
        desk.assert_leads("after the redo", &[("One", left), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
        assert_eq!(rows_of(&desk.bytes(), PAGE1).len(), left.len(), "{way:?}: a row that no shape names is gone");
        assert_eq!((desk.holding(FIRST), desk.holding(SECOND)), (1, 1), "{way:?}");
    }
}

#[test]
fn the_document_leaves_the_file_with_the_last_shape_that_shows_it() {
    let mut desk = two_pages();
    let (made, _) = desk.go(Way::Paste, 1, &[5], 2);
    desk.save();
    desk.run("shape.delete", json!({ "page": 1, "ids": [5] }));
    desk.save();
    desk.assert_leads("one is left", &[("One", &[SECOND_LEAD]), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
    desk.run("shape.delete", json!({ "page": 2, "ids": made }));
    desk.save();
    assert_eq!((desk.holding(FIRST), desk.holding(SECOND)), (0, 1));
    desk.assert_leads("none is left", &[("One", &[SECOND_LEAD]), ("Two", &[SECOND_LEAD])]);
}

#[test]
fn a_document_that_was_cut_and_saved_away_is_pasted_on_another_page() {
    for name in ["two.vsdx", "cut.vsdx", "cut.diacraft"] {
        let mut desk = two_pages();
        desk.run("edit.cut", json!({ "page": 1, "ids": [5] }));
        desk.save_as(name);
        assert_eq!(desk.holding(FIRST), 0, "{name}");
        desk.run("edit.paste", json!({ "page": 2 }));
        desk.assert_in_each_format(&[("One", &[SECOND_LEAD]), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
    }
}

#[test]
fn a_page_names_one_row_for_a_document_however_often_it_is_pasted() {
    let mut desk = two_pages();
    desk.run("edit.copy", json!({ "page": 1, "ids": [5, 6] }));
    for _ in 0..5 {
        desk.run("edit.paste", json!({ "page": 2 }));
    }
    desk.save();
    // The page had a row to the second document, which a shape of it named.
    let targets: Vec<String> = rows_of(&desk.bytes(), PAGE2).into_values().collect();
    assert_eq!(targets.len(), 2, "{targets:?}");
    desk.assert_leads("five pastes", &[("Two", &[[FIRST_LEAD; 5].as_slice(), &[SECOND_LEAD; 6]].concat())]);
}

#[test]
fn a_row_that_no_shape_names_is_the_files_own_and_is_not_shared() {
    let mut desk = {
        let two = page_of(2, "Two", &rectangle(9), &[("rId4", package_type(), "../embeddings/document1.docx")]);
        Desk::opened("loose.vsdx", &VsdxBuilder::new().page(first_page()).page(two).with(documents()).build())
    };
    let (made, _) = desk.go(Way::Paste, 1, &[5], 2);
    desk.save();
    assert_eq!(rows_of(&desk.bytes(), PAGE2).len(), 2);
    desk.run("shape.delete", json!({ "page": 2, "ids": made }));
    desk.save();
    assert_eq!(rows_of(&desk.bytes(), PAGE2).into_keys().collect::<Vec<_>>(), ["rId4"], "the file's own row stays");
}

#[test]
fn an_object_in_a_group_goes_with_the_group_and_alone() {
    for way in WAYS {
        let mut desk = two_pages();
        let group = number(&desk.run("shape.group", json!({ "page": 1, "ids": [5, 7] })), "id");
        let (made, _) = desk.go(way, 1, &[group], 2);
        assert_eq!(made.len(), 1);
        let left: &[&str] = if way == Way::Move { &[SECOND_LEAD] } else { &[FIRST_LEAD, SECOND_LEAD] };
        desk.assert_in_each_format(&[("One", left), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
    }
    let mut desk = two_pages();
    desk.run("shape.group", json!({ "page": 1, "ids": [5, 7] }));
    desk.go(Way::Paste, 1, &[5], 2);
    desk.assert_in_each_format(&[("One", &[FIRST_LEAD, SECOND_LEAD]), ("Two", &[FIRST_LEAD, SECOND_LEAD])]);
}

#[test]
fn an_object_goes_to_and_from_a_page_that_the_file_has_not_yet() {
    for way in WAYS {
        for saved in [false, true] {
            let mut desk = two_pages();
            // A new page, a copy of the first page and a background page have no part until a save gives them one.
            let new = number(&desk.run("page.add", json!({ "name": "New" })), "id");
            let copy = number(&desk.run("page.duplicate", json!({ "id": 1 })), "id");
            let copy_name = desk.s.document().unwrap().page(copy).unwrap().name.to_string();
            let back = number(&desk.run("page.add", json!({ "name": "Back", "background": true })), "id");
            if saved {
                desk.save();
            }
            // From the copy, whose shapes have the numbers of the first page's.
            desk.go(way, copy, &[5], new);
            desk.go(Way::Copy, new, &[1], back);
            desk.go(Way::Paste, copy, &[6], 2);
            desk.go(way, 1, &[6], copy);
            let (one, copied): (&[&str], &[&str]) = if way == Way::Move {
                (&[FIRST_LEAD], &[SECOND_LEAD, SECOND_LEAD])
            } else {
                (&[FIRST_LEAD, SECOND_LEAD], &[FIRST_LEAD, SECOND_LEAD, SECOND_LEAD])
            };
            desk.assert_in_each_format(&[
                ("One", one),
                ("Two", &[SECOND_LEAD, SECOND_LEAD]),
                ("New", &[FIRST_LEAD]),
                ("Back", &[FIRST_LEAD]),
                (&copy_name, copied),
            ]);
        }
    }
}

#[test]
fn a_linked_object_and_a_linked_picture_keep_their_address_and_get_a_row_of_the_page() {
    let picture = object(8, "rId4").replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="Bitmap""#);
    let one = page_of(1, "One", &format!("{}{picture}{}", object(5, "rId3"), rectangle(7)), &[]);
    let links =
        |parts: Pkg| parts.rel_external(PAGE1, "rId3", &format!("{OD}oleObject"), PLAN).rel_external(PAGE1, "rId4", &format!("{OD}image"), PHOTO);
    let bytes = VsdxBuilder::new().page(one).page(second_page()).with(links(documents())).build();
    let (plan, photo) = (format!("oleObject {PLAN}"), format!("image {PHOTO}"));
    for way in WAYS {
        let mut desk = Desk::opened("links.vsdx", &bytes);
        let (made, answer) = desk.go(way, 1, &[5, 7, 8], 2);
        assert_eq!(made.len(), 3, "{way:?}: {answer}");
        let left: &[&str] = if way == Way::Move { &[] } else { &[&plan, &photo] };
        desk.save();
        desk.assert_leads(&format!("{way:?}"), &[("One", left), ("Two", &[&plan, &photo, SECOND_LEAD])]);
        let bytes = desk.bytes();
        desk.save();
        assert!(desk.bytes() == bytes, "a second save writes the same bytes");
        desk.save_as("links.diacraft");
        let mut again = Desk::opened("links.diacraft", &desk.bytes());
        again.save_as("back.vsdx");
        again.assert_leads(&format!("{way:?}, by a .diacraft"), &[("One", left), ("Two", &[&plan, &photo, SECOND_LEAD])]);
    }
}

#[test]
fn an_object_that_a_shape_keeps_as_markup_goes_with_its_document() {
    let kept = object(8, "rId3").replace(r#"Type="Foreign""#, r#"Type="Shape""#);
    for way in WAYS {
        let mut desk = with_one_more(&kept, documents().rel(PAGE1, "rId3", &package_type(), "../embeddings/document2.docx"));
        let (made, answer) = desk.go(way, 1, &[7, 8], 2);
        assert_eq!(made.len(), 2, "{way:?}: {answer}");
        desk.save();
        let left: &[&str] = if way == Way::Move { &[FIRST_LEAD] } else { &[FIRST_LEAD, SECOND_LEAD] };
        desk.assert_leads(&format!("{way:?}"), &[("One", left), ("Two", &[SECOND_LEAD])]);
    }
}

/// A shape that shows a control through the relationship `rId3`, and the control when `there`.
fn with_a_control(there: bool) -> Desk {
    let shape = object(8, "rId3").replace(r#"ObjectType="2""#, r#"ObjectType="1024""#);
    let parts =
        documents().rel(PAGE1, "rId3", "http://schemas.microsoft.com/office/2006/relationships/activeXControlBinary", "../activeX/activeX1.bin");
    let part = format!("{DIR}/activeX/activeX1.bin");
    with_one_more(&shape, if there { parts.part(&part, "application/vnd.ms-office.activeX", document(CONTROL)) } else { parts })
}

#[test]
fn a_control_goes_to_another_page_as_the_bytes_it_is() {
    for way in WAYS {
        let mut desk = with_a_control(true);
        let (made, answer) = desk.go(way, 1, &[8], 2);
        assert_eq!(made.len(), 1, "{way:?}: {answer}");
        let left: &[&str] = if way == Way::Move { &[FIRST_LEAD] } else { &[FIRST_LEAD, "activeXControlBinary CONTROL"] };
        desk.save();
        desk.assert_leads(&format!("{way:?}"), &[("One", left), ("Two", &["activeXControlBinary CONTROL"])]);
        assert_eq!(desk.holding(CONTROL), 1);
    }
}

// ---- what cannot go ---------------------------------------------------------------------------------------------------------------

/// The markup of a shape that names a row of its page that DiaCraft does not know.
fn unknown_shape(id: u32) -> String {
    rectangle(id).replace("</Shape>", r#"<x:part xmlns:x="urn:example:another" r:id="rId9"/></Shape>"#)
}

fn with_an_unknown_row(shape: &str) -> Desk {
    let part = format!("{DIR}/other/thing1.xml");
    let parts = documents().part(&part, "application/xml", "<thing/>").rel(PAGE1, "rId9", "urn:example:thing", "../other/thing1.xml");
    with_one_more(shape, parts)
}

/// Whether the drawing's page `page` holds a shape with markup of its own.
fn keeps_markup(desk: &Desk, page: u32) -> bool {
    desk.s.document().unwrap().page(page).unwrap().shapes.walk().any(|(shape, _)| !shape.passthrough.is_empty())
}

#[test]
fn a_shape_with_a_relationship_that_nothing_knows_is_left_out_of_a_paste_which_says_so() {
    let words = "1 shape was left out of the paste: it holds data of another program that DiaCraft does not know, which stays on its page";
    for way in [Way::Paste, Way::Copy] {
        let mut desk = with_an_unknown_row(&unknown_shape(8));
        let (made, answer) = desk.go(way, 1, &[5, 7, 8], 2);
        assert_eq!((made.len(), number(&answer, "created")), (2, 2), "{way:?}: {answer}");
        assert_eq!(answer["notes"], json!([words]), "{way:?}");
        assert!(!keeps_markup(&desk, 2) && keeps_markup(&desk, 1), "{way:?}");
        desk.save();
        desk.assert_leads(&format!("{way:?}"), &[("One", &[FIRST_LEAD]), ("Two", &[FIRST_LEAD])]);
    }
    // On its own page it is pasted, as it is.
    let mut desk = with_an_unknown_row(&unknown_shape(8));
    let (made, answer) = desk.go(Way::Paste, 1, &[7, 8], 1);
    assert_eq!((made.len(), answer.get("notes")), (2, None), "{answer}");
}

#[test]
fn a_group_with_a_shape_that_cannot_go_is_left_out_whole_and_counts_its_members_in_nothing_made() {
    let mut desk = with_an_unknown_row(&unknown_shape(8));
    let group = number(&desk.run("shape.group", json!({ "page": 1, "ids": [5, 8] })), "id");
    let (made, answer) = desk.go(Way::Paste, 1, &[7, group], 2);
    assert_eq!((made.len(), number(&answer, "created")), (1, 1), "{answer}");
    assert_eq!(answer["notes"].as_array().unwrap().len(), 1, "{answer}");
    desk.save();
    desk.assert_leads("the group stays", &[("One", &[FIRST_LEAD]), ("Two", &[])]);
}

#[test]
fn a_connector_to_a_shape_that_is_left_out_keeps_its_place_with_a_free_end() {
    let mut desk = with_an_unknown_row(&unknown_shape(8));
    let connector = number(&desk.run("connector.add", json!({ "page": 1, "from": { "id": 5 }, "to": { "id": 8 } })), "id");
    let (made, answer) = desk.go(Way::Paste, 1, &[5, 8, connector], 2);
    assert_eq!(made.len(), 2, "{answer}");
    let page = desk.s.document().unwrap().page(2).unwrap();
    assert_eq!(page.connects.iter().map(|row| row.to_sheet).collect::<Vec<_>>(), [made[0]], "the end at the object is glued, and the other is free");
}

#[test]
fn a_paste_of_which_nothing_can_go_is_refused_in_words() {
    let mut desk = with_an_unknown_row(&unknown_shape(8));
    desk.run("edit.copy", json!({ "page": 1, "ids": [8] }));
    let words = desk.refused("edit.paste", json!({ "page": 2 }));
    assert!(words.contains("nothing can be pasted on this page: 1 shape was left out of the paste: it holds data of another program"), "{words}");
}

#[test]
fn a_move_of_a_shape_that_cannot_go_is_refused_whole_since_the_shape_would_be_lost() {
    let mut desk = with_an_unknown_row(&unknown_shape(8));
    let words = desk.refused("shape.transfer_page", json!({ "page": 1, "to": 2, "ids": [5, 7, 8] }));
    assert!(words.contains("holds data of another program that DiaCraft does not know, and the shape would be lost"), "{words}");
    assert!(!words.contains("picture"), "{words}");
}

#[test]
fn the_words_name_an_object_a_control_and_a_picture_that_the_drawing_lacks() {
    let link = |id: &str, last: &str, target: &str| documents().rel(PAGE1, id, &format!("{OD}{last}"), target);
    let lacks_object = || with_one_more(&object(8, "rId3"), link("rId3", "oleObject", "../embeddings/gone.bin"));
    let picture = object(8, "rId3").replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="Bitmap""#);
    let lacks_picture = || with_one_more(&picture, link("rId3", "image", "../media/gone.png"));
    let cases: [(&dyn Fn() -> Desk, &str, &str); 3] = [
        (&lacks_object, "the drawing lacks the document of its object of another program", "the drawing lacks the document of an object among them"),
        (&|| with_a_control(false), "the drawing lacks the control it shows", "the drawing lacks a control among them"),
        (&lacks_picture, "the drawing lacks the picture it shows", "the drawing lacks a picture among them"),
    ];
    for (made, left_out, refused) in cases {
        let mut desk = made();
        let (ids, answer) = desk.go(Way::Paste, 1, &[7, 8], 2);
        assert_eq!((ids.len(), &answer["notes"]), (1, &json!([format!("1 shape was left out of the paste: {left_out}")])));
        let words = made().refused("shape.transfer_page", json!({ "page": 1, "to": 2, "ids": [7, 8] }));
        assert!(words.contains(refused), "{words}");
    }
}
