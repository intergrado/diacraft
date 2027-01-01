//! What a person deletes leaves the file, and nothing else does, by the writer alone: a session's drawing keeps the document of a deleted shape, and a save
//! writes the drawing without it. Every input is built in code. "Gone" means that no entry of the file, inflated, holds the text.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::package::NamedLeads;
use diacraft_doc::{Document, Part, Shape, ShapeType, SharedVec};
use diacraft_testkit::embedded_documents::{
    FIRST, SECOND, document, document_part, documents, drawing, metafile, object, package_type, page, picture_part, rectangle,
};
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{let_go, work};

use crate::support::saved::{Saved, from_the_model, rows_of, shape_in, with_a_copy, with_shapes, without};
use crate::write::model::model_writer::{CT_OLE, MS, PAGE1, package, parts};

const PAGE2: &str = "/visio/pages/page2.xml";
const LOOSE: &str = "LOOSE-BYTES";

/// The rows of a file that lead to a part it lacks.
fn dangling(file: &Saved) -> Vec<String> {
    let package = package(&file.bytes);
    let mut out = Vec::new();
    for source in package.parts().filter(|name| !name.ends_with(".rels")) {
        for row in package.rels(source).unwrap().items {
            if row.target.as_deref().is_some_and(|target| package.part(target).is_none()) {
                out.push(format!("{source} {} {}", row.id, row.target_raw));
            }
        }
    }
    out
}

/// The document is in no entry of the file, and no row leads to a part that is not there.
#[track_caller]
fn assert_gone(file: &Saved, text: &str) {
    assert_eq!(file.holding(text), Vec::<String>::new(), "{text} is in the file");
    assert_eq!(dangling(file), Vec::<String>::new());
}

/// The document is in the file once.
#[track_caller]
fn assert_there(file: &Saved, text: &str) {
    assert_eq!(file.holding(text).len(), 1, "{text} is in {:?}, and the file has {:?}", file.holding(text), file.names());
    assert_eq!(dangling(file), Vec::<String>::new());
}

/// Document `n`, its picture, its type and its rows are those of `was`, byte for byte.
#[track_caller]
fn assert_as_it_was(file: &Saved, was: &Saved, n: u32) {
    let (now, before) = (package(&file.bytes), package(&was.bytes));
    for part in [document_part(n), picture_part(n)] {
        assert_eq!(now.part(&part), before.part(&part), "{part}");
        assert_eq!(now.content_type(&part), before.content_type(&part), "the type of {part}");
    }
    assert_eq!(rows_of(&file.bytes, &document_part(n)), rows_of(&was.bytes, &document_part(n)));
}

fn a_group(id: u32, members: &str) -> String {
    format!(r#"<Shape ID="{id}" Type="Group"><Shapes>{members}</Shapes></Shape>"#)
}

fn moved(doc: &Document, id: u32) -> Document {
    with_shapes(doc, 0, |shapes| {
        let place = shapes.iter().position(|shape| shape.id == id).unwrap();
        let mut copy = Shape::clone(shapes.get(place).unwrap());
        copy.name = Some(Arc::from(format!("{} again", copy.name.as_deref().unwrap_or("moved"))));
        shapes.set(place, Arc::new(copy)).unwrap();
    })
}

// ---- what goes ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_deleted_document_leaves_the_file_with_its_picture_its_rows_and_its_type() {
    let file = Saved::opened(drawing().build());
    let one_gone = without(&file.document, 0, 5);
    for (what, saved) in [("into the file", file.save(&one_gone)), ("from the model", from_the_model(&one_gone))] {
        assert_gone(&saved, FIRST);
        let names = saved.names();
        assert!(!names.iter().any(|name| name.contains("document1") || name.contains("image1")), "{what}: {names:?}");
        assert_eq!(saved.rows(), [("rId2".to_owned(), "package".to_owned(), "../embeddings/document2.docx".to_owned())], "{what}");
        assert_there(&saved, SECOND);
        assert_as_it_was(&saved, &file, 2);
        assert_eq!(saved.holding("document1"), Vec::<String>::new(), "{what}: not its name either");
    }
    let saved = file.save(&one_gone);
    assert_eq!(saved.save(&one_gone).bytes, saved.bytes, "a save with no edit writes the same bytes");
    let none_left = without(&one_gone, 0, 6);
    for last in [saved.save(&none_left), from_the_model(&none_left)] {
        let names = last.names();
        assert!(!names.iter().any(|name| name.contains("/embeddings/") || name.contains("/media/")), "{names:?}");
        assert_eq!(last.rows(), []);
    }
}

