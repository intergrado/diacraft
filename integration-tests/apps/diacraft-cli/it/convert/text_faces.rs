//! Text widths of a drawing `convert` writes: the faces are read before the open, so the text is measured in the faces `run` measures it in, not in a stand-in.

use std::path::Path;

use diacraft_container::zip::{ArchiveWriter, Method};
use serde_json::json;

use super::convert::{converted, vsdx};
use crate::{TempDir, cli, json_lines, s, text};

const DRAWING: &str = "application/vnd.oasis.opendocument.graphics";

const NS: &str = concat!(
    r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" "#,
    r#"xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
    r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
    r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
);

/// A one-page OpenDocument drawing of one text frame `Word`, 0.8 inches wide and holding the bold 9 point word `Acceleration` in Arial, a face the bundled fonts give a face for.
/// The word is wider than its frame, so the frame's `TxtWidth` is the width of the word as the faces a measure reads give it.
fn odg() -> Vec<u8> {
    let style = r##"<style:style style:name="grow" style:family="graphic"><style:graphic-properties draw:auto-grow-width="true"/><style:text-properties fo:font-family="Arial" fo:font-size="9pt" fo:font-weight="bold"/></style:style>"##;
    let frame = r#"<draw:frame draw:style-name="grow" draw:name="Word" svg:x="2cm" svg:y="2cm" svg:width="2.032cm" svg:height="1cm"><draw:text-box><text:p>Acceleration</text:p></draw:text-box></draw:frame>"#;
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-content {NS} office:version=\"1.3\"><office:automatic-styles>{style}</office:automatic-styles><office:body><office:drawing><draw:page draw:name=\"p\" draw:master-page-name=\"Default\">{frame}</draw:page></office:drawing></office:body></office:document-content>"
    );
    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-styles {NS} office:version=\"1.3\"><office:styles/><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\"/></style:page-layout></office:automatic-styles><office:master-styles><draw:layer-set><draw:layer draw:name=\"layout\"/></draw:layer-set><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles></office:document-styles>"
    );
    let manifest = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{DRAWING}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>"
    );
    let mut w = ArchiveWriter::new();
    w.add("mimetype", DRAWING.as_bytes(), Method::Stored).unwrap();
    w.add("content.xml", content.as_bytes(), Method::Deflated).unwrap();
    w.add("styles.xml", styles.as_bytes(), Method::Deflated).unwrap();
    w.add("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated).unwrap();
    w.finish().unwrap()
}

/// `convert` that is to succeed: its one line.
fn convert(input: &Path, out: &Path, extra: &[&str]) {
    let mut args = vec!["convert", s(input), "--out", s(out)];
    args.extend_from_slice(extra);
    let run = cli(&args, None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert_eq!(json_lines(&run.stdout).len(), 1, "one line and nothing else: {}", text(&run.stdout));
}

/// `run` with `file.open` and `file.save_as` that is to succeed.
fn run_save(input: &Path, out: &Path, extra: &[&str]) {
    let open = json!({"path": s(input)}).to_string();
    let save = json!({"path": s(out)}).to_string();
    let mut args = vec!["run"];
    args.extend_from_slice(extra);
    args.extend(["--cmd", "file.open", "--params", &open, "--cmd", "file.save_as", "--params", &save]);
    let run = cli(&args, None);
    assert!(run.status.success(), "{}", text(&run.stderr));
}

/// The `TxtWidth` of the one shape of the VSDX file, in inches, as the file saved it.
fn txt_width(path: &Path) -> f64 {
    let bytes = std::fs::read(path).unwrap();
    let (doc, _) = diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap();
    let shape = doc.pages.get(0).and_then(|page| page.shapes.iter().next()).unwrap();
    shape.sheet.cell("TxtWidth").and_then(|cell| cell.value.as_ref()?.number()).unwrap()
}

/// The pages of the converted drawing drawn to SVG, with the bundled faces, as text.
fn drawn(dir: &TempDir, file: &Path) -> String {
    let svg = dir.path("drawn.svg");
    let run = cli(&["export", s(file), "--out", s(&svg), "--bundled-fonts"], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    std::fs::read_to_string(&svg).unwrap()
}

#[test]
fn convert_with_the_bundled_faces_measures_the_text_of_an_odg_as_run_does() {
    let dir = TempDir::new("convert-text-bundled");
    let input = dir.write("word.odg", &odg());
    let by_convert = dir.path("by-convert.vsdx");
    let by_run = dir.path("by-run.vsdx");
    convert(&input, &by_convert, &["--bundled-fonts"]);
    run_save(&input, &by_run, &["--bundled-fonts"]);
    let (measured, wanted) = (txt_width(&by_convert), txt_width(&by_run));
    assert!((measured - wanted).abs() < 1e-9, "convert measured {measured}, run {wanted}");
    assert!(measured > 0.8, "the word is wider than its 0.8 inch frame: {measured}");
    let drawn = drawn(&dir, &by_convert);
    assert!(drawn.contains(">Acceleration</text>"), "the word stays on one line: {drawn}");
}

#[test]
fn convert_without_the_option_measures_the_text_of_an_odg_as_run_does() {
    let dir = TempDir::new("convert-text-machine");
    let input = dir.write("word.odg", &odg());
    let by_convert = dir.path("by-convert.vsdx");
    let by_run = dir.path("by-run.vsdx");
    convert(&input, &by_convert, &[]);
    run_save(&input, &by_run, &[]);
    let (measured, wanted) = (txt_width(&by_convert), txt_width(&by_run));
    assert!((measured - wanted).abs() < 1e-9, "convert measured {measured}, run {wanted}");
    assert!(measured > 0.8, "the word is wider than its 0.8 inch frame: {measured}");
    let drawn = drawn(&dir, &by_convert);
    assert!(drawn.contains(">Acceleration</text>"), "the word stays on one line: {drawn}");
}

/// `--bundled-fonts` is a reading choice for the text a drawing measures, not a picture's alone: every drawing type takes it.
#[test]
fn the_bundled_faces_are_accepted_for_every_drawing_type() {
    let dir = TempDir::new("conv-bundled-fonts");
    let input = dir.write("in.vsdx", &vsdx());
    for name in ["out.vsdx", "out.odg", "out.diacraft"] {
        let out = dir.path(name);
        let line = converted(&input, &out, &["--bundled-fonts"]);
        assert_eq!(line["in"], "vsdx", "{name}: {line}");
        assert!(out.is_file(), "{name} was written");
    }
}
