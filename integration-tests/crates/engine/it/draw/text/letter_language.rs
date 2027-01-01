//! **The language that DiaCraft gives the Japanese and Chinese letters it writes**.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Lookup, Owner, RowKey, TextPart};
use diacraft_engine::Session;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::Renderer;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::support::native_common::{Dir, PINNED, opened};
use crate::{run, snapshot};

/// The size of the type of the labels below, in inches: an ideograph is this wide.
const EM: f64 = 0.2;

/// Every character of those labels that is as wide as the type is high.
const WIDE: &str = "水温を測ります定器检查阀门记录가나다라마바";

/// A drawing whose `DocLangID` is `document` under a root style that says `root` (nothing where `root` is empty), with these shapes on page 1.
fn drawing(document: &str, root: &str, shapes: Vec<ShapeBuilder>) -> Session {
    let page = shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    let mut builder = DocBuilder::new().doc_cell("DocLangID", document);
    if !root.is_empty() {
        builder = builder.root(|r| r.row_cell("Character", None, RowKey::Ix(0), "LangID", root));
    }
    Session::with_test_document(builder.page(1, page).build()).unwrap()
}

/// Empty shapes 1 to `count`.
fn empty(count: u32) -> Vec<ShapeBuilder> {
    (1..=count).map(ShapeBuilder::new).collect()
}

/// The `LangID` that shape `id` of page 1 holds itself on `Character` row `row`.
fn own_language(s: &Session, id: u32, row: u32) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    match doc.shape(&at).unwrap().sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID")) {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()),
        _ => None,
    }
}

fn set(s: &mut Session, id: u32, text: &str) {
    run(s, "shape.set_text", json!({ "id": id, "text": text }));
}

/// Two runs, `Ventil ` on row 0 and `检查` on row 1 in bold, as a drawing of an older DiaCraft holds them.
fn two_runs(first: &str, second: &str) -> ShapeBuilder {
    let parts = vec![TextPart::Cp(0), TextPart::Chars(Arc::from(first)), TextPart::Cp(1), TextPart::Chars(Arc::from(second))];
    ShapeBuilder::new(1).text_parts(parts).row_cell("Character", None, RowKey::Ix(1), "Style", "1")
}

#[test]
fn a_text_written_whole_gets_the_language_of_its_letters() {
    let cases = [
        ("检查阀门", Some("zh-CN")),
        ("水温を測る", Some("ja-JP")),
        ("測定器", Some("zh-CN")),
        ("Pump 检查", Some("zh-CN")),
        ("Valve check", None),
        ("（Valve）", None),
        ("밸브 점검", None),
    ];
    let mut s = drawing("en-US", "en-US", empty(7));
    for ((text, wanted), id) in cases.into_iter().zip(1..) {
        let answer = run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
        assert_eq!(answer, json!({ "page": 1, "id": id }), "{text}");
        assert_eq!(own_language(&s, id, 0).as_deref(), wanted, "{text}");
    }
    let before = snapshot(&s);
    set(&mut s, 1, "检查阀门");
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps), "the same text a second time changes nothing");
}

#[test]
fn text_without_ideographs_or_kana_writes_no_cell_of_its_row() {
    let mut s = drawing("en-US", "en-US", empty(1));
    set(&mut s, 1, "Valve check");
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(1), 1).unwrap()).unwrap();
    assert!(shape.sheet.sections.is_empty(), "{:?}", shape.sheet.sections);
}

#[test]
fn one_undo_takes_the_text_and_its_language_away() {
    let mut s = drawing("en-US", "en-US", empty(1));
    set(&mut s, 1, "水温を測る");
    run(&mut s, "edit.undo", json!({}));
    let doc = s.document().unwrap();
    assert!(doc.shape(&doc.find_shape(Owner::Page(1), 1).unwrap()).unwrap().text.is_none());
    assert_eq!(own_language(&s, 1, 0), None);
}

