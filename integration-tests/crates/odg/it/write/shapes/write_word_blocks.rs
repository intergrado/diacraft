//! What a save does to the cells that say whether words stay on one line: those that the markup gives are the file's whatever their values, a person's ride in DiaCraft's
//! data, and a new custom shape says whether its words break where the styles above it say another.

pub(crate) mod older_program;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Links, RowKey, Shape, Text, Value};
use diacraft_odg::{WriteOptions, write_with};

use crate::support::drawing::{Drawing, cell, formula, num, page};
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, set_num, set_num_new, shape_mut};
use crate::write::shapes::write_new::{connector, push_shape, rectangle};
use crate::write::text::write_runs::chars;

const WORDS: &str = "Alpha beta gamma delta epsilon";

/// The names of the three cells.
const BLOCK: [&str; 3] = ["TxtWidth", "TxtPinX", "TxtLocPinX"];

/// The width of a block of words no narrower than the shape.
const AT_LEAST_THE_SHAPE: &str = "MAX(Width,TEXTWIDTH(TheText))";

const NO_WRAP: &str = r#"fo:wrap-option="no-wrap""#;

/// The common styles of a file whose default graphic style says `says` and whose style `standard` says nothing.
fn common(says: &str) -> String {
    format!(
        r#"<style:default-style style:family="graphic"><style:graphic-properties {says}/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#
    )
}

/// A drawing of one custom shape, with `graphic` on its style, in a file whose default graphic style says `default`.
fn drawing(default: &str, graphic: &str) -> Drawing {
    drawing_in(&common(default), graphic)
}

/// The same in a file with the common styles `common`.
fn drawing_in(common: &str, graphic: &str) -> Drawing {
    let style = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:auto-grow-height="false" {graphic}/></style:style>"#
    );
    Drawing::a4().common(common).auto(&style).page(&format!(
        r#"<draw:custom-shape draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><text:p>{WORDS}</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
    ))
}

/// The shape at `at` of the first page.
fn shape(doc: &Document, at: usize) -> &Shape {
    page(doc, 0).shapes.get(at).unwrap()
}

/// What each of the three cells says, "-" for no cell and "=" for a number.
fn block(doc: &Document, at: usize) -> [String; 3] {
    BLOCK.map(|name| match cell(shape(doc, at), name) {
        None => "-".to_owned(),
        found => formula(found).unwrap_or("=").to_owned(),
    })
}

fn put(o: &mut Open, id: u32, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).cells.insert(CellName::new(name), cell);
}

fn words(shape: &mut Shape, text: &str) {
    shape.text = Some(Arc::new(Text { parts: vec![chars(text)], ..Text::default() }));
}

/// The first id of the page's shapes.
fn id(o: &Open) -> u32 {
    shape(&o.doc, 0).id
}

/// `o` saved into its file, opened again, and the content part.
fn saved(o: &Open) -> (Open, String) {
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let content = part(&written.bytes, "content.xml");
    (open_bytes(written.bytes), content)
}

/// What the engine does when it opens the file: other values, the same formulas.
fn work_out(o: &mut Open) {
    let id = id(o);
    for name in BLOCK {
        if cell(shape(&o.doc, 0), name).is_some() {
            set_num(shape_mut(&mut o.doc, 0, id), name, 2.75);
        }
    }
}

#[test]
fn odg_word_block_with_the_values_of_this_machine_is_no_edit() {
    for graphic in ["", r#"draw:textarea-horizontal-align="right""#] {
        let mut o = open(&drawing(NO_WRAP, graphic));
        work_out(&mut o);
        assert_eq!(num(cell(shape(&o.doc, 0), "TxtWidth")), 2.75);
        let written = real(&o.doc, &o.bytes, &o.index).unwrap();
        assert!(!written.edited && written.bytes == o.bytes, "{graphic}");
    }
}

