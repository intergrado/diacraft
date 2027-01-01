//! **The language of Japanese and Chinese letters in a drawing that came from an `.odg`**: what the file states for Asian letters
//! counts as what a style gives, a Korean text stays Korean, and the language is written so that LibreOffice and DiaCraft read it back.
//!
//! Every drawing here is made by code from the ODF 1.4 Part 3 vocabulary: the default style (§16.2) and the text properties (§16.29).

use diacraft_doc::{CellAddr, Lookup, Owner, RowKey, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::run;
use crate::stencil::store::stencil_open::box_cells;
use crate::support::native_common::Dir;
use crate::support::odg_build::{Drawing, part_of};

/// The most steps of reading the styles that one Find and Replace over one of the two drawings below may take: each has some 200 to 400 kept styles and 400 runs,
/// and lists made again for each row would take 80,000 and more.
const MOST_STEPS: u64 = 1_000;

/// The text properties of a run in bold alone.
const BOLD: &str = r#"fo:font-weight="bold""#;

/// The text properties of a default style whose Latin letters are English and whose Asian ones are `asian` (`zh-TW`), none where it is empty.
fn default_style(asian: &str) -> String {
    format!(
        r#"<style:default-style style:family="graphic"><style:text-properties fo:language="en" fo:country="US"{}/></style:default-style>"#,
        triplet(asian)
    )
}

/// The attributes of the Asian triplet for `tag`.
fn triplet(tag: &str) -> String {
    let Some((language, country)) = tag.split_once('-') else { return String::new() };
    format!(r#" style:language-asian="{language}" style:country-asian="{country}""#)
}

/// A rectangle with no words at `y` centimetres, of the graphic style `style`.
fn empty_box(style: &str, y: u32) -> String {
    format!(r#"<draw:rect draw:style-name="{style}" svg:x="1cm" svg:y="{y}cm" svg:width="8cm" svg:height="2cm"><text:p/></draw:rect>"#)
}

/// A drawing of one empty box whose default style states `asian`.
fn drawing(asian: &str) -> Vec<u8> {
    Drawing::new().common(&default_style(asian)).page(&empty_box("gr1", 1)).bytes()
}

/// The `LangID` of the run that the words of shape `id` start in.
fn language(s: &Session, id: u32) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let row = shape.text.iter().flat_map(|text| text.parts.iter()).find_map(|part| match part {
        TextPart::Cp(ix) => Some(Some(*ix)),
        TextPart::Chars(_) => Some(None),
        _ => None,
    });
    let row = row.flatten().unwrap_or(0);
    match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID")) {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()),
        _ => None,
    }
}

/// The only shape's id.
fn only_shape(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id
}

/// The drawing `bytes`, opened.
fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("in.odg", bytes) }));
    s
}

/// The drawing saved as `name` and opened again.
fn reopened(dir: &Dir, s: &mut Session, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    t
}

