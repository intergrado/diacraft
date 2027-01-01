//! The process document written as a Word document, read back by the shared reader and as the XML of its parts, and held against the web page of the same run.

use std::collections::HashSet;
use std::io::Cursor;
use std::sync::Arc;

use craft_wordmodel::numbering::Counters;
use craft_wordmodel::{Block, Document, InlineObject, Paragraph};
use diacraft_engine::Session;
use diacraft_engine::file_access::{self, AutomationRoots};
use diacraft_opc::xml::{El, parse};
use diacraft_opc::{Limits, Package};
use serde_json::{Value, json};

use super::process_document::{STEPS, flat, page, written};
use crate::solutions::process_graph::{approval, drop_at, join};
use crate::support::native_common::Dir;
use crate::{run, snapshot};

/// Every paragraph of `blocks` in order, those of the cells of tables among them.
fn paragraphs(blocks: &[Arc<Block>]) -> Vec<&Paragraph> {
    let mut found = Vec::new();
    for block in blocks {
        match block.as_ref() {
            Block::Para(paragraph) => found.push(paragraph),
            Block::Table(table) => found.extend(table.rows.iter().flat_map(|row| &row.cells).flat_map(|cell| paragraphs(&cell.blocks))),
        }
    }
    found
}

fn style(paragraph: &Paragraph) -> &str {
    paragraph.props.style.as_deref().unwrap_or_default()
}

/// The number each listed heading of `document` shows, counted as Word counts, and its words.
fn numbered_headings(document: &Document) -> Vec<(String, String)> {
    let mut counters = Counters::default();
    let mut shown = Vec::new();
    for paragraph in paragraphs(&document.body) {
        let Some(numbering) = paragraph.props.numbering else { continue };
        let Some((label, _)) = counters.next_label(&document.numbering, numbering.num, numbering.level) else { continue };
        if style(paragraph).starts_with("Heading") {
            shown.push((label, paragraph.plain_text()));
        }
    }
    shown
}

fn pictures(document: &Document) -> usize {
    let objects = paragraphs(&document.body).into_iter().flat_map(|paragraph| &paragraph.objects);
    objects.filter(|object| matches!(object, InlineObject::Image { .. })).count()
}

/// Whether one of the sections of `document` is turned on its side.
fn has_landscape(document: &Document) -> bool {
    let ends = paragraphs(&document.body).into_iter().filter_map(|paragraph| paragraph.section.as_deref());
    ends.chain([&document.last_section]).any(|section| section.page_w > section.page_h)
}

fn package(bytes: &[u8]) -> Package {
    Package::read(bytes, &Limits::default()).unwrap()
}

fn body_xml(bytes: &[u8]) -> El {
    parse(package(bytes).part("/word/document.xml").expect("the document part")).unwrap()
}

/// Every element of the tree of `root`, itself included.
fn all(root: &El) -> Vec<&El> {
    let mut found = vec![root];
    let mut at = 0;
    while let Some(el) = found.get(at).copied() {
        found.extend(el.elements());
        at += 1;
    }
    found
}

fn named<'a>(root: &'a El, local: &str) -> Vec<&'a El> {
    all(root).into_iter().filter(|el| el.local() == local).collect()
}

/// The words of `text`, without the colon that a line of the facts ends with.
fn words_of(text: &str) -> Vec<String> {
    text.split_whitespace().map(|word| word.trim_matches(':')).filter(|word| !word.is_empty()).map(str::to_owned).collect()
}

/// The words of a web page: its body without the drawings in it, the markup taken away.
fn html_words(html: &str) -> Vec<String> {
    let mut rest = html.split_once("<body>").map_or(html, |(_, body)| body);
    let mut text = String::new();
    while let Some(at) = rest.find("<svg") {
        text.push_str(&rest[..at]);
        rest = rest[at..].split_once("</svg>").map_or("", |(_, after)| after);
    }
    text.push_str(rest);
    let mut plain = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                plain.push(' ');
            }
            c if !in_tag => plain.push(c),
            _ => {}
        }
    }
    let plain = plain.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&");
    let mut words = words_of(&plain);
    words.sort();
    words
}

/// The words of a Word document, with the numbers that the headings are given by the list of the document.
fn docx_words(document: &Document) -> Vec<String> {
    let mut words: Vec<String> = paragraphs(&document.body).iter().flat_map(|paragraph| words_of(&paragraph.plain_text())).collect();
    words.extend(numbered_headings(document).into_iter().map(|(number, _)| number));
    words.sort();
    words
}

