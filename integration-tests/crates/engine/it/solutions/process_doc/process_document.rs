//! The three commands of the process document: the file they write, the choices a drawing keeps and what a program reads of the drawing before it asks for one.

use diacraft_engine::Session;
use diacraft_engine::file_access::{self, AutomationRoots};
use serde_json::{Value, json};

use crate::solutions::process_graph::{approval, drop_at, join};
use crate::support::native_common::Dir;
use crate::{run, snapshot};

/// The names of the six elements of the approval, in the order they flow.
pub(super) const STEPS: [&str; 6] = ["Start", "Enter", "OK?", "Pay", "End", "Rejected"];

/// The page without pools, so that no lane says which element stands where.
pub(super) fn flat() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let steps = [("start-event", "Start"), ("task", "Enter"), ("gateway", "OK?"), ("task", "Pay"), ("end-event", "End"), ("end-event", "Rejected")];
    let mut x = 0.0;
    let ids = steps.map(|(master, name)| {
        x += 1.5;
        drop_at(&mut s, master, name, x, 5.0)
    });
    for (name, from, to) in [("", 0, 1), ("", 1, 2), ("Yes", 2, 3), ("No", 2, 5), ("", 3, 4)] {
        join(&mut s, "sequence-flow", name, ids[from], ids[to]);
    }
    s
}

pub(super) fn written(s: &mut Session, dir: &Dir, file: &str, more: Value) -> (Value, Vec<u8>) {
    let mut params = json!({"path": dir.path(file)});
    if let (Some(map), Value::Object(more)) = (params.as_object_mut(), more) {
        map.extend(more);
    }
    let answer = run(s, "process.document", params);
    (answer, dir.read(file))
}

pub(super) fn page(s: &mut Session, dir: &Dir, file: &str, more: Value) -> String {
    String::from_utf8(written(s, dir, file, more).1).unwrap()
}

/// The text of the web page between its tags, one line each.
fn headings(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    for part in html.split("<h").skip(1) {
        let Some((level, rest)) = part.split_once('>') else { continue };
        let level = level.chars().next().and_then(|c| c.to_digit(10));
        if level.is_some_and(|level| level >= 2) {
            found.push(rest.split("</h").next().unwrap_or_default().to_owned());
        }
    }
    found
}

/// The names of the steps among the headings of a web page, in the order they stand.
fn told_steps(html: &str) -> Vec<String> {
    headings(html).iter().filter_map(|heading| STEPS.iter().find(|step| heading.ends_with(**step)).map(|step| (*step).to_owned())).collect()
}

/// The text a PDF shows, page after page.
fn pdf_text(bytes: &[u8]) -> String {
    readback::Words::of(bytes).text()
}

/// Reading a PDF back by its own reader, which knows nothing of the writer.
pub(crate) mod readback {
    use std::sync::Arc;

    use craft_pdf::interpret::font::Glyph;
    use craft_pdf::interpret::{
        BlendMode, ClipPath, Context, Device, GlyphDrawMode, Image, InterpreterCache, InterpreterSettings, Paint, PathDrawMode, SoftMask,
        TransformExt,
    };
    use craft_pdf::syntax::Pdf;
    use craft_pdf::syntax::object::{Array, Dict, MaybeRef, Name, ObjRef, Object, ObjectIdentifier, String as PdfString};
    use kurbo::{Affine, BezPath, Rect};

    /// The words of each page of a PDF, and the width and height of the widest one.
    #[derive(Default)]
    pub(crate) struct Words {
        pages: Vec<String>,
        pub(super) widest: (f64, f64),
    }

    /// What collects the glyphs of a page.
    #[derive(Default)]
    struct Taken(String);