#[test]
fn a_document_goes_with_the_group_its_shape_was_in_and_stays_when_the_group_is_taken_apart() {
    let shapes = format!("{}{}", a_group(9, &format!("{}{}", object(5, "rId1"), rectangle(7))), object(6, "rId2"));
    let file = Saved::opened(VsdxBuilder::new().page(page("").shapes(&shapes)).with(documents()).build());
    let apart = with_shapes(&file.document, 0, |shapes| {
        let group = shapes.remove(0).unwrap();
        for member in group.children.iter() {
            shapes.push(Arc::clone(member));
        }
    });
    for saved in [file.save(&apart), from_the_model(&apart)] {
        assert_there(&saved, FIRST);
        assert_eq!(shape_in(&saved.bytes, 5).foreign.unwrap().rel_id.as_deref(), Some("rId1"));
        assert_as_it_was(&saved, &file, 1);
    }
    let deleted = without(&file.document, 0, 9);
    for saved in [file.save(&deleted), from_the_model(&deleted), file.save(&apart).save(&deleted)] {
        assert_gone(&saved, FIRST);
        assert_there(&saved, SECOND);
    }
}

#[test]
fn a_document_of_a_member_moved_out_of_its_group_stays() {
    let shapes = format!("{}{}", a_group(9, &format!("{}{}", object(5, "rId1"), rectangle(7))), object(6, "rId2"));
    let file = Saved::opened(VsdxBuilder::new().page(page("").shapes(&shapes)).with(documents()).build());
    let out = with_shapes(&file.document, 0, |shapes| {
        let mut group = Shape::clone(shapes.get(0).unwrap());
        let member = group.children.remove(0).unwrap();
        shapes.set(0, Arc::new(group)).unwrap();
        shapes.push(member);
    });
    for saved in [file.save(&out), from_the_model(&out)] {
        assert_there(&saved, FIRST);
        assert_there(&saved, SECOND);
    }
}

#[test]
fn an_id_counts_in_the_part_of_its_own_page() {
    let one = PageSpec::new(1, "A").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let two = PageSpec::new(2, "B").shapes(&object(6, "rId1")).rel("rId1", &package_type(), "../embeddings/document2.docx");
    let file = Saved::opened(VsdxBuilder::new().page(one).page(two).with(documents()).build());
    let deleted = without(&file.document, 0, 5);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_gone(&saved, FIRST);
        assert_there(&saved, SECOND);
        assert_eq!(rows_of(&saved.bytes, PAGE1), []);
        assert_eq!(rows_of(&saved.bytes, PAGE2), rows_of(&file.bytes, PAGE2));
    }
    assert_eq!(parts(&file.save(&deleted).bytes)[PAGE2], parts(&file.bytes)[PAGE2], "page 2 is as it was");
}

/// Two pages whose shapes name one document, by `rId1` on the first and `rId4` on the second.
fn one_document_on_two_pages() -> Saved {
    let one = PageSpec::new(1, "A").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let two = PageSpec::new(2, "B").shapes(&object(6, "rId4")).rel("rId4", &package_type(), "../embeddings/document1.docx");
    let parts = Pkg::new()
        .default_type("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document")
        .default_type("emf", "image/x-emf")
        .part_without_override(&document_part(1), document(FIRST))
        .part_without_override(&picture_part(1), metafile(50))
        .rel(&document_part(1), "rId1", &format!("{OD}image"), "../media/image1.emf");
    Saved::opened(VsdxBuilder::new().page(one).page(two).with(parts).build())
}

#[test]
fn a_document_that_a_shape_of_another_page_shows_stays_until_that_goes_too() {
    let file = one_document_on_two_pages();
    let deleted = without(&file.document, 0, 5);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_there(&saved, FIRST);
        assert_as_it_was(&saved, &file, 1);
        assert_eq!(rows_of(&saved.bytes, PAGE1), [], "the row that no shape names goes");
        assert_eq!(rows_of(&saved.bytes, PAGE2), rows_of(&file.bytes, PAGE2));
        // The file opened again: nothing it holds says that the document was on the first page.
        let again = Saved::opened(saved.bytes);
        let last = without(&again.document, 1, 6);
        assert_gone(&again.save(&last), FIRST);
        assert_gone(&from_the_model(&last), FIRST);
    }
}

