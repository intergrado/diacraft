//! Each run of a text is written on a row of its own, numbered in the order of the text (of `docs/commands/file.md`): the program that opens a
//! VSDX file gives row 0 to the first run, row 1 to the second and so on, whatever the marks say. Every drawing here is made by hand.

use std::sync::Arc;

use diacraft_doc::whole_row::{Unsaid, is_whole_row};
use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, Row, RowKey, SectionKey, Shape, ShapeRef, SheetRef, Text, TextPart, Value};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::fixtures::{letter_looks, misnumbered_texts};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_vsdx::test_support::caps::with_part_items;
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, largest_part, read, write_with};

const PAGE_XML: &str = concat!("/vis", "io/pages/page1.xml");

const DOCUMENT_XML: &str = concat!("/vis", "io/document.xml");

/// A style whose letters are 18 points, and one whose paragraphs stand at the right.
const STYLES: &str = concat!(
    r#"<StyleSheet ID="7" NameU="Large" LineStyle="0" FillStyle="0" TextStyle="0"><Section N="Character"><Row IX="0"><Cell N="Size" V="0.25"/></Row></Section></StyleSheet>"#,
    r#"<StyleSheet ID="8" NameU="Right" LineStyle="0" FillStyle="0" TextStyle="0"><Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section></StyleSheet>"#,
);

/// The rows of `Character` of a text of a bold and a plain format.
const BOLD_AND_PLAIN: &str = r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="0"/></Row></Section>"#;

/// The first text: two lines, where the line end stands on a row with a blank.
const BLANK_AND_LINE_END: &str = "<cp IX=\"0\"/>one<cp IX=\"1\"/> <cp IX=\"1\"/>\n<cp IX=\"0\"/>two";

/// Row 0 says bold and takes its size of 18 points from the text style of the shape, and row 1 says plain and 10 points.
const OTHER_WAY_ROUND: &str = r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="0"/><Cell N="Size" V="0.1388888888888889"/></Row></Section>"#;

// --------------------------------------------------------------------------------------------------------------------- masters and shapes of them

/// Master 1, whose words `ab`, `cd` and `ef` stand on the rows 0, 1 and 0 of letters: bold and red.
const CARD: &str = concat!(
    r##"<Shape ID="5" Type="Shape"><Section N="Character"><Row IX="0"><Cell N="Style" V="1"/><Cell N="Size" V="0.3"/></Row><Row IX="1"><Cell N="Color" V="#ff0000"/></Row></Section>"##,
    r#"<Text><cp IX="0"/>ab<cp IX="1"/>cd<cp IX="0"/>ef</Text></Shape>"#,
);

/// The shapes of page 1 stand for the shape of [`CARD`]: one as it is, one with a row 0 of its own, one with a row 1 of its own, one with words of its own, one that deletes row 1, one in another
/// text style, and one whose words all stand on row 1.
const CARDS: &str = concat!(
    r#"<Shape ID="1" Type="Shape" Master="1"/>"#,
    r#"<Shape ID="2" Type="Shape" Master="1"><Section N="Character"><Row IX="0"><Cell N="Style" V="2"/></Row></Section></Shape>"#,
    r#"<Shape ID="3" Type="Shape" Master="1"><Section N="Character"><Row IX="1"><Cell N="Size" V="0.4"/></Row></Section></Shape>"#,
    r#"<Shape ID="4" Type="Shape" Master="1"><Text>x<cp IX="1"/>y<cp IX="0"/>z</Text></Shape>"#,
    r#"<Shape ID="5" Type="Shape" Master="1"><Section N="Character"><Row IX="1" Del="1"/></Section></Shape>"#,
    r#"<Shape ID="6" Type="Shape" Master="1" TextStyle="7"/>"#,
    r#"<Shape ID="7" Type="Shape" Master="1"><Text><cp IX="1"/>all</Text></Shape>"#,
);

