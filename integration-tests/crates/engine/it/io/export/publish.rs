//! `file.export` with a `.pdf` name publishes pages with their links, a contents list and properties (`docs/commands/file.md`).
//! The drawing has three Letter pages with "one" and "web" linked on the
//! first, "two" on a landscape second, "three" on the third, a band across the top of their background page, a shape on a layer whose Print
//! is off and one on a layer that is hidden but prints.

use std::sync::Arc;

use craft_pdf::syntax::Pdf;
use craft_pdf::syntax::object::{Array, Dict, MaybeRef, Name, ObjectIdentifier, String as PdfString};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use serde_json::{Value, json};

use crate::draw::copy::clip_picture::readback::{Seen, read_page};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{run, snapshot};

/// The band of the background page.
const BAND: [u8; 4] = [0, 112, 192, 255];

/// The properties T99, S99 and k99, and an author.
const CORE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>T99</dc:title><dc:subject>S99</dc:subject><dc:creator>A. Writer</dc:creator><cp:keywords>k99</cp:keywords></cp:coreProperties>";

/// Where a link annotation goes: a page of the file, by its place from 0, or an address.
#[derive(Clone, Debug, PartialEq)]
enum Goes {
    Page(usize),
    Address(String),
}

/// A box of `w` by `h` inches with its lower left corner at (`x`, `y`), filled with `fill` or not at all, then `extra`.
fn boxed(x: f64, y: f64, w: f64, h: f64, fill: Option<&str>, extra: &str) -> String {
    let fill = fill.map_or_else(|| cell("FillPattern", "0"), |colour| cell("FillPattern", "1") + &cell("FillForegnd", colour));
    let cells: String = [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", 0.0), ("LocPinY", 0.0)]
        .iter()
        .map(|(n, v)| cell(n, &v.to_string()))
        .collect();
    let corners = [("0", "0"), ("1", "0"), ("1", "1"), ("0", "1"), ("0", "0")];
    let rows: String = corners
        .iter()
        .enumerate()
        .map(|(i, (cx, cy))| {
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            let (px, py) = (if *cx == "1" { w } else { 0.0 }, if *cy == "1" { h } else { 0.0 });
            format!("<Row T=\"{kind}\" IX=\"{}\">{}{}</Row>", i + 1, cell("X", &px.to_string()), cell("Y", &py.to_string()))
        })
        .collect();
    format!("{cells}{}{fill}<Section N=\"Geometry\" IX=\"0\">{rows}</Section>{extra}", cell("LinePattern", "0"))
}

/// A box with `text` of 0.3 in letters, linked to `address` or `sub_address` when either is given.
fn worded(x: f64, y: f64, text: &str, address: &str, sub_address: &str) -> String {
    let link = if address.is_empty() && sub_address.is_empty() {
        String::new()
    } else {
        format!(
            "<Section N=\"Hyperlink\"><Row N=\"Row_1\">{}{}{}</Row></Section>",
            cell("Address", address),
            cell("SubAddress", sub_address),
            cell("Default", "1")
        )
    };
    let chars = format!("<Section N=\"Character\"><Row IX=\"0\">{}</Row></Section>", cell("Size", "0.3"));
    boxed(x, y, 2.0, 1.0, None, &format!("{chars}{link}<Text><cp IX=\"0\"/>{text}</Text>"))
}

/// The sheet of a page of `w` by `h` inches, with `extra` sections.
fn sheet(w: f64, h: f64, extra: &str) -> String {
    format!(
        "{}{}{}{}{extra}",
        cell("PageWidth", &w.to_string()),
        cell("PageHeight", &h.to_string()),
        cell("PageScale", "1"),
        cell("DrawingScale", "1")
    )
}

/// Two layers: 0, "hid", hidden on screen and printed; 1, "off", shown on screen and not printed.
fn layers() -> String {
    let row = |ix: u32, name: &str, visible: &str, print: &str| {
        format!("<Row IX=\"{ix}\">{}{}{}{}</Row>", cell("Name", name), cell("NameUniv", name), cell("Visible", visible), cell("Print", print))
    };
    format!("<Section N=\"Layer\">{}{}</Section>", row(0, "hid", "0", "1"), row(1, "off", "1", "0"))
}

/// The drawing of the tests, written to `plan.vsdx` in `dir` and opened.
fn open_drawing(dir: &Dir, more_pages: Vec<PageSpec>) -> Session {
    let band = shape(1, &boxed(0.0, 10.5, 8.5, 0.5, Some("#0070C0"), ""));
    let first = [
        shape(1, &worded(3.0, 8.0, "one", "", "Third")),
        shape(2, &worded(3.0, 5.0, "web", "https://example.com", "")),
        shape(3, &(worded(1.0, 2.0, "hid", "", "") + &cell("LayerMember", "0"))),
        shape(4, &(worded(4.0, 2.0, "off", "", "") + &cell("LayerMember", "1"))),
    ]
    .concat();
    let mut builder = VsdxBuilder::new()
        .page(PageSpec::new(9, "BG").sheet(&sheet(8.5, 11.0, "")).attrs(" Background=\"1\"").shapes(&band))
        .page(PageSpec::new(1, "Page-1").sheet(&sheet(8.5, 11.0, &layers())).attrs(" BackPage=\"9\"").shapes(&first))
        .page(PageSpec::new(2, "Second").sheet(&sheet(11.0, 8.5, "")).shapes(&shape(1, &worded(3.0, 3.0, "two", "", ""))))
        .page(PageSpec::new(3, "Third").sheet(&sheet(8.5, 11.0, "")).shapes(&shape(1, &worded(3.0, 3.0, "three", "", ""))))
        .core(CORE);
    for page in more_pages {
        builder = builder.page(page);
    }
    std::fs::write(dir.path("plan.vsdx"), builder.build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("plan.vsdx")}));
    s
}

