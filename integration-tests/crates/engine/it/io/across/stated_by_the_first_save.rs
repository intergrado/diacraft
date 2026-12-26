//! What the first save of a new drawing states for its VSDX file beside the drawing stays in the file when a later save writes the marks of a flowchart with lanes into the document.

use diacraft_opc::xml::El;
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, pinned};

/// The `DocumentSettings` of the VSDX file at `path`.
fn settings(path: &str) -> El {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|name| name.ends_with("/document.xml")).expect("a document part").to_owned();
    let document = diacraft_opc::xml::parse(package.part(&name).expect("listed")).unwrap();
    document.child("DocumentSettings").expect("the settings").clone()
}

#[test]
fn lanes_added_after_the_first_save_keep_the_settings_that_save_stated() {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "shape.drop", json!({ "master": "process", "stencil": "flowchart", "page": 1, "x": 2, "y": 2 }));
    run(&mut s, "file.save_as", json!({ "path": path }));
    let stated = settings(&path);
    for name in ["TopPage", "DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"] {
        assert!(stated.attr(name).is_some(), "{name}");
    }
    run(&mut s, "swimlane.create", json!({ "page": 1, "lanes": 2, "phases": 0 }));
    for save in ["the save that writes the marks", "a save after it"] {
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{save}: {said}");
        assert_eq!(settings(&path), stated, "{save}");
    }
}