/// Master 1, whose words stand in three formats, on the rows 0, 1 and 2 of letters.
const THREE_FORMATS: &str = concat!(
    r#"<Shape ID="5" Type="Shape"><Section N="Character"><Row IX="0"><Cell N="Size" V="0.1"/></Row><Row IX="1"><Cell N="Size" V="0.2"/></Row><Row IX="2"><Cell N="Size" V="0.3"/></Row></Section>"#,
    r#"<Text><cp IX="0"/>ab<cp IX="1"/>cd<cp IX="2"/>ef</Text></Shape>"#,
);

/// The shapes of page 1 stand for the shape of [`THREE_FORMATS`] and show two formats: one deletes both of the later rows of the master and has a row 3 of its own, and one deletes row 1 and lays its own row 2 over the master's.
const TWO_OF_THREE: &str = concat!(
    r#"<Shape ID="1" Type="Shape" Master="1"><Section N="Character"><Row IX="1" Del="1"/><Row IX="2" Del="1"/><Row IX="3"><Cell N="Style" V="1"/></Row></Section><Text><cp IX="0"/>one<cp IX="3"/>two</Text></Shape>"#,
    r#"<Shape ID="2" Type="Shape" Master="1"><Section N="Character"><Row IX="1" Del="1"/><Row IX="2"><Cell N="Style" V="1"/></Row></Section><Text><cp IX="0"/>one<cp IX="2"/>two</Text></Shape>"#,
);

// --------------------------------------------------------------------------------------------------------------------- a save into a file

/// Two texts that another program numbered in no order, each spelled its own way, and a shape beside them.
const OF_ANOTHER_PROGRAM: &str = concat!(
    "<Shape  ID='1' Type='Shape'><Section  N='Character'><Row IX='0'><Cell N='Style' V='1'/></Row><Row  IX='1'><Cell N='Style' V='0'/></Row></Section>",
    "<Text><cp  IX='0'/>ab<cp IX='1'/>cde<cp IX='0'/>fghi</Text></Shape>",
    "<Shape  ID='2' Type='Shape'><Section  N='Character'><Row  IX='1'><Cell N='Style' V='4'/></Row></Section><Text>one<cp  IX='1'/>two</Text></Shape>",
    "<Shape  ID='9' Type='Shape'><Cell N='PinX' V='1'/></Shape>",
);

fn read_doc(bytes: &[u8]) -> Document {
    read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0
}

/// A file with `shapes` on its page.
fn file_of(shapes: &str) -> Vec<u8> {
    VsdxBuilder::new().more_styles(STYLES).page(PageSpec::new(1, "P").shapes(shapes)).build()
}

/// Shape 1 with these attributes, sections and words.
fn shape_1(attrs: &str, sections: &str, words: &str) -> String {
    format!(r#"<Shape ID="1" Type="Shape"{attrs}>{sections}<Text>{words}</Text></Shape>"#)
}

/// Shape 1 as one of a drawing of another format is written, with no file under it.
fn written_anew(shape: &str) -> (Document, Vec<u8>) {
    let doc = read_doc(&file_of(shape));
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let file = read_doc(&bytes);
    assert_eq!(misnumbered_texts(&file), Vec::<String>::new(), "{}", words_in(&bytes, 0));
    assert_eq!(letter_looks(&file, &at(0)), letter_looks(&doc, &at(0)), "a character looks otherwise: {}", words_in(&bytes, 0));
    (file, bytes)
}

/// The place of the shape `place` of the page.
fn at(place: u32) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: vec![place] }
}

fn save_into(doc: &Document, original: &[u8], base: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(base) }), &WriteOptions::default()).unwrap()
}

fn page_xml(bytes: &[u8]) -> String {
    String::from_utf8(Package::read(bytes, &Limits::default()).unwrap().part(PAGE_XML).unwrap().to_vec()).unwrap()
}