    impl<'a> Device<'a> for Taken {
        fn set_soft_mask(&mut self, _: Option<SoftMask<'a>>) {}
        fn set_blend_mode(&mut self, _: BlendMode) {}
        fn draw_path(&mut self, _: &BezPath, _: Affine, _: &Paint<'a>, _: &PathDrawMode) {}
        fn push_clip_path(&mut self, _: &ClipPath) {}
        fn push_transparency_group(&mut self, _: f32, _: Option<SoftMask<'a>>, _: BlendMode) {}
        fn draw_glyph(&mut self, glyph: &Glyph<'_>, _: Affine, _: Affine, _: &Paint<'a>, mode: &GlyphDrawMode) {
            if !matches!(mode, GlyphDrawMode::Fill) {
                return;
            }
            match glyph.as_unicode() {
                Some(craft_pdf::interpret::hayro_cmap::BfString::Char(c)) => self.0.push(c),
                Some(craft_pdf::interpret::hayro_cmap::BfString::String(s)) => self.0.push_str(&s),
                None => {}
            }
        }
        fn draw_image(&mut self, _: Image<'a, '_>, _: Affine) {}
        fn pop_clip_path(&mut self) {}
        fn pop_transparency_group(&mut self) {}
    }

    impl Words {
        pub(crate) fn of(bytes: &[u8]) -> Words {
            let pdf = craft_pdf::open(Arc::new(bytes.to_vec()), None).expect("the PDF opens");
            let mut words = Words::default();
            for page in pdf.pages().iter() {
                let (w, h) = page.render_dimensions();
                let cache = InterpreterCache::new();
                let mut context = Context::new(
                    page.initial_transform(true).to_kurbo(),
                    Rect::new(0.0, 0.0, f64::from(w), f64::from(h)),
                    &cache,
                    page.xref(),
                    InterpreterSettings::default(),
                );
                let mut taken = Taken::default();
                craft_pdf::interpret::interpret_page(page, &mut context, &mut taken);
                words.pages.push(taken.0);
                if f64::from(w) > words.widest.0 {
                    words.widest = (f64::from(w), f64::from(h));
                }
            }
            words
        }

        pub(crate) fn text(&self) -> String {
            self.pages.join("\n")
        }
    }

    /// What a sheet of a PDF links: its width and, for each link annotation, what it says and how wide it is, all in points.
    pub(crate) struct Linked {
        pub(crate) width: f32,
        pub(crate) links: Vec<(String, f32)>,
    }

    /// The link annotations of each page.
    pub(crate) fn links(bytes: &[u8]) -> Vec<Linked> {
        let pdf = craft_pdf::open(Arc::new(bytes.to_vec()), None).expect("the PDF opens");
        let widths: Vec<f32> = pdf.pages().iter().map(|page| page.render_dimensions().0).collect();
        let root = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id()).expect("a catalog");
        let mut pages = Vec::new();
        walk(&pdf, root.get_ref("Pages").expect("a page tree"), &mut pages);
        pages.into_iter().zip(widths).map(|(page, width)| Linked { width, links: links_of(&pdf, page) }).collect()
    }

    fn object(pdf: &Pdf, at: ObjRef) -> Dict<'_> {
        pdf.xref().get::<Dict<'_>>(ObjectIdentifier::from(at)).expect("an object")
    }

    fn walk(pdf: &Pdf, at: ObjRef, pages: &mut Vec<ObjRef>) {
        let node = object(pdf, at);
        match node.get::<Array<'_>>("Kids") {
            Some(kids) => kids.raw_iter().filter_map(|kid| kid.as_obj_ref()).for_each(|kid| walk(pdf, kid, pages)),
            None => pages.push(at),
        }
    }

    fn links_of(pdf: &Pdf, page: ObjRef) -> Vec<(String, f32)> {
        let page = object(pdf, page);
        let mut links = Vec::new();
        let Some(annotations) = page.get::<Array<'_>>("Annots") else { return links };
        for entry in annotations.raw_iter() {
            let annotation = match entry {
                MaybeRef::Ref(at) => object(pdf, at),
                MaybeRef::NotRef(Object::Dict(dict)) => dict,
                MaybeRef::NotRef(_) => continue,
            };
            if annotation.get::<Name<'_>>("Subtype").is_none_or(|kind| kind.as_ref() != b"Link") {
                continue;
            }
            let numbers: Vec<f32> = annotation.get::<Array<'_>>("Rect").expect("a box").iter::<f32>().take(4).collect();
            let words = annotation.get::<PdfString>("Contents").map(|words| text_string(words.as_bytes())).unwrap_or_default();
            links.push((words, numbers[2] - numbers[0]));
        }
        links
    }

    /// The text of a string of a PDF: UTF-16 after its mark, else one character a byte.
    fn text_string(bytes: &[u8]) -> String {
        match bytes.strip_prefix(&[0xFE, 0xFF]) {
            Some(utf16) => String::from_utf16_lossy(&utf16.as_chunks::<2>().0.iter().map(|pair| u16::from_be_bytes(*pair)).collect::<Vec<_>>()),
            None => bytes.iter().copied().map(char::from).collect(),
        }
    }
}