#[test]
fn a_row_that_two_shapes_name_stays_until_the_second_is_deleted() {
    let shapes = format!("{}{}", object(5, "rId1"), object(6, "rId1"));
    let file = Saved::opened(VsdxBuilder::new().page(page("").shapes(&shapes)).with(documents()).build());
    let one = without(&file.document, 0, 5);
    for saved in [file.save(&one), from_the_model(&one)] {
        assert_there(&saved, FIRST);
        assert!(saved.rows().iter().any(|(id, ..)| id == "rId1"), "{:?}", saved.rows());
    }
    let none = without(&one, 0, 6);
    assert_gone(&file.save(&one).save(&none), FIRST);
    assert_gone(&from_the_model(&none), FIRST);
}

/// The first document leads to a chart, the chart to a workbook, and the workbook back to the chart. `more` is what else the package holds.
fn with_a_chart(more: Pkg) -> Saved {
    let (chart, workbook) = (format!("{DIR}/charts/chart1.xml"), format!("{DIR}/embeddings/book1.xlsx"));
    let sheet = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    let chart_type = "urn:example:chart";
    let parts = Pkg::new()
        .part(&chart, "application/vnd.openxmlformats-officedocument.drawingml.chart+xml", "<chart>CHART-SECRET</chart>")
        .part(&workbook, sheet, document("WORKBOOK-SECRET"))
        .rel(&document_part(1), "rId2", chart_type, "/visio/charts/chart1.xml")
        .rel(&chart, "rId1", &package_type(), "/visio/embeddings/book1.xlsx")
        .rel(&workbook, "rId1", chart_type, "/visio/charts/chart1.xml");
    Saved::opened(drawing().with(parts).with(more).build())
}

#[test]
fn what_only_a_deleted_document_led_to_goes_with_it_though_it_is_a_ring() {
    let file = with_a_chart(Pkg::new());
    let deleted = without(&file.document, 0, 5);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        for text in [FIRST, "CHART-SECRET", "WORKBOOK-SECRET"] {
            assert_gone(&saved, text);
        }
        assert_eq!(saved.holding("book1.xlsx"), Vec::<String>::new(), "its type goes too");
        assert_there(&saved, SECOND);
    }
    // An undo gives all of it back, with every row.
    let back = file.save(&deleted).save(&file.document);
    for text in [FIRST, "CHART-SECRET", "WORKBOOK-SECRET"] {
        assert_there(&back, text);
    }
    for part in [document_part(1), format!("{DIR}/charts/chart1.xml"), format!("{DIR}/embeddings/book1.xlsx")] {
        assert_eq!(rows_of(&back.bytes, &part), rows_of(&file.bytes, &part), "{part}");
        assert_eq!(package(&back.bytes).content_type(&part), package(&file.bytes).content_type(&part), "{part}");
    }
}

#[test]
fn a_workbook_that_a_document_left_leads_to_stays() {
    let file = with_a_chart(Pkg::new().rel(&document_part(2), "rId2", &package_type(), "book1.xlsx"));
    let deleted = without(&file.document, 0, 5);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_gone(&saved, FIRST);
        // The workbook leads to the chart, so the chart is led to as well.
        assert_there(&saved, "WORKBOOK-SECRET");
        assert_there(&saved, "CHART-SECRET");
        assert_as_it_was(&saved, &file, 2);
    }
}

#[test]
fn the_address_of_a_deleted_link_leaves_the_file_and_comes_back_as_it_was() {
    let address = "file:///C:/Users/ann/plan.docx";
    let ole = format!("{OD}oleObject");
    let parts = documents().rel_external(PAGE1, "rId3", &ole, address);
    let file = Saved::opened(VsdxBuilder::new().page(page(&object(8, "rId3"))).with(parts).build());
    assert_eq!(file.holding("Users/ann").len(), 1);
    let deleted = without(&file.document, 0, 8);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_gone(&saved, "Users/ann");
        assert_there(&saved, FIRST);
        let back = saved.save(&file.document);
        assert!(back.rows().contains(&("rId3".to_owned(), "oleObject".to_owned(), address.to_owned())), "{:?}", back.rows());
        assert_eq!(package(&back.bytes).rels(PAGE1).unwrap().items.iter().filter(|row| row.target.is_none()).count(), 1, "it leads outside");
    }
}