/// Publishes with `params` to `name`: the answer and the file.
#[track_caller]
fn publish(s: &mut Session, dir: &Dir, name: &str, mut params: Value) -> (Value, Vec<u8>) {
    params["path"] = json!(dir.path(name));
    let answer = run(s, "file.export", params);
    (answer, std::fs::read(dir.path(name)).unwrap())
}

/// The words of a refusal of the parameters, with no file written.
#[track_caller]
fn refused(s: &mut Session, dir: &Dir, mut params: Value) -> String {
    if params.get("path").is_none() {
        params["path"] = json!(dir.path("x.pdf"));
    }
    let before = snapshot(s);
    let error = s.execute("file.export", &params).unwrap_err();
    assert!(matches!(error, EngineError::BadParams { .. }), "{params}: {error}");
    assert!(!std::path::Path::new(params["path"].as_str().unwrap()).exists(), "{params}: a file was written");
    assert_eq!(snapshot(s), before);
    error.to_string()
}

fn open(bytes: &[u8]) -> Pdf {
    craft_pdf::open(Arc::new(bytes.to_vec()), None).expect("the PDF opens")
}

fn pages_of(bytes: &[u8]) -> usize {
    open(bytes).pages().len()
}

fn page(bytes: &[u8], n: usize) -> Seen {
    read_page(bytes, n)
}

fn text_of(value: PdfString<'_>) -> String {
    String::from_utf8_lossy(value.as_bytes()).into_owned()
}

fn page_at(pdf: &Pdf, destination: &Array<'_>) -> usize {
    let Some(MaybeRef::Ref(to)) = destination.raw_iter().next() else { panic!("a destination starts with its page") };
    let id = ObjectIdentifier::from(to);
    pdf.pages().iter().position(|p| p.raw().obj_id() == Some(id)).expect("a page of the file")
}

