//! The words a person is told of a refused `.vsdx` save, for the causes a composed file can reach, and whether a Save As gets past them.

use serde_json::json;

use diacraft_engine::Session;
use diacraft_testkit::package::{CT_DRAWING, CT_PAGE, CT_PAGES, NS_2012, NS_R, Pkg, VIS, cell, shape};
use diacraft_vsdx::Say;

use crate::run;
use crate::support::native_common::{Dir, opened};

/// A drawing built by hand: the pages index with `rows`, the relationships of the index as `(Id, target)`, and a page part for each `(file, inside of the root)`. A relationship may name a part that is not there.
fn by_hand(rows: &str, rels: &[(&str, &str)], parts: &[(&str, &str)]) -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let mut pkg = Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part("/visio/document.xml", CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), "visio/document.xml")
        .part("/visio/pages/pages.xml", CT_PAGES, root("Pages", rows))
        .rel("/visio/document.xml", "rId1", &format!("{VIS}pages"), "pages/pages.xml");
    for (file, inner) in parts {
        pkg = pkg.part(&format!("/visio/pages/{file}"), CT_PAGE, root("PageContents", inner));
    }
    for (id, target) in rels {
        pkg = pkg.rel("/visio/pages/pages.xml", id, &format!("{VIS}page"), target);
    }
    pkg.build()
}

fn page_row(id: u32, name: &str) -> String {
    let sheet = "<PageSheet><Cell N=\"PageWidth\" V=\"8.5\"/><Cell N=\"PageHeight\" V=\"11\"/></PageSheet>";
    format!("<Page ID=\"{id}\" Name=\"{name}\">{sheet}<Rel r:id=\"rId{id}\"/></Page>")
}

/// The message of the refusal of the command `id`.
fn refused(s: &mut Session, id: &str, params: serde_json::Value) -> String {
    s.execute(id, &params).unwrap_err().to_string()
}

/// A Save is refused with the words of `say`, so is a Save As to a new `.vsdx` (it is a save into the old file), and a Save As to `.diacraft` is not.
fn refused_and_saved_as_diacraft(dir: &Dir, s: &mut Session, say: Say) {
    let told = format!("the drawing could not be saved: {}.", say.words());
    let saved = refused(s, "file.save", json!({}));
    assert!(saved.contains(&told), "{saved}");
    let as_new = refused(s, "file.save_as", json!({ "path": dir.path("new.vsdx") }));
    assert!(as_new.contains(&told), "{as_new}");
    run(s, "file.save_as", json!({ "path": dir.path("new.diacraft") }));
}

#[test]
fn an_edit_to_one_of_two_pages_that_share_a_drawing_is_refused_in_words_and_only_a_diacraft_file_takes_it() {
    let rows = format!("{}{}", page_row(1, "A"), page_row(2, "B"));
    let cells = format!("{}{}{}{}", cell("PinX", "2"), cell("PinY", "2"), cell("Width", "1"), cell("Height", "1"));
    let content = format!("<Shapes>{}</Shapes>", shape(1, &cells));
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &by_hand(&rows, &[("rId1", "page1.xml"), ("rId2", "page1.xml")], &[("page1.xml", &content)]));
    let mut s = opened(&path);
    run(&mut s, "shape.set_text", json!({ "id": 1, "page": 1, "text": "changed" }));
    refused_and_saved_as_diacraft(&dir, &mut s, Say::SharedPage);
}

#[test]
fn an_edit_to_a_page_whose_part_the_file_lacks_is_refused_in_words_and_only_a_diacraft_file_takes_it() {
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &by_hand(&page_row(1, "A"), &[("rId1", "page9.xml")], &[]));
    let mut s = opened(&path);
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 4.0 }));
    refused_and_saved_as_diacraft(&dir, &mut s, Say::Missing);
}