/// The places of `wanted` in `text`, each found after the one before it.
fn in_order(text: &str, wanted: &[&str]) -> bool {
    let mut from = 0;
    wanted.iter().all(|word| match text[from..].find(word) {
        Some(at) => {
            from += at + word.len();
            true
        }
        None => false,
    })
}

/// As a web page: the headings in order, a list of contents, one picture, a link from a shape to its section, and nothing that runs.
#[test]
fn the_web_page_tells_the_approval_in_the_order_it_flows_with_links_from_its_shapes() {
    let (mut s, _) = approval();
    let dir = Dir::new();
    let (answer, bytes) = written(&mut s, &dir, "approval.html", json!({}));
    let html = String::from_utf8(bytes).unwrap();
    assert_eq!(told_steps(&html), STEPS);
    assert!(html.contains("<nav>"), "a table of contents");
    assert_eq!(html.matches("<svg").count(), 1, "one picture");
    assert!(!html.contains("<script"));
    let pay =
        run(&mut s, "bpmn.graph", json!({"page": 1}))["elements"].as_array().unwrap().iter().find(|e| e["name"] == "Pay").unwrap()["shape"].clone();
    let anchor = format!("element-1-{pay}");
    assert!(html.contains(&format!("id=\"{anchor}\"")), "a section of Pay");
    let picture = &html[html.find("<svg").unwrap()..html.find("</svg>").unwrap()];
    assert!(picture.contains(&format!("#{anchor}")), "a link from the shape to its section");
    assert_eq!(answer["format"], "html");
    assert_eq!(answer["path"], dir.path("approval.html"));
    assert_eq!(answer["bytes"].as_u64().unwrap(), u64::try_from(html.len()).unwrap());
    assert_eq!(answer["elements"], 6);
    assert_eq!(answer["resources"], 0);
    assert_eq!(answer["sheets"], Value::Null);
    assert_eq!(answer["links_dropped"], 0);
    assert_eq!(answer["documentation_plain"], 0);
    assert_eq!(answer["pages"][0]["id"], 1);
    assert_eq!(answer["pages"][0]["elements"], 6);
    assert!(answer["skipped"].is_array());
}

/// As a PDF: the same words in the same order, on sheets of which the diagram's is landscape.
#[test]
fn the_pdf_holds_the_same_words_in_the_same_order_and_a_landscape_sheet() {
    let (mut s, _) = approval();
    let dir = Dir::new();
    let (answer, bytes) = written(&mut s, &dir, "approval.pdf", json!({}));
    let words = pdf_text(&bytes);
    assert!(in_order(&words, &STEPS), "{words}");
    assert!(in_order(&words, &["1.1.1", "1.1.2", "1.1.3", "1.1.4", "1.1.5", "1.1.6"]), "{words}");
    assert!(readback::Words::of(&bytes).widest.0 > readback::Words::of(&bytes).widest.1, "a landscape sheet");
    assert_eq!(answer["format"], "pdf");
    assert!(answer["sheets"].as_u64().unwrap() >= 2);
    let (_, portrait) = written(&mut s, &dir, "portrait.pdf", json!({"landscape": false}));
    assert!(readback::Words::of(&portrait).widest.0 < readback::Words::of(&portrait).widest.1, "every sheet upright");
}