/// Where the link annotations of page `n` go.
fn links_on(bytes: &[u8], n: usize) -> Vec<Goes> {
    let pdf = open(bytes);
    let Some(annotations) = pdf.pages()[n].raw().get::<Array<'_>>(b"Annots") else { return Vec::new() };
    annotations
        .iter::<Dict<'_>>()
        .map(|a| {
            assert_eq!(a.get::<Name<'_>>(b"Subtype").as_deref(), Some(&b"Link"[..]));
            match a.get::<Dict<'_>>(b"A") {
                Some(action) => Goes::Address(text_of(action.get::<PdfString<'_>>(b"URI").expect("an address"))),
                None => Goes::Page(page_at(&pdf, &a.get::<Array<'_>>(b"Dest").expect("a destination"))),
            }
        })
        .collect()
}

/// The contents list: the drawing's line, then each page's line, each with the page it goes to.
fn contents(bytes: &[u8]) -> Vec<(String, usize)> {
    let pdf = open(bytes);
    let catalog: Dict<'_> = pdf.xref().get(pdf.xref().root_id()).expect("a catalog");
    let Some(outlines) = catalog.get::<Dict<'_>>(b"Outlines") else { return Vec::new() };
    let entry = |item: &Dict<'_>| {
        let title = text_of(item.get::<PdfString<'_>>(b"Title").expect("a title"));
        (title, page_at(&pdf, &item.get::<Array<'_>>(b"Dest").expect("a destination")))
    };
    let drawing = outlines.get::<Dict<'_>>(b"First").expect("an entry");
    let mut lines = vec![entry(&drawing)];
    let mut next = drawing.get::<Dict<'_>>(b"First");
    while let Some(line) = next {
        lines.push(entry(&line));
        next = line.get::<Dict<'_>>(b"Next");
    }
    lines
}

fn metadata_of(bytes: &[u8]) -> [Option<String>; 4] {
    let pdf = open(bytes);
    let found = pdf.metadata();
    let words = [found.title.as_deref(), found.subject.as_deref(), found.keywords.as_deref(), found.author.as_deref()];
    words.map(|value| value.map(|v| String::from_utf8_lossy(v).into_owned()))
}

fn has_colour(seen: &Seen, colour: [u8; 4]) -> bool {
    seen.paths.iter().any(|p| p.rgba == Some(colour))
}

fn all(extra: Value) -> Value {
    let mut params = json!({"scope": "all"});
    params.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    params
}

#[test]
fn publishing_all_gives_the_foreground_pages_by_their_print_layers() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let before = snapshot(&s);
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "all"}));
    assert_eq!(answer["format"], "pdf");
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(612), Some(792)), "the first page, in points");
    assert_eq!(answer["pages"], json!([{"id": 1, "name": "Page-1"}, {"id": 2, "name": "Second"}, {"id": 3, "name": "Third"}]));
    assert_eq!(answer["bytes"].as_u64(), Some(bytes.len() as u64));
    assert_eq!(pages_of(&bytes), 3, "the background page is no page of its own");
    assert_eq!(page(&bytes, 0).size, (612.0, 792.0));
    assert_eq!(page(&bytes, 1).size, (792.0, 612.0));
    let words = page(&bytes, 0).text();
    assert!(words.contains("one") && words.contains("web") && words.contains("hid"), "{words}");
    assert!(!words.contains("off"), "a layer that does not print is left out: {words}");
    assert!(has_colour(&page(&bytes, 0), BAND), "the background page is behind page 1");
    // An export is journaled, as a save is; all else is as it was.
    let mut after = snapshot(&s);
    assert_eq!(after.journal.pop().map(|(id, _)| id).as_deref(), Some("file.export"));
    assert_eq!(after, before, "an export changes nothing in the drawing");
}

#[test]
fn a_published_file_holds_links_contents_and_properties() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", all(json!({"name": "Plan of the plant"})));
    assert_eq!((answer["links_written"].as_u64(), answer["links_left_out"].as_u64()), (Some(2), Some(0)), "{answer}");
    let mut links = links_on(&bytes, 0);
    links.sort_by_key(|goes| format!("{goes:?}"));
    assert_eq!(links, [Goes::Address("https://example.com".to_owned()), Goes::Page(2)]);
    assert!(links_on(&bytes, 1).is_empty() && links_on(&bytes, 2).is_empty());
    let expected = [("Plan of the plant", 0), ("Page-1", 0), ("Second", 1), ("Third", 2)].map(|(t, n)| (t.to_owned(), n));
    assert_eq!(contents(&bytes), expected);
    let some = |v: &str| Some(v.to_owned());
    assert_eq!(metadata_of(&bytes), [some("T99"), some("S99"), some("k99"), some("A. Writer")]);
}