/// The picture of the first page as pixels: its bytes as RGBA, its width and its height.
fn first_picture(bytes: &[u8]) -> (Vec<u8>, u32, u32) {
    let package = package(bytes);
    let name = package.parts().find(|name| name.starts_with("/word/media/")).expect("a picture in the file").to_owned();
    let mut reader = png::Decoder::new(Cursor::new(package.part(&name).unwrap())).read_info().expect("a PNG");
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    (rgba, info.width, info.height)
}

/// As Word: the headings numbered as the outline numbers them with the names in order, one picture, a landscape section and the same words as the web page of the same run.
#[test]
fn a_word_document_tells_the_approval_as_the_web_page_does() {
    let (mut s, _) = approval();
    let dir = Dir::new();
    let (answer, bytes) = written(&mut s, &dir, "approval.docx", json!({}));
    assert_eq!(answer["format"], "docx");
    assert_eq!(answer["elements"], 6);
    assert_eq!(answer["sheets"], Value::Null);
    assert_eq!(answer["bytes"].as_u64().unwrap(), u64::try_from(bytes.len()).unwrap());
    let document = craft_docx::read(&bytes).expect("a Word document");
    let headings = numbered_headings(&document);
    let numbers: Vec<&str> = headings.iter().map(|(number, _)| number.as_str()).collect();
    assert_eq!(numbers, ["1", "1.1", "1.1.1", "1.1.2", "1.1.3", "1.1.4", "1.1.5", "1.1.6"]);
    let names: Vec<&str> = headings.iter().skip(2).map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, STEPS);
    assert_eq!(pictures(&document), 1, "one picture");
    assert!(has_landscape(&document), "the diagram's page is turned on its side");
    let html = page(&mut s, &dir, "approval.html", json!({}));
    assert_eq!(docx_words(&document), html_words(&html));
}

/// The names that a branch goes to are links to bookmarks that are in the file.
#[test]
fn the_links_of_the_branches_lead_to_bookmarks_of_the_document() {
    let (mut s, _) = approval();
    let dir = Dir::new();
    let (_, bytes) = written(&mut s, &dir, "approval.docx", json!({}));
    let document = body_xml(&bytes);
    let bookmarks: HashSet<&str> = named(&document, "bookmarkStart").iter().filter_map(|el| el.attr_local("name")).collect();
    let in_tables: Vec<&str> =
        named(&document, "tbl").into_iter().flat_map(|table| named(table, "hyperlink")).filter_map(|el| el.attr_local("anchor")).collect();
    assert!(!in_tables.is_empty(), "the branches of OK? are links");
    for link in in_tables {
        assert!(bookmarks.contains(link), "{link} of {bookmarks:?}");
    }
}

/// As a task's documentation: a list and a table are a list and a table, and markup is text.
#[test]
fn a_documentation_is_a_list_and_a_table_in_the_word_document_too() {
    let mut s = flat();
    let pay =
        run(&mut s, "bpmn.graph", json!({"page": 1}))["elements"].as_array().unwrap().iter().find(|e| e["name"] == "Pay").unwrap()["shape"].clone();
    let text = "- first\n- second\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n<img src=x onerror=alert(1)> <b>bold</b>";
    run(&mut s, "shapedata.set", json!({"id": pay, "row": "BpmnDocumentation", "value": text}));
    let dir = Dir::new();
    let (_, bytes) = written(&mut s, &dir, "a.docx", json!({}));
    let document = craft_docx::read(&bytes).expect("a Word document");
    let listed = |words: &str| paragraphs(&document.body).into_iter().any(|p| p.plain_text() == words && p.props.numbering.is_some());
    assert!(listed("first") && listed("second"), "a list");
    let cells: Vec<Vec<String>> = document
        .body
        .iter()
        .filter_map(|block| block.as_table())
        .flat_map(|table| &table.rows)
        .map(|row| row.cells.iter().map(|cell| paragraphs(&cell.blocks).iter().map(|p| p.plain_text()).collect()).collect())
        .collect();
    assert!(cells.contains(&vec!["a".to_owned(), "b".to_owned()]) && cells.contains(&vec!["1".to_owned(), "2".to_owned()]), "{cells:?}");
    assert!(paragraphs(&document.body).iter().any(|p| p.plain_text().contains("<img src=x onerror=alert(1)>")), "the markup is text");
}

