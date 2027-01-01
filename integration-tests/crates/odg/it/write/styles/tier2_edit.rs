//! An edit of a shape of the file whose tier 2 is, or becomes, DiaCraft's (the last row of "Styles").
//!
//! What the extension carries of a shape is refreshed from the model by every save that edits the shape, so that a pose, a text or a name it carries never
//! comes back as it was, and what the file's markup cannot say of an edit (a user cell, a section, a formula) is added to it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, RawAttrs, Row, Section, SectionKey, Text, TextPart, Value};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, custom, drawing_of, move_by, open, open_bytes, part, real, shape_mut};
use crate::write::shapes::write_new::{push_shape, rectangle};
use crate::write::text::write_runs::{id_of, row_cell, set_parts, set_row, shape, the_shape};

const DARK: &str = "RGB(25,25,25)";
const RED: &str = "RGB(200,30,30)";

fn cell(formula: Option<&str>, value: &str) -> Cell {
    Cell::read(formula, Some(value), None, None, &mut 1_000)
}

/// A saved drawing whose new shape carries tier 2, and the shape's id.
fn saved_with_tier2() -> (Vec<u8>, u32) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (2.0, 3.0, 4.0, 2.0));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("mine")));
    push_shape(&mut o.doc, shape);
    (real(&o.doc, &o.bytes, &o.index).unwrap().bytes, id)
}

/// The text of the style the shape named `name` uses, in `content.xml`.
fn style_of(content: &str, name: &str) -> String {
    let at = content.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no shape {name}"));
    let open = content[..at].rfind('<').unwrap_or_default();
    let tag = &content[open..open + content[open..].find('>').unwrap_or_default()];
    let style =
        tag.split("draw:style-name=\"").nth(1).unwrap_or_else(|| panic!("no style on {tag}")).split('"').next().unwrap_or_default().to_owned();
    let start = content.find(&format!("<style:style style:name=\"{style}\"")).unwrap_or_else(|| panic!("no style {style}"));
    content[start..].split("</style:style>").next().unwrap().to_owned()
}

#[test]
fn an_edit_of_a_cell_the_file_says_through_tier_2_is_written_into_it_and_the_rest_is_as_it_was() {
    let (bytes, id) = saved_with_tier2();
    let mut o = open_bytes(bytes.clone());
    {
        let shape = shape_mut(&mut o.doc, 0, id);
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("edited")));
        sheet.cells.insert(CellName::new("Added"), cell(Some("Width*3"), "9"));
    }
    let saved = real(&o.doc, &bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let (before, after) = (part(&bytes, "content.xml"), part(&saved.bytes, "content.xml"));
    // Only the shape's style changed: the shape's element is as it was.
    let element =
        |c: &str| c.split("<draw:custom-shape draw:style-name=\"gr1\"").nth(1).unwrap().split("</draw:custom-shape>").next().unwrap().to_owned();
    assert_eq!(element(&before), element(&after));
    assert!(after.contains("edited") && !after.contains("mine"), "{after}");
    let back = open_bytes(saved.bytes.clone());
    let shape = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    assert_eq!(shape.sheet.cell("Comment").and_then(|c| c.value.as_ref()).map(Value::text), Some("edited"));
    assert_eq!(shape.sheet.cell("Added").and_then(|c| c.formula.text()), Some("Width*3"));
    // Saved again, it is no edit.
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited);
}

#[test]
fn a_section_added_to_a_shape_that_carries_no_tier_2_makes_its_own_style_carry_it() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    {
        let shape = shape_mut(&mut o.doc, 0, id);
        let sheet = Arc::make_mut(&mut shape.sheet);
        let mut prop = Section::new("Property", None);
        let mut row = Row { name: Some(Arc::from("Cost")), ..Row::default() };
        row.cells.insert(CellName::new("Value"), cell(None, "12.5"));
        prop.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(prop));
        sheet.cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("n")));
        shape.name = Some(Arc::from("Renamed"));
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let after = part(&saved.bytes, "content.xml");
    // (The new name is what `draw:name` says.)
    let style = style_of(&after, "Renamed");
    assert!(
        style.contains("diacraft:version=\"1\"") && style.contains(&format!("diacraft:id=\"{id}\"")) && style.contains("diacraft:s-Property="),
        "{style}"
    );
    let back = open_bytes(saved.bytes.clone());
    let shape = back.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(shape.id, id);
    assert!(shape.sheet.section(&SectionKey::new("Property", None)).is_some());
    assert_eq!((shape.name.as_deref(), shape.name_u.as_deref()), (Some("Renamed"), Some("s1")));
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited);
}

