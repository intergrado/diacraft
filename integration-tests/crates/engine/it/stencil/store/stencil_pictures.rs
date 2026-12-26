//! A picture belongs to the drawing's master after a drop, even when two stencils used the same part name.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{CT_DRAWING, MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use super::stencil_open::{CT_STENCIL, Dir, box_cells, master_named, open, refusal};
use crate::io::across::across::png;
use crate::{blank_session, check_session, run};

const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const OBJECT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject";
const PART: &str = "/visio/media/image1.png"; // brand-ok: a part name the format defines

fn stencil(name: &str, kind: &str, rel: &str, target: &str) -> VsdxBuilder {
    stencil_with_compression(name, kind, rel, target, Some("PNG"))
}

fn stencil_with_compression(name: &str, kind: &str, rel: &str, target: &str, compression: Option<&str>) -> VsdxBuilder {
    let frame = r#"<Cell N="ImgWidth" V="5" F="Width"/><Cell N="ImgHeight" V="0.5" F="Height"/>"#;
    let attr = compression.map(|c| format!(r#" CompressionType="{c}""#)).unwrap_or_default();
    let data = format!(r#"{frame}<ForeignData ForeignType="{kind}"{attr}><Rel r:id="rId7"/></ForeignData>"#);
    let shape = shape_with(5, r#" Type="Foreign""#, &format!("{}{data}", box_cells(5.0, 0.5)));
    VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, name).shapes(&shape).rel("rId7", rel, target))
}

fn drop_logo(s: &mut Session, dir: &Dir, name: &str, shade: u8) {
    let bytes = stencil(name, "Bitmap", IMAGE, "../media/image1.png").pkg().part(PART, "image/png", png(shade)).build();
    drop_picture(s, dir, name, &bytes);
}

fn drop_picture(s: &mut Session, dir: &Dir, name: &str, bytes: &[u8]) {
    let opened = open(s, &dir.write(&format!("{name}.vssx"), bytes));
    run(s, "shape.drop", json!({"master":name, "stencil":opened["id"], "page":1, "x":4, "y":5}));
    run(s, "stencil.close", json!({"id":opened["id"]}));
}

fn check_logo(s: &Session, name: &str, shade: u8, saved_vsdx: Option<&str>) {
    let doc = s.document().unwrap();
    let master = master_named(doc, name).unwrap();
    let foreign = master.shapes.get(0).unwrap().foreign.as_ref().unwrap();
    assert_eq!(foreign.picture.as_ref().unwrap().bytes.as_ref(), png(shade));
    if let Some(path) = saved_vsdx {
        let pkg = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
        let rows = pkg.rels(master.part_name.as_deref().unwrap()).unwrap();
        let row = rows.get(foreign.rel_id.as_deref().unwrap()).unwrap();
        assert_eq!(row.ty, IMAGE);
        assert_eq!(pkg.part(row.target.as_deref().unwrap()).unwrap(), png(shade));
    } else {
        assert!(foreign.rel_id.is_none(), "no relationship to the stencil remains");
    }
    let instance = doc.page(1).unwrap().shapes.iter().find(|shape| shape.master == Some(master.id)).unwrap();
    assert!(instance.foreign.is_none(), "the instance inherits its master's picture");
    if doc.masters.len() == 1 {
        // The centre at (4, 5) on the 8.5 inch high page shows grey at half opacity over white.
        let view = diacraft_render::View::fit_page(doc, 1, 40.0).unwrap();
        let page = crate::support::untimed::renderer().render(doc, 1, &view);
        let pixel = page.rgba_premul[(140 * page.width as usize + 160) * 4];
        assert!((185..=197).contains(&pixel), "dropped picture shows {pixel}, skipped {:?}", page.skipped);
    }
    assert_eq!(check_session(s), Ok(()));
}

#[test]
fn the_picture_stays_with_the_master_after_close_and_save() {
    let dir = Dir::new();
    for name in ["out.diacraft", "out.vsdx"] {
        let mut s = blank_session();
        drop_logo(&mut s, &dir, "Logo", 128);
        check_logo(&s, "Logo", 128, None);
        run(&mut s, "edit.undo", json!({}));
        assert!(s.document().unwrap().masters.is_empty());
        run(&mut s, "edit.redo", json!({}));
        let path = dir.path(name);
        let vsdx = name.ends_with("vsdx").then_some(path.as_str());
        run(&mut s, "file.save_as", json!({"path":path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path":path}));
        check_logo(&t, "Logo", 128, vsdx);
        drop_logo(&mut t, &dir, "Logo", 128);
        assert_eq!(t.document().unwrap().masters.len(), 1, "a saved master is still the same in {name}");
        drop_logo(&mut t, &dir, "Second", 200);
        run(&mut t, "file.save", json!({}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path":path}));
        check_logo(&again, "Logo", 128, vsdx);
        check_logo(&again, "Second", 200, vsdx);
    }
}

#[test]
fn only_the_compression_added_by_a_vsdx_save_can_differ_on_the_next_drop() {
    let dir = Dir::new();
    let logo = |compression| {
        stencil_with_compression("Logo", "Bitmap", IMAGE, "../media/image1.png", compression).pkg().part(PART, "image/png", png(128)).build()
    };
    let attr = |s: &Session| {
        let master = master_named(s.document().unwrap(), "Logo").unwrap();
        master.shapes.get(0).unwrap().foreign.as_ref().unwrap().attr("CompressionType").map(str::to_owned)
    };
    for (declared, written, expected) in [(None, "PNG", 1), (Some("JPEG"), "JPEG", 2)] {
        let mut s = blank_session();
        drop_picture(&mut s, &dir, "Logo", &logo(declared));
        assert_eq!(attr(&s).as_deref(), declared);
        let path = dir.path("saved.vsdx");
        run(&mut s, "file.save_as", json!({"path":path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path":path}));
        assert_eq!(attr(&t).as_deref(), Some(written));
        drop_picture(&mut t, &dir, "Logo", &logo(None));
        assert_eq!(t.document().unwrap().masters.len(), expected, "only the file's PNG compression is implicit");
        if declared.is_none() {
            drop_picture(&mut t, &dir, "Logo", &logo(Some("JPEG")));
            assert_eq!(t.document().unwrap().masters.len(), 2, "an explicit change is part of the master");
        }
        assert_eq!(check_session(&t), Ok(()));
    }
}

#[test]
fn the_drawing_cannot_reuse_an_object_with_the_same_preview_as_an_incoming_bitmap() {
    let dir = Dir::new();
    let object = "/visio/embeddings/object1.bin"; // brand-ok: a part name the format defines
    let bytes = stencil("Logo", "Bitmap", OBJECT, "../embeddings/object1.bin")
        .document_type(CT_DRAWING)
        .page(PageSpec::new(1, "Page-1"))
        .pkg()
        .part(object, "application/octet-stream", [1, 2, 3])
        .rel(object, "rId1", IMAGE, "../media/image1.png")
        .part(PART, "image/png", png(128))
        .build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path":dir.write("preview.vsdx", &bytes)}));
    let incoming = stencil_with_compression("Logo", "Bitmap", IMAGE, "../media/image1.png", None).pkg().part(PART, "image/png", png(128)).build();
    drop_picture(&mut s, &dir, "Logo", &incoming);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 2);
    let first = doc.masters.get(0).unwrap();
    let second = doc.masters.get(1).unwrap();
    let picture = |master: &diacraft_doc::Master| master.shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.clone().unwrap();
    assert!(Arc::ptr_eq(&picture(first), &picture(second)));
    assert_eq!(doc.page(1).unwrap().shapes.get(0).unwrap().master, Some(second.id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn two_pictures_of_the_same_name_with_different_bytes_are_distinct_masters() {
    let dir = Dir::new();
    let mut s = blank_session();
    drop_logo(&mut s, &dir, "Logo", 128);
    drop_logo(&mut s, &dir, "Logo", 200);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 2);
    for (master, shade) in doc.masters.iter().zip([128, 200]) {
        let foreign = master.shapes.get(0).unwrap().foreign.as_ref().unwrap();
        assert_eq!(foreign.picture.as_ref().unwrap().bytes.as_ref(), png(shade));
    }
}

#[test]
fn an_objects_preview_is_never_taken_as_its_picture_even_if_it_says_bitmap() {
    let dir = Dir::new();
    for kind in ["Object", "Bitmap"] {
        let object = "/visio/embeddings/object1.bin"; // brand-ok: a part name the format defines
        let bytes = stencil("Logo", kind, OBJECT, "../embeddings/object1.bin")
            .pkg()
            .part(object, "application/octet-stream", [1, 2, 3])
            .rel(object, "rId1", IMAGE, "../media/image1.png")
            .part(PART, "image/png", png(150))
            .build();
        let mut s = blank_session();
        open(&mut s, &dir.write("object.vssx", &bytes));
        let msg = refusal(&mut s, "shape.drop", json!({"master":"Logo", "stencil":"file-1", "page":1, "x":4, "y":5}));
        assert!(msg.contains("object") && msg.contains("Logo"), "{msg}");
    }
}

#[test]
fn a_picture_in_a_group_is_shared_and_a_later_drop_reuses_the_master() {
    let dir = Dir::new();
    let mut s = blank_session();
    let data = r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId7"/></ForeignData>"#;
    let member = |id| shape_with(id, r#" Type="Foreign""#, &format!("{}{data}", box_cells(1.0, 1.0)));
    let group = shape_with(1, r#" Type="Group""#, &format!("{}<Shapes>{}{}</Shapes>", box_cells(2.0, 1.0), member(2), member(3)));
    // An absolute target leaves the relationship among the rows held by the document.
    let master = MasterSpec::new(1, "Group").shapes(&group).rel("rId7", IMAGE, PART);
    let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(master).pkg().part(PART, "image/png", png(190)).build();
    open(&mut s, &dir.write("group.vssx", &bytes));
    for y in [2, 4] {
        run(&mut s, "shape.drop", json!({"master":"Group", "stencil":"file-1", "page":1, "x":4, "y":y}));
    }
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 1);
    assert_eq!(doc.page(1).unwrap().shapes.len(), 2);
    let members = &master_named(doc, "Group").unwrap().shapes.get(0).unwrap().children;
    let picture = |index| members.get(index).unwrap().foreign.as_ref().unwrap().picture.as_ref().unwrap();
    assert!(Arc::ptr_eq(picture(0), picture(1)));
    let path = dir.path("pair.vsdx");
    run(&mut s, "file.save_as", json!({"path":path}));
    let pkg = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    assert_eq!(pkg.parts().filter(|name| name.contains("/media/")).count(), 1);
}

#[test]
fn a_broken_picture_or_a_second_relationship_refuses_the_drop_as_one_edit() {
    let dir = Dir::new();
    let mut large = png(180);
    large[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
    for (image, extra, reason) in
        [(large, "", "megapixels"), (png(180), r#" r:link="rId8""#, "part"), (vec![0x89, b'P', b'N', b'G'], "", "cut short")]
    {
        let data = format!(r#"<ForeignData ForeignType="Bitmap"><Rel r:id="rId7"{extra}/></ForeignData>"#);
        let member = shape_with(1, r#" Type="Foreign""#, &format!("{}{data}", box_cells(1.0, 1.0)));
        let master = MasterSpec::new(1, "Logo").shapes(&member).rel("rId7", IMAGE, "../media/image1.png");
        let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(master).pkg().part(PART, "image/png", image).build();
        let mut s = blank_session();
        open(&mut s, &dir.write("odd.vssx", &bytes));
        let msg = refusal(&mut s, "shape.drop", json!({"master":"Logo", "stencil":"file-1", "page":1, "x":4, "y":5}));
        assert!(msg.contains(reason) && msg.contains("Logo"), "{msg}");
    }
}