#[test]
fn a_deleted_control_leaves_the_file() {
    let control = format!("{DIR}/activeX/activeX1.bin");
    let kind = format!("{MS}activeXControlBinary");
    let parts = documents().part(&control, "application/vnd.ms-office.activeX", document("CONTROL-SECRET")).rel(
        PAGE1,
        "rId3",
        &kind,
        "../activeX/activeX1.bin",
    );
    let file = Saved::opened(VsdxBuilder::new().page(page(&object(8, "rId3"))).with(parts).build());
    let deleted = without(&file.document, 0, 8);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_gone(&saved, "CONTROL-SECRET");
        assert_there(&saved, FIRST);
        assert_there(&saved.save(&file.document), "CONTROL-SECRET");
    }
}

/// The file D with a fourth row, to a document that no shape names, and a second page.
fn with_a_loose_document() -> Saved {
    let loose = documents().part_without_override(&format!("{DIR}/embeddings/loose.docx"), document(LOOSE));
    let spec = page("").rel("rId9", &package_type(), "../embeddings/loose.docx");
    Saved::opened(VsdxBuilder::new().page(spec).page(PageSpec::new(2, "B").shapes(&rectangle(8))).with(loose).build())
}

#[test]
fn a_document_that_no_shape_showed_when_the_file_was_opened_is_the_files_own_and_stays() {
    let file = with_a_loose_document();
    let one_gone = without(&file.document, 0, 5);
    let (into, model) = (file.save(&one_gone), from_the_model(&one_gone));
    for saved in [&into, &model, &into.save(&moved(&one_gone, 7)), &from_the_model(&read(&into)), &into.save(&without(&one_gone, 0, 6))] {
        assert_gone(saved, FIRST);
        assert_there(saved, LOOSE);
        assert!(saved.rows().contains(&("rId9".to_owned(), "package".to_owned(), "../embeddings/loose.docx".to_owned())), "{:?}", saved.rows());
    }
}

fn read(file: &Saved) -> Document {
    crate::read_ok(&file.bytes).0
}

#[test]
fn a_deleted_page_takes_its_documents_along_the_loose_one_too_and_an_undo_brings_them_back() {
    let file = with_a_loose_document();
    let mut deleted = file.document.clone();
    deleted.pages.remove(0).unwrap();
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        for text in [FIRST, SECOND, LOOSE] {
            assert_gone(&saved, text);
        }
        assert!(!saved.names().iter().any(|name| name.contains("/media/") || name.contains("/embeddings/")), "{:?}", saved.names());
    }
    let back = file.save(&deleted).save(&file.document);
    let (doc, _) = crate::read_ok(&back.bytes);
    let page = doc.page(1).unwrap();
    let part = page.part_name.clone().unwrap();
    let rows: BTreeMap<String, String> = rows_of(&back.bytes, &part).into_iter().map(|(id, _, target)| (id, target)).collect();
    for (shape, n, text) in [(5, 1, FIRST), (6, 2, SECOND)] {
        assert_there(&back, text);
        let id = page.shapes.iter().find(|held| held.id == shape).unwrap().foreign.as_ref().unwrap().rel_id.clone().unwrap();
        assert!(rows[&*id].ends_with(&format!("document{n}.docx")), "shape {shape} names {id}: {rows:?}");
        assert_as_it_was(&back, &file, n);
    }
    assert_there(&back, LOOSE);
    assert!(rows["rId9"].ends_with("loose.docx"), "{rows:?}");
}

#[test]
fn a_deleted_page_whose_part_name_another_page_took_has_its_documents_when_it_comes_back() {
    let file = with_a_loose_document();
    let mut deleted = file.document.clone();
    deleted.pages.remove(0).unwrap();
    let mut other = deleted.clone();
    let id = other.add_page(Some("New")).unwrap();
    let at = other.pages.iter().position(|page| page.id == id).unwrap();
    let other = with_shapes(&other, at, |shapes| shapes.push(Arc::new(Shape::new(1))));
    let taken = file.save(&deleted).save(&other);
    assert!(taken.names().iter().any(|name| name == PAGE1), "the new page has the name: {:?}", taken.names());
    let mut both = file.document.clone();
    both.pages.push(other.pages.get(at).cloned().unwrap());
    let back = taken.save(&both);
    assert_there(&back, FIRST);
    assert_there(&back, SECOND);
}