/// As a PDF: each step of the diagram links to its section, and the pool links from its name alone, so that a click elsewhere in the pool does not.
#[test]
fn the_pdf_links_each_step_of_the_diagram_to_its_section_and_the_pool_from_its_name() {
    let (mut s, [pool, ..]) = approval();
    run(&mut s, "shape.set_text", json!({"id": pool, "text": "Orders"}));
    let dir = Dir::new();
    let (answer, bytes) = written(&mut s, &dir, "linked.pdf", json!({}));
    assert_eq!(answer["links_dropped"], 0);
    let sheets = readback::links(&bytes);
    let has = |sheet: &readback::Linked, words: &str| sheet.links.iter().any(|(said, _)| said == words);
    let picture = sheets.iter().find(|sheet| STEPS.iter().all(|step| has(sheet, step))).expect("the diagram's sheet has a link for each step");
    assert!(has(picture, "Orders"), "and one for the pool's name");
    for (words, width) in &picture.links {
        assert!(*width < picture.width / 3.0, "{words} is a link of {width} points on a sheet of {} points", picture.width);
    }
}

/// Nothing new to undo, the drawing not marked changed, equal bytes from two runs.
#[test]
fn writing_the_file_changes_nothing_in_the_drawing_and_gives_the_same_bytes_twice() {
    let (mut s, _) = approval();
    let dir = Dir::new();
    let before = snapshot(&s);
    let dirty = s.is_dirty();
    for file in ["a.html", "a.pdf"] {
        let (_, first) = written(&mut s, &dir, file, json!({}));
        let (_, second) = written(&mut s, &dir, file, json!({}));
        assert_eq!(first, second, "{file}");
    }
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
    assert_eq!(after.revision, before.revision);
    assert_eq!(s.is_dirty(), dirty);
}

/// The ending of the path says the type, in any letter case; another is refused before anything is read, with nothing written, and so is the drawing's own file.
#[test]
fn another_type_and_the_drawings_own_file_are_refused_in_words_with_nothing_written() {
    let mut s = flat();
    let dir = Dir::new();
    for bad in ["a.doc", "a.txt", "a", "a.html.txt", "a.xlsx"] {
        let err = s.execute("process.document", &json!({"path": dir.path(bad)})).unwrap_err().to_string();
        assert!(err.contains(".html, .htm, .pdf or .docx"), "{bad}: {err}");
    }
    assert!(dir.files().is_empty());
    for good in ["a.HTM", "b.Html", "c.PDF"] {
        let (answer, _) = written(&mut s, &dir, good, json!({}));
        assert_eq!(answer["elements"], 6, "{good}");
    }
    let own = dir.path("plan.diacraft");
    run(&mut s, "file.save_as", json!({"path": own}));
    let bytes = std::fs::read(&own).unwrap();
    #[cfg(unix)]
    {
        let link = dir.path("link.pdf");
        std::os::unix::fs::symlink(&own, &link).unwrap();
        let err = s.execute("process.document", &json!({"path": link})).unwrap_err().to_string();
        assert!(err.contains(".html, .htm, .pdf or .docx") || err.contains("own file"), "{err}");
    }
    assert_eq!(std::fs::read(&own).unwrap(), bytes);
    let err = s.execute("process.document", &json!({"path": own})).unwrap_err().to_string();
    assert!(err.contains(".html, .htm, .pdf or .docx"), "{err}");
    let err = s.execute("process.document", &json!({"path": dir.path("no/such/a.html")})).unwrap_err().to_string();
    assert!(err.contains("could not be saved"), "{err}");
}