#[test]
fn the_contents_list_is_headed_by_the_files_name_when_no_name_is_given() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (_, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "all"}));
    assert_eq!(contents(&bytes).first().map(|(t, _)| t.clone()), Some("plan".to_owned()));
}

#[test]
fn without_document_properties_the_file_holds_none_of_them() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (_, bytes) = publish(&mut s, &dir, "a.pdf", all(json!({"pdf": {"properties": false}})));
    assert_eq!(metadata_of(&bytes), [None, None, None, None]);
}

#[test]
fn a_custom_range_counts_the_pages_that_print() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "custom", "from": 2, "to": 3}));
    assert_eq!(answer["pages"], json!([{"id": 2, "name": "Second"}, {"id": 3, "name": "Third"}]));
    assert_eq!(pages_of(&bytes), 2);
    assert_eq!(page(&bytes, 0).text(), "two");
    assert_eq!(page(&bytes, 1).text(), "three");
}

#[test]
fn a_hidden_page_is_not_published_and_a_link_to_a_page_left_out_is_counted() {
    let dir = Dir::new();
    let hidden = PageSpec::new(4, "Kept aside").sheet(&sheet(8.5, 11.0, &cell("UIVisibility", "1")));
    let mut s = open_drawing(&dir, vec![hidden]);
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "all"}));
    assert_eq!(pages_of(&bytes), 3, "{answer}");
    let (answer, bytes) = publish(&mut s, &dir, "b.pdf", json!({"scope": "custom", "from": 1, "to": 2}));
    assert_eq!((answer["links_written"].as_u64(), answer["links_left_out"].as_u64()), (Some(1), Some(1)), "{answer}");
    assert_eq!(links_on(&bytes, 0), [Goes::Address("https://example.com".to_owned())]);
}

#[test]
fn a_selection_is_one_page_of_the_pages_size_holding_the_shapes_chosen_alone() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "selection", "shapes": [1]}));
    assert_eq!(pages_of(&bytes), 1);
    assert_eq!(answer["pages"], json!([{"id": 1, "name": "Page-1"}]));
    assert_eq!(page(&bytes, 0).size, (612.0, 792.0));
    assert_eq!(page(&bytes, 0).text(), "one");
    assert!(!has_colour(&page(&bytes, 0), BAND), "no background page behind a selection");
}

#[test]
fn a_view_is_one_page_as_large_as_the_part_in_view() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let view = json!({"left": 2.0, "bottom": 7.0, "right": 6.0, "top": 9.0});
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "view", "page": 1, "view": view}));
    assert_eq!(pages_of(&bytes), 1, "{answer}");
    assert_eq!(page(&bytes, 0).size, (288.0, 144.0));
    assert!(page(&bytes, 0).text().contains("one"));
}

#[test]
fn without_the_background_the_band_is_gone_from_every_page() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (_, bytes) = publish(&mut s, &dir, "a.pdf", all(json!({"pdf": {"background": false}})));
    assert_eq!(pages_of(&bytes), 3);
    assert!(!has_colour(&page(&bytes, 0), BAND));
}

#[test]
fn color_as_black_draws_the_band_and_the_words_black() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (_, bytes) = publish(&mut s, &dir, "a.pdf", all(json!({"pdf": {"color_as_black": true}})));
    let seen = page(&bytes, 0);
    assert!(has_colour(&seen, [0, 0, 0, 255]) && !has_colour(&seen, BAND));
    assert!(seen.glyphs.iter().all(|g| g.rgba == [0, 0, 0, 255]));
}

#[test]
fn tags_write_a_structure_tree_and_without_them_there_is_none() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let tagged = |bytes: &[u8]| {
        let pdf = open(bytes);
        let catalog: Dict<'_> = pdf.xref().get(pdf.xref().root_id()).expect("a catalog");
        catalog.get::<Dict<'_>>(b"StructTreeRoot").is_some()
    };
    let (_, bytes) = publish(&mut s, &dir, "a.pdf", json!({"scope": "all"}));
    assert!(tagged(&bytes), "the dialog's first state has the tags ticked");
    let (_, bytes) = publish(&mut s, &dir, "b.pdf", all(json!({"pdf": {"tags": false}})));
    assert!(!tagged(&bytes));
}