#[test]
fn a_deleted_master_takes_its_document_along_and_one_that_comes_back_has_it() {
    let spec = MasterSpec::new(1, "M").shapes(&format!("{}{}", shape(4, &cell("Width", "1")), object(5, "rId3")));
    let spec = spec.rel("rId3", &package_type(), "../embeddings/document1.docx");
    let page = PageSpec::new(1, "A").shapes(&object(6, "rId2")).rel("rId2", &package_type(), "../embeddings/document2.docx");
    let file = Saved::opened(VsdxBuilder::new().master(spec).page(page).with(documents()).build());
    let mut deleted = file.document.clone();
    deleted.masters.remove(0).unwrap();
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_gone(&saved, FIRST);
        assert_there(&saved, SECOND);
    }
    let back = file.save(&deleted).save(&file.document);
    assert_there(&back, FIRST);
    let (doc, _) = crate::read_ok(&back.bytes);
    let part = doc.masters.get(0).unwrap().part_name.clone().unwrap();
    assert!(rows_of(&back.bytes, &part).iter().any(|(_, kind, target)| kind == "package" && target.ends_with("document1.docx")));

    // A shape deleted from the master, and not the master: the same.
    let mut emptied = file.document.clone();
    Arc::make_mut(emptied.masters.get_mut(0).unwrap()).shapes.remove(1).unwrap();
    for saved in [file.save(&emptied), from_the_model(&emptied)] {
        assert_gone(&saved, FIRST);
        assert_there(&saved.save(&file.document), FIRST);
    }
}

// ---- what an undo brings back ----------------------------------------------------------------------------------------------------

#[test]
fn an_undo_after_a_save_brings_the_document_back_and_a_redo_takes_it_out_again() {
    let file = Saved::opened(drawing().build());
    let deleted = without(&file.document, 0, 5);
    let once = file.save(&deleted);
    // Two more saves, each with an edit of another shape.
    let further = moved(&deleted, 7);
    let twice = once.save(&further).save(&moved(&further, 7));
    for saved in [once, twice] {
        let back = saved.save(&file.document);
        for (n, text) in [(1, FIRST), (2, SECOND)] {
            assert_there(&back, text);
            assert_as_it_was(&back, &file, n);
        }
        let sorted = |file: &Saved| {
            let mut rows = file.rows();
            rows.sort();
            rows
        };
        assert_eq!(sorted(&back), sorted(&file), "the rows of the page");
        assert_eq!(shape_in(&back.bytes, 5).foreign, shape_in(&file.bytes, 5).foreign);
        assert_eq!(back.save(&file.document).bytes, back.bytes, "a save with no edit writes the same bytes");
        let redone = back.save(&deleted);
        assert_gone(&redone, FIRST);
        assert_there(&redone, SECOND);
        assert_there(&redone.save(&file.document), FIRST);
    }
}

#[test]
fn an_undo_brings_the_row_back_when_its_document_stayed_for_another_page() {
    let file = one_document_on_two_pages();
    let saved = file.save(&without(&file.document, 0, 5));
    assert_eq!(rows_of(&saved.bytes, PAGE1), []);
    let back = saved.save(&file.document);
    assert_eq!(rows_of(&back.bytes, PAGE1), rows_of(&file.bytes, PAGE1), "a shape with no row shows nothing");
    assert_there(&back, FIRST);
}

// ---- the copy of a page -----------------------------------------------------------------------------------------------------------

#[test]
fn the_copy_of_a_page_keeps_its_document_when_the_first_page_or_its_shape_is_deleted() {
    let file = Saved::opened(drawing().build());
    let copied = with_a_copy(&file.document);
    let mut page_gone = copied.clone();
    page_gone.pages.remove(0).unwrap();
    let shape_gone = without(&copied, 0, 5);
    for doc in [&page_gone, &shape_gone] {
        for saved in [file.save(doc), file.save(&copied).save(doc), from_the_model(doc)] {
            assert_there(&saved, FIRST);
            assert_there(&saved, SECOND);
            // Opened again, the document goes with the copy's shape: the first page has no row to it left.
            let again = Saved::opened(saved.bytes);
            let at = again.document.pages.iter().position(|page| &*page.name == "Copy").unwrap();
            let last = without(&again.document, at, 5);
            assert_gone(&again.save(&last), FIRST);
            assert_gone(&from_the_model(&last), FIRST);
        }
    }
}