#[test]
fn odg_word_block_stays_out_of_the_data_when_the_words_or_the_frame_change() {
    let mut o = open(&drawing(NO_WRAP, ""));
    work_out(&mut o);
    let id = id(&o);
    words(shape_mut(&mut o.doc, 0, id), "Al");
    let (back, content) = saved(&o);
    assert!(content.contains(">Al<") && !BLOCK.iter().any(|name| content.contains(name)), "{content}");
    assert_eq!(block(&back.doc, 0), [AT_LEAST_THE_SHAPE, "Width*0", "TxtWidth*0"]);
    let mut o = open(&drawing(NO_WRAP, ""));
    work_out(&mut o);
    for (name, value) in [("Width", 3.0), ("PinX", 4.0), ("LocPinX", 1.5)] {
        set_num(shape_mut(&mut o.doc, 0, id), name, value);
    }
    let (_, content) = saved(&o);
    assert!(!content.contains("TxtWidth") && !content.contains("TxtPinX"), "{content}");
}

#[test]
fn odg_word_block_that_a_person_sets_rides_in_the_data_until_it_is_set_back() {
    let mut o = open(&drawing(NO_WRAP, ""));
    work_out(&mut o);
    let (id, was) = (id(&o), cell(shape(&o.doc, 0), "TxtWidth").unwrap().clone());
    put(&mut o, id, "TxtWidth", Cell::inches(3.0));
    let (mut back, content) = saved(&o);
    assert!(content.contains("TxtWidth") && !content.contains("wrap-option"), "{content}");
    assert_eq!(block(&back.doc, 0), ["=", "Width*0", "TxtWidth*0"], "only the cell that changed is the person's");
    assert_eq!(num(cell(shape(&back.doc, 0), "TxtWidth")), 3.0);
    // Saved again with no edit, the file keeps its bytes.
    let again = real(&back.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == back.bytes);
    put(&mut back, id, "TxtWidth", was);
    let (last, content) = saved(&back);
    assert!(!content.contains("TxtWidth"), "{content}");
    assert_eq!(block(&last.doc, 0), [AT_LEAST_THE_SHAPE, "Width*0", "TxtWidth*0"]);
}

#[test]
fn odg_word_block_that_a_person_takes_off_stays_off() {
    let mut o = open(&drawing(NO_WRAP, ""));
    let id = id(&o);
    for name in BLOCK {
        Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).cells.remove(name);
    }
    let (back, content) = saved(&o);
    assert!(!content.contains("wrap-option"), "{content}");
    assert_eq!(block(&back.doc, 0), ["-", "-", "-"]);
}

#[test]
fn odg_word_block_of_data_that_does_not_name_it_is_none() {
    // A file with DiaCraft's data that says nothing of the block shows its words as they were shown when it was written.
    let mut o = open(&drawing(NO_WRAP, ""));
    let id = id(&o);
    put(&mut o, id, "Cost", Cell::number(7.0));
    let (back, content) = saved(&o);
    let token = r#" diacraft:text-block="markup""#;
    assert!(content.contains(token), "{content}");
    assert_eq!(block(&back.doc, 0), [AT_LEAST_THE_SHAPE, "Width*0", "TxtWidth*0"]);
    let files: Vec<(String, Vec<u8>)> = drawing(NO_WRAP, "").files();
    let without = crate::support::build::replace(files, "content.xml", content.replace(token, "").into_bytes());
    let old = open_bytes(crate::support::build::package("application/vnd.oasis.opendocument.graphics", without));
    assert_eq!(block(&old.doc, 0), ["-", "-", "-"]);
    let again = real(&old.doc, &old.bytes, &old.index).unwrap();
    assert!(!again.edited && again.bytes == old.bytes, "and that is no edit");
}