#[test]
fn the_drawing_and_its_root_style_say_which_chinese_or_japanese_it_is() {
    for (document, root, text, wanted) in [
        ("zh-TW", "en-US", "檢查閥門", Some("zh-TW")),
        // Kana do not occur in Chinese: they stand before the drawing's language, and not before a style's.
        ("zh-CN", "en-US", "水温を測る", Some("ja-JP")),
        ("zh-CN", "", "水温を測る", Some("ja-JP")),
        ("zh-CN", "zh-CN", "水温を測る", None),
        // A run that reads as that language already, by the drawing alone or by its style, needs none.
        ("zh-CN", "", "检查阀门", None),
        ("ja-JP", "ja-JP", "測定器", None),
        ("ja-JP", "en-US", "測定器", Some("ja-JP")),
        ("de-DE", "de-DE", "检查", Some("zh-CN")),
    ] {
        let mut s = drawing(document, root, empty(1));
        set(&mut s, 1, text);
        assert_eq!(own_language(&s, 1, 0).as_deref(), wanted, "{document} {root} {text}");
    }
}

#[test]
fn a_language_that_the_shape_or_its_master_states_stays() {
    let own = ShapeBuilder::new(1).row_cell("Character", None, RowKey::Ix(0), "LangID", "de-DE");
    let mut s = drawing("en-US", "en-US", vec![own]);
    set(&mut s, 1, "检查");
    assert_eq!(own_language(&s, 1, 0).as_deref(), Some("de-DE"));

    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).row_cell("Character", None, RowKey::Ix(0), "LangID", "en-US"));
    let page = PageBuilder::new().shape(ShapeBuilder::new(1).master(1).master_shape(5));
    let doc = DocBuilder::new().doc_cell("DocLangID", "en-US").master(1, master).page(1, page).build();
    let mut s = Session::with_test_document(doc).unwrap();
    set(&mut s, 1, "检查");
    assert_eq!(own_language(&s, 1, 0), None);
}

#[test]
fn a_part_written_gives_a_language_only_to_its_own_runs_and_looks_for_kana_in_the_whole() {
    let mut s = drawing("de-DE", "de-DE", vec![two_runs("Ventil ", "检查")]);
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "再检查", "start": 7, "end": 9 }));
    assert_eq!((own_language(&s, 1, 0), own_language(&s, 1, 1).as_deref()), (None, Some("zh-CN")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((own_language(&s, 1, 0), own_language(&s, 1, 1)), (None, None));

    // A part written into the run of Latin letters leaves the other run as it is.
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "Pumpe", "start": 0, "end": 6 }));
    assert_eq!((own_language(&s, 1, 0), own_language(&s, 1, 1)), (None, None));

    // Both runs written: the kana of the one say Japanese of the other.
    let mut s = drawing("en-US", "en-US", vec![two_runs("a", "b")]);
    run(
        &mut s,
        "shape.set_text",
        json!({ "id": 1, "edits": [{ "start": 0, "end": 1, "text": "バルブ" }, { "start": 1, "end": 2, "text": "検査" }] }),
    );
    assert_eq!((own_language(&s, 1, 0).as_deref(), own_language(&s, 1, 1).as_deref()), (Some("ja-JP"), Some("ja-JP")));
}