/// One undo step, none when nothing differs, and a call without choices gives the bytes of a call with them.
#[test]
fn the_choices_are_kept_in_the_drawing_in_one_step_and_a_later_call_repeats_them() {
    let mut s = flat();
    let dir = Dir::new();
    let flow = page(&mut s, &dir, "flow.html", json!({}));
    let by_name = page(&mut s, &dir, "name.html", json!({"order": "name"}));
    let steps = |s: &Session| snapshot(s).undo_steps;
    let at = steps(&s);
    let answer = run(&mut s, "process.document_set", json!({"order": "name"}));
    assert_eq!(answer["changed"], true);
    assert_eq!(steps(&s), at + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Process Document Options"));
    let again = run(&mut s, "process.document_set", json!({"order": "name"}));
    assert_eq!(again["changed"], false);
    assert_eq!(steps(&s), at + 1);
    assert_eq!(page(&mut s, &dir, "kept.html", json!({})), by_name);
    assert_eq!(told_steps(&by_name), ["End", "Enter", "OK?", "Pay", "Rejected", "Start"]);
    assert_eq!(page(&mut s, &dir, "given.html", json!({"order": "flow"})), flow);
    assert_eq!(page(&mut s, &dir, "aside.html", json!({"saved": false})), flow);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(page(&mut s, &dir, "undone.html", json!({})), flow);
}

/// `null` puts a choice back to its default.
#[test]
fn a_null_choice_puts_the_default_back() {
    let mut s = flat();
    run(&mut s, "process.document_set", json!({"order": "name", "contents": false}));
    run(&mut s, "process.document_set", json!({"order": null}));
    let told = run(&mut s, "process.document_options", json!({}));
    assert_eq!(told["saved"], json!({"contents": false}));
    assert_eq!(told["options"]["order"], "flow");
    assert_eq!(told["options"]["contents"], false);
}

/// The choices are kept by every format the program saves.
#[test]
fn the_kept_choices_stay_through_a_save_and_an_open_in_each_format() {
    let dir = Dir::new();
    for name in ["kept.vsdx", "kept.odg", "kept.diacraft"] {
        let mut s = flat();
        run(&mut s, "process.document_set", json!({"order": "name", "title": "Orders", "paper": "a4"}));
        let before = run(&mut s, "process.document_options", json!({}))["saved"].clone();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path": path}));
        assert_eq!(run(&mut opened, "process.document_options", json!({}))["saved"], before, "{name}");
    }
}

/// What a program reads first: the choices a call without any would use, those kept, the defaults, the pages and the words.
#[test]
fn the_options_answer_the_choices_the_pages_and_the_words() {
    let mut s = flat();
    run(&mut s, "page.add", json!({"name": "Notes"}));
    let told = run(&mut s, "process.document_options", json!({}));
    assert_eq!(told["saved"], json!({}));
    assert_eq!(told["options"]["order"], "flow");
    assert_eq!(told["options"]["pages"], json!([1]), "only the page with a BPMN element");
    assert_eq!(told["options"]["kinds"], json!(["activities", "gateways", "events", "data"]));
    assert_eq!(told["defaults"]["pages"], json!([1]));
    assert_eq!(told["pages"].as_array().unwrap().len(), 2);
    assert_eq!(told["pages"][0]["bpmn"], true);
    assert_eq!(told["pages"][0]["elements"], 6);
    assert_eq!(told["pages"][1]["name"], "Notes");
    assert_eq!(told["pages"][1]["bpmn"], false);
    assert_eq!(told["pages"][1]["elements"], 0);
    assert_eq!(told["words"]["contents"], "Contents");
}

/// For the two file types: without annotations the note is neither told nor drawn.
#[test]
fn without_annotations_the_note_is_in_neither_file() {
    let mut s = flat();
    let enter = run(&mut s, "bpmn.graph", json!({"page": 1}))["elements"].as_array().unwrap().iter().find(|e| e["name"] == "Enter").unwrap()["shape"]
        .as_u64()
        .unwrap();
    let note = drop_at(&mut s, "text-annotation", "Zebra note", 3.0, 8.0);
    join(&mut s, "association", "", note, enter);
    let dir = Dir::new();
    assert!(page(&mut s, &dir, "with.html", json!({})).contains("Zebra note"));
    assert!(!page(&mut s, &dir, "without.html", json!({"annotations": false})).contains("Zebra note"));
    let (_, with) = written(&mut s, &dir, "with.pdf", json!({}));
    assert!(pdf_text(&with).contains("Zebra note"));
    let (_, without) = written(&mut s, &dir, "without.pdf", json!({"annotations": false}));
    assert!(!pdf_text(&without).contains("Zebra note"));
}

/// As a task's documentation: a list and a table are a list and a table, and markup is no markup of the page.
#[test]
fn a_documentation_shows_its_list_and_table_and_gives_no_markup_of_its_text() {
    let mut s = flat();
    let pay =
        run(&mut s, "bpmn.graph", json!({"page": 1}))["elements"].as_array().unwrap().iter().find(|e| e["name"] == "Pay").unwrap()["shape"].clone();
    let text = "- first\n- second\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n<img src=x onerror=alert(1)> <b>bold</b>";
    run(&mut s, "shapedata.set", json!({"id": pay, "row": "BpmnDocumentation", "value": text}));
    let dir = Dir::new();
    let html = page(&mut s, &dir, "a.html", json!({}));
    assert!(html.contains("<li>"), "a list");
    assert!(html.contains("<table"), "a table");
    assert!(!html.contains("<img src=x"), "no markup of the text");
    assert!(html.contains("&lt;img src=x"), "the text is shown");
}

/// A report in another language takes its words by key, and a key that is not known is refused in words.
#[test]
fn the_words_of_the_report_can_be_given_and_an_unknown_one_is_refused() {
    let mut s = flat();
    let dir = Dir::new();
    let html = page(&mut s, &dir, "de.html", json!({"words": {"contents": "Inhalt"}}));
    assert!(html.contains("<h2>Inhalt</h2>"), "a German heading of the contents");
    assert!(!html.contains("<h2>Contents</h2>"));
    for (words, said) in [(json!({"contens": "Inhalt"}), "no word \"contens\""), (json!([1]), "an object of texts by key")] {
        let err = s.execute("process.document", &json!({"path": dir.path("x.html"), "words": words})).unwrap_err().to_string();
        assert!(err.contains(said), "{err}");
    }
    assert!(!dir.files().contains(&"x.html".to_owned()));
}

/// Choices that are not as they are named are refused, and nothing is written.
#[test]
fn a_bad_choice_is_refused_in_words_and_nothing_is_written() {
    let mut s = flat();
    let before = snapshot(&s).document;
    let dir = Dir::new();
    let path = dir.path("a.html");
    let long = "x".repeat(501);
    for (params, words) in [
        (json!({"path": path, "title": long}), "\"title\" takes a text of at most 500 characters"),
        (json!({"path": path, "pages": [99]}), "\"pages\" takes"),
        (json!({"path": path, "pages": "some"}), "\"pages\" takes"),
        (json!({"path": path, "order": "size"}), "\"order\" takes"),
        (json!({"path": path, "paper": "a3"}), "\"paper\" takes"),
        (json!({"path": path, "kinds": ["shapes"]}), "\"kinds\" takes"),
        (json!({"path": path, "landscape": 1}), "\"landscape\" takes true or false"),
        (json!({"path": path, "saved": 1}), "`saved` must be true or false"),
        (json!({}), "missing `path`"),
    ] {
        let err = s.execute("process.document", &params).unwrap_err().to_string();
        assert!(err.contains(words), "{params}: {err}");
    }
    let err = s.execute("process.document_set", &json!({"order": "size"})).unwrap_err().to_string();
    assert!(err.contains("\"order\" takes"), "{err}");
    assert!(dir.files().is_empty());
    assert_eq!(snapshot(&s).document, before);
}

/// The automation roots: the file is written only inside a folder granted for writing.
#[test]
fn a_process_document_is_written_only_inside_a_write_root() {
    let granted = Dir::new();
    let away = Dir::new();
    let roots = AutomationRoots::new(&[], &[std::path::Path::new(&granted.path(""))]).unwrap();
    let mut s = flat();
    let outside = away.path("a.html");
    let err = file_access::confine_automation(roots.as_ref(), || s.execute("process.document", &json!({"path": outside}))).unwrap_err().to_string();
    assert!(err.contains("automation path rejected"), "{err}");
    assert!(away.files().is_empty());
    let inside = granted.path("a.html");
    let ok = file_access::confine_automation(roots.as_ref(), || s.execute("process.document", &json!({"path": inside}))).unwrap();
    assert_eq!(ok["elements"], 6);
    assert!(std::path::Path::new(&inside).exists());
}

/// A drawing with no BPMN shape still gives a report: an empty one too.
#[test]
fn an_empty_drawing_gives_a_report_and_no_refusal() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let dir = Dir::new();
    let (answer, _) = written(&mut s, &dir, "a.pdf", json!({}));
    assert_eq!(answer["elements"], 0);
    assert_eq!(answer["pages"].as_array().unwrap().len(), 1);
}