#[test]
fn a_document_deleted_from_a_page_and_from_its_copy_goes_and_comes_back_on_the_copy() {
    let file = Saved::opened(drawing().build());
    let copied = with_a_copy(&file.document);
    let one = without(&copied, 0, 5);
    let none = without(&one, 1, 5);
    let saved = file.save(&copied).save(&one);
    assert_there(&saved, FIRST);
    let gone = saved.save(&none);
    assert_gone(&gone, FIRST);
    let back = gone.save(&one);
    assert_there(&back, FIRST);
    let (doc, _) = crate::read_ok(&back.bytes);
    let page = doc.page(7).unwrap();
    let id = page.shapes.iter().find(|shape| shape.id == 5).unwrap().foreign.as_ref().unwrap().rel_id.clone().unwrap();
    let rows = rows_of(&back.bytes, page.part_name.as_deref().unwrap());
    assert!(rows.iter().any(|(held, _, target)| *held == *id && target.ends_with("document1.docx")), "the copy's shape names {id}: {rows:?}");
}

// ---- what is never taken ---------------------------------------------------------------------------------------------------------

#[test]
fn a_macro_project_that_a_shape_named_as_its_object_is_no_shapes_to_take() {
    let project = format!("{DIR}/vbaProject.bin");
    let bytes = document("PROJECT-BYTES");
    let parts = documents()
        .part(&project, "application/vnd.ms-office.vbaProject", &bytes)
        .rel("/visio/document.xml", "rId70", &format!("{MS}vbaProject"), "vbaProject.bin")
        .rel(PAGE1, "rId3", &format!("{OD}oleObject"), "../vbaProject.bin");
    let macro_enabled = "application/vnd.ms-visio.drawing.macroEnabled.main+xml"; // brand-ok: a content type the format defines
    let builder = VsdxBuilder::new().document_type(macro_enabled).page(page(&object(8, "rId3"))).with(parts);
    let file = Saved::opened(builder.build());
    let deleted = without(&file.document, 0, 8);
    let saved = file.save(&deleted);
    assert_eq!(package(&saved.bytes).part(&project), Some(&bytes[..]));
    assert!(let_go(&deleted).unwrap().parts.iter().any(|part| *part.name == *project), "a save from the model has it too");
}

#[test]
fn a_drawing_with_no_note_and_a_row_that_leads_nowhere_lose_nothing() {
    let file = Saved::opened(drawing().build());
    let mut deleted = without(&file.document, 0, 5);
    deleted.named_leads = NamedLeads::default();
    assert!(let_go(&deleted).is_none());
    let saved = file.save(&deleted);
    assert_there(&saved, FIRST);
    assert_eq!(saved.rows().len(), 2, "{:?}", saved.rows());

    // A target that names no part.
    let parts = documents().rel(PAGE1, "rId3", &package_type(), "../embeddings/");
    let file = Saved::opened(VsdxBuilder::new().page(page(&object(8, "rId3"))).with(parts).build());
    let deleted = without(&file.document, 0, 8);
    assert!(let_go(&deleted).is_none());
    assert_eq!(file.save(&deleted).rows(), file.rows());
}

#[test]
fn relationships_that_do_not_read_may_lead_anywhere_so_no_part_goes() {
    let odd = format!("{DIR}/extra/odd.bin");
    let rels = format!("{DIR}/extra/_rels/odd.bin.rels");
    let parts = documents().part(&odd, "application/octet-stream", "x").part_without_override(&rels, "<Relationships");
    let file = Saved::opened(VsdxBuilder::new().page(page("")).with(parts).build());
    let given = let_go(&without(&file.document, 0, 5)).expect("the row goes");
    assert!(given.parts.iter().any(|part| *part.name == *document_part(1)), "the part may be led to from {rels}");
}

/// The name of the relationships part of document `n`.
fn rels_part(n: u32) -> String {
    format!("{DIR}/embeddings/_rels/document{n}.docx.rels")
}