#[test]
fn a_carried_pin_follows_a_move_of_the_shape_and_a_carried_text_follows_a_retext() {
    // A shape whose pin is not its centre carries `LocPinX`, `LocPinY`, `PinX` and `PinY`; a move writes the frame and the carried pin follows.
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (2.0, 3.0, 4.0, 2.0));
    {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let h = 2.0 / 2.54;
        // The pin at the frame's lower left.
        sheet.cells.insert(CellName::new("LocPinX"), cell(None, "0"));
        sheet.cells.insert(CellName::new("LocPinY"), cell(None, "0"));
        sheet.cells.insert(CellName::new("PinX"), cell(None, &(2.0 / 2.54).to_string()));
        sheet.cells.insert(CellName::new("PinY"), cell(None, &((29.7 - 3.0) / 2.54 - h).to_string()));
    }
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Cp(1), TextPart::Chars(Arc::from("one"))], ..Default::default() }));
    push_shape(&mut o.doc, shape);
    let first = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let mut again = open_bytes(first.bytes.clone());
    let (pin_was, y_was) = {
        let s = again.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
        (
            s.sheet.cell("PinX").and_then(|c| c.value.as_ref()?.number()).unwrap(),
            s.sheet.cell("PinY").and_then(|c| c.value.as_ref()?.number()).unwrap(),
        )
    };
    move_by(&mut again.doc, 0, id, 1.0, 0.5);
    shape_mut(&mut again.doc, 0, id).text =
        Some(Arc::new(Text { parts: vec![TextPart::Cp(1), TextPart::Chars(Arc::from("two words"))], ..Default::default() }));
    let saved = real(&again.doc, &first.bytes, &again.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let back = open_bytes(saved.bytes.clone());
    let s = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    let num = |c: &str| s.sheet.cell(c).and_then(|c| c.value.as_ref()?.number()).unwrap();
    assert!((num("PinX") - pin_was - 1.0 / 2.54).abs() < 1e-6, "the carried pin moved: {pin_was} -> {}", num("PinX"));
    assert!((num("PinY") - y_was - 0.5 / 2.54).abs() < 1e-6);
    assert_eq!(num("LocPinX"), 0.0);
    let chars: String = s.text.as_ref().unwrap().parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect();
    assert_eq!(chars, "two words", "the carried text follows the retext");
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited);
}

/// A drawing with a new shape whose `Character` rows hold a colour formula each (which the markup cannot say, so DiaCraft's data carries the rows) and whose text is `parts`, saved into it; and
/// the shape's `ID`.
fn saved_with_text_rows(colours: &[&str], parts: Vec<TextPart>) -> (Vec<u8>, u32) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (2.0, 3.0, 4.0, 2.0));
    let mut character = Section::new("Character", None);
    for (ix, formula) in (0_u32..).zip(colours) {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("Color"), cell(Some(formula), "#191919"));
        character.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(character));
    shape.text = Some(Arc::new(Text { parts, ..Default::default() }));
    push_shape(&mut o.doc, shape);
    (real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).bytes, id)
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// The characters of the second shape of the page read from `bytes`, and the colour formula of each of its `Character` rows.
fn words_and_colours(bytes: &[u8]) -> (String, Vec<Option<String>>) {
    let back = open_bytes(bytes.to_vec());
    let shape = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    let words = shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect())
        .unwrap_or_default();
    let colours = shape
        .sheet
        .section(&SectionKey::new("Character", None))
        .map(|s| s.rows.iter().map(|r| r.cells.get("Color").and_then(|c| c.formula.text()).map(str::to_owned)).collect())
        .unwrap_or_default();
    (words, colours)
}

/// The file read from `bytes`, its second shape's text made `parts`, saved into it: the bytes, and a save of what they read as is no edit.
fn retyped(bytes: &[u8], id: u32, parts: Vec<TextPart>) -> Vec<u8> {
    let mut again = open_bytes(bytes.to_vec());
    shape_mut(&mut again.doc, 0, id).text = Some(Arc::new(Text { parts, ..Default::default() }));
    let saved = real(&again.doc, bytes, &again.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let back = open_bytes(saved.bytes.clone());
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited, "a save of what was read is no edit");
    saved.bytes
}

