//! The texts of a drawing of another format as a VSDX file holds them: **each run of a text on a row of its own, numbered in the order of the text** (
//! of `docs/commands/file.md`). The program that opens such files gives row 0 to the first run, row 1 to the second and so on, whatever the marks say, and the readers of `.odg` and draw.io files make one row
//! for every run of one look. Every file here is made by hand.

use diacraft_doc::{Document, Owner, ShapeRef, TextPart};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::fixtures::{LetterLook, letter_looks, misnumbered_texts};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::drop_shape;
use crate::io::formats::drawiofile::drawio_save_labels::file_on;
use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, rect};
use crate::{blank_session, run};

/// The part of the first page.
const PAGE: &str = concat!("/vi", "sio/pages/page1.xml");

/// The marks of a text of three runs of letters.
const THREE_RUNS: [&str; 3] = [r#"<cp IX="0"/>"#, r#"<cp IX="1"/>"#, r#"<cp IX="2"/>"#];

/// Automatic styles: bold letters, small letters, a paragraph with a bullet's margin, and one at the right.
const STYLES: &str = concat!(
    r#"<style:style style:name="Bold" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#,
    r##"<style:style style:name="Small" style:family="text"><style:text-properties fo:font-size="8pt" fo:color="#336699"/></style:style>"##,
    r#"<style:style style:name="Deep" style:family="paragraph"><style:paragraph-properties fo:margin-left="1cm" fo:text-align="start"/></style:style>"#,
    r#"<style:style style:name="Right" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
);

/// Words, the bold ones between stars.
const BOLD_ON_THE_OUTSIDE: &str = "*One* two *three*";
const PLAIN_FIRST: &str = "One *two* three";
const FIVE_RUNS: &str = "*One* two *three* four *five*";

/// An `.odg` drawing of one box for each of `texts`, whose bold words stand between stars.
fn odg(texts: &[&str]) -> Vec<u8> {
    odg_of(&boxes(texts))
}

/// The boxes of [`odg`].
fn boxes(texts: &[&str]) -> String {
    (0u8..)
        .zip(texts)
        .map(|(at, text)| {
            let spans = text.split('*').enumerate().map(|(n, piece)| {
                if n % 2 == 1 { format!(r#"<text:span text:style-name="Bold">{piece}</text:span>"#) } else { piece.replace(' ', "<text:s/>") }
            });
            rect(&format!("box{at}"), (2.0, 2.0 + 3.0 * f64::from(at), 8.0, 2.0), &spans.collect::<String>())
        })
        .collect()
}

/// An `.odg` drawing that holds `shapes`.
fn odg_of(shapes: &str) -> Vec<u8> {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(STYLES);
    drawing.page(shapes).bytes()
}

/// A draw.io drawing of one box for each of `texts`, whose bold words stand between stars.
fn drawio(texts: &[&str]) -> Vec<u8> {
    let boxes: String = (0u32..)
        .zip(texts)
        .map(|(at, text)| {
            let html: String = text
                .split('*')
                .enumerate()
                .map(|(n, piece)| if n % 2 == 1 { format!("&lt;b&gt;{piece}&lt;/b&gt;") } else { piece.to_owned() })
                .collect();
            drawio_box(at, &html)
        })
        .collect();
    file_on(&boxes)
}

fn drawio_box(at: u32, html: &str) -> String {
    let y = 40 + 100 * at;
    format!(
        "<mxCell id=\"b{at}\" value=\"{html}\" style=\"whiteSpace=wrap;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"{y}\" width=\"200\" height=\"80\" as=\"geometry\"/></mxCell>"
    )
}

/// The drawing of `bytes`, a file with the ending `kind`, opened and saved as `out.vsdx` in `dir`.
fn saved_across(dir: &Dir, kind: &str, bytes: &[u8]) -> Session {
    let mut s = opened(&dir.write(&format!("in.{kind}"), bytes));
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("out.vsdx") }));
    assert_eq!(saved["checked"]["classes"], json!([]), "{kind}: the check after the save finds the file as the drawing: {saved}");
    s
}

