//! `diacraft-cli stencil-sheet`: the binary draws a stencil's shapes in one PNG and prints one line of what it made. The stencil files are written here or converted here.

use std::path::Path;
use std::process::Output;

use diacraft_testkit::package::{MasterSpec, VsdxBuilder, typical_shape};
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

const STENCIL_TYPE: &str = "application/vnd.ms-visio.stencil.main+xml";
const NAMESPACE: &str = "http://schemas.microsoft.com/visio/2003/core"; // brand-ok: a namespace the format defines

/// A stencil of two masters, each a box with a text.
fn vssx() -> Vec<u8> {
    let master = |id, name| MasterSpec::new(id, name).shapes(&typical_shape(1));
    VsdxBuilder::new().document_type(STENCIL_TYPE).master(master(1, "First")).master(master(2, "Second")).build()
}

/// A legacy XML stencil of one master with a box and a text.
fn vsx() -> Vec<u8> {
    format!(
        "<VisioDocument xmlns='{NAMESPACE}'><Masters><Master ID='0' NameU='Box' Name='Box'><Shapes><Shape ID='1' Type='Shape'>\
         <XForm><PinX>0.5</PinX><PinY>0.5</PinY><Width>1</Width><Height>1</Height><LocPinX>0.5</LocPinX><LocPinY>0.5</LocPinY></XForm>\
         <Geom IX='0'><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X>1</X><Y>0</Y></LineTo><LineTo IX='3'><X>1</X><Y>1</Y></LineTo>\
         <LineTo IX='4'><X>0</X><Y>0</Y></LineTo></Geom><Text>Box</Text></Shape></Shapes></Master></Masters></VisioDocument>"
    )
    .into_bytes()
}

fn run(stencil: &str, out: &Path, extra: &[&str]) -> Output {
    let mut args = vec!["stencil-sheet", stencil, "--out", s(out), "--bundled-fonts"];
    args.extend_from_slice(extra);
    cli(&args, None)
}

/// The line of a run that is to succeed, and the width and height the PNG's head says.
fn drawn(stencil: &str, out: &Path, extra: &[&str]) -> (Value, u32, u32) {
    let output = run(stencil, out, extra);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let line = json_lines(&output.stdout).remove(0);
    let bytes = std::fs::read(out).unwrap();
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "a PNG");
    assert_eq!(line["bytes"], json!(bytes.len()));
    let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    let (width, height) = (side(16), side(20));
    assert_eq!((&line["width"], &line["height"]), (&json!(width), &json!(height)));
    assert_eq!(line["out"], json!(s(out)));
    assert_eq!(line["stencil"], json!(stencil));
    (line, width, height)
}

#[test]
fn a_built_in_stencil_is_drawn_by_its_id_and_the_line_says_what_was_made() {
    let dir = TempDir::new("sheet-id");
    let (line, width, height) = drawn("basic", &dir.path("a.png"), &[]);
    let masters = line["masters"].as_u64().unwrap();
    assert!(masters > 8, "{masters}");
    assert_eq!(width, 8 * 96);
    assert_eq!(height, u32::try_from(masters.div_ceil(8)).unwrap() * 129);
    assert_eq!(line["skipped"], json!([]));
}

#[test]
fn the_options_change_the_size_of_the_picture() {
    let dir = TempDir::new("sheet-options");
    let extra = ["--columns", "4", "--tile", "64", "--no-names", "--scale", "2", "--units", "metric", "--transparent"];
    let (line, width, height) = drawn("basic", &dir.path("a.png"), &extra);
    assert_eq!(width, 4 * 128);
    assert_eq!(height, u32::try_from(line["masters"].as_u64().unwrap().div_ceil(4)).unwrap() * 128);
}