#[test]
fn an_archive_and_a_file_of_minimum_size_say_so() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", all(json!({"pdf": {"archive": true, "tags": false, "minimum_size": true}})));
    assert_eq!(answer["archive"], "PDF/A-2b", "{answer}");
    assert!(String::from_utf8_lossy(&bytes).contains("pdfaid"), "the XMP names the format");
    let (answer, _) = publish(&mut s, &dir, "b.pdf", json!({"scope": "all"}));
    assert!(answer["archive"].is_null(), "{answer}");
}

#[test]
fn one_page_with_neither_scope_nor_options_is_as_before_but_by_print_layers() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    for (name, params) in [("a.pdf", json!({})), ("b.pdf", json!({"scope": "page"}))] {
        let (answer, bytes) = publish(&mut s, &dir, name, params);
        assert_eq!(answer["page"], json!({"id": 1, "name": "Page-1"}), "{answer}");
        assert_eq!(answer["width"].as_u64(), Some(612), "{answer}");
        assert_eq!(pages_of(&bytes), 1);
        assert!(contents(&bytes).is_empty() && links_on(&bytes, 0).is_empty(), "no contents list and no links, as before");
        let seen = page(&bytes, 0);
        assert!(has_colour(&seen, [255, 255, 255, 255]), "white paper");
        let words = seen.text();
        assert!(words.contains("hid") && !words.contains("off"), "{words}");
    }
}

#[test]
fn a_page_with_options_is_published_with_them() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    let (answer, bytes) = publish(&mut s, &dir, "a.pdf", json!({"page": 2, "pdf": {}}));
    assert_eq!(answer["pages"], json!([{"id": 2, "name": "Second"}]), "{answer}");
    assert_eq!(pages_of(&bytes), 1);
    assert_eq!(contents(&bytes).len(), 2, "the drawing's line and the page's");
}

#[test]
fn a_range_that_runs_backwards_or_past_the_pages_is_refused_in_words() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    for (from, to, said) in [(3, 2, "comes after the last"), (0, 2, "counted from 1"), (1, 4, "3 pages to print")] {
        let words = refused(&mut s, &dir, json!({"scope": "custom", "from": from, "to": to}));
        assert!(words.contains(said), "{from} to {to}: {words}");
    }
}

#[test]
fn a_parameter_of_another_scope_or_another_type_is_refused_in_words() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, Vec::new());
    for (params, word) in [
        (json!({"scope": "all", "from": 1, "to": 2}), "from"),
        (json!({"scope": "all", "page": 1}), "page"),
        (json!({"scope": "custom", "from": 1, "to": 2, "shapes": [1]}), "shapes"),
        (json!({"scope": "page", "view": {"left": 0.0, "bottom": 0.0, "right": 1.0, "top": 1.0}}), "view"),
        (json!({"view": {"left": 0.0, "bottom": 0.0, "right": 1.0, "top": 1.0}}), "view"),
        (json!({"scope": "content", "from": 1}), "from"),
        (json!({"to": 2, "path": dir.path("a.png")}), "to"),
        (json!({"scope": "custom", "from": 1}), "to"),
        (json!({"scope": "selection"}), "shapes"),
        (json!({"scope": "selection", "shapes": [99]}), "99"),
        (json!({"scope": "everything"}), "scope"),
        (json!({"scope": "content", "pdf": {"tags": true}}), "pdf"),
        (json!({"pdf": {"colour": true}}), "colour"),
        (json!({"pdf": {"tags": 1}}), "tags"),
        (json!({"pdf": true}), "pdf"),
        (json!({"pdf": {}, "path": dir.path("a.png")}), "pdf"),
        (json!({"scope": "all", "dpi": 100}), "dpi"),
        (json!({"scope": "all", "options": {}}), "options"),
    ] {
        let words = refused(&mut s, &dir, params.clone());
        assert!(words.contains(word), "{params}: {words}");
    }
}