fn read_back(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

/// The XML of each `Text` of the first page of the file, as it stands there.
fn texts_in(dir: &Dir, name: &str) -> Vec<String> {
    let page = String::from_utf8(Package::read(&dir.read(name), &Limits::default()).unwrap().part(PAGE).unwrap().to_vec()).unwrap();
    page.split("<Text>").skip(1).map(|rest| rest.split("</Text>").next().unwrap().to_owned()).collect()
}

/// The places of the shapes of the first page that hold words, in the order of the page.
fn with_words(doc: &Document) -> Vec<ShapeRef> {
    let page = doc.first_foreground_page().unwrap();
    let holds = |place: &u32| page.shapes.get(usize::try_from(*place).unwrap()).unwrap().text.is_some();
    (0..u32::try_from(page.shapes.len()).unwrap()).filter(holds).map(|place| ShapeRef { owner: Owner::Page(page.id), path: vec![place] }).collect()
}

/// The look of every character of the first page, shape by shape.
fn looks(doc: &Document) -> Vec<Vec<LetterLook>> {
    with_words(doc).iter().map(|at| letter_looks(doc, at)).collect()
}

/// The words of a look and whether each is bold, for a failure a person can read.
fn bold_words(looks: &[LetterLook]) -> String {
    let (mut out, mut bold) = (String::new(), false);
    for look in looks {
        let now = look.says["Character.Style"].parse::<f64>().unwrap() % 2.0 == 1.0;
        if now != bold {
            out.push('*');
            bold = now;
        }
        out.push(look.letter);
    }
    if bold { out + "*" } else { out }
}

/// Checks the file `out.vsdx` of `dir` against the drawing of `s`: its texts are numbered, and each character looks as it did.
fn check(s: &Session, dir: &Dir, what: &str) {
    let file = read_back(dir, "out.vsdx");
    assert_eq!(misnumbered_texts(&file), Vec::<String>::new(), "{what}: {:?}", texts_in(dir, "out.vsdx"));
    assert_eq!(looks(&file), looks(s.document().unwrap()), "{what}: a character looks otherwise");
}

/// The marks of the kind `cp` in `text`, as they stand there.
fn letter_marks(text: &str) -> Vec<&str> {
    text.split_inclusive("/>").filter_map(|piece| piece.find("<cp ").map(|at| &piece[at..])).collect()
}

// ------------------------------------------------------------------------------------------------------------------- the runs of a text

#[test]
fn each_run_of_an_odg_text_is_on_a_row_of_its_own_in_a_vsdx_file() {
    let dir = Dir::new();
    let s = saved_across(&dir, "odg", &odg(&[BOLD_ON_THE_OUTSIDE, PLAIN_FIRST]));
    for text in texts_in(&dir, "out.vsdx") {
        assert_eq!(letter_marks(&text), THREE_RUNS, "{text}");
        assert!(text.starts_with(THREE_RUNS[0]), "the first mark stands before the first word: {text}");
    }
    check(&s, &dir, "odg");
}

#[test]
fn each_run_of_a_drawio_text_is_on_a_row_of_its_own_in_a_vsdx_file() {
    let dir = Dir::new();
    let s = saved_across(&dir, "drawio", &drawio(&[BOLD_ON_THE_OUTSIDE, PLAIN_FIRST]));
    let texts = texts_in(&dir, "out.vsdx");
    assert_eq!(texts.len(), 2);
    for text in texts {
        assert_eq!(letter_marks(&text), THREE_RUNS, "{text}");
        assert!(text.starts_with(THREE_RUNS[0]), "the first mark stands before the first word: {text}");
    }
    check(&s, &dir, "drawio");
}

#[test]
fn a_plain_line_between_two_bullets_is_on_a_row_of_its_own_in_a_vsdx_file() {
    let list = |words: &str| format!(r#"<text:list text:style-name="L1"><text:list-item><text:p>{words}</text:p></text:list-item></text:list>"#);
    let lines = format!("</text:p>{}<text:p>plain</text:p>{}<text:p>", list("first"), list("second"));
    let levels = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/></text:list-level-style-bullet></text:list-style>"#;
    let mut drawing = Drawing::new();
    drawing.auto.push_str(levels);
    three_paragraphs("odg", &drawing.page(&rect("lines", (2.0, 2.0, 8.0, 4.0), &lines)).bytes());
}

/// (The reader of a draw.io file makes letters of its bullets, so a line there has a row by the side it stands at.)
#[test]
fn a_line_between_two_that_stand_at_another_side_is_on_a_row_of_its_own_in_a_vsdx_file() {
    let at_the_right = |words: &str| format!("&lt;div style=&quot;text-align:right&quot;&gt;{words}&lt;/div&gt;");
    let html = format!("{}&lt;div&gt;plain&lt;/div&gt;{}", at_the_right("first"), at_the_right("second"));
    three_paragraphs("drawio", &file_on(&drawio_box(0, &html)));
}

/// Checks the drawing of `bytes`, whose one text has three paragraphs, the first and the last of one format, once it is a VSDX file.
fn three_paragraphs(kind: &str, bytes: &[u8]) {
    let dir = Dir::new();
    let s = saved_across(&dir, kind, bytes);
    let text = texts_in(&dir, "out.vsdx").remove(0);
    for mark in [r#"<pp IX="0"/>"#, r#"<pp IX="1"/>"#, r#"<pp IX="2"/>"#] {
        assert_eq!(text.matches(mark).count(), 1, "{kind}: {text}");
    }
    check(&s, &dir, kind);
}

/// A file of another program whose first and last paragraph share their stops: the reader of no other format makes a second row of them. The shape is pasted into a drawing of no file.
#[test]
fn paragraphs_that_share_their_tab_stops_are_on_rows_of_their_own_in_a_vsdx_file() {
    let stops = |at: u32| format!(r#"<Cell N="Position0" V="{at}"/><Cell N="Alignment0" V="0"/><Cell N="Leader0" V="0"/>"#);
    let shape = format!(
        "<Shape ID=\"1\" Type=\"Shape\"><Cell N=\"PinX\" V=\"2\"/><Cell N=\"PinY\" V=\"2\"/><Cell N=\"Width\" V=\"3\"/><Cell N=\"Height\" V=\"2\"/><Section N=\"Tabs\"><Row IX=\"0\">{}</Row><Row IX=\"1\">{}</Row></Section><Text><tp IX=\"0\"/>a\tb\n<tp IX=\"1\"/>c\td\n<tp IX=\"0\"/>e\tf</Text></Shape>",
        stops(1),
        stops(2),
    );
    let dir = Dir::new();
    let mut from = opened(&dir.write("in.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape)).build()));
    run(&mut from, "edit.copy", json!({ "ids": [1] }));
    let mut into = blank_session();
    paste_from(&mut into, &fragment_of(&from));
    run(&mut into, "file.save_as", json!({ "path": dir.path("out.vsdx") }));
    let text = texts_in(&dir, "out.vsdx").remove(0);
    assert!(text.contains(r#"<tp IX="1"/>"#), "the paragraphs have stops of their own: {text}");
    check(&into, &dir, "stops");
}

// ------------------------------------------------------------------------------------------------------------------- saves one after another

/// The numbers of the shapes of the first page that hold words.
fn shape_ids(s: &Session) -> Vec<u32> {
    let doc = s.document().unwrap();
    let id = |at: &ShapeRef| doc.first_foreground_page().unwrap().shapes.get(usize::try_from(at.path[0]).unwrap()).unwrap().id;
    with_words(doc).iter().map(id).collect()
}

/// What each step of a chain of saves leaves: the letters that are bold in the window and in the file, and every other thing the file says of a character.
fn saved_now(s: &mut Session, dir: &Dir, what: &str) -> (String, Vec<u8>) {
    let saved = run(s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{what}: {saved}");
    check(s, dir, what);
    (bold_words(&looks(&read_back(dir, "out.vsdx"))[0]), dir.read("out.vsdx"))
}

/// Trap: the drawing in the window may keep numbers of its own after the save that numbered the file's.
#[test]
fn a_word_formatted_and_formatted_back_between_saves_keeps_the_look_of_every_character() {
    for (kind, bytes) in
        [("odg", odg(&[FIVE_RUNS, PLAIN_FIRST])), ("drawio", drawio(&[FIVE_RUNS, PLAIN_FIRST])), ("fodg", flat(&[FIVE_RUNS, PLAIN_FIRST]))]
    {
        let dir = Dir::new();
        let mut s = saved_across(&dir, kind, &bytes);
        check(&s, &dir, kind);
        let first = dir.read("out.vsdx");
        let (words, again) = saved_now(&mut s, &dir, "saved with no edit");
        assert_eq!(words, FIVE_RUNS, "{kind}");
        assert_eq!(again, first, "{kind}: a save with no edit writes the same bytes");

        let id = shape_ids(&s)[0];
        // "two", from the fifth character on.
        let format = |bold: bool| json!({ "ids": [id], "start": 4, "end": 7, "bold": bold });
        run(&mut s, "text.format", format(true));
        assert_eq!(saved_now(&mut s, &dir, "one word formatted").0, "*One* *two* *three* four *five*", "{kind}");
        run(&mut s, "text.format", format(false));
        assert_eq!(saved_now(&mut s, &dir, "formatted back").0, FIVE_RUNS, "{kind}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(saved_now(&mut s, &dir, "undone").0, "*One* *two* *three* four *five*", "{kind}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(saved_now(&mut s, &dir, "undone to the start").0, FIVE_RUNS, "{kind}");
    }
}

/// The drawing of [`odg`] as one flat document.
fn flat(texts: &[&str]) -> Vec<u8> {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(STYLES);
    drawing.page(&boxes(texts)).flat_bytes()
}

/// The drawing of an `.odg` saved as `.diacraft`, then as a VSDX file, then in a stencil.
#[test]
fn a_drawing_that_went_through_diacrafts_own_file_is_numbered_in_a_vsdx_file_and_in_a_stencil() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("in.odg", &odg(&[FIVE_RUNS])));
    run(&mut s, "file.save_as", json!({ "path": dir.path("own.diacraft") }));
    let mut own = opened(&dir.path("own.diacraft"));
    for name in ["out.vsdx", "out.vstx", "out.vssx"] {
        let saved: Value = run(&mut own, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(saved["checked"]["classes"], json!([]), "{name}: {saved}");
        let file = read_back(&dir, name);
        assert_eq!(misnumbered_texts(&file), Vec::<String>::new(), "{name}");
        assert_eq!(bold_words(&looks(&file)[0]), FIVE_RUNS, "{name}");
    }
}

/// A shape pasted from an `.odg` drawing into an opened VSDX file is new to that file.
#[test]
fn a_shape_brought_into_an_opened_vsdx_file_is_numbered_there() {
    let dir = Dir::new();
    let mut from = opened(&dir.write("in.odg", &odg(&[FIVE_RUNS])));
    let mut into = blank_session();
    run(&mut into, "file.save_as", json!({ "path": dir.path("out.vsdx") }));
    let ids = shape_ids(&from);
    run(&mut from, "edit.copy", json!({ "ids": ids }));
    paste_from(&mut into, &fragment_of(&from));
    let (words, _) = saved_now(&mut into, &dir, "pasted");
    assert_eq!(words, FIVE_RUNS);
}

/// A `.vdx` file may hold a row of letters or of paragraphs that says one cell: the reader makes no other of it, and the VSDX file states them all.
#[test]
fn a_row_of_a_vdx_file_that_says_one_cell_says_every_cell_in_a_vsdx_file() {
    let shape = "<Shape ID='5' Type='Shape'><XForm><PinX>4</PinX><PinY>4</PinY><Width>3</Width><Height>2</Height><LocPinX>1.5</LocPinX><LocPinY>1</LocPinY></XForm>\
        <Char IX='0'><Style>1</Style><Size>0.25</Size></Char><Char IX='1'><Color>#ff0000</Color></Char>\
        <Para IX='0'><HorzAlign>0</HorzAlign></Para><Para IX='1'><SpBefore>0.1</SpBefore></Para>\
        <Text><cp IX='0'/><pp IX='0'/>One <cp IX='1'/>two\n<pp IX='1'/>three</Text></Shape>";
    let page = format!("<Pages><Page ID='1' NameU='P' Name='P'><Shapes>{shape}</Shapes></Page></Pages>");
    let dir = Dir::new();
    let mut s = opened(&dir.write("in.vdx", document(&page).as_bytes()));
    assert_eq!(misnumbered_texts(s.document().unwrap()).len(), 2, "the second row of each kind says one cell");
    run(&mut s, "file.save_as", json!({ "path": dir.path("out.vsdx") }));
    check(&s, &dir, "vdx");
    let file = read_back(&dir, "out.vsdx");
    let look = looks(&file).remove(0);
    assert_eq!(look.iter().map(|letter| letter.letter).collect::<String>(), "One two\nthree");
    assert_eq!(bold_words(&look), "*One *two\nthree");
}

/// The text of a shape whose words nobody formatted has no mark but the ones its rows need.
#[test]
fn a_text_with_no_format_of_its_own_is_written_with_no_mark() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Plain" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("out.vsdx") }));
    let file = read_back(&dir, "out.vsdx");
    let at = file.find_shape(Owner::Page(1), id).unwrap();
    let shape = diacraft_doc::Resolver::new(&file).shape(&at).unwrap().clone();
    assert_eq!(misnumbered_texts(&file), Vec::<String>::new());
    if shape.sheet.sections.iter().all(|section| section.name.as_str() != "Character") {
        let marks = shape.text.as_deref().unwrap().parts.iter().filter(|part| matches!(part, TextPart::Cp(ix) if *ix > 0)).count();
        assert_eq!(marks, 0);
    }
}