#[test]
fn a_vssx_and_a_diacraft_stencil_file_are_drawn() {
    let dir = TempDir::new("sheet-files");
    let package = dir.write("s.vssx", &vssx());
    let native = dir.path("s.diacraft-stencil");
    let converted = cli(&["convert", s(&package), "--out", s(&native)], None);
    assert!(converted.status.success(), "{}", text(&converted.stderr));
    for (file, out) in [(&package, "a.png"), (&native, "b.png")] {
        let (line, width, _) = drawn(s(file), &dir.path(out), &[]);
        assert_eq!((&line["masters"], &line["skipped"], width), (&json!(2), &json!([]), 768), "{}", s(file));
    }
}

#[test]
fn a_legacy_xml_stencil_is_drawn() {
    let dir = TempDir::new("sheet-legacy");
    let file = dir.write("s.vsx", &vsx());
    let (line, _, _) = drawn(s(&file), &dir.path("a.png"), &[]);
    assert_eq!((&line["masters"], &line["skipped"]), (&json!(1), &json!([])));
}

#[test]
fn two_runs_give_the_same_bytes() {
    let dir = TempDir::new("sheet-twice");
    drawn("basic", &dir.path("a.png"), &[]);
    drawn("basic", &dir.path("b.png"), &[]);
    assert!(std::fs::read(dir.path("a.png")).unwrap() == std::fs::read(dir.path("b.png")).unwrap(), "the pictures differ");
}

#[test]
fn an_id_that_is_not_found_names_the_three_nearest() {
    let dir = TempDir::new("sheet-unknown");
    let out = run("basci", &dir.path("a.png"), &[]);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("unknown stencil `basci`") && said.contains("nearest ids are `basic`, `"), "{said}");
    assert_eq!(said.split("nearest ids are ").nth(1).unwrap().split(" (").next().unwrap().matches('`').count(), 6, "{said}");
    assert!(!dir.path("a.png").exists());
}

#[test]
fn the_stencil_is_never_written_over() {
    let dir = TempDir::new("sheet-same");
    let bytes = vssx();
    let file = dir.write("s.vssx", &bytes);
    let out = run(s(&file), &file, &[]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out.stderr));
    assert!(text(&out.stderr).contains("--out is the stencil itself"), "{}", text(&out.stderr));
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    #[cfg(unix)]
    {
        let link = dir.path("link.png");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let out = run(s(&file), &link, &[]);
        assert!(text(&out.stderr).contains("--out is the stencil itself"), "{}", text(&out.stderr));
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
    }
}

#[test]
fn a_damaged_file_is_refused_in_words_that_hold_no_path_and_nothing_is_written() {
    let dir = TempDir::new("sheet-damaged");
    let file = dir.write("Zebrafish.vssx", b"this is no package");
    let out = run(s(&file), &dir.path("a.png"), &[]);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("cannot open the stencil: "), "{said}");
    assert!(!said.contains("Zebrafish"), "{said}");
    assert!(!dir.path("a.png").exists());
}

#[test]
fn a_value_that_is_out_of_range_is_a_mistake_in_the_line() {
    let dir = TempDir::new("sheet-values");
    for (option, value, words) in [
        ("--columns", "0", "--columns must be a whole number from 1 to 40"),
        ("--columns", "41", "--columns must be a whole number from 1 to 40"),
        ("--tile", "31", "--tile must be a whole number from 32 to 512"),
        ("--scale", "5", "--scale must be a number from 1 to 4"),
        ("--units", "miles", "--units must be `us` or `metric`"),
    ] {
        let out = run("basic", &dir.path("a.png"), &[option, value]);
        assert_eq!(out.status.code(), Some(2), "{option} {value}");
        assert!(text(&out.stderr).contains(words), "{option} {value}: {}", text(&out.stderr));
    }
    let out = run("basic", &dir.path("a.jpg"), &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("--out must end in .png"), "{}", text(&out.stderr));
}

#[test]
fn a_sheet_past_the_limits_of_a_picture_is_refused_with_the_numbers() {
    let dir = TempDir::new("sheet-limits");
    let out = run("basic", &dir.path("a.png"), &["--columns", "1", "--tile", "512", "--scale", "4"]);
    let said = text(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("cannot make the sheet: ") && said.contains("at most 16384 pixels a side"), "{said}");
    assert!(!dir.path("a.png").exists());
}