/// Writes `text` into the empty box of a drawing whose default style states `asian`, and expects `wanted` on the run, in the drawing and after it went
/// through `.odg`, `.vsdx`, and `.vsdx` back to `.odg`.
fn written(asian: &str, text: &str, wanted: &str) {
    let dir = Dir::new();
    let given = drawing(asian);
    let mut s = opened(&dir, &given);
    run(&mut s, "file.save_as", json!({ "path": dir.path("same.odg") }));
    let same = std::fs::read(dir.path("same.odg")).unwrap();
    for part in ["content.xml", "styles.xml"] {
        assert_eq!(part_of(&same, part), part_of(&given, part), "{asian}: {part} saved with no edit");
    }
    let id = only_shape(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
    assert_eq!(language(&s, id).as_deref(), Some(wanted), "{asian}: {text}");
    let odg = reopened(&dir, &mut s, "out.odg");
    assert_eq!(language(&odg, only_shape(&odg)).as_deref(), Some(wanted), "{asian}: {text} from .odg");
    let mut vsdx = reopened(&dir, &mut s, "out.vsdx");
    assert_eq!(language(&vsdx, only_shape(&vsdx)).as_deref(), Some(wanted), "{asian}: {text} from .vsdx");
    let back = reopened(&dir, &mut vsdx, "back.odg");
    assert_eq!(language(&back, only_shape(&back)).as_deref(), Some(wanted), "{asian}: {text} from .vsdx and .odg");
    let saved = std::fs::read(dir.path("out.odg")).unwrap();
    let content = part_of(&saved, "content.xml");
    if !wanted.ends_with("CN") {
        assert!(!content.contains(r#"country-asian="CN""#), "{asian}: {text}: {content}");
    }
    run(&mut s, "edit.undo", json!({}));
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    assert!(
        shape.text.iter().all(|text| !text.parts.iter().any(|part| matches!(part, TextPart::Chars(c) if !c.is_empty()))),
        "{asian}: {text}: undone"
    );
    assert_eq!(language(&s, id), None, "{asian}: {text}: undone");
}

#[test]
fn the_asian_language_of_the_default_style_counts_for_ideographs() {
    written("zh-TW", "繁體中文的測試句子", "zh-TW");
    written("ja-JP", "東京都庁会議室", "ja-JP");
    written("ko-KR", "漢字", "ko-KR");
    written("", "检查阀门", "zh-CN");
}

#[test]
fn kana_win_over_a_chinese_asian_language() {
    written("zh-TW", "水温を測る", "ja-JP");
}

#[test]
fn hangul_wins_over_a_chinese_asian_language() {
    written("zh-CN", "한국어 漢字", "ko-KR");
    written("", "한국어 漢字", "ko-KR");
    written("ko-KP", "한국어 漢字", "ko-KP");
}

#[test]
fn a_named_style_that_states_another_asian_language_comes_before_the_default() {
    let named = r#"<style:style style:name="Signs" style:family="graphic"><style:text-properties style:language-asian="ja" style:country-asian="JP"/></style:style>"#;
    let gr = r#"<style:style style:name="gr3" style:family="graphic" style:parent-style-name="Signs"/>"#;
    let mut made = Drawing::new().common(&format!("{}{named}", default_style("zh-TW"))).page(&empty_box("gr3", 1));
    made.auto.push_str(gr);
    let dir = Dir::new();
    let mut s = opened(&dir, &made.bytes());
    let id = only_shape(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "東京都庁会議室" }));
    assert_eq!(language(&s, id).as_deref(), Some("ja-JP"));
}

#[test]
fn a_range_and_a_replacement_take_the_asian_language_too() {
    let dir = Dir::new();
    let mut s = opened(&dir, &drawing("zh-TW"));
    let id = only_shape(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Valve" }));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "閥門", "start": 0, "end": 5 }));
    assert_eq!(language(&s, id).as_deref(), Some("zh-TW"), "a range");

    let mut s = opened(&dir, &drawing("zh-TW"));
    let id = only_shape(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Valve" }));
    run(&mut s, "edit.replace", json!({ "what": "Valve", "with": "閥門", "scope": "all", "in": ["text"] }));
    assert_eq!(language(&s, id).as_deref(), Some("zh-TW"), "find and replace");
}

#[test]
fn a_persons_own_japanese_on_a_mixed_run_comes_back() {
    let latin = r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:language="en" fo:country="US"/></style:style>"#;
    let both = r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:language="en" fo:country="US" style:language-asian="zh" style:country-asian="CN"/></style:style>"#;
    for t1 in [latin, both] {
        let shape = concat!(
            r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="8cm" svg:height="2cm">"#,
            "<text:p><text:span text:style-name=\"T1\">Status設定</text:span></text:p></draw:rect>"
        );
        let mut made = Drawing::new().common(&default_style("zh-CN")).page(shape);
        made.auto.push_str(t1);
        let dir = Dir::new();
        let mut s = opened(&dir, &made.bytes());
        let id = only_shape(&s);
        run(&mut s, "text.format", json!({ "ids": [id], "language": "ja-JP" }));
        assert_eq!(language(&s, id).as_deref(), Some("ja-JP"), "{t1}");
        let whole = reopened(&dir, &mut s, "whole.odg");
        assert_eq!(language(&whole, only_shape(&whole)).as_deref(), Some("ja-JP"), "{t1}: saved whole");

        let dir = Dir::new();
        let mut s = opened(&dir, &made.bytes());
        run(&mut s, "text.format", json!({ "ids": [id], "language": "ja-JP" }));
        run(&mut s, "file.save", json!({}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("in.odg") }));
        assert_eq!(language(&again, only_shape(&again)).as_deref(), Some("ja-JP"), "{t1}: saved into its file");
    }
}

#[test]
fn korean_keeps_korean_and_hangul_alone_stays_as_it_is() {
    let dir = Dir::new();
    let latin_korean =
        r#"<style:default-style style:family="graphic"><style:text-properties fo:language="ko" fo:country="KR"/></style:default-style>"#;
    let korean_style = Drawing::new().common(latin_korean).page(&empty_box("gr1", 1)).bytes();
    let korean_drawing = Drawing::new().common(&default_style("")).meta("<dc:language>ko-KR</dc:language>").page(&empty_box("gr1", 1)).bytes();
    for (bytes, text, wanted) in [(korean_style, "漢字", None), (korean_drawing, "漢字", Some("ko-KR")), (drawing("zh-CN"), "밸브 점검", None)]
    {
        let mut s = opened(&dir, &bytes);
        let id = only_shape(&s);
        run(&mut s, "shape.set_text", json!({ "id": id, "text": text }));
        assert_eq!(language(&s, id).as_deref(), wanted, "{text}");
    }
}

/// A run of `word` in the text style `style`.
fn span(style: &str, word: &str) -> String {
    format!(r#"<text:span text:style-name="{style}">{word}</text:span>"#)
}

/// The automatic text style `name` of the colour `colour`, which also says that its letters blink: the reader keeps such a style whole.
fn text_style(name: &str, colour: u32) -> String {
    format!(
        r##"<style:style style:name="{name}" style:family="text"><style:text-properties fo:color="#{colour:06x}" style:text-blinking="true"/></style:style>"##
    )
}

/// A drawing of the `page` and the automatic styles `auto` whose default style states `asian` for Asian letters and nothing for Latin ones, so that no run of
/// Latin letters is read with a language.
fn asian_alone(asian: &str, page: &str, auto: &str) -> Vec<u8> {
    let default = format!(r#"<style:default-style style:family="graphic"><style:text-properties{}/></style:default-style>"#, triplet(asian));
    let mut made = Drawing::new().common(&default).page(page);
    made.auto.push_str(auto);
    made.bytes()
}

/// A drawing of 200 boxes, each with a graphic style of its own that states Chinese of Taiwan for Asian letters, and two runs of `word`.
fn many_labels(word: &str) -> Vec<u8> {
    let words = [span("Red", word), span("Blue", word)].concat();
    let label = |n: u32| {
        format!(
            r#"<draw:rect draw:style-name="g{n}" svg:x="1cm" svg:y="{n}cm" svg:width="8cm" svg:height="0.8cm"><text:p>{words}</text:p></draw:rect>"#
        )
    };
    let style =
        |n: u32| format!(r#"<style:style style:name="g{n}" style:family="graphic"><style:text-properties{}/></style:style>"#, triplet("zh-TW"));
    let auto = (0..200).map(style).collect::<String>() + &text_style("Red", 0x00ff_0000) + &text_style("Blue", 0x0000_00ff);
    asian_alone("zh-CN", &(0..200).map(label).collect::<String>(), &auto)
}

/// A drawing of one box of 400 runs of `word`, each with a text style of its own.
fn many_runs(word: &str) -> Vec<u8> {
    let shape = format!(
        r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="20cm" svg:height="20cm"><text:p>{}</text:p></draw:rect>"#,
        (0..400).map(|n| span(&format!("T{n}"), word)).collect::<String>()
    );
    asian_alone("zh-TW", &shape, &(0..400).map(|n| text_style(&format!("T{n}"), n)).collect::<String>())
}

/// Writes ideographs over every `from` of the drawing with one Find and Replace: the kept styles are listed once for the command, and the runs of a text once for
/// its shape.
fn steps_stay(bytes: &[u8], from: &str) {
    let dir = Dir::new();
    let mut s = opened(&dir, bytes);
    diacraft_doc::work::reset();
    run(&mut s, "edit.replace", json!({ "what": from, "with": "閥", "scope": "all", "in": ["text"] }));
    let steps = diacraft_doc::work::asian_style_steps();
    let first = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    assert_eq!(language(&s, first).as_deref(), Some("zh-TW"));
    assert!(steps > 0 && steps <= MOST_STEPS, "Find and Replace took {steps} steps");
}

#[test]
fn the_styles_are_listed_once_for_a_command_however_many_labels_it_writes() {
    steps_stay(&many_labels("Valve"), "Valve");
}

#[test]
fn the_runs_of_a_text_are_listed_once_for_its_shape() {
    steps_stay(&many_runs("v"), "v");
}

/// The `LangID` on `Character` row `row` of the shape `id`, as the shape itself holds it.
fn row_language(s: &Session, id: u32, row: u32) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID")) {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()),
        _ => None,
    }
}

/// A drawing whose default style states English and `asian` for Asian letters, and one box of two runs: `Status ` and `ok` in the text style
/// `Run`, whose text properties are `properties`.
fn two_runs(asian: &str, properties: &str) -> Vec<u8> {
    let text = format!("Status {}", span("Run", "ok"));
    let shape = empty_box("gr1", 1).replace("<text:p/>", &format!("<text:p>{text}</text:p>"));
    let style = format!(r#"<style:style style:name="Run" style:family="text"><style:text-properties {properties}/></style:style>"#);
    let mut made = Drawing::new().common(&default_style(asian)).page(&shape);
    made.auto.push_str(&style);
    made.bytes()
}

/// Opens the two-run drawing and puts `typed` behind the last letter of `ok`.
fn typed_after(dir: &Dir, asian: &str, properties: &str, typed: &str) -> (Session, u32) {
    let mut s = opened(dir, &two_runs(asian, properties));
    let id = only_shape(&s);
    run(&mut s, "text.insert", json!({ "id": id, "text": typed }));
    (s, id)
}

#[test]
fn a_later_run_of_an_odg_text_gets_the_language_its_file_states() {
    let dir = Dir::new();
    let (mut s, id) = typed_after(&dir, "ja-JP", BOLD, "設定");
    assert_eq!(row_language(&s, id, 1).as_deref(), Some("ja-JP"));
    assert_eq!(row_language(&s, id, 0), None);
    let odg = reopened(&dir, &mut s, "typed.odg");
    assert_eq!(row_language(&odg, only_shape(&odg), 1).as_deref(), Some("ja-JP"), "opened from .odg");
    let vsdx = reopened(&dir, &mut s, "typed.vsdx");
    assert_eq!(row_language(&vsdx, only_shape(&vsdx), 1).as_deref(), Some("ja-JP"), "opened from .vsdx");
}

#[test]
fn a_later_run_without_an_asian_language_gets_chinese() {
    let dir = Dir::new();
    let (s, id) = typed_after(&dir, "", BOLD, "設定");
    assert_eq!(row_language(&s, id, 1).as_deref(), Some("zh-CN"));
    assert_eq!(row_language(&s, id, 0), None);
}

#[test]
fn kana_in_a_later_run_says_japanese_in_both_drawings() {
    for asian in ["ja-JP", ""] {
        let dir = Dir::new();
        let (s, id) = typed_after(&dir, asian, BOLD, "設定する");
        assert_eq!(row_language(&s, id, 1).as_deref(), Some("ja-JP"), "{asian:?}");
        assert_eq!(row_language(&s, id, 0), None, "{asian:?}");
    }
}

#[test]
fn a_later_run_made_italic_first_gets_the_same_language() {
    for (asian, wanted) in [("ja-JP", "ja-JP"), ("", "zh-CN")] {
        let dir = Dir::new();
        let mut s = opened(&dir, &two_runs(asian, BOLD));
        let id = only_shape(&s);
        run(&mut s, "text.format", json!({ "ids": [id], "start": 7, "end": 9, "italic": true }));
        run(&mut s, "text.insert", json!({ "id": id, "text": "設定" }));
        assert_eq!(row_language(&s, id, 1).as_deref(), Some(wanted), "{asian:?}");
        assert_eq!(row_language(&s, id, 0), None, "{asian:?}");
    }
}

#[test]
fn a_later_run_whose_own_style_states_german_keeps_it() {
    let dir = Dir::new();
    let (s, id) = typed_after(&dir, "ja-JP", r#"fo:font-weight="bold" fo:language="de" fo:country="DE""#, "設定");
    assert_eq!(row_language(&s, id, 1).as_deref(), Some("de-DE"));
    assert_eq!(row_language(&s, id, 0), None);
}

#[test]
fn a_later_run_of_a_vsdx_keeps_the_language_its_program_stated() {
    let style = r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="EnableFillProps" V="1"/><Cell N="EnableLineProps" V="1"/><Cell N="EnableTextProps" V="1"/><Section N="Character"><Row IX="0"><Cell N="LangID" V="en-US"/></Row></Section></StyleSheet>"#;
    let rows = r#"<Row IX="0"><Cell N="LangID" V="en-US"/><Cell N="Size" V="0.2"/></Row><Row IX="1"><Cell N="LangID" V="en-US"/><Cell N="Style" V="1"/><Cell N="Size" V="0.2"/></Row>"#;
    let text = r#"<cp IX="0"/>Status <cp IX="1"/>ok"#;
    let cells = format!(r##"{}<Cell N="FillPattern" V="1"/><Section N="Character">{rows}</Section><Text>{text}</Text>"##, box_cells(2.0, 1.0));
    let shape = shape_with(1, r#" Type="Shape""#, &cells);
    let page_sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    let bytes = VsdxBuilder::new().styles(style).page(PageSpec::new(1, "Page-1").sheet(page_sheet).shapes(&shape)).build();
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("in.vsdx", &bytes) }));
    let id = only_shape(&s);
    run(&mut s, "text.insert", json!({ "id": id, "text": "設定" }));
    assert_eq!(row_language(&s, id, 1).as_deref(), Some("en-US"));
}