/// Whether the drawing that a save is given holds the part `name`.
fn is_given(given: &Document, name: &str) -> bool {
    given.parts.iter().any(|part| *part.name == *name)
}

#[test]
fn relationships_that_do_not_read_of_a_part_that_stays_may_lead_to_a_part_that_would_go() {
    // Page 1 shows both documents, page 2 the first. The relationships of the first document do not read.
    let kind = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let parts = Pkg::new().part(&document_part(1), kind, document(FIRST)).part_without_override(&rels_part(1), "<Relationships").part(
        &document_part(2),
        kind,
        document(SECOND),
    );
    let second = PageSpec::new(2, "Page-2").shapes(&object(9, "rId4")).rel("rId4", &package_type(), "../embeddings/document1.docx");
    let file = Saved::opened(VsdxBuilder::new().page(page("")).page(second).with(parts).build());
    let deleted = without(&without(&file.document, 0, 5), 0, 6);
    let given = let_go(&deleted).expect("the rows go");
    assert!(is_given(&given, &document_part(1)), "page 2 shows it");
    assert!(is_given(&given, &document_part(2)), "the relationships of document 1, which stays, may lead to it");
}

/// Page 1 shows the documents 1, 2 and 3 and page 2 shows the first. The relationships of the first two are held as the bytes `first` and `second`. → what a save is given when the shapes of page 1 are
/// deleted.
fn given_with_bytes(first: &str, second: &str) -> Document {
    let kind = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let parts = documents().part(&document_part(3), kind, document("THIRD-SECRET"));
    let one = page(&object(8, "rId3")).rel("rId3", &package_type(), "../embeddings/document3.docx");
    let two = PageSpec::new(2, "Page-2").shapes(&object(9, "rId4")).rel("rId4", &package_type(), "../embeddings/document1.docx");
    let mut doc = Saved::opened(VsdxBuilder::new().page(one).page(two).with(parts).build()).document;
    let mut held: Vec<Arc<Part>> = doc.parts.iter().cloned().collect();
    for (n, bytes) in [(1, first), (2, second)] {
        let document = held.iter_mut().find(|part| *part.name == *document_part(n)).unwrap();
        let without_rows = Part { rels: Arc::default(), ..Part::clone(document) };
        *document = Arc::new(without_rows.clone());
        held.push(Arc::new(Part { name: Arc::from(rels_part(n)), bytes: Arc::from(bytes.as_bytes()), ..without_rows }));
    }
    doc.parts = SharedVec::from_vec(held);
    let_go(&[5, 6, 8].into_iter().fold(doc, |doc, id| without(&doc, 0, id))).expect("the rows go")
}

