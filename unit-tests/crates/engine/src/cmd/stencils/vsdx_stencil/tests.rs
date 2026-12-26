use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_testkit::package::{DIR, MasterSpec, OD, Pkg, VsdxBuilder, cell, cell_f, shape, shape_with};
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use serde_json::json;

use super::*;
use crate::EngineError;
use crate::error::OpenProblem;
use crate::memory::Budget;
use crate::stencil::{OpenedStencil, bring_master};

const CT_STENCIL: &str = "application/vnd.ms-visio.stencil.main+xml"; // brand-ok: a content type the format defines
const OLE: &str = "application/vnd.openxmlformats-officedocument.oleObject";

/// The attributes of a master row: a `UniqueID` that starts as no other's, and a `BaseID`.
fn ids(id: u32) -> String {
    format!(r#" UniqueID="{{{id:08}-0000-4000-8000-000000000000}}" BaseID="{{{id:08}-0000-4000-9000-000000000000}}" Prompt="Drag it, {id}""#)
}

/// A stencil with a master for each thing that stands beside a master in its file, or that a copy is refused for: pictures in the file, one of another program's object, one that is missing and
/// one at a web address, masters that name others by `USE()`, a second master of an `ID`, one with no part, an icon and search words.
fn kinds() -> VsdxBuilder {
    let image = format!("{OD}image");
    let foreign = |attrs: &str| shape_with(5, r#" Type="Foreign""#, &format!(r#"<ForeignData {attrs}><Rel r:id="rId1"/></ForeignData>"#));
    let picture = foreign(r#"ForeignType="Bitmap""#);
    let object = foreign(r#"ForeignType="Object" ObjectType="33280""#);
    let named = |cell: &str, name: &str| cell_f(cell, "254", &format!(r#"USE("{name}")"#));
    [
        MasterSpec::new(1, "Vector").shapes(&picture).rel("rId1", &image, "../media/a.svg"),
        MasterSpec::new(2, "Photo").shapes(&picture).rel("rId1", &image, "../media/b.webp"),
        MasterSpec::new(3, "Photo again").shapes(&picture).rel("rId1", &image, "../media/b.webp"),
        MasterSpec::new(4, "Object").shapes(&object).rel("rId1", &format!("{OD}oleObject"), "../embeddings/object1.bin"),
        MasterSpec::new(5, "Lost").shapes(&picture).rel("rId1", &image, "../media/none.png"),
        MasterSpec::new(6, "Elsewhere").shapes(&picture),
        MasterSpec::new(7, "Uses pictures").shapes(&shape(5, &(named("FillPattern", "Photo") + &named("LinePattern", "Vector")))),
        MasterSpec::new(8, "Uses an object").shapes(&shape(5, &named("FillPattern", "Object"))),
        MasterSpec::new(9, "Words").shapes(&shape(5, &(cell("Width", "2") + &cell("ShapeKeywords", "wall, brick")))).icon("AAABAA=="),
        MasterSpec::new(10, "Row only").without_part(),
    ]
    .into_iter()
    .zip(1..)
    .map(|(master, id)| master.attrs(&ids(id)))
    .chain([MasterSpec::new(2, "The same ID").shapes(&shape(5, &cell("Width", "3")))])
    .fold(VsdxBuilder::new().document_type(CT_STENCIL), VsdxBuilder::master)
    .with(
        Pkg::new()
            .part(&format!("{DIR}/media/a.svg"), "image/svg+xml", SVG_RED)
            .part(&format!("{DIR}/media/b.webp"), "image/webp", webp_2x2())
            .part(&format!("{DIR}/embeddings/object1.bin"), OLE, b"an object")
            .rel_external(&format!("{DIR}/masters/master6.xml"), "rId1", &image, "https://example.invalid/a.png"),
    )
}

/// The stencil `bytes` as a person opens it.
fn opened(bytes: Vec<u8>) -> OpenedStencil {
    let s = Session::isolated();
    let (path, size) = (Path::new("shapes.vssx"), bytes.len() as u64);
    let read = read_vsdx_stencil(&s, bytes, path, &Budget::private().reserve_read_brief()).unwrap();
    read.model.opened("file-1".to_owned(), "shapes".to_owned(), None, size, read.cost)
}

#[test]
fn a_file_kept_as_its_bytes_says_and_brings_every_master_as_the_whole_model_does() {
    let bytes = kinds().build();
    let whole = diacraft_vsdx::read(&bytes, &Limits::default()).unwrap().0;
    let eager = OpenedStencil::new("file-1".to_owned(), "shapes".to_owned(), None, bytes.len() as u64, ModelCost::default(), whole);
    let lazy = opened(bytes);
    assert_eq!((lazy.entries().len(), lazy.ignored()), (10, 1));
    assert_eq!((eager.entries().len(), eager.ignored()), (10, 1));
    let mut refused = 0;
    for (kept, whole) in lazy.entries().iter().zip(eager.entries()) {
        let what = &whole.name;
        assert_eq!(kept.to_json(), whole.to_json(), "{what}");
        assert_eq!(lazy.identity(kept), eager.identity(whole), "{what}");
        assert_eq!(lazy.keywords(kept), eager.keywords(whole), "{what}");
        assert_eq!(lazy.prompt(kept), eager.prompt(whole), "{what}");
        assert_eq!(lazy.icon_text(kept), eager.icon_text(whole), "{what}");
        assert_eq!(lazy.find(what).map(|m| m.id), eager.find(what).map(|m| m.id), "{what}");
        // What a drop and Change Shape bring into a drawing, or are refused for.
        let (from, at) = lazy.source(kept).unwrap();
        let (other, there) = eager.source(whole).unwrap();
        let (mut by_bytes, mut by_model) = (Document::new_blank(), Document::new_blank());
        let brought = bring_master(&mut by_bytes, &from, at, lazy.identity(kept));
        refused += usize::from(brought.is_err());
        assert_eq!(brought, bring_master(&mut by_model, &other, there, eager.identity(whole)), "{what}");
        assert!(by_bytes.masters == by_model.masters, "{what}: the masters brought differ");
        assert!(by_bytes.styles == by_model.styles, "{what}: the styles brought differ");
        assert!(by_bytes.colors == by_model.colors && by_bytes.fonts == by_model.fonts, "{what}: the colours or the faces differ");
    }
    assert!(refused >= 3, "an object, a part that is missing and a web address are refused: {refused}");
    // The whole of it, as a copy of the stencil takes it.
    let ((all, places), (every, whole_places)) = (lazy.whole_source().unwrap(), eager.whole_source().unwrap());
    for (entry, (at, there)) in lazy.entries().iter().zip(places.into_iter().zip(whole_places)) {
        assert_eq!(at.and_then(|at| all.masters.get(at)), there.and_then(|at| every.masters.get(at)), "{}", entry.name);
    }
}

#[test]
fn what_the_file_holds_beside_a_master_is_in_the_document_it_is_brought_from() {
    let bytes = kinds().build();
    let whole = diacraft_vsdx::read(&bytes, &Limits::default()).unwrap().0;
    let lazy = opened(bytes);
    let mut rows = 0;
    for entry in lazy.entries() {
        let (from, at) = lazy.source(entry).unwrap();
        let part = from.masters.get(at).unwrap().part_name.clone();
        let of_part = |doc: &Document| -> Vec<diacraft_doc::Rel> {
            let held = doc.vsdx.iter().flat_map(|held| held.rels.iter());
            held.filter(|row| part.as_deref() == Some(&*row.source)).cloned().collect()
        };
        assert_eq!(of_part(&from), of_part(&whole), "{}", entry.name);
        rows += of_part(&from).len();
    }
    assert!(rows > 0, "the object's relationship is one no field of its master says");
}

/// The master a second drop asks for is the one the first was given, so that the drawing's copy is found without a look at its picture.
#[test]
fn a_master_asked_for_again_is_the_same_one_while_it_is_kept() {
    let lazy = opened(kinds().build());
    let read = lazy.masters_inflated();
    let entry = lazy.find("Photo").unwrap();
    let first = lazy.master(entry).unwrap();
    assert!(Arc::ptr_eq(&first, &lazy.master(entry).unwrap()));
    let (from, at) = lazy.source(entry).unwrap();
    assert!(Arc::ptr_eq(&first, from.masters.get(at).unwrap()));
    assert_eq!(lazy.masters_inflated(), read + 1);
}

#[test]
fn a_read_with_no_room_is_refused_beside_what_is_held_and_a_drawing_is_no_stencil() {
    let budget = Budget::private();
    let bytes = kinds().build();
    let others = budget.hold(diacraft_vsdx::MAX_MEMORY - 1_000);
    let s = Session::with_budget(budget.clone());
    let path = Path::new("shapes.vssx");
    match read_vsdx_stencil(&s, bytes.clone(), path, &budget.reserve_read_brief()).map(|_| ()).unwrap_err() {
        EngineError::CannotOpen { problem, msg, .. } => {
            assert_eq!(problem, OpenProblem::OutOfMemory);
            assert!(msg.contains("not enough memory beside what is open") && msg.contains("close a stencil"), "{msg}");
        }
        other => panic!("{other}"),
    }
    drop(others);
    // Room for the file and not for reading it: the reader's own refusal, in the same words.
    let others = budget.hold(diacraft_vsdx::MAX_MEMORY - 1_000 - bytes.len() as u64);
    let error = read_vsdx_stencil(&s, bytes, path, &budget.reserve_read_brief()).map(|_| ()).unwrap_err().to_string();
    assert!(error.contains("not enough memory beside what is open"), "{error}");
    drop(others);

    let drawing = VsdxBuilder::new().build();
    let error = read_vsdx_stencil(&s, drawing, path, &budget.reserve_read_brief()).map(|_| ()).unwrap_err().to_string();
    assert!(error.contains("this is a drawing, not a stencil"), "{error}");
}

/// The stencil's own count, the bytes held in the budget and the figure of the open are one: the file, its document part, its listing and the masters kept.
#[test]
fn a_stencil_file_is_charged_for_its_bytes_and_the_masters_kept_and_gives_them_back() {
    let dir = std::env::temp_dir().join(format!("diacraft-engine-vsdx-stencil-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let place = dir.join("shapes.vssx");
    let bytes = kinds().build();
    std::fs::write(&place, &bytes).unwrap();
    let budget = Budget::private();
    let mut s = Session::with_budget(budget.clone());
    let nothing = budget.held();
    s.execute("stencil.open", &json!({ "path": place })).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let stencil = Arc::clone(s.stencils().get("file-1").unwrap());
    let open = stencil.memory_bytes();
    assert!(open > bytes.len() as u64);
    assert_eq!((budget.held() - nothing, stencil.cost().media_bytes), (open, 0));
    stencil.master(stencil.find("Vector").unwrap()).unwrap();
    assert!(stencil.memory_bytes() > open);
    assert_eq!(budget.held() - nothing, stencil.memory_bytes());
    drop(stencil);
    s.execute("stencil.close", &json!({ "id": "file-1" })).unwrap();
    assert_eq!(budget.held(), nothing);
}