/// A text the file says in its characters, whose formatting the markup cannot say whole, rides in DiaCraft's data as its rows alone, with the fingerprint of the formatting that the markup had
/// (`fp-format`), which counts the characters. A retext to another length writes other characters. The old fingerprint judged the carried rows stale at the next read: the colour formula was
/// lost without a word, or, where the save also checked the shape, the save was refused as "not read back as the model has it" (a panel's symbol label after an `.odg` reopen). The
/// fingerprint is made again for the words written.
#[test]
fn the_rows_of_a_text_follow_a_retext_to_another_length_and_to_the_same() {
    let (first, id) = saved_with_text_rows(&[DARK], vec![chars("one")]);
    assert!(part(&first, "content.xml").contains("fp-format"), "the rows ride with the fingerprint of the markup's formatting");
    for words in ["one and a half", "two", "x"] {
        let saved = retyped(&first, id, vec![chars(words)]);
        assert_eq!(words_and_colours(&saved), (words.to_owned(), vec![Some(DARK.to_owned())]), "the formula rides on");
        assert!(part(&saved, "content.xml").contains("fp-format"), "{words}: the words written are fingerprinted");
    }
}

#[test]
fn the_rows_of_a_text_of_several_runs_follow_a_retext() {
    let runs = |a: &str, b: &str| vec![TextPart::Cp(0), chars(a), TextPart::Cp(1), chars(b)];
    let (first, id) = saved_with_text_rows(&[DARK, RED], runs("ab", "cd"));
    let saved = retyped(&first, id, runs("abcdefgh", "ij"));
    assert_eq!(words_and_colours(&saved), ("abcdefghij".to_owned(), vec![Some(DARK.to_owned()), Some(RED.to_owned())]));
}

/// **The fingerprint still does its work**: the words changed in the file by another program, with the data left as it was, make the carried rows stale, so that what the markup says stands.
#[test]
fn rows_whose_words_another_program_changed_after_a_retext_are_stale() {
    let (first, id) = saved_with_text_rows(&[DARK], vec![chars("one")]);
    for (words, another) in [("one and a half", "typed elsewhere, and longer than it was"), ("four", "5")] {
        let saved = retyped(&first, id, vec![chars(words)]);
        assert_eq!(words_and_colours(&saved).1, vec![Some(DARK.to_owned())], "{words}: the rows are the shape's after DiaCraft's retext");
        // (What was typed after the word in its span begins with the element of a space.)
        let written = format!(">{}<", words.replacen("one ", "one<text:s/>", 1));
        let changed = crate::ext::carry::repack(&saved, "content.xml", |xml| {
            assert!(xml.contains(&written), "{xml}");
            xml.replace(&written, &format!(">{another}<"))
        });
        let (read, colours) = words_and_colours(&changed);
        assert_eq!(read, another, "the markup's words");
        assert!(colours.iter().all(Option::is_none), "{words}: the stale rows are left out: {colours:?}");
    }
}