/// The bytes of a relationships part with one row, to `target`.
fn rels_to(target: &str) -> String {
    let namespace = "http://schemas.openxmlformats.org/package/2006/relationships";
    format!(r#"<Relationships xmlns="{namespace}"><Relationship Id="rId1" Type="{}" Target="{target}"/></Relationships>"#, package_type())
}

#[test]
fn relationships_held_as_bytes_of_a_part_that_stays_keep_what_they_lead_to_and_no_more() {
    let there = |given: &Document| [1, 2, 3].map(|n| is_given(given, &document_part(n)));
    // Document 1 stays for page 2. It leads to document 2, and that to document 3 or to nothing.
    let to_nothing = rels_to("../media/none.emf");
    assert_eq!(there(&given_with_bytes(&rels_to("document2.docx"), &to_nothing)), [true, true, false]);
    assert_eq!(there(&given_with_bytes(&rels_to("document2.docx"), &rels_to("document3.docx"))), [true, true, true]);
    let given = given_with_bytes(&to_nothing, &rels_to("document3.docx"));
    assert_eq!(there(&given), [true, false, false], "document 2 goes, and what only it leads to");
    assert_eq!([1, 2].map(|n| is_given(&given, &rels_part(n))), [true, false], "its relationships go with it");
    // What document 2 leads to cannot be told: with document 2 kept no part goes, and with document 2 gone nobody asks.
    assert_eq!(there(&given_with_bytes(&rels_to("document2.docx"), "<Relationships")), [true, true, true]);
    assert_eq!(there(&given_with_bytes(&to_nothing, "<Relationships")), [true, false, false]);
}

#[test]
fn a_document_that_the_document_part_or_a_held_part_leads_to_stays() {
    let held = format!("{DIR}/extra/x.bin");
    for more in [
        Pkg::new().rel("/visio/document.xml", "rId90", &package_type(), "embeddings/document1.docx"),
        Pkg::new().part(&held, "application/octet-stream", "x").rel(&held, "rId1", "urn:example:any", "../embeddings/document1.docx"),
    ] {
        let file = Saved::opened(drawing().with(more).build());
        let deleted = without(&file.document, 0, 5);
        for saved in [file.save(&deleted), from_the_model(&deleted)] {
            assert_there(&saved, FIRST);
            assert!(!saved.rows().iter().any(|(id, ..)| id == "rId1"), "the page's own row goes: {:?}", saved.rows());
        }
    }
}

#[test]
fn an_object_kept_as_markup_goes_with_its_shape_and_comes_back() {
    let kept = r#"<Shape ID="8" Type="Shape"><ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId3"/></ForeignData></Shape>"#;
    let part = format!("{DIR}/embeddings/oleObject3.bin");
    let parts =
        documents().part(&part, CT_OLE, document("KEPT-SECRET")).rel(PAGE1, "rId3", &format!("{OD}oleObject"), "../embeddings/oleObject3.bin");
    let file = Saved::opened(VsdxBuilder::new().page(page(kept)).with(parts).build());
    let deleted = without(&file.document, 0, 8);
    for saved in [file.save(&deleted), from_the_model(&deleted)] {
        assert_gone(&saved, "KEPT-SECRET");
        let back = saved.save(&file.document);
        assert_there(&back, "KEPT-SECRET");
        assert!(back.rows().iter().any(|(id, ..)| id == "rId3"), "{:?}", back.rows());
    }
}

// ---- the cost --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drawing_with_no_object_is_not_walked() {
    let shapes: String = (1..=10_000).map(|id| shape(id, "")).collect();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "A").shapes(&shapes)).build();
    diacraft_doc::work::reset();
    let file = Saved::opened(bytes);
    let deleted = without(&file.document, 0, 7);
    assert!(let_go(&deleted).is_none());
    assert_eq!(diacraft_doc::work::leads_looked_at(), 0, "neither the read nor the save looks at a shape");
}

#[test]
fn half_of_many_objects_go_in_steps_that_grow_with_the_rows_and_the_parts() {
    let steps = |count: u32| {
        let mut parts = Pkg::new();
        let mut spec = PageSpec::new(1, "A").shapes(&(1..=count).map(|n| object(n, &format!("rId{n}"))).collect::<String>());
        for n in 1..=count {
            parts = parts.part(&format!("{DIR}/embeddings/oleObject{n}.bin"), CT_OLE, n.to_le_bytes());
            spec = spec.rel(&format!("rId{n}"), &format!("{OD}oleObject"), &format!("../embeddings/oleObject{n}.bin"));
        }
        let file = Saved::opened(VsdxBuilder::new().page(spec).with(parts).build());
        let half = with_shapes(&file.document, 0, |shapes| *shapes = shapes.iter().filter(|shape| shape.id % 2 == 0).cloned().collect());
        diacraft_doc::work::reset();
        let before = work::let_go_steps_taken();
        let given = let_go(&half).unwrap();
        assert_eq!(given.parts.len(), count as usize / 2);
        (work::let_go_steps_taken() - before) + diacraft_doc::work::leads_looked_at()
    };
    let (few, many) = (steps(1_000), steps(10_000));
    eprintln!("1,000 objects: {few} steps, 10,000: {many}");
    assert!(many <= few * 11, "{many} steps for ten times the objects of {few}");
    assert!(many <= 10_000 * 40, "{many} steps for 10,000 objects");
}

#[test]
fn an_instance_of_a_master_is_no_object() {
    // A shape that names nothing leaves nothing behind: the drawing a save is given is the drawing.
    let file = Saved::opened(drawing().build());
    let added = with_shapes(&file.document, 0, |shapes| {
        let mut shape = Shape::new(20);
        shape.kind = ShapeType::Shape;
        shapes.push(Arc::new(shape));
    });
    assert!(let_go(&added).is_none());
    assert!(let_go(&without(&added, 0, 20)).is_none());
}
