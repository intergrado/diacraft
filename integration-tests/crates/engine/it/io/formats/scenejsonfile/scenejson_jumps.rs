//! A page of an Excalidraw scene takes no line jumps: its program draws none.

use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::json;

use crate::support::jump_rows::jump_code;
use crate::{run, support::native_common::Dir};

#[test]
fn a_scene_takes_no_jumps() {
    for (what, elements) in [("a scene with a shape", vec![rect("a", 0., 0., 96., 48.)]), ("an empty scene", Vec::new())] {
        let dir = Dir::new();
        let path = dir.write("scene.excalidraw", &encoded(&elements));
        let mut s = Session::new();
        run(&mut s, "file.open", json!({ "path": path }));
        assert_eq!(jump_code(&mut s), 0, "{what}");
    }
}
