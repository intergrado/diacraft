//! `diacraft-cli export` and `convert` to a published PDF, with its pages and choices, run through the binary over drawings built in code.

use std::path::Path;

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use super::pictures::{TRIANGLE, drawn_by_the_writers};
use crate::{TempDir, cli, json_lines, s, text};

/// The drawing's title, subject, author, keywords and dates, so that a file with them is the same bytes on every run.
const CORE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>Plans</dc:title><dc:subject>Subject</dc:subject><dc:creator>A. Writer</dc:creator><cp:keywords>keys</cp:keywords><dcterms:created xsi:type="dcterms:W3CDTF">2026-01-02T03:04:05Z</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">2026-01-02T03:04:05Z</dcterms:modified></cp:coreProperties>"#;

/// Three pages with a triangle each, the first on a background page with another.
fn three_pages() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="5"/><Cell N="PageHeight" V="4"/>"#;
    let triangle = |x: u32| {
        let cells = format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#);
        shape(1, &(cells + TRIANGLE))
    };
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1").attrs(r#" BackPage="9""#).sheet(sheet).shapes(&triangle(1)))
        .page(PageSpec::new(2, "Second").sheet(sheet).shapes(&triangle(2)))
        .page(PageSpec::new(3, "Third").sheet(sheet).shapes(&triangle(3)))
        .page(PageSpec::new(9, "BG").attrs(r#" Background="1""#).sheet(sheet).shapes(&triangle(4)))
        .core(CORE)
        .build()
}

/// Exports `drawing` to `name` with `extra` and returns the line and the bytes written.
fn exported(dir: &TempDir, drawing: &Path, name: &str, extra: &[&str]) -> (Value, Vec<u8>) {
    let out = dir.path(name);
    let mut args = vec!["export", s(drawing), "--out", s(&out), "--bundled-fonts"];
    args.extend_from_slice(extra);
    let run = cli(&args, None);
    assert!(run.status.success(), "{args:?}: {}", text(&run.stderr));
    (json_lines(&run.stdout).remove(0), std::fs::read(&out).unwrap())
}

/// The file `file.export` writes of `drawing` with `params`, in a session of this process.
fn by_the_command(dir: &TempDir, drawing: &Path, name: &str, mut params: Value) -> Vec<u8> {
    diacraft_engine::measure::use_bundled_fonts();
    let mut session = Session::new();
    session.execute("file.open", &json!({ "path": drawing, "edit_template": true })).unwrap();
    let out = dir.path(name);
    params["path"] = json!(out);
    session.execute("file.export", &params).unwrap();
    std::fs::read(&out).unwrap()
}

/// The names of the pages a line says were published.
fn names(line: &Value) -> Vec<&str> {
    line["pages"].as_array().unwrap_or_else(|| panic!("no pages: {line}")).iter().map(|page| page["name"].as_str().unwrap()).collect()
}

#[test]
fn a_range_of_the_pages_or_all_of_them_is_published() {
    let dir = TempDir::new("publish-range");
    let drawing = dir.write("d.vsdx", &three_pages());
    for (pages, params, listed) in [
        ("all", json!({"scope": "all"}), &["Page-1", "Second", "Third"][..]),
        ("2-3", json!({"scope": "custom", "from": 2, "to": 3}), &["Second", "Third"]),
        ("2", json!({"scope": "custom", "from": 2, "to": 2}), &["Second"]),
    ] {
        let (line, bytes) = exported(&dir, &drawing, "p.pdf", &["--pages", pages]);
        assert_eq!(names(&line), listed, "{pages}");
        assert_eq!(line["format"], "pdf");
        assert_eq!(line["scope"], params["scope"], "{line}");
        assert!(line.get("page").is_none() && line["links_written"].is_u64(), "{line}");
        assert!(bytes.starts_with(b"%PDF"), "{pages}");
        assert_eq!(bytes, by_the_command(&dir, &drawing, "engine.pdf", params), "{pages}: the file is the command's");
    }
    let out = dir.path("c.pdf");
    let run = cli(&["convert", s(&drawing), "--out", s(&out), "--pages", "all", "--bundled-fonts"], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    assert_eq!(names(&json_lines(&run.stdout).remove(0)), ["Page-1", "Second", "Third"]);
}

#[test]
fn the_contents_list_is_headed_by_the_name_given() {
    let dir = TempDir::new("publish-contents");
    let drawing = dir.write("d.vsdx", &three_pages());
    let (_, named) = exported(&dir, &drawing, "n.pdf", &["--pages", "all", "--contents-name", "Ground floor"]);
    assert_eq!(named, by_the_command(&dir, &drawing, "engine.pdf", json!({"scope": "all", "name": "Ground floor"})));
    assert_ne!(named, by_the_command(&dir, &drawing, "unnamed.pdf", json!({"scope": "all"})), "the name is in the file");
}

#[test]
fn each_choice_and_part_of_a_published_pdf_reaches_the_file() {
    let dir = TempDir::new("publish-choices");
    let drawing = dir.write("d.vsdx", &three_pages());
    let plain = by_the_command(&dir, &drawing, "plain.pdf", json!({"pdf": {}}));
    let cases: [(&[&str], Value, bool); 7] = [
        (&["--color-as-black"], json!({"pdf": {"color_as_black": true}}), true),
        (&["--no-background"], json!({"pdf": {"background": false}}), true),
        (&["--no-properties"], json!({"pdf": {"properties": false}}), true),
        (&["--no-tags"], json!({"pdf": {"tags": false}}), true),
        // No picture to make smaller: the file is the standard one.
        (&["--minimum-size"], json!({"pdf": {"minimum_size": true}}), false),
        (&["--view", "0,0,3,2.5"], json!({"scope": "view", "page": 1, "view": {"left": 0.0, "bottom": 0.0, "right": 3.0, "top": 2.5}}), true),
        (&["--part", "selection", "--shapes", "1"], json!({"scope": "selection", "shapes": [1]}), true),
    ];
    for (extra, params, changes) in cases {
        let (_, bytes) = exported(&dir, &drawing, "p.pdf", extra);
        assert_eq!(bytes, by_the_command(&dir, &drawing, "engine.pdf", params), "{extra:?}: the file is the command's");
        assert_eq!(bytes != plain, changes, "{extra:?}");
    }
    let (line, bytes) = exported(&dir, &drawing, "a.pdf", &["--pdf-a"]);
    assert!(line["archive"].as_str().is_some_and(|level| level.starts_with("PDF/A")), "{line}");
    assert!(bytes.starts_with(b"%PDF"));
}

#[test]
fn a_wrong_pair_is_refused_before_the_drawing_is_read() {
    let dir = TempDir::new("publish-refused");
    let missing = dir.path("nothing.vsdx");
    let cases: [(&str, &[&str], &str); 20] = [
        ("a.png", &["--pages", "all"], "--pages is for a PDF"),
        ("a.svg", &["--no-tags"], "--no-tags is for a PDF"),
        ("a.html", &["--color-as-black"], "--color-as-black is for a PDF"),
        ("a.pdf", &["--pages", "all", "--view", "0,0,1,1"], "--pages or --view"),
        ("a.pdf", &["--pages", "all", "--part", "page"], "--pages or --part"),
        ("a.pdf", &["--view", "0,0,1,1", "--part", "selection", "--shapes", "1"], "--view or --part"),
        ("a.pdf", &["--pages", "2-3", "--page", "1"], "--page names one page"),
        ("a.pdf", &["--part", "content", "--no-tags"], "--no-tags is not for --part content"),
        ("a.pdf", &["--part", "content", "--contents-name", "X"], "--contents-name is not for --part content"),
        ("a.pdf", &["--contents-name", "X"], "--contents-name heads the contents list"),
        ("a.pdf", &["--pages", "all", "--transparent"], "--transparent is not for a published PDF"),
        ("a.pdf", &["--part", "selection", "--shapes", "1", "--transparent"], "--transparent is not for a published PDF"),
        ("a.pdf", &["--pages", "3-2"], "--pages 3-2 runs backwards"),
        ("a.pdf", &["--pages", "0"], "--pages must be"),
        ("a.pdf", &["--pages", "1-x"], "--pages must be"),
        ("a.pdf", &["--view", "1,2,3"], "--view must be"),
        ("a.pdf", &["--view", "3,0,1,1"], "--view must be"),
        ("a.pdf", &["--view", "0,0,inf,1"], "--view must be"),
        ("a.pdf", &["--contents-name", " ", "--pages", "all"], "--contents-name needs a name"),
        ("a.pdf", &["--pages", "all", "--dpi", "96"], "--dpi"),
    ];
    for (name, extra, words) in cases {
        for command in ["export", "convert"] {
            // `convert` writes no web page, so it has nothing to say about its options.
            if command == "convert" && name == "a.html" {
                continue;
            }
            let out = dir.path(name);
            let mut args = vec![command, s(&missing), "--out", s(&out)];
            args.extend_from_slice(extra);
            let run = cli(&args, None);
            let stderr = text(&run.stderr);
            assert_eq!(run.status.code(), Some(2), "{args:?}: {stderr}");
            assert!(stderr.contains(words), "{args:?}: {stderr}");
            assert!(!out.exists() && run.stdout.is_empty(), "{args:?}");
        }
    }
    let run = cli(&["convert", s(&missing), "--out", s(&dir.path("a.vsdx")), "--pages", "all"], None);
    assert_eq!(run.status.code(), Some(2), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("--pages is for a picture"), "{}", text(&run.stderr));
    // Past the last page is the command's to say, once the drawing is read.
    let drawing = dir.write("d.vsdx", &three_pages());
    let out = dir.path("far.pdf");
    let run = cli(&["export", s(&drawing), "--out", s(&out), "--pages", "5"], None);
    assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("page"), "{}", text(&run.stderr));
    assert!(!out.exists());
}

#[test]
fn a_pdf_without_the_new_options_is_the_one_page_it_was() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = TempDir::new("publish-none");
    let bytes = three_pages();
    let drawing = dir.write("d.vsdx", &bytes);
    let (line, written) = exported(&dir, &drawing, "a.pdf", &[]);
    assert!(line.get("pages").is_none() && line["page"]["name"] == "Page-1", "{line}");
    let doc = diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap().0;
    assert!(written == drawn_by_the_writers(doc, "pdf"), "the bytes differ from the writer's");
}