#[test]
fn find_and_replace_gives_the_run_it_writes_a_language_in_the_same_step() {
    let mut s = drawing("de-DE", "de-DE", vec![two_runs("Ventil ", "检查")]);
    run(&mut s, "edit.replace", json!({ "what": "检查", "with": "再检查", "scope": "all" }));
    assert_eq!((own_language(&s, 1, 0), own_language(&s, 1, 1).as_deref()), (None, Some("zh-CN")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(own_language(&s, 1, 1), None);
}

/// One text of three runs, the middle one bold, from a drawing that states no language, saved as `name` in `dir`: the path and the answer of the save.
fn saved_as_vsdx(dir: &Dir, name: &str, first: &str, bold: &str, last: &str) -> (String, serde_json::Value) {
    let parts = vec![
        TextPart::Cp(0),
        TextPart::Chars(Arc::from(first)),
        TextPart::Cp(1),
        TextPart::Chars(Arc::from(bold)),
        TextPart::Cp(0),
        TextPart::Chars(Arc::from(last)),
    ];
    let shape = ShapeBuilder::new(1).text_parts(parts).row_cell("Character", None, RowKey::Ix(1), "Style", "1");
    let mut s = drawing("en-US", "en-US", vec![shape]);
    s.pin_clock(Some(PINNED));
    let path = dir.path(name);
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    (path, saved)
}

#[test]
fn a_save_as_vsdx_states_the_language_of_the_letters_in_the_rows_it_adds() {
    let dir = Dir::new();
    for (first, bold, last, wanted) in [("请先", "关闭", "进水泵", "zh-CN"), ("水温を", "測る", "です", "ja-JP"), ("Start ", "the", " pump", "en-US")]
    {
        let (path, saved) = saved_as_vsdx(&dir, "words.vsdx", first, bold, last);
        assert_eq!(saved["written"]["notes"].as_array().map_or(0, Vec::len), 0, "{saved}");
        let mut read = opened(&path);
        for row in [1, 2] {
            assert_eq!(own_language(&read, 1, row).as_deref(), Some(wanted), "{first} row {row}");
        }
        // The first row is added empty: it says the language of its letters where they are Japanese or Chinese, and nothing else.
        assert_eq!(own_language(&read, 1, 0).as_deref(), (wanted != "en-US").then_some(wanted), "{first} row 0");
        let bytes = std::fs::read(&path).unwrap();
        let again = dir.path("again.vsdx");
        run(&mut read, "file.save_as", json!({ "path": again }));
        assert_eq!(std::fs::read(&again).unwrap(), bytes, "{first}: saved a second time");
        std::fs::remove_file(&again).unwrap();
        std::fs::remove_file(&path).unwrap();
    }
}

/// Shape `id` as a reader makes a label that is bold and has a face of its own: the plain look on `Character` row 0, and the words on row 1.
fn bold_label(id: u32, text: &str) -> ShapeBuilder {
    let size = EM.to_string();
    let shape = ShapeBuilder::new(id).text_parts(vec![TextPart::Cp(1), TextPart::Chars(Arc::from(text))]);
    let block = [("Width", "2"), ("Height", "2"), ("TxtWidth", "0.840001"), ("TxtHeight", "4"), ("LeftMargin", "0"), ("RightMargin", "0")];
    let shape = block.into_iter().fold(shape, |shape, (name, value)| shape.cell(name, value));
    [0, 1]
        .into_iter()
        .fold(shape, |shape, row| {
            shape.row_cell("Character", None, RowKey::Ix(row), "Size", &size).row_cell("Character", None, RowKey::Ix(row), "Font", "Em")
        })
        .row_cell("Character", None, RowKey::Ix(1), "Style", "1")
}

/// The lines that shape `id` of page 1 shows, in a face in which an ideograph is as wide as the type is high and a Latin letter half of that.
fn lines(s: &Session, id: u32) -> Vec<String> {
    let mut db = FontDb::bundled();
    db.add_font_data(SynthFont::new("Em").ascii(500).chars(WIDE, 1000).build());
    let text = Renderer::with_fonts(db).shape_text(s.document().unwrap(), 1, id).unwrap();
    let chars: Vec<char> = text.runs.iter().flat_map(|run| run.text.chars()).collect();
    text.laid.lines.iter().map(|line| chars.get(line.chars.clone()).unwrap_or(&[]).iter().collect()).collect()
}

#[test]
fn a_bold_label_keeps_its_lines_through_a_save_as_vsdx() {
    // Japanese with kana and without, Chinese, Korean, which is given no language, and a label of Latin letters and ideographs.
    let labels = [
        ("ab 水温を測ります", "ja-JP"),
        ("ab 測定器測定器", "zh-CN"),
        ("ab 检查阀门记录", "zh-CN"),
        ("ab 가나다라마바", "en-US"),
        ("Pump 检查阀门记录", "zh-CN"),
    ];
    let shapes = labels.iter().zip(1..).map(|((text, _), id)| bold_label(id, text)).collect();
    let mut s = drawing("en-US", "en-US", shapes);
    s.pin_clock(Some(PINNED));
    let before: Vec<Vec<String>> = (1..=5).map(|id| lines(&s, id)).collect();
    let dir = Dir::new();
    let (path, again) = (dir.path("labels.vsdx"), dir.path("again.vsdx"));
    let saved = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["written"]["notes"].as_array().map_or(0, Vec::len), 0, "{saved}");
    let mut read = opened(&path);
    for (((text, wanted), id), was) in labels.into_iter().zip(1..).zip(&before) {
        assert_eq!(own_language(&read, id, 0).as_deref(), Some(wanted), "{text}");
        assert_eq!(&lines(&read, id), was, "{text}");
    }
    run(&mut read, "file.save_as", json!({ "path": again }));
    assert_eq!(std::fs::read(&again).unwrap(), std::fs::read(&path).unwrap(), "saved a second time");
    let twice = opened(&again);
    assert_eq!((1..=5).map(|id| lines(&twice, id)).collect::<Vec<_>>(), before);
}
