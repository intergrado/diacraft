//! What `diacraft-cli convert` calls the OpenDocument file it read, in the `in` of its line: a drawing (`odg`) or a template (`otg`), by the package's own type and
//! not by the name of the file, for a picture and a presentation as for a drawing type.

use std::path::Path;

use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

/// A drawing of one rectangle that the engine saved as `name`, whose extension gives the type.
fn saved(dir: &TempDir, name: &str) -> std::path::PathBuf {
    let path = dir.path(name);
    let drop = json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 3.0}).to_string();
    let save = json!({"path": path}).to_string();
    let ran = cli(&["run", "--cmd", "file.new", "--cmd", "shape.drop", "--params", &drop, "--cmd", "file.save_as", "--params", &save], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    path
}

/// The line of a convert that is to succeed.
fn converted(input: &Path, out: &Path) -> Value {
    let ran = cli(&["convert", s(input), "--out", s(out)], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    json_lines(&ran.stdout).remove(0)
}

#[test]
fn a_picture_of_an_open_document_template_reports_the_package_type() {
    let dir = TempDir::new("conv-template-picture");
    let template = saved(&dir, "plan.otg");
    let renamed = dir.path("plan.odg");
    std::fs::rename(template, &renamed).unwrap();
    let line = converted(&renamed, &dir.path("plan.svg"));
    assert_eq!(line["in"], "otg", "{line}");
    assert_eq!(line["format"], "svg");
}

/// Every type that is written says the same of one file, and a drawing with a template's name is a drawing.
#[test]
fn every_type_written_calls_the_file_read_by_its_package() {
    let dir = TempDir::new("conv-template-types");
    let template = saved(&dir, "plan.otg");
    let misnamed = dir.path("drawing.otg");
    std::fs::rename(saved(&dir, "drawing.odg"), &misnamed).unwrap();
    for (input, called) in [(&template, "otg"), (&misnamed, "odg")] {
        for out in ["png", "pdf", "pptx", "excalidraw", "mmd", "vsdx"] {
            let line = converted(input, &dir.path(&format!("out.{out}")));
            assert_eq!(line["in"], called, "{out}: {line}");
        }
    }
}