/// The picture is white behind the drawing and 2,400 pixels on its longer side, and two runs give the same bytes and change nothing in the drawing.
#[test]
fn the_picture_is_white_behind_the_drawing_and_the_bytes_are_the_same_twice() {
    let (mut s, _) = approval();
    let dir = Dir::new();
    let before = snapshot(&s);
    let (_, first) = written(&mut s, &dir, "a.docx", json!({}));
    let (_, second) = written(&mut s, &dir, "a.docx", json!({}));
    assert_eq!(first, second);
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    let (rgba, width, height) = first_picture(&first);
    assert_eq!(width.max(height), 2_400, "{width} by {height}");
    assert_eq!(rgba.len(), usize::try_from(width * height * 4).unwrap());
    assert_eq!(&rgba[..4], [255, 255, 255, 255], "the corner of the sheet is white, not transparent");
    assert!(rgba.chunks(4).all(|pixel| pixel[3] == 255), "every pixel is opaque");
}

/// Without annotations the note is neither told nor drawn.
#[test]
fn without_annotations_the_note_is_in_no_text_and_no_picture_of_the_word_document() {
    let mut s = flat();
    let enter = run(&mut s, "bpmn.graph", json!({"page": 1}))["elements"].as_array().unwrap().iter().find(|e| e["name"] == "Enter").unwrap()["shape"]
        .as_u64()
        .unwrap();
    let note = drop_at(&mut s, "text-annotation", "Zebra note", 3.0, 8.0);
    join(&mut s, "association", "", note, enter);
    let dir = Dir::new();
    let (_, with) = written(&mut s, &dir, "with.docx", json!({}));
    let (_, without) = written(&mut s, &dir, "without.docx", json!({"annotations": false}));
    let tells = |bytes: &[u8]| {
        let document = craft_docx::read(bytes).expect("a Word document");
        paragraphs(&document.body).iter().any(|p| p.plain_text().contains("Zebra note"))
    };
    assert!(tells(&with));
    assert!(!tells(&without));
    assert_ne!(first_picture(&with).0, first_picture(&without).0, "the note is drawn in one picture and not in the other");
}

/// `.DOCX` names a Word document; a folder that is not granted and the drawing's own file are refused, and nothing is written.
#[test]
fn a_word_document_has_the_ending_in_any_case_and_keeps_to_the_granted_folder() {
    let granted = Dir::new();
    let away = Dir::new();
    let roots = AutomationRoots::new(&[], &[std::path::Path::new(&granted.path(""))]).unwrap();
    let mut s = flat();
    let outside = away.path("a.docx");
    let err = file_access::confine_automation(roots.as_ref(), || s.execute("process.document", &json!({"path": outside}))).unwrap_err().to_string();
    assert!(err.contains("automation path rejected"), "{err}");
    assert!(away.files().is_empty());
    let inside = granted.path("b.DOCX");
    let ok = file_access::confine_automation(roots.as_ref(), || s.execute("process.document", &json!({"path": inside}))).unwrap();
    assert_eq!(ok["format"], "docx");
    assert!(std::path::Path::new(&inside).exists());
    assert!(run(&mut s, "process.document_options", json!({}))["types"].as_array().unwrap().contains(&json!("docx")));
}

#[cfg(unix)]
#[test]
fn a_word_document_is_never_written_over_the_drawing() {
    let dir = Dir::new();
    let mut s = flat();
    let own = dir.path("plan.diacraft");
    run(&mut s, "file.save_as", json!({"path": own}));
    let bytes = std::fs::read(&own).unwrap();
    let link = dir.path("link.docx");
    std::os::unix::fs::symlink(&own, &link).unwrap();
    let err = s.execute("process.document", &json!({"path": link})).unwrap_err().to_string();
    assert!(err.contains(".docx") || err.contains("own file"), "{err}");
    assert_eq!(std::fs::read(&own).unwrap(), bytes);
}

/// A drawing of no BPMN shape gives a report as Word too.
#[test]
fn an_empty_drawing_gives_a_word_document() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let dir = Dir::new();
    let (answer, bytes) = written(&mut s, &dir, "a.docx", json!({}));
    assert_eq!(answer["elements"], 0);
    assert!(craft_docx::read(&bytes).is_ok());
}