/// What stands between the tags of the text number `place` of the page.
fn words_in(bytes: &[u8], place: usize) -> String {
    page_xml(bytes).split("<Text>").nth(place + 1).unwrap().split("</Text>").next().unwrap().to_owned()
}

/// The numbers of the rows that shape 1 holds itself in the section `name`.
fn numbers(doc: &Document, name: &str) -> Vec<u32> {
    let resolver = Resolver::new(doc);
    let sheet = resolver.shape(&at(0)).unwrap().sheet.clone();
    sheet.section(&SectionKey::new(name, None)).map_or(Vec::new(), |section| section.rows.iter().filter_map(|row| row.ix).collect())
}

fn row(doc: &Document, name: &str, ix: u32) -> Row {
    let resolver = Resolver::new(doc);
    let sheet = resolver.shape(&at(0)).unwrap().sheet.clone();
    Row::clone(sheet.section(&SectionKey::new(name, None)).unwrap().row(&RowKey::Ix(ix)).unwrap())
}

/// The value of a cell that a row holds itself.
fn says(doc: &Document, (name, ix, cell): (&str, u32, &str)) -> Option<f64> {
    row(doc, name, ix).cells.get(cell)?.value.as_ref()?.number()
}

/// What the shape reads for a cell of its first row, or of the row that a formula there names.
fn reads(doc: &Document, name: &str, ix: u32, cell: &str) -> f64 {
    let resolver = Resolver::new(doc);
    let found = resolver.resolve_or_root(&SheetRef::Shape(at(0)), &CellAddr::in_row(name, None, RowKey::Ix(ix), cell)).unwrap();
    found.value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
}

// --------------------------------------------------------------------------------------------------------------------- one text at a time

