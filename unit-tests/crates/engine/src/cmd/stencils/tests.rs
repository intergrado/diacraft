use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::*;

const CT_STENCIL: &str = "application/vnd.ms-visio.stencil.main+xml"; // brand-ok: a content type the format defines

fn folder() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("diacraft-engine-stencil-warnings-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A stencil whose reader gives more than twenty warnings and whose extension disagrees with the package lists the extension's warning first and nineteen of the reader's, and counts them all.
#[test]
fn a_stencil_with_more_than_twenty_warnings_lists_twenty_with_the_extension_note_first() {
    let shapes: String = (0..26).map(|_| r#"<Shape ID="5"/>"#).collect();
    let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, "M").shapes(&shapes)).build();
    let dir = folder();
    let path = dir.join("shapes.vssm");
    std::fs::write(&path, &bytes).unwrap();
    let mut s = Session::isolated();
    let opened = s.execute("stencil.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let file = &opened["file"];
    let warnings = file["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 20, "{opened}");
    assert_eq!(warnings[0], "the extension says a stencil that allows macros, and the package is a stencil");
    assert!(warnings[1].as_str().unwrap().contains("two shapes"), "{opened}");
    assert_eq!(file["warning_count"], 26, "{opened}");
}

/// A stencil file that looks as it did when it was read is taken as it is held: its bytes are not read again, no master is read for it, and a master one session asks for is the one the other is
/// given. A file that was written since is not taken.
#[test]
fn a_stencil_file_taken_again_unchanged_reads_no_master() {
    let stencil = |names: &[&str]| {
        let rows = (1..).zip(names).map(|(id, name)| MasterSpec::new(id, name).shapes(r#"<Shape ID="5"/>"#));
        rows.fold(VsdxBuilder::new().document_type(CT_STENCIL), VsdxBuilder::master).build()
    };
    let bytes = stencil(&["One", "Two"]);
    let dir = folder();
    let place = dir.join("shapes.vssx");
    std::fs::write(&place, &bytes).unwrap();
    let path = place.to_str().unwrap();
    let mut first = Session::isolated();
    first.execute("stencil.open", &json!({ "path": path })).unwrap();
    let held = Arc::clone(first.stencils().get("file-1").unwrap());
    assert_eq!(held.masters_inflated(), 2, "the open read each master once, for the listing");

    let mut second = Session::isolated();
    let answer = unchanged(&mut second, path, &held).expect("the file looks as it did");
    assert_eq!((&answer["masters_total"], &answer["file"]), (&json!(2), &json!({ "bytes": bytes.len() })), "{answer}");
    let taken = Arc::clone(second.stencils().get("file-1").unwrap());
    assert!(Arc::ptr_eq(&held, &taken));
    assert_eq!(held.masters_inflated(), 2, "taking it read none");
    let entry = &held.entries()[1];
    assert!(Arc::ptr_eq(&held.master(entry).unwrap(), &taken.master(entry).unwrap()), "one master for both");
    assert_eq!(held.masters_inflated(), 3);

    std::fs::write(&place, stencil(&["One", "Two", "Three"])).unwrap();
    assert!(unchanged(&mut Session::isolated(), path, &held).is_none(), "the file is another");
    let _ = std::fs::remove_dir_all(&dir);
}
