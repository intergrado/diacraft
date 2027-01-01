//! The shape numbers a save gives the shapes of a master: none under 4 is written, what names a renumbered shape follows, and a master
//! numbered from 4 or more is left as it was.

use diacraft_doc::{CellAddr, CellEdit, Document, Master, Owner, SectionKey, Shape, SheetRef, Value, WriteOrigin};
use diacraft_testkit::package::{DIR, MasterSpec, NS_2012, NS_R, PageSpec, VsdxBuilder, cell, shape, shape_with};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, numbered_as_saved, write_with};

use crate::write::model::model_writer::package;
use crate::{direct, read_ok};

/// The start tag of a `Shape` whose `ID` is no number, and of one that has none.
const NO_NUMBERS: [&str; 3] = [r#"<Shape ID="4x" Type="Shape">"#, r#"<Shape ID="" Type="Shape">"#, r#"<Shape Type="Shape">"#];

/// A `Shape` of the group master: a cell of `name` whose formula is `formula`.
fn formula(name: &str, value: &str, formula: &str) -> String {
    format!("<Cell N=\"{name}\" V=\"{value}\" F=\"{formula}\"/>")
}

/// A drawing with a group master numbered from `first` (the group, then two members), and an instance of it whose members stand for those two. The second member reads the
/// first by `Sheet.<id>!` and holds its number in `User.Follows`; a connect joins them.
fn group_drawing(first: u32) -> Vec<u8> {
    let (group, one, two) = (first, first + 1, first + 2);
    let size = format!("{}{}", cell("Width", "2"), cell("Height", "1"));
    let reader = format!(
        "{}{}<Section N=\"User\"><Row N=\"Follows\"><Cell N=\"Value\" V=\"{one}\"/></Row></Section>",
        formula("Width", "4", &format!("Sheet.{one}!Width*2")),
        formula("Angle", "0", &format!("IF(Sheet.{group}!Width&gt;0,0,Sheet.{one}!Height)")),
    );
    let members = format!("{}{}", shape_with(one, &format!(" Name=\"Sheet.{one}\""), &size), shape(two, &reader));
    let master = shape_with(group, " Type=\"Group\"", &format!("{size}<Shapes>{members}</Shapes>"));
    let connects = format!("<Connect FromSheet=\"{two}\" FromCell=\"BeginX\" ToSheet=\"{one}\" ToCell=\"PinX\"/>");
    let instance = format!(
        "<Shapes>{}{}</Shapes>",
        shape_with(11, &format!(" MasterShape=\"{one}\""), ""),
        shape_with(12, &format!(" MasterShape=\"{two}\""), "")
    );
    let part =
        format!("<MasterContents xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\"><Shapes>{master}</Shapes><Connects>{connects}</Connects></MasterContents>");
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Pair").part(&part))
        .page(PageSpec::new(0, "Page-1").shapes(&shape_with(10, " Type=\"Group\" Master=\"1\"", &format!("{}{instance}", cell("PinX", "3")))))
        .build()
}

/// The `ID`s of the shapes of a master, the group before its members.
fn ids(master: &Master) -> Vec<u32> {
    master.shapes.walk().map(|(shape, _)| shape.id).collect()
}

fn shape_of(doc: &Document, owner: Owner, id: u32) -> &Shape {
    let at = doc.find_shape(owner, id).unwrap_or_else(|| panic!("no shape {id} of {owner:?}"));
    doc.shape(&at).unwrap()
}

fn formula_of(doc: &Document, id: u32, name: &str) -> String {
    let sheet = &shape_of(doc, Owner::Master(1), id).sheet;
    direct(sheet, name).formula.text().unwrap_or_default().to_owned()
}

/// What a drawing of [`group_drawing`] holds once its master is numbered from 5.
fn numbered_from_5(doc: &Document, what: &str) {
    assert_eq!(ids(doc.master(1).unwrap()), [5, 6, 7], "{what}: every shape of the master is raised by one amount");
    assert_eq!(formula_of(doc, 7, "Width"), "Sheet.6!Width*2", "{what}: the formula names the member by its new number");
    assert_eq!(formula_of(doc, 7, "Angle"), "IF(Sheet.5!Width>0,0,Sheet.6!Height)", "{what}");
    let follows = shape_of(doc, Owner::Master(1), 7)
        .sheet
        .section(&SectionKey::new("User", None))
        .unwrap()
        .rows
        .iter()
        .next()
        .unwrap()
        .cells
        .get("Value")
        .unwrap();
    assert_eq!(follows.value.as_ref().and_then(|v| v.number()), Some(6.0), "{what}: the row that holds a shape's number follows");
    assert_eq!(shape_of(doc, Owner::Master(1), 6).name.as_deref(), Some("Sheet.6"), "{what}: a name that says the number follows");
    let connects: Vec<(u32, u32)> = doc.master(1).unwrap().connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect();
    assert_eq!(connects, [(7, 6)], "{what}");
    let page = Owner::Page(0);
    assert_eq!(shape_of(doc, page, 11).master_shape, Some(6), "{what}: the instance's member stands for the same shape");
    assert_eq!(shape_of(doc, page, 12).master_shape, Some(7), "{what}");
}

fn save(doc: &Document, bytes: &[u8], baseline: &Document) -> Written {
    let original = OriginalBytes { bytes, baseline: Some(baseline) };
    write_with(doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("the save: {e}"))
}

/// A file whose master is numbered from 1, saved into: the program that opens it leaves the instance out, so the save numbers the master from 5 and moves what names its
/// shapes. A save of the model alone does the same. The drawing handed to the writer is not changed, and the next save finds nothing to do.
#[test]
fn a_master_numbered_from_1_is_saved_numbered_from_5_and_what_names_its_shapes_follows() {
    let bytes = group_drawing(1);
    let (doc, _) = read_ok(&bytes);
    assert_eq!(ids(doc.master(1).unwrap()), [1, 2, 3], "the file as made");

    let saved = save(&doc, &bytes, &doc);
    let (back, report) = read_ok(&saved.bytes);
    numbered_from_5(&back, "saved into the file");
    assert!(!report.warnings.iter().any(|w| w.contains("master shape")), "{:?}", report.warnings);
    let as_written = saved.as_written.as_ref().expect("the writer says it numbered the drawing anew");
    numbered_from_5(as_written, "what a check of the file compares with");
    assert_eq!(ids(doc.master(1).unwrap()), [1, 2, 3], "the caller's drawing is not changed");

    let alone = write_with(&doc, None, &WriteOptions::default()).unwrap();
    numbered_from_5(&read_ok(&alone.bytes).0, "written from the model alone");

    // The caller keeps its own drawing, numbered from 1, and the file it was saved as: nothing is written anew.
    let again = save(&doc, &saved.bytes, &saved.document);
    numbered_from_5(&read_ok(&again.bytes).0, "saved again");
    assert!(!again.rewritten.iter().any(|part| part.contains("/masters/master1") || part.contains("/pages/page1")), "{:?}", again.rewritten);
}

/// A save with nothing edited numbers a master from 5 whose shapes are numbered from 0 or from 1, and the save after it writes the same bytes.
#[test]
fn a_save_with_nothing_edited_numbers_a_master_once() {
    for first in [0, 1] {
        let bytes = group_drawing(first);
        let (doc, _) = read_ok(&bytes);
        let saved = save(&doc, &bytes, &doc);
        let (back, _) = read_ok(&saved.bytes);
        numbered_from_5(&back, &format!("numbered from {first}"));
        let again = save(&back, &saved.bytes, &back);
        assert_eq!((again.bytes == saved.bytes, again.rewritten), (true, Vec::<String>::new()), "numbered from {first}");
    }
}

/// The text of the part of the first master of a file.
fn master_part(bytes: &[u8]) -> String {
    String::from_utf8(package(bytes).part(&format!("{DIR}/masters/master1.xml")).unwrap().to_vec()).unwrap()
}

/// A shape whose `ID` is no number is not one numbered under 4: it stays as the file has it, in a save with nothing edited, in one after an edit and in a new file.
#[test]
fn a_master_shape_whose_id_is_no_number_stays_as_it_is() {
    for start in NO_NUMBERS {
        let own = format!("{start}{}</Shape>", cell("Width", "1"));
        let bytes = VsdxBuilder::new().master(MasterSpec::new(1, "Odd").shapes(&own)).page(PageSpec::new(0, "Page-1").shapes(&shape(10, ""))).build();
        let (doc, _) = read_ok(&bytes);
        // A save that finds an edit gives the file the time of `now`. Every save names DiaCraft in the application's part, and that is no edit.
        let options = WriteOptions { now: Some(1_700_000_000), ..WriteOptions::default() };
        let quiet = write_with(&doc, Some(&OriginalBytes { bytes: &bytes, baseline: Some(&doc) }), &options).unwrap();
        assert_eq!((quiet.rewritten, quiet.as_written.is_none()), (vec!["/docProps/app.xml".to_owned()], true), "{start}: nothing was edited");
        let mut edited = doc.clone();
        let at = edited.find_shape(Owner::Page(0), 10).unwrap();
        edited.write_cell(&SheetRef::Shape(at), &CellAddr::direct("PinX"), CellEdit::Value(Value::from_text("4")), WriteOrigin::Drawing).unwrap();
        assert_eq!(master_part(&save(&edited, &bytes, &doc).bytes), master_part(&bytes), "{start}: after an edit of the page");
        let alone = write_with(&doc, None, &WriteOptions::default()).unwrap();
        assert!(master_part(&alone.bytes).contains(start), "{start}: {}", master_part(&alone.bytes));
    }
}

/// Beside a shape numbered 1, which is given the number 5, and what names it follows.
#[test]
fn a_master_shape_whose_id_is_no_number_stays_beside_one_that_is_given_another() {
    for start in NO_NUMBERS {
        let odd = format!("{start}{}</Shape>", formula("Height", "1", "Sheet.1!Width"));
        let shapes = format!("{odd}{}", shape(1, &cell("Width", "1")));
        let bytes = VsdxBuilder::new().master(MasterSpec::new(1, "Odd").shapes(&shapes)).page(PageSpec::new(0, "Page-1")).build();
        let (doc, _) = read_ok(&bytes);
        let saved = save(&doc, &bytes, &doc);
        let alone = write_with(&doc, None, &WriteOptions::default()).unwrap();
        for (what, written) in [("into the file", &saved.bytes), ("a new file", &alone.bytes)] {
            let part = master_part(written);
            assert!(part.contains(start) && part.contains(r#"<Shape ID="5""#), "{start}, {what}: {part}");
            assert!(part.contains("Sheet.5!Width"), "{start}, {what}: {part}");
            assert_eq!(part.matches("<Shape ").count(), 2, "{start}, {what}: {part}");
        }
        let (back, _) = read_ok(&saved.bytes);
        assert_eq!(save(&back, &saved.bytes, &back).bytes, saved.bytes, "{start}: the second save");
    }
}

/// A master numbered from 4, as files have them, and from 5: the save leaves its part byte for byte.
#[test]
fn a_master_numbered_from_4_or_5_is_written_as_it_was() {
    for first in [4, 5] {
        let bytes = group_drawing(first);
        let (doc, _) = read_ok(&bytes);
        let mut edited = doc.clone();
        let at = edited.find_shape(Owner::Page(0), 10).unwrap();
        edited.write_cell(&SheetRef::Shape(at), &CellAddr::direct("PinX"), CellEdit::Value(Value::from_text("4")), WriteOrigin::Drawing).unwrap();
        let saved = save(&edited, &bytes, &doc);
        assert!(!saved.rewritten.iter().any(|part| part.contains("/masters/")), "from {first}: {:?}", saved.rewritten);
        assert!(saved.as_written.is_none(), "from {first}: the drawing is written as it was given");
        let (back, _) = read_ok(&saved.bytes);
        assert_eq!(ids(back.master(1).unwrap()), [first, first + 1, first + 2]);
    }
}

/// The master a caller compares with one of a saved drawing is the one the save writes; a master that keeps its numbers is given back as none.
#[test]
fn the_master_numbered_as_a_save_would_is_the_one_the_saved_file_holds() {
    for first in [0, 1, 3] {
        let bytes = group_drawing(first);
        let (doc, _) = read_ok(&bytes);
        let (back, _) = read_ok(&save(&doc, &bytes, &doc).bytes);
        let (given, held) = (numbered_as_saved(doc.master(1).unwrap()).unwrap(), back.master(1).unwrap());
        assert_eq!((&given.shapes, &given.connects), (&held.shapes, &held.connects), "numbered from {first}");
        assert_eq!(ids(doc.master(1).unwrap())[0], first, "the caller's master is not changed");
    }
    for first in [4, 5] {
        assert_eq!(numbered_as_saved(read_ok(&group_drawing(first)).0.master(1).unwrap()), None, "numbered from {first}");
    }
}

/// A master of two shapes numbered 1 and 5: the first becomes 5, the number the other had. The elements of the file are not those of the shapes that now have their
/// numbers, so the part's shapes are written anew; patched by number, the first one's `Data1` would be a change the save refuses.
#[test]
fn a_new_number_that_another_shape_had_does_not_give_that_shape_the_others_element() {
    let size = cell("Width", "1");
    let shapes = format!("{}{}", shape(1, &format!("<Data1>first</Data1>{size}")), shape(5, &size));
    let bytes = VsdxBuilder::new().master(MasterSpec::new(1, "Two").shapes(&shapes)).page(PageSpec::new(0, "Page-1")).build();
    let (doc, _) = read_ok(&bytes);
    let saved = save(&doc, &bytes, &doc);
    let (back, _) = read_ok(&saved.bytes);
    let master = back.master(1).unwrap();
    assert_eq!(ids(master), [5, 9]);
    let data: Vec<Option<&str>> = master.shapes.iter().map(|s| s.data1.as_deref()).collect();
    assert_eq!(data, [Some("first"), None]);
}

/// A second save gives the bytes of the first: of the drawing as the session holds it, still numbered from 1, and of the drawing as the file is read.
#[test]
fn a_second_save_of_a_renumbered_drawing_gives_the_same_bytes() {
    let bytes = group_drawing(1);
    let (doc, _) = read_ok(&bytes);
    let first = save(&doc, &bytes, &doc);
    assert_eq!(save(&doc, &first.bytes, &first.document).bytes, first.bytes, "the session's drawing");
    let (back, _) = read_ok(&first.bytes);
    assert_eq!(save(&back, &first.bytes, &back).bytes, first.bytes, "the file read again");
}