#[test]
fn two_runs_on_one_row_are_given_a_row_each() {
    let (file, bytes) = written_anew(&shape_1("", BOLD_AND_PLAIN, r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="0"/>fghi"#));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="2"/>fghi"#);
    assert_eq!(numbers(&file, "Character"), [0, 1, 2]);
    assert_eq!([0, 1, 2].map(|ix| says(&file, ("Character", ix, "Style"))), [Some(1.0), Some(0.0), Some(1.0)]);
}

/// The first run takes its face from the root style, and so a later run with no face says the root's: the default face in a drawing made here, and none in the file of another program.
#[test]
fn a_row_past_the_first_names_the_face_that_the_root_style_names_in_the_file() {
    let shape = shape_1("", BOLD_AND_PLAIN, r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="0"/>fghi"#);
    let face = |cell: &Row| cell.cells.get("Font").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    let (foreign, _) = written_anew(&shape);
    assert_eq!([1, 2].map(|ix| face(&row(&foreign, "Character", ix))), [Some("0".to_owned()), Some("0".to_owned())]);

    let mut made_here = read_doc(&file_of(&shape));
    made_here.vsdx = None;
    let bytes = write_with(&made_here, None, &WriteOptions::default()).unwrap().bytes;
    let file = read_doc(&bytes);
    assert_eq!(misnumbered_texts(&file), Vec::<String>::new());
    let named = page_xml(&bytes).matches(r#"<Cell N="Font" V="Calibri"/>"#).count();
    assert_eq!(
        (named, [1, 2].map(|ix| face(&row(&file, "Character", ix)))),
        (2, [None, None]),
        "the file names it, and the drawing opened from it does not hold it"
    );
    let document = String::from_utf8(Package::read(&bytes, &Limits::default()).unwrap().part(DOCUMENT_XML).unwrap().to_vec()).unwrap();
    assert!(document.contains(r#"<Cell N="Font" V="Calibri"/>"#), "the root style names it");
}

#[test]
fn words_before_the_first_mark_are_given_the_mark_and_the_empty_row_0() {
    let bold = r#"<Section N="Character"><Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#;
    let (file, bytes) = written_anew(&shape_1("", bold, r#"ab<cp IX="1"/>cd"#));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cd"#);
    assert_eq!(numbers(&file, "Character"), [0, 1]);
    assert_eq!(row(&file, "Character", 0).cells.len(), 0, "the first row says nothing");
    assert_eq!(says(&file, ("Character", 1, "Style")), Some(1.0));
}

#[test]
fn rows_that_stand_the_other_way_round_change_places_and_take_what_the_style_gave() {
    let (file, bytes) = written_anew(&shape_1(r#" TextStyle="7""#, OTHER_WAY_ROUND, r#"<cp IX="1"/>ab<cp IX="0"/>cd"#));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cd"#);
    let said = [0, 1].map(|ix| ["Style", "Size"].map(|cell| (says(&file, ("Character", ix, cell)).unwrap() * 72.0).round()));
    assert_eq!(said, [[0.0, 10.0], [72.0, 18.0]], "plain and 10 points, then bold and 18 points");
}

/// The three paragraphs of a text, the first and the last with what `first` says.
fn three_paragraphs(name: &str, mark: &str, first: &str) -> String {
    let rows = format!(r#"<Section N="{name}"><Row IX="0">{first}</Row><Row IX="1"/></Section>"#);
    shape_1("", &rows, &format!("<{mark} IX=\"0\"/>one\n<{mark} IX=\"1\"/>two\n<{mark} IX=\"0\"/>three"))
}

#[test]
fn paragraphs_with_a_bullet_and_with_tab_stops_are_given_a_row_each() {
    let (file, bytes) = written_anew(&three_paragraphs("Paragraph", "pp", r#"<Cell N="Bullet" V="1"/><Cell N="IndLeft" V="0.25"/>"#));
    assert_eq!(words_in(&bytes, 0), "<pp IX=\"0\"/>one\n<pp IX=\"1\"/>two\n<pp IX=\"2\"/>three");
    assert_eq!([0, 1, 2].map(|ix| says(&file, ("Paragraph", ix, "Bullet"))), [Some(1.0), Some(0.0), Some(1.0)]);
    let unsaid = Unsaid { face: "0", language: "" };
    assert!([1, 2].iter().all(|ix| is_whole_row("Paragraph", &unsaid, &row(&file, "Paragraph", *ix).cells)));

    let stop = r#"<Cell N="Position0" V="1"/><Cell N="Alignment0" V="0"/><Cell N="Leader0" V="0"/>"#;
    let (file, bytes) = written_anew(&three_paragraphs("Tabs", "tp", stop));
    assert_eq!(words_in(&bytes, 0), "<tp IX=\"0\"/>one\n<tp IX=\"1\"/>two\n<tp IX=\"2\"/>three");
    assert_eq!(says(&file, ("Tabs", 0, "Position0")), Some(1.0));
    assert_eq!(says(&file, ("Tabs", 2, "Position0")), Some(1.0));
    assert_eq!(row(&file, "Tabs", 1).cells.len(), 0, "the second paragraph has no stop");
}

#[test]
fn a_text_of_one_run_has_a_mark_only_where_its_row_says_something() {
    let bold = r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row></Section>"#;
    let (_, bytes) = written_anew(&shape_1("", bold, "ab"));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab"#);
    let (file, bytes) = written_anew(&shape_1("", "", "ab"));
    assert_eq!(words_in(&bytes, 0), "ab");
    assert_eq!(numbers(&file, "Character"), Vec::<u32>::new());
}

/// The mark 0 of the only run takes what the text style gives, as in a file of another program that states no row of its own. A text of two runs needs the first row, also where it says nothing.
#[test]
fn a_mark_before_the_only_run_is_given_no_row() {
    let sections = |doc: &Document| ["Character", "Paragraph", "Tabs"].map(|name| numbers(doc, name));
    for style in ["", r#" TextStyle="7""#, r#" TextStyle="8""#] {
        for words in [r#"<cp IX="0"/>ab"#, r#"<cp IX="0"/><pp IX="0"/><tp IX="0"/>ab"#] {
            let shape = shape_1(style, "", words);
            let (file, bytes) = written_anew(&shape);
            assert_eq!((words_in(&bytes, 0).as_str(), sections(&file)), (words, [vec![], vec![], vec![]]), "{style}");

            let original = file_of(&shape);
            let base = read_doc(&original);
            let doc = edited(base.clone(), 0, |shape| {
                let text = Arc::make_mut(shape.text.as_mut().unwrap());
                *text.parts.last_mut().unwrap() = TextPart::Chars(Arc::from("abc"));
            });
            let saved = save_into(&doc, &original, &base).bytes;
            assert_eq!((words_in(&saved, 0), sections(&read_doc(&saved))), (format!("{words}c"), [vec![], vec![], vec![]]), "{style}: into the file");
        }
    }
    let bold = r#"<Section N="Character"><Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#;
    let (file, _) = written_anew(&shape_1("", bold, r#"<cp IX="0"/>ab<cp IX="1"/>cd"#));
    assert_eq!((numbers(&file, "Character"), row(&file, "Character", 0).cells.len()), (vec![0, 1], 0), "two runs");
}

#[test]
fn runs_side_by_side_on_one_row_are_one_but_for_a_line_end_among_blanks() {
    let bold = r#"<Section N="Character"><Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#;
    let (_, bytes) = written_anew(&shape_1("", bold, r#"ab<cp IX="1"/>cd<cp IX="1"/>ef"#));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cdef"#);

    let doc = read_doc(&file_of(&shape_1("", BOLD_AND_PLAIN, BLANK_AND_LINE_END)));
    let (file, bytes) = written_anew(&shape_1("", BOLD_AND_PLAIN, BLANK_AND_LINE_END));
    assert_eq!(words_in(&bytes, 0), "<cp IX=\"0\"/>one<cp IX=\"1\"/> <cp IX=\"2\"/>\n<cp IX=\"3\"/>two");
    assert_eq!(row(&file, "Character", 1).cells, row(&file, "Character", 2).cells);
    let lines = |doc: &Document| letter_looks(doc, &at(0)).iter().filter(|look| look.letter == '\n').count();
    assert_eq!((lines(&file), lines(&doc)), (1, 1), "two lines");
}

#[test]
fn a_mark_at_the_end_has_a_number_and_a_row_of_its_own() {
    let (file, bytes) = written_anew(&shape_1("", BOLD_AND_PLAIN, r#"<cp IX="0"/>ab<cp IX="1"/>cd<cp IX="0"/>"#));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cd<cp IX="2"/>"#);
    assert_eq!(numbers(&file, "Character"), [0, 1, 2]);
    assert_eq!(says(&file, ("Character", 2, "Style")), Some(1.0));
}

/// The formula of `Width` is the size of the letters of the second row.
#[test]
fn a_formula_that_names_a_row_by_its_number_reads_the_same_size() {
    let cells = r#"<Cell N="Width" V="0.1388888888888889" F="Char.Size[2]"/>"#;
    let shape = shape_1(r#" TextStyle="7""#, &format!("{cells}{OTHER_WAY_ROUND}"), r#"<cp IX="1"/>ab<cp IX="0"/>cd"#);
    let doc = read_doc(&file_of(&shape));
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let file = read_doc(&bytes);
    assert_eq!((reads(&file, "Character", 1, "Size") * 72.0).round(), 10.0, "the second row, which the formula names");
    assert_eq!(letter_looks(&file, &at(0)), letter_looks(&doc, &at(0)));
}

/// Row 1 of a text of three runs is named by a formula and is the second run's anyway: the third is numbered beside it.
#[test]
fn a_formula_does_not_keep_the_other_runs_from_their_numbers() {
    let cells = r#"<Cell N="Width" V="0.1666666666666667" F="Char.Size[2]"/>"#;
    let (file, bytes) = written_anew(&shape_1("", &format!("{cells}{BOLD_AND_PLAIN}"), r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="0"/>fghi"#));
    assert_eq!(words_in(&bytes, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="2"/>fghi"#);
    assert_eq!(numbers(&file, "Character"), [0, 1, 2]);
}

/// The colour of a row that follows the theme follows it on the rows that take its place.
#[test]
fn a_row_that_takes_the_place_of_another_holds_its_formulas() {
    let rows = concat!(
        r##"<Section N="Character"><Row IX="0"><Cell N="Color" V="#336699" F="THEMEVAL(&quot;TextColor&quot;,0)"/><Cell N="Size" V="0.2" U="PT" F="Height*0.2"/></Row>"##,
        r#"<Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#,
    );
    let (file, _) = written_anew(&shape_1("", rows, r#"<cp IX="0"/>ab<cp IX="1"/>cd<cp IX="0"/>ef"#));
    let (first, last) = (row(&file, "Character", 0), row(&file, "Character", 2));
    for name in ["Color", "Size"] {
        let formula = |row: &Row| row.cells.get(name).unwrap().formula.text().map(str::to_owned);
        assert!(formula(&first).is_some(), "{name}");
        assert_eq!(formula(&last), formula(&first), "{name}");
    }
}

fn cards() -> Vec<u8> {
    VsdxBuilder::new().more_styles(STYLES).master(MasterSpec::new(1, "Card").shapes(CARD)).page(PageSpec::new(1, "P").shapes(CARDS)).build()
}

#[test]
fn a_master_with_two_runs_on_one_row_is_numbered_and_each_of_its_shapes_keeps_its_look() {
    let doc = read_doc(&cards());
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let file = read_doc(&bytes);
    assert_eq!(misnumbered_texts(&file), Vec::<String>::new());
    for place in 0..7 {
        assert_eq!(letter_looks(&file, &at(place)), letter_looks(&doc, &at(place)), "shape {}", place + 1);
    }
    let bare = Resolver::new(&file).shape(&at(0)).unwrap().sheet.clone();
    assert!(bare.section(&SectionKey::new("Character", None)).is_none(), "the shape that says nothing of its own still says nothing");
}

/// The words of a shape name a row that its master numbers otherwise now.
#[test]
fn a_shape_whose_master_is_edited_in_an_opened_file_keeps_its_look() {
    let original = cards();
    let base = read_doc(&original);
    let mut doc = base.clone();
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    type_marks(shape, &[(Some(0), "ab"), (Some(1), "cd"), (Some(0), "gh")]);
    let file = read_doc(&save_into(&doc, &original, &base).bytes);
    assert_eq!(misnumbered_texts(&file), Vec::<String>::new());
    for place in 0..7 {
        assert_eq!(letter_looks(&file, &at(place)), letter_looks(&doc, &at(place)), "shape {}", place + 1);
    }
}

/// A row of the master that the words of a shape do not use is deleted in the shape, whether it was so or a run left its number: the program that opens the file would show the format of the master otherwise.
#[test]
fn a_row_of_the_master_that_no_run_of_a_shape_has_now_is_deleted_in_the_shape() {
    let original =
        VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(THREE_FORMATS)).page(PageSpec::new(1, "P").shapes(TWO_OF_THREE)).build();
    let base = read_doc(&original);
    let mut typed = base.clone();
    for (place, row) in [(0, 3), (1, 2)] {
        typed = edited(typed, place, |shape| type_marks(shape, &[(Some(0), "one"), (Some(row), "three")]));
    }
    let anew = write_with(&base, None, &WriteOptions::default()).unwrap().bytes;
    for (what, doc, bytes) in [("a new file", &base, anew), ("into the file", &typed, save_into(&typed, &original, &base).bytes)] {
        let file = read_doc(&bytes);
        // (The words of the master, which nobody edited, stay in the file as another program wrote them.)
        let faults: Vec<String> = misnumbered_texts(&file).into_iter().filter(|fault| !fault.starts_with("Master")).collect();
        assert_eq!(faults, Vec::<String>::new(), "{what}");
        for place in 0..2u32 {
            let shape = Arc::clone(Resolver::new(&file).shape(&at(place)).unwrap());
            let rows = &shape.sheet.section(&SectionKey::new("Character", None)).unwrap().rows;
            let held: Vec<(u32, bool)> = rows.iter().filter_map(|row| Some((row.ix?, row.del))).filter(|(ix, _)| *ix > 0).collect();
            assert_eq!(held, [(1, false), (2, true)], "{what}, shape {}: row 1 is its own and row 2 of the master is deleted", place + 1);
            assert_eq!(letter_looks(&file, &at(place)), letter_looks(doc, &at(place)), "{what}, shape {}", place + 1);
        }
    }
}

/// Gives `shape` a text of runs, each on the row given.
fn type_marks(shape: &mut Shape, runs: &[(Option<u32>, &str)]) {
    let mut parts = Vec::new();
    for (row, words) in runs {
        parts.extend(row.map(TextPart::Cp));
        parts.push(TextPart::Chars(Arc::from(*words)));
    }
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
}

/// `doc` with `edit` made to the shape at `place` of its page.
fn edited(mut doc: Document, place: usize, edit: impl FnOnce(&mut Shape)) -> Document {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    edit(Arc::make_mut(page.shapes.get_mut(place).unwrap()));
    doc
}

fn move_it(shape: &mut Shape) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::number(6.5));
}

/// The bytes of the element of the shape `id`.
fn element(bytes: &[u8], id: u32) -> String {
    let page = page_xml(bytes);
    // (As the other program wrote it, or as a save writes the start of one that changed.)
    let found = [format!("<Shape  ID='{id}'"), format!("<Shape ID=\"{id}\"")].iter().find_map(|start| page.find(start));
    let from = found.unwrap_or_else(|| panic!("no shape {id}: {page}"));
    page[from..from + page[from..].find("</Shape>").unwrap()].to_owned()
}

#[test]
fn a_text_of_another_programs_file_stays_byte_for_byte_when_another_shape_moves() {
    let original = file_of(OF_ANOTHER_PROGRAM);
    let base = read_doc(&original);
    let written = save_into(&edited(base.clone(), 2, move_it), &original, &base);
    assert_ne!(page_xml(&written.bytes), page_xml(&original), "shape 9 moved");
    for id in [1, 2] {
        assert_eq!(element(&written.bytes, id), element(&original, id));
    }
}

/// A move of the shape itself leaves its words and its rows as the file has them: what is written of it is the cell that moved it.
#[test]
fn a_text_of_another_programs_file_keeps_its_numbers_when_its_own_shape_moves_and_is_numbered_when_its_words_change() {
    let original = file_of(OF_ANOTHER_PROGRAM);
    let base = read_doc(&original);
    let moved = save_into(&edited(base.clone(), 0, move_it), &original, &base).bytes;
    assert_eq!(words_in(&moved, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="0"/>fghi"#);
    assert_eq!(letter_looks(&read_doc(&moved), &at(0)), letter_looks(&base, &at(0)));

    let typed = edited(base.clone(), 0, |shape| type_marks(shape, &[(Some(0), "ab"), (Some(1), "cde"), (Some(0), "xyz")]));
    let written = save_into(&typed, &original, &base);
    let file = read_doc(&written.bytes);
    assert_eq!(numbers(&file, "Character"), [0, 1, 2]);
    assert_eq!(letter_looks(&file, &at(0)), letter_looks(&typed, &at(0)));
    assert_eq!(element(&written.bytes, 2), element(&original, 2), "the text beside it keeps its numbers");
    let as_written = written.as_written.expect("the drawing with its runs numbered is handed back");
    assert_eq!(numbers(&as_written, "Character"), [0, 1, 2]);
}

/// The drawing in the window keeps its own numbers: it is given back to the writer as it was, with one word in another format.
#[test]
fn a_drawing_that_keeps_its_own_numbers_is_saved_again_into_the_file_that_was_numbered() {
    let own = read_doc(&file_of(&shape_1("", BOLD_AND_PLAIN, r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="0"/>fghi"#)));
    let first = write_with(&own, None, &WriteOptions::default()).unwrap().bytes;
    let base = read_doc(&first);
    assert_eq!(page_xml(&save_into(&base, &first, &base).bytes), page_xml(&first));

    // The word in the middle in italics, in the numbers of the window.
    let italic = edited(own, 0, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let cell = Cell::constant(Value::from_text("2"));
        let _ = sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(1), "Style"), cell).unwrap();
    });
    let second = save_into(&italic, &first, &base).bytes;
    assert_eq!(words_in(&second, 0), r#"<cp IX="0"/>ab<cp IX="1"/>cde<cp IX="2"/>fghi"#);
    let file = read_doc(&second);
    assert_eq!([0, 1, 2].map(|ix| says(&file, ("Character", ix, "Style"))), [Some(1.0), Some(2.0), Some(1.0)]);
    assert_eq!(letter_looks(&file, &at(0)), letter_looks(&italic, &at(0)));
}

// --------------------------------------------------------------------------------------------------------------------- large texts

/// 100,000 characters in 20,000 runs on two rows: each run has a row, and the work and the rows are as many as the runs.
#[test]
fn a_text_of_twenty_thousand_runs_is_numbered() {
    let words: String = (0..20_000u32).map(|run| format!(r#"<cp IX="{}"/>words"#, run % 2)).collect();
    let (file, _) = written_anew(&shape_1("", BOLD_AND_PLAIN, &words));
    assert_eq!(numbers(&file, "Character").len(), 20_000);
}

/// A text of more runs than a mark can number is written with the marks it has, and the save does not fail.
#[test]
fn a_text_of_more_runs_than_marks_can_number_is_written_as_it_is() {
    let words: String = (0..70_000u32).map(|run| format!(r#"<cp IX="{}"/>a"#, run % 2)).collect();
    let doc = read_doc(&file_of(&shape_1("", BOLD_AND_PLAIN, &words)));
    let file = read_doc(&write_with(&doc, None, &WriteOptions::default()).unwrap().bytes);
    assert_eq!(numbers(&file, "Character"), [0, 1]);
    let marks = |doc: &Document| Resolver::new(doc).shape(&at(0)).unwrap().text.as_deref().unwrap().parts.len();
    assert_eq!(marks(&file), marks(&doc));
}

/// The rows that the numbers take make the page larger than a file may have it: the drawing is written with the numbers it has, and the question before a save says that it can be.
#[test]
fn a_page_that_is_too_large_with_the_rows_is_written_without_them() {
    let words: String = (0..200u32).map(|run| format!(r#"<cp IX="{}"/>a"#, run % 2)).collect();
    let doc = read_doc(&file_of(&shape_1("", BOLD_AND_PLAIN, &words)));
    let (items, _) = largest_part(&doc, Some(false)).unwrap();
    assert!(items > 200 * 17, "{items} items with a whole row for each run");
    let file = with_part_items(2_000, || {
        assert!(largest_part(&doc, Some(false)).is_some_and(|(items, _)| items < 2_000));
        read_doc(&write_with(&doc, None, &WriteOptions::default()).unwrap().bytes)
    });
    assert_eq!(numbers(&file, "Character"), [0, 1]);
    assert_eq!(letter_looks(&file, &at(0)), letter_looks(&doc, &at(0)));
}