/// The graphic style of the shape named `new` in `content`.
fn style_of_new(content: &str) -> &str {
    let tag =
        content.split("<draw:custom-shape ").find(|tag| tag.contains(r#"draw:name="new""#)).unwrap_or_else(|| panic!("no new shape in {content}"));
    let name = tag.split(r#"draw:style-name=""#).nth(1).and_then(|rest| rest.split('"').next()).unwrap();
    let from = content.find(&format!(r#"<style:style style:name="{name}""#)).unwrap();
    content[from..].split("</style:style>").next().unwrap()
}

/// A rectangle named `new` with the words, and the width of its block when it has one.
fn new_shape(o: &Open, width: Option<&str>) -> Shape {
    let mut shape = rectangle(o.index.next_id(0).unwrap(), "new", (3.0, 12.0, 4.0, 2.0));
    words(&mut shape, WORDS);
    if let Some(text) = width {
        let cell = Cell::with_formula(text, Some(Value::number9(2.5))).with_unit("IN");
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("TxtWidth"), cell);
    }
    shape
}

#[test]
fn odg_word_block_of_a_new_shape_is_said_where_the_file_says_another() {
    let one_line = Some(AT_LEAST_THE_SHAPE);
    let cases = [
        (NO_WRAP, None, Some("wrap")),
        ("", None, None),
        ("", one_line, Some("no-wrap")),
        (NO_WRAP, one_line, None),
        ("", Some("TEXTWIDTH(TheText,3)"), None),
    ];
    for (default, width, says) in cases {
        let mut o = open(&drawing(default, ""));
        let shape = new_shape(&o, width);
        push_shape(&mut o.doc, shape);
        let made = block(&o.doc, 1);
        let (back, content) = saved(&o);
        let style = style_of_new(&content);
        assert_eq!(style.contains("wrap-option"), says.is_some(), "{default} {width:?}: {style}");
        assert!(says.is_none_or(|word| style.contains(&format!(r#"fo:wrap-option="{word}""#))), "{default} {width:?}: {style}");
        assert_eq!(block(&back.doc, 1), made, "{default} {width:?}: the cells come back as they were");
        let again = real(&back.doc, &back.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == back.bytes, "{default} {width:?}");
    }
}

#[test]
fn odg_word_block_of_a_new_connector_is_none_when_it_is_read_again() {
    let mut o = open(&drawing(NO_WRAP, ""));
    let mut new = connector(o.index.next_id(0).unwrap(), (3.0, 12.0, 6.0, 12.0));
    words(&mut new, WORDS);
    push_shape(&mut o.doc, new);
    let (back, _) = saved(&o);
    assert_eq!(block(&back.doc, 1), ["-", "-", "-"]);
}

#[test]
fn odg_word_block_of_a_drawing_written_anew_comes_back() {
    for graphic in ["", r#"draw:textarea-horizontal-align="right""#, r#"fo:wrap-option="wrap""#] {
        let o = open(&drawing(NO_WRAP, graphic));
        let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(block(&open_bytes(written.bytes).doc, 0), block(&o.doc, 0), "{graphic}");
    }
}

#[test]
fn odg_word_block_of_an_aligned_shape_written_anew_holds_no_data() {
    let says = |align: &str| if align.is_empty() { String::new() } else { format!(r#"<style:paragraph-properties fo:text-align="{align}"/>"#) };
    for (own, named) in [("", "center"), ("", "start"), ("center", ""), ("start", ""), ("center", "start"), ("start", "center")] {
        let styles = format!(
            r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:fill="none"/>{}</style:style><style:style style:name="P1" style:family="paragraph">{}</style:style>"#,
            says(own),
            says(named)
        );
        let o = open(&Drawing::a4().common(&common("")).auto(&styles).page(&format!(
            r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><text:p text:style-name="P1">{WORDS}</text:p></draw:rect>"#
        )));
        // The paragraph style that the shape names is nearer to its words than its graphic style.
        let centred = if named.is_empty() { own } else { named } == "center";
        let expected = if centred { [AT_LEAST_THE_SHAPE, "-", "-"] } else { [AT_LEAST_THE_SHAPE, "Width*0", "TxtWidth*0"] };
        assert_eq!(block(&o.doc, 0), expected, "{own} {named}");
        let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
        let content = part(&written.bytes, "content.xml");
        assert!(!BLOCK.iter().any(|name| content.contains(name)), "{own} {named}: {content}");
        assert_eq!(block(&open_bytes(written.bytes).doc, 0), expected, "{own} {named}: written anew");
    }
}

#[test]
fn odg_word_block_stands_as_it_did_when_a_person_aligns_the_words() {
    let styles = r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:fill="none"/></style:style><style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="start"/></style:style>"#;
    for named in [r#" draw:text-style-name="P1""#, ""] {
        let mut o = open(&Drawing::a4().common(&common("")).auto(styles).page(&format!(
            r#"<draw:rect draw:style-name="gr1"{named} svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><text:p text:style-name="P1">{WORDS}</text:p></draw:rect>"#
        )));
        let (id, before) = (id(&o), block(&o.doc, 0));
        assert_eq!(before, [AT_LEAST_THE_SHAPE, "Width*0", "TxtWidth*0"]);
        let first = CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign");
        Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).set_cell(&first, Cell::number(1.0)).unwrap();
        let (back, content) = saved(&o);
        assert!(content.contains(r#"fo:text-align="center""#), "{content}");
        assert_eq!(block(&back.doc, 0), before, "{named}: {content}");
        let again = real(&back.doc, &back.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == back.bytes, "{named}");
    }
}

#[test]
fn odg_word_block_stands_as_it_did_on_another_style_sheet() {
    // What the style sheet `standard` says, on which the shape is, and `Base`, which it is put on and which is based on none; and what the shape's own style says then.
    let cases = [
        (r#"fo:wrap-option="wrap""#, "", Some("wrap")),
        ("", r#"fo:wrap-option="wrap""#, Some("no-wrap")),
        ("", "", None),
        (r#"fo:wrap-option="wrap""#, r#"fo:wrap-option="wrap" draw:textarea-horizontal-align="right""#, None),
        ("", r#"draw:textarea-horizontal-align="right""#, None),
    ];
    for (standard, base, says) in cases {
        let common = format!(
            r#"<style:default-style style:family="graphic"><style:graphic-properties {NO_WRAP}/></style:default-style><style:style style:name="standard" style:family="graphic"><style:graphic-properties {standard}/></style:style><style:style style:name="Base" style:family="graphic"><style:graphic-properties {base}/></style:style>"#
        );
        let mut o = open(&drawing_in(&common, ""));
        work_out(&mut o);
        let (id, made) = (id(&o), block(&o.doc, 0));
        let is_base = |name: &Option<Arc<str>>| name.as_deref() == Some("Base");
        let sheet = o.doc.styles.iter().find(|style| is_base(&style.name) || is_base(&style.name_u)).unwrap().id;
        let links = Links { line: Some(sheet), fill: Some(sheet), text: Some(sheet) };
        Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).links = links;
        let (back, content) = saved(&o);
        assert!(content.contains(r#"style:parent-style-name="Base""#), "{content}");
        assert_eq!(content.contains("wrap-option"), says.is_some(), "{standard} {base}: {content}");
        assert!(says.is_none_or(|word| content.contains(&format!(r#"fo:wrap-option="{word}""#))), "{standard} {base}: {content}");
        assert_eq!(block(&back.doc, 0), made, "{standard} {base}: the cells come back as they were");
        assert_eq!(content.contains("TxtWidth"), base.contains("align"), "{standard} {base}: {content}");
        let again = real(&back.doc, &back.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == back.bytes, "{standard} {base}");
    }
}

#[test]
fn odg_word_block_stands_as_it_did_when_its_style_sheet_is_aligned() {
    let mut o = open(&drawing(NO_WRAP, ""));
    let before = block(&o.doc, 0);
    let is_standard = |name: &Option<Arc<str>>| name.as_deref() == Some("standard");
    let at = o.doc.styles.iter().position(|style| is_standard(&style.name) || is_standard(&style.name_u)).unwrap();
    let sheet = &mut Arc::make_mut(o.doc.styles.get_mut(at).unwrap()).sheet;
    Arc::make_mut(sheet).set_cell(&CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), Cell::number(1.0)).unwrap();
    // The edit rides in DiaCraft's data, and the markup says of the words what it said.
    let (back, content) = saved(&o);
    assert_eq!(block(&back.doc, 0), before, "{content}");
    assert!(!content.contains("TxtWidth"), "{content}");
    let again = real(&back.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == back.bytes);
}

/// A drawing of one empty custom shape with a text area of its own, whose style says `graphic` and which names a paragraph style with `align`, in a file whose default graphic style says `default`.
fn empty_drawing(default: &str, graphic: &str, align: &str) -> Drawing {
    drawing_with_area((default, graphic, align), "")
}

/// The same with the paragraphs `text` in the shape.
fn drawing_with_area((default, graphic, align): (&str, &str, &str), text: &str) -> Drawing {
    let aligned = if align.is_empty() { String::new() } else { format!(r#"<style:paragraph-properties fo:text-align="{align}"/>"#) };
    let styles = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {graphic}/></style:style><style:style style:name="P1" style:family="paragraph">{aligned}</style:style>"#
    );
    Drawing::a4().common(&common(default)).auto(&styles).page(&format!(
        r#"<draw:custom-shape draw:style-name="gr1" draw:text-style-name="P1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm">{text}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:text-areas="2000 1000 19600 20600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#,
    ))
}

#[test]
fn odg_word_block_of_the_first_words_stands_as_it_was_shown() {
    // The empty shape holds the cells of its text area, whatever its styles say of words that it does not have; words typed into it break in that area, also when the markup would keep them on one line.
    let places =
        ["", r#"draw:textarea-horizontal-align="left""#, r#"draw:textarea-horizontal-align="center""#, r#"draw:textarea-horizontal-align="justify""#];
    for (default, own) in [(NO_WRAP, ""), ("", NO_WRAP), (r#"fo:wrap-option="wrap""#, ""), ("", "")] {
        for (place, align) in places.into_iter().flat_map(|place| ["", "start", "center", "end"].map(|align| (place, align))) {
            let case = format!("{default} {own} {place} {align}");
            let mut o = open(&empty_drawing(default, &format!("{own} {place}"), align));
            let (id, shown) = (id(&o), block(&o.doc, 0));
            words(shape_mut(&mut o.doc, 0, id), WORDS);
            let (back, content) = saved(&o);
            assert_eq!(block(&back.doc, 0), shown, "{case}: {content}");
            let again = real(&back.doc, &back.bytes, &back.index).unwrap();
            assert!(!again.edited && again.bytes == back.bytes, "{case}");
        }
    }
}

/// A session saves into its file again and again: the model stays its own, and the index of each save is the next one's.
#[test]
fn odg_word_block_of_a_shape_that_was_saved_is_no_edit_of_the_next_save() {
    let edits: [(&str, f64); 4] = [("LineWeight", 0.05), ("FillForegndTrans", 0.5), ("PinX", 4.0), ("Width", 2.0)];
    for (default, own) in [(NO_WRAP, ""), ("", NO_WRAP), (r#"fo:wrap-option="wrap""#, "")] {
        for (text, align) in ["", "<text:p>Alpha beta gamma</text:p>"].into_iter().flat_map(|text| ["", "center"].map(|align| (text, align))) {
            for (name, value) in edits {
                let case = format!("{default} {own} {text} {align} {name}");
                let mut o = open(&drawing_with_area((default, own, align), text));
                let (id, shown) = (id(&o), block(&o.doc, 0));
                set_num_new(shape_mut(&mut o.doc, 0, id), name, value);
                let first = real(&o.doc, &o.bytes, &o.index).unwrap();
                let second = real(&o.doc, &first.bytes, &first.index).unwrap();
                assert!(first.edited && !second.edited, "{case}: {}", part(&second.bytes, "content.xml"));
                assert!(second.bytes == first.bytes, "{case}");
                // Another edit of the shape says nothing of the cells that the markup gives, but in data that the first one made (the one opacity of a fill has the other go).
                set_num(shape_mut(&mut o.doc, 0, id), "PinY", 5.0);
                let third = real(&o.doc, &second.bytes, &second.index).unwrap();
                let content = part(&third.bytes, "content.xml");
                assert!(content.contains("diacraft:gone") || !content.contains("TxtWidth"), "{case}: {content}");
                assert_eq!(block(&open_bytes(third.bytes).doc, 0), shown, "{case}: {content}");
            }
        }
    }
}
