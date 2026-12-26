//! XPDL packages through `export`. The files are written here.

use serde_json::json;

use crate::convert::xpdl::source;
use crate::{TempDir, cli, json_lines, s, text};

#[test]
fn a_package_is_exported_as_a_picture_with_its_notes() {
    let d = TempDir::new("xpdl-export");
    let input = d.write("order.xpdl", &source());
    let out = d.path("order.svg");
    let r = cli(&["export", s(&input), "--out", s(&out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    let line = json_lines(&r.stdout).remove(0);
    let classes: Vec<_> = line["imported"]["notes"].as_array().unwrap().iter().map(|note| note["class"].clone()).collect();
    assert_eq!(classes, [json!("bpmn_layout_made"), json!("xpdl_version_read"), json!("xpdl_details_left_out"), json!("xpdl_extended_left_out")]);
    assert!(std::fs::read_to_string(&out).unwrap().contains("<svg"));
}