/// A group's own data is the document file's, keyed by the page and the group's name and number: a cell added to a group
/// is carried in a `group` entry and read back with the group, a move of the group is written, the same file saved again is no edit, and a cell taken away takes the
/// entry (and the file) away. A new **name** is written on the group's element, and the entry is found by it. A `Name` that is changed alone has no place in the file: it is refused in words and never
/// dropped.
#[test]
fn a_change_to_the_cells_and_the_name_of_a_group_is_carried_and_a_name_in_one_language_is_refused_in_words() {
    let group = concat!(
        r#"<draw:g draw:name="Grp">"#,
        r#"<draw:rect draw:name="in1" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p/></draw:rect>"#,
        r#"<draw:rect draw:name="in2" svg:x="4cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"><text:p/></draw:rect>"#,
        r#"</draw:g>"#
    );
    let o = open(&Drawing::a4().page(group));
    let id = o.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.kind == diacraft_doc::ShapeType::Group).map(|s| s.id).expect("a group");
    let mut doc = o.doc.clone();
    Arc::make_mut(&mut shape_mut(&mut doc, 0, id).sheet).cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("on a group")));
    let saved = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("a cell on a group was refused: {e}"));
    assert!(saved.edited);
    let file = part(&saved.bytes, "DiaCraft/document.xml");
    assert!(file.contains(&format!(r#"<diacraft:group page="page1" name="Grp" id="{id}">"#)) && file.contains("Comment"), "{file}");
    let back = open_bytes(saved.bytes.clone());
    let read = back.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.kind == diacraft_doc::ShapeType::Group).unwrap().clone();
    assert_eq!(read.sheet.cell("Comment").and_then(|c| c.value.as_ref().map(|v| v.text().to_owned())).as_deref(), Some("on a group"));
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited, "what was read is saved as no edit");
    // A rename is written, and the data is found by the new name.
    let mut renamed = back.doc.clone();
    let group = shape_mut(&mut renamed, 0, id);
    (group.name, group.name_u) = (Some(Arc::from("Renamed")), Some(Arc::from("Renamed")));
    let written = real(&renamed, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("a renamed group was refused: {e}"));
    assert!(written.edited && part(&written.bytes, "content.xml").contains(r#"<draw:g draw:name="Renamed">"#));
    let file = part(&written.bytes, "DiaCraft/document.xml");
    assert!(file.contains(r#"name="Renamed""#) && !file.contains(r#"name="Grp""#) && file.contains("Comment"), "{file}");
    // The name in one language alone is refused, in words.
    let mut renamed = o.doc.clone();
    shape_mut(&mut renamed, 0, id).name = Some(Arc::from("Renamed"));
    match real(&renamed, &o.bytes, &o.index) {
        Err(diacraft_odg::WriteError::Unsupported(words)) => assert!(words.contains("group") || words.contains("name"), "{words}"),
        other => panic!("expected a refusal in words: {other:?}"),
    }
    // A move of the group is no change of its own data: it is written.
    let mut moved = o.doc.clone();
    move_by(&mut moved, 0, id, 1.0, 0.0);
    assert!(real(&moved, &o.bytes, &o.index).unwrap_or_else(|e| panic!("a moved group was refused: {e}")).edited);
}

/// A drawing of one custom shape `s1` on the automatic graphic style `gr1`, whose graphic properties hold `attrs`.
fn on_style(attrs: &str) -> Drawing {
    Drawing::a4()
        .auto(&format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none" {attrs}/></style:style>"#))
        .page(
            r#"<draw:custom-shape draw:style-name="gr1" draw:name="s1" svg:x="1cm" svg:y="3cm" svg:width="4cm" svg:height="2.5cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#,
        )
}

/// The attributes of the extension a style holds for one cell `Note` of value 1, with the shape's id 5 and `more`.
fn note_attrs(version: bool, more: &str) -> String {
    let cells = "&lt;Sheet&gt;&lt;Cell N=&quot;Note&quot; V=&quot;1&quot;/&gt;&lt;/Sheet&gt;";
    format!(r#"{} diacraft:id="5" diacraft:cells="{cells}" {more}"#, if version { r#"diacraft:version="1""# } else { "" })
}

/// The graphic style `gr1` of the saved drawing, as written.
fn gr1_of(saved: &[u8]) -> String {
    let content = part(saved, "content.xml");
    let start = content.find(r#"<style:style style:name="gr1""#).unwrap_or_else(|| panic!("no style gr1: {content}"));
    content[start..].split("</style:style>").next().unwrap_or_default().to_owned()
}

/// Saves the drawing with the shape's `Note` cell set by `edit` (`None` takes it out).
fn saved_with_note(drawing: &Drawing, edit: Option<&str>) -> diacraft_odg::Written {
    let mut o = open(drawing);
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    assert_eq!(id, 5, "the shape takes the id its style carries");
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    match edit {
        Some(v) => drop(sheet.cells.insert(CellName::new("Note"), Cell::constant(Value::from_text(v)))),
        None => drop(sheet.cells.remove("Note")),
    }
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"))
}

/// The version attribute is `1` while any attribute of the extension is on the style: a style that holds the extension's attributes and no version gets it when
/// it is edited, and a cell taken out of what the style carries leaves the version for the name of what is gone.
#[test]
fn a_style_that_holds_attributes_and_no_version_gets_it_when_edited_and_a_cell_taken_out_is_gone() {
    let saved = saved_with_note(&on_style(&note_attrs(false, "")), Some("2"));
    let style = gr1_of(&saved.bytes);
    assert!(style.contains(r#"diacraft:version="1""#) && style.contains("V=&quot;2&quot;"), "{style}");
    let style = gr1_of(&saved_with_note(&on_style(&note_attrs(true, "")), None).bytes);
    assert!(style.contains(r#"diacraft:version="1""#) && style.contains(r#"diacraft:gone="c.Note""#) && !style.contains("diacraft:cells"), "{style}");
}

/// The attributes of the extension a style holds that the writer owns are decoded for an edit, and only those: a style that holds the version and a name the
/// writer does not own has nothing to decode, and one that holds a cell has one decode.
#[test]
fn a_style_is_decoded_for_an_edit_only_when_it_holds_an_attribute_the_writer_owns() {
    let decodes = |drawing: &Drawing| {
        let mut o = open(drawing);
        let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
        Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("c")));
        real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).work.tier2_decodes
    };
    assert_eq!(decodes(&on_style(r#"diacraft:version="1" diacraft:filled="1""#)), 0);
    assert_eq!(decodes(&on_style(&note_attrs(true, ""))), 1);
}

/// A style cell whose formula rides beside its attribute gives way to the value another program wrote in the attribute: the width of the line, the transparencies and where the text stands.
#[test]
fn a_width_a_transparency_and_a_text_position_set_in_libreoffice_win_over_the_carried_formulas() {
    let carried = [
        ("LineWeight", "Width*0.02", 0.04, "svg:stroke-width", "0.2in", 0.2),
        ("FillForegndTrans", "30%", 0.3, "draw:opacity", "15%", 0.85),
        ("LineColorTrans", "30%", 0.3, "svg:stroke-opacity", "15%", 0.85),
        ("VerticalAlign", "IF(Width>1,0,2)", 0.0, "draw:textarea-vertical-align", "bottom", 2.0),
    ];
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (2.0, 3.0, 4.0, 2.0));
    for (name, formula, value, ..) in carried {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::with_formula(formula, Value::from_number(value)));
    }
    push_shape(&mut o.doc, shape);
    let bytes = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).bytes;
    let cell_of = |bytes: &[u8], name: &str| {
        let o = open_bytes(bytes.to_vec());
        o.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).and_then(|s| s.sheet.cell(name).cloned())
    };
    let mut ignored = Vec::new();
    for (name, formula, _, attribute, set, wanted) in carried {
        let before = cell_of(&bytes, name).unwrap_or_else(|| panic!("{name} is read"));
        assert_eq!(before.formula.text(), Some(formula), "{name}: the formula rides while the attribute is as it was saved");
        let edit = |content: &[u8]| {
            let content = std::str::from_utf8(content).unwrap();
            let (start, rest) = content.split_once(&format!("{attribute}=\"")).unwrap_or_else(|| panic!("{attribute} is written"));
            let (_, end) = rest.split_once('"').unwrap();
            format!("{start}{attribute}=\"{set}\"{end}").into_bytes()
        };
        let entry = |name: &str, b: &[u8]| Some(if name == "content.xml" { edit(b) } else { b.to_vec() });
        let changed = crate::ext::docfile::rebuild(&bytes, entry, str::to_owned);
        let read = cell_of(&changed, name).and_then(|c| c.value.as_ref()?.number());
        if !read.is_some_and(|n| (n - wanted).abs() < 1e-6) {
            ignored.push(format!("{name}: {attribute}=\"{set}\" reads as {read:?}"));
        }
    }
    assert!(ignored.is_empty(), "the edits of the other program are not read: {ignored:#?}");
}

/// The package with each attribute `name` of its content part set to `value`, or taken out for `None`.
fn with_attribute(bytes: &[u8], name: &str, value: Option<&str>) -> Vec<u8> {
    let edit = |content: &[u8]| {
        let content = std::str::from_utf8(content).unwrap();
        let marker = format!("{name}=\"");
        let mut parts = content.split(&marker);
        let mut out = parts.next().unwrap_or_default().to_owned();
        let mut found = false;
        for part in parts {
            let (_, end) = part.split_once('"').unwrap_or_else(|| panic!("{name} is not closed"));
            if let Some(value) = value {
                out.push_str(&format!("{name}=\"{value}\""));
            }
            out.push_str(end);
            found = true;
        }
        assert!(found, "{name} is written: {content}");
        out.into_bytes()
    };
    let entry = |part: &str, b: &[u8]| Some(if part == "content.xml" { edit(b) } else { b.to_vec() });
    crate::ext::docfile::rebuild(bytes, entry, str::to_owned)
}

/// A new rectangle with `cells` as formulas and their values, saved, and its id.
fn saved_with_formulas(cells: &[(&str, &str, f64)]) -> (Vec<u8>, u32) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (2.0, 3.0, 4.0, 2.0));
    for (name, formula, value) in cells {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::with_formula(formula, Value::from_number(*value)));
    }
    push_shape(&mut o.doc, shape);
    (real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).bytes, id)
}

/// The cell `name` of shape `id` as the file reads: its formula and its number.
fn read_as(bytes: &[u8], id: u32, name: &str) -> (Option<String>, Option<f64>) {
    let o = open_bytes(bytes.to_vec());
    let shape = o.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no shape {id}"));
    let cell = shape.sheet.cell(name);
    (cell.and_then(|c| c.formula.text().map(str::to_owned)), cell.and_then(|c| c.value.as_ref()?.number()))
}

/// A margin's formula rides while the padding is as it was saved, and the padding another program set wins over it, each margin for itself.
#[test]
fn a_margin_set_in_libreoffice_wins_over_the_carried_formula() {
    let carried = [("TopMargin", "Height*0.1", 0.2), ("LeftMargin", "Width*0.05", 0.2)];
    let (bytes, id) = saved_with_formulas(&carried);
    for (name, formula, value) in carried {
        assert_eq!(read_as(&bytes, id, name), (Some(formula.to_owned()), Some(value)), "{name} as saved");
    }
    let changed = with_attribute(&bytes, "fo:padding-top", Some("0.5in"));
    assert_eq!(read_as(&changed, id, "TopMargin"), (None, Some(0.5)));
    assert_eq!(read_as(&changed, id, "LeftMargin"), (Some("Width*0.05".to_owned()), Some(0.2)), "the margin left alone");
}

/// LibreOffice writes a length to a thousandth of a centimetre and an opacity in whole percents: that rounding is no edit, and the formulas stay.
#[test]
fn a_width_a_transparency_and_a_margin_rounded_by_libreoffice_keep_the_carried_formulas() {
    let carried = [
        ("LineWeight", "Width*0.01003", 0.040_12),
        ("FillForegndTrans", "30.4%", 0.304),
        ("LineColorTrans", "29.6%", 0.296),
        ("TopMargin", "Height*0.00617", 0.012_34),
    ];
    let (bytes, id) = saved_with_formulas(&carried);
    let mut rounded = bytes;
    for (attribute, value) in [("svg:stroke-width", "0.102cm"), ("draw:opacity", "70%"), ("svg:stroke-opacity", "70%"), ("fo:padding-top", "0.031cm")]
    {
        rounded = with_attribute(&rounded, attribute, Some(value));
    }
    for (name, formula, _) in carried {
        assert_eq!(read_as(&rounded, id, name).0.as_deref(), Some(formula), "{name}");
    }
}

/// A file with no fingerprint for these cells (as 0.2.8 wrote it) opens as the one that has them, and its carried formulas are applied whatever its
/// attributes say, as before.
#[test]
fn a_file_with_no_fingerprint_for_a_width_a_transparency_or_a_margin_reads_as_before() {
    let carried = [
        ("LineWeight", "Width*0.02", 0.04),
        ("FillForegndTrans", "30%", 0.3),
        ("LineColorTrans", "30%", 0.3),
        ("VerticalAlign", "IF(Width>1,0,2)", 0.0),
        ("TopMargin", "Height*0.1", 0.2),
    ];
    let (bytes, id) = saved_with_formulas(&carried);
    let mut old = bytes.clone();
    for (name, ..) in carried {
        old = with_attribute(&old, &format!("diacraft:fp-c-{name}"), None);
    }
    for (name, formula, value) in carried {
        assert_eq!(read_as(&old, id, name), read_as(&bytes, id, name), "{name}: opens with no difference");
        assert_eq!(read_as(&old, id, name), (Some(formula.to_owned()), Some(value)), "{name}");
    }
    let edited = with_attribute(&old, "svg:stroke-width", Some("0.2in"));
    assert_eq!(read_as(&edited, id, "LineWeight"), (Some("Width*0.02".to_owned()), Some(0.04)), "no fingerprint judges it");
}

/// The line's transparency is read on steps of a half percent, and its fingerprint is of what the attribute says: a share between two steps keeps its formula.
#[test]
fn a_line_transparency_between_two_half_percents_keeps_its_formula() {
    let (bytes, id) = saved_with_formulas(&[("LineColorTrans", "29.49%", 0.294_9)]);
    assert_eq!(read_as(&bytes, id, "LineColorTrans"), (Some("29.49%".to_owned()), Some(0.294_9)));
}

/// A shape of the file given a name by a person: `Name` and `NameU` both, and the marks that say a person gave them, as `shape.rename` writes them. The element's
/// `draw:name` is the new name, the file read again gives it, and nothing else of the shape changes.
#[test]
fn a_shape_of_the_file_renamed_by_a_person_is_saved_under_its_new_name() {
    let o = open(&Drawing::a4().page(&custom("Box A", "1cm")));
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let mut doc = o.doc.clone();
    let shape = shape_mut(&mut doc, 0, id);
    shape.name = Some(Arc::from("Box B"));
    shape.name_u = Some(Arc::from("Box B"));
    shape.raw.push("IsCustomName", "1");
    shape.raw.push("IsCustomNameU", "1");
    let saved = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r#"draw:name="Box B""#) && !content.contains("Box A"), "{content}");
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(back.doc.pages.get(0).unwrap().shapes.get(0).unwrap().name.as_deref(), Some("Box B"));
}

/// The `UniqueID` that the edit of a flowchart with lanes gives its parts (`docs/commands/containers.md`) is saved as the shape holds it: one that is new, another in its
/// place, and none any more. Its name and what else its data says stay, and a save of the file read again is no edit. A group's are in its entry of DiaCraft's document file.
#[test]
fn a_unique_id_given_to_a_shape_or_a_group_of_the_file_is_saved_as_it_is_held() {
    let member = custom("In", "8cm");
    for (what, markup) in [("a shape", custom("Box", "1cm")), ("a group", format!(r#"<draw:g draw:name="Box">{member}</draw:g>"#))] {
        let mut o = open(&Drawing::a4().page(&markup));
        for unique in [Some("{D1AC0007-0000-4000-9000-000000000001}"), Some("{D1AC0007-0000-4000-9000-000000000002}"), None] {
            let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
            shape_mut(&mut o.doc, 0, id).raw = RawAttrs::from_pairs(unique.map(|unique| ("UniqueID", unique)));
            let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}, {unique:?}: the save is refused: {e}"));
            o = open_bytes(saved.bytes.clone());
            let back = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
            assert_eq!((back.raw.get("UniqueID"), back.name.as_deref()), (unique, Some("Box")), "{what}");
            let again = real(&o.doc, &o.bytes, &o.index).unwrap();
            assert!(!again.edited && again.bytes == saved.bytes, "{what}, {unique:?}: a second save is no edit");
        }
    }
}

/// The text `abcd` of the one shape, its rows set by `rows` and its parts made `parts`, saved into the file.
fn formatted(parts: Vec<TextPart>, rows: fn(&mut Open)) -> diacraft_odg::Written {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>abcd</text:p>")));
    rows(&mut o);
    set_parts(&mut o, parts);
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"))
}

/// The `Character` row 1 holds a colour by a formula, which no run's style says.
fn blue_by_formula(o: &mut Open) {
    set_row(o, "Character", 1, &[]);
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").unwrap();
    let row = Arc::make_mut(section).rows.iter_mut().find(|r| r.ix == Some(1)).unwrap();
    Arc::make_mut(row).cells.insert(CellName::new("Color"), cell(Some("RGB(0,0,255)"), "#0000ff"));
}

/// The file with the words `cd` in a span of bold, as another program makes them: a style of its own and the span round them.
fn made_bold_elsewhere(bytes: &[u8]) -> Vec<u8> {
    crate::ext::carry::repack(bytes, "content.xml", |xml| {
        assert!(xml.contains(">cd</") && xml.contains("</office:automatic-styles>"), "{xml}");
        let style = r#"<style:style style:name="Elsewhere" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style></office:automatic-styles>"#;
        xml.replace("</office:automatic-styles>", style).replace(">cd</", r#"><text:span text:style-name="Elsewhere">cd</text:span></"#)
    })
}

/// The number of the `Character` row the characters `words` of the shape's text are in.
fn row_of(o: &Open, words: &str) -> u32 {
    let mut row = 0;
    for part in the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) if c.contains(words) => break,
            _ => {}
        }
    }
    row
}

/// **Rows a save makes ride for the first time are fingerprinted**: a word another program makes bold afterwards is read bold, and the colour that a
/// formula gave is the value the file says.
#[test]
fn a_word_made_bold_elsewhere_after_a_formula_coloured_it_is_read_bold() {
    let saved = formatted(vec![TextPart::Cp(0), chars("ab"), TextPart::Cp(1), chars("cd")], blue_by_formula);
    assert!(part(&saved.bytes, "content.xml").contains("diacraft:s-Character="), "the rows ride");
    let back = open_bytes(made_bold_elsewhere(&saved.bytes));
    let row = row_of(&back, "cd");
    assert_eq!(row_cell(the_shape(&back.doc), "Character", row, "Style"), Some(1.0), "the word is bold");
    let section = the_shape(&back.doc).sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap();
    let colour = section.rows.iter().find(|r| r.ix == Some(row)).and_then(|r| r.cells.get("Color")).unwrap();
    assert_eq!(colour.formula.text(), None, "the formula is left out");
    assert_eq!(colour.value.as_ref().map(|v| v.text().to_ascii_lowercase()).as_deref(), Some("#0000ff"));
}

/// The same for each of the other reasons a text's rows ride: a cell that no attribute gives back.
#[test]
fn a_word_made_bold_elsewhere_is_read_bold_whatever_made_the_rows_ride() {
    type Case = (&'static str, Vec<TextPart>, fn(&mut Open));
    let character = || vec![TextPart::Cp(0), chars("ab"), TextPart::Cp(1), chars("cd")];
    let paragraph = || vec![TextPart::Pp(0), chars("ab\n"), TextPart::Pp(1), chars("cd")];
    let cases: [Case; 5] = [
        ("two strike-throughs", character(), |o| set_row(o, "Character", 1, &[("Strikethru", 1.0), ("DoubleStrikethrough", 1.0)])),
        ("a size of 0", character(), |o| set_row(o, "Character", 1, &[("Size", 0.0)])),
        ("a line spacing of 0", paragraph(), |o| set_row(o, "Paragraph", 1, &[("HorzAlign", 0.0), ("SpLine", 0.0)])),
        ("a later paragraph with no alignment", paragraph(), |o| set_row(o, "Paragraph", 1, &[("IndLeft", 0.5)])),
        ("a bullet's size beside no bullet", paragraph(), |o| {
            set_row(o, "Paragraph", 1, &[("HorzAlign", 0.0), ("Bullet", 0.0), ("BulletFontSize", 0.5)]);
        }),
    ];
    let mut not_bold = Vec::new();
    for (why, parts, rows) in cases {
        let saved = formatted(parts, rows);
        let xml = part(&saved.bytes, "content.xml");
        assert!(xml.contains("diacraft:s-Character=") || xml.contains("diacraft:s-Paragraph="), "{why}: the rows ride: {xml}");
        let back = open_bytes(made_bold_elsewhere(&saved.bytes));
        if row_cell(the_shape(&back.doc), "Character", row_of(&back, "cd"), "Style") != Some(1.0) {
            not_bold.push(why);
        }
    }
    assert_eq!(not_bold, Vec::<&str>::new());
}

/// **One second pass serves every shape of a save**, and a save that writes no words makes none.
#[test]
fn rows_that_first_ride_in_three_shapes_are_fingerprinted_by_one_second_pass() {
    let mut o = open(&drawing_of(3));
    let ids: Vec<u32> = o.doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect();
    for &id in &ids {
        let shape = shape_mut(&mut o.doc, 0, id);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new("Color"), cell(Some(DARK), "#191919"));
        let mut character = Section::new("Character", None);
        character.rows.push(Arc::new(row));
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|s| s.name.as_str() != "Character");
        sheet.sections.push(Arc::new(character));
        shape.text = Some(Arc::new(Text { parts: vec![chars("abcd")], ..Default::default() }));
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let stamps = |bytes: &[u8]| part(bytes, "content.xml").matches("diacraft:fp-format=").count();
    assert_eq!((saved.work.format_reads, stamps(&saved.bytes)), (1, 3), "one read of the file made, for the three shapes");
    let mut back = open_bytes(saved.bytes.clone());
    move_by(&mut back.doc, 0, ids[0], 1.0, 0.5);
    let moved = real(&back.doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!((moved.work.format_reads, stamps(&moved.bytes)), (0, 3), "a save that writes no words makes no second pass");
}
