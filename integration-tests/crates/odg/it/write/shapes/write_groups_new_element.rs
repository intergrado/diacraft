//! A group that a save writes in a new element (a copy of it, or the same group cut and pasted), and one that is given words, are what the file holds after the save, and the save after it with nothing
//! changed is no edit.
//!
//! The `odg_write` fuzz target found the first with the 24 bytes `21 0a ff 0e 60 34 6f 41 6d 63 50 61 50 61 67 65 57 69 64 74 68 74 0a 0a`: a template of ODF 1.0, whose page of centimetres is given a
//! group of members in inches; the group is given a fill, and a page is added that holds a copy of it. The save of that wrote `units="IN"` in the copy's entry of DiaCraft's document file, and the save
//! after it, with nothing changed, took the attribute out again: an edit. The causes:
//!
//! - A save does not know the unit in which it is about to write the first member of a new group, so it names the group's own unit in case the two differ. The save after it knows, and would name
//!   none. A list of units that the file holds and that is true stays now.
//! - Two groups of one name were compared by their entries alone. A group of the file has its look and its glue points from its markup, so the entry of a group that was cut and pasted, whose new
//!   element has no such markup, was found the same, and was not written: the file lost the group's fill and a glue point of its own that no connector used.
//! - A group with words is measured by the face that holds them, and has what the face says of them. The save compared it with the group that a person typed them on, and took the difference for data.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Row, Section, SectionKey, Shape, Text, TextPart, Value};
use diacraft_odg::{ShapeIndex, WriteError};

use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{num_of, open_bytes, part, real, set_num};

/// The automatic style a group names: a solid red fill.
pub(super) const GR1: &str =
    r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000"/></style:style>"##;

/// The margins that the default style gives the words of every shape, and a style sheet that gives another one.
const PADDED: &str = concat!(
    r#"<style:default-style style:family="graphic"><style:graphic-properties fo:padding-top="0.125cm" fo:padding-bottom="0.125cm" fo:padding-left="0.25cm" fo:padding-right="0.25cm"/>"#,
    r#"</style:default-style><style:style style:name="padded" style:family="graphic"><style:graphic-properties fo:padding-left="0.4cm"/></style:style>"#
);

pub(super) const NAMED: &str = r#" draw:name="Box""#;
pub(super) const STYLED: &str = r#" draw:style-name="gr1""#;
pub(super) const FILL: &str = "#091B3F";
/// The units a member of the page of centimetres is written in, each with how many of it a centimetre is.
pub(super) const UNITS: [(&str, f64); 3] = [("cm", 1.0), ("mm", 10.0), ("in", 0.4)];

/// A drawing that a person has open, and the file it was last saved in.
pub(super) struct Opened {
    pub(super) doc: Document,
    pub(super) bytes: Vec<u8>,
    index: ShapeIndex,
}

impl Opened {
    pub(super) fn new(bytes: Vec<u8>) -> Opened {
        let open = open_bytes(bytes);
        Opened { doc: open.doc, bytes: open.bytes, index: open.index }
    }

    /// Saves the drawing into its file, and says whether that was an edit.
    pub(super) fn try_save(&mut self) -> Result<bool, WriteError> {
        let saved = real(&self.doc, &self.bytes, &self.index)?;
        (self.bytes, self.index) = (saved.bytes, saved.index);
        Ok(saved.edited)
    }

    fn save(&mut self, what: &str) -> bool {
        self.try_save().unwrap_or_else(|e| panic!("{what}: {e}"))
    }

    /// Saves the drawing, which is an edit, and again with nothing changed, which is none.
    pub(super) fn saves_once(&mut self, what: &str) {
        assert!(self.save(what), "{what}: the change is an edit");
        let was = self.bytes.clone();
        for turn in ["again", "a third time"] {
            assert!(!self.save(what) && self.bytes == was, "{what}: saved {turn} with nothing changed, it is an edit");
        }
    }

    /// The first page of the drawing.
    pub(super) fn page(&mut self) -> &mut Page {
        Arc::make_mut(self.doc.pages.get_mut(0).expect("a page"))
    }

    /// The group that the first page starts with.
    pub(super) fn group(&mut self) -> &mut Shape {
        Arc::make_mut(self.page().shapes.get_mut(0).expect("the group"))
    }

    pub(super) fn set(&mut self, cell: &str, value: Value) {
        Arc::make_mut(&mut self.group().sheet).cells.insert(CellName::new(cell), Cell::constant(value));
    }

    pub(super) fn type_words(&mut self, words: &str) {
        self.group().text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    }

    /// The first group's words in bold.
    fn embolden(&mut self) {
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new("Style"), Cell::constant(Value::from_number(1.0).expect("a number")));
        let mut characters = Section::new("Character", None);
        characters.rows.push(Arc::new(row));
        Arc::make_mut(&mut self.group().sheet).sections.push(Arc::new(characters));
    }

    fn move_group(&mut self) {
        let x = num_of(self.group(), "PinX");
        set_num(self.group(), "PinX", x + 1.0);
    }

    /// Adds a page that holds a copy of the group.
    fn copy_to_a_page(&mut self) {
        let mut copy = Page::new(self.doc.pages.iter().map(|page| page.id).max().unwrap_or(0) + 1, "Copy");
        copy.sheet = Arc::clone(&self.page().sheet);
        let mut group = Arc::new(self.group().clone());
        number(&mut group, &mut 1);
        copy.shapes.push(group);
        self.doc.pages.push(Arc::new(copy));
    }

    /// The group as cut and pasted: the same but for its `ID` and those of its members.
    fn cut_and_paste(&mut self) {
        number(self.page().shapes.get_mut(0).expect("the group"), &mut 400);
    }
}

/// A group of the attributes `attrs`, a title and a glue point of its own where `points` asks for them, and two members in `unit` at `y` centimetres.
pub(super) fn group_at(y: f64, attrs: &str, (unit, per_cm): (&str, f64), points: bool) -> String {
    let member = |x: f64| {
        let [x, y, side] = [x, y, 2.0].map(|cm| format!("{}{unit}", cm * per_cm));
        format!(
            concat!(
                r#"<draw:custom-shape svg:x="{x}" svg:y="{y}" svg:width="{side}" svg:height="{side}"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" "#,
                r#"draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
            ),
            x = x,
            y = y,
            side = side
        )
    };
    let own = if points { r#"<svg:title>A pump</svg:title><draw:glue-point draw:id="4" svg:x="1cm" svg:y="1cm"/>"# } else { "" };
    format!("<draw:g{attrs}>{own}{}{}</draw:g>", member(1.0), member(4.0))
}

/// A file of one page with one group ([`group_at`]).
pub(super) fn file(attrs: &str, unit: (&str, f64), points: bool) -> Vec<u8> {
    Drawing::a4().auto(GR1).page(&group_at(5.0, attrs, unit, points)).bytes()
}

/// Numbers `shape` and its members from `next` on.
fn number(shape: &mut Arc<Shape>, next: &mut u32) {
    let shape = Arc::make_mut(shape);
    shape.id = *next;
    *next += 1;
    for at in 0..shape.children.len() {
        number(shape.children.get_mut(at).expect("a member"), next);
    }
}

fn text_of(shape: &Shape) -> String {
    let parts = shape.text.iter().flat_map(|text| text.parts.iter());
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect::<String>().trim().to_owned()
}

/// What a person sees of the group beside its place: its color in capitals, the unit its width is shown in, its words, and how many connection points it has.
fn seen(shape: &Shape) -> (Option<String>, Option<String>, String, usize) {
    let color = shape.sheet.cell("FillForegnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_uppercase());
    let unit = shape.sheet.cell("Width").and_then(|cell| cell.unit.as_ref()).map(ToString::to_string);
    let points = shape.sheet.section(&SectionKey::new("Connection", None)).map_or(0, |section| section.rows.len());
    (color, unit, text_of(shape), points)
}

/// The file reads as the drawing: each group with its color, its unit, its words and its points. (The unit of a group with no name has no place in a flat drawing, and none in a
/// package when the group has a look or a point of its own.)
pub(super) fn reads_as_the_drawing(drawing: &mut Opened, what: &str) -> Opened {
    let back = Opened::new(drawing.bytes.clone());
    let packed = drawing.bytes.starts_with(b"PK");
    assert_eq!(back.doc.pages.len(), drawing.doc.pages.len(), "{what}: the pages");
    for (page, was) in back.doc.pages.iter().zip(drawing.doc.pages.iter()) {
        let of_group = |shape: &Shape| {
            let (color, unit, words, points) = seen(shape);
            let unit = unit.filter(|_| shape.name.is_some() || (packed && color.is_none() && points == 4));
            (color, unit, words, points, shape.children.len())
        };
        let groups = |page: &Page| page.shapes.iter().map(|shape| of_group(shape)).collect::<Vec<_>>();
        assert_eq!(groups(page), groups(was), "{what}: the groups of page {}", was.name);
    }
    back
}

/// **The find of the fuzz target**: a page with a copy of a group that was given a fill, whose members are in another unit than the page. (A group given words, and one given nothing, too.)
#[test]
fn a_copy_of_a_group_in_another_unit_than_its_page_is_saved_once() {
    for unit in UNITS {
        for given in ["nothing", "a fill", "words"] {
            let what = format!("members in {}, given {given}", unit.0);
            let mut drawing = Opened::new(file(NAMED, unit, false));
            match given {
                "a fill" => drawing.set("FillForegnd", Value::from_text(FILL)),
                "words" => drawing.type_words("A pump"),
                _ => {}
            }
            drawing.save(&what);
            drawing.copy_to_a_page();
            drawing.saves_once(&what);
            let mut back = reads_as_the_drawing(&mut drawing, &what);
            assert!(!back.save(&what), "{what}: opened again and saved with nothing changed, it is an edit");
        }
    }
}

/// **A group that is cut and pasted keeps what the markup gave it**: its fill, its title and the glue point of its own, which are in its entry once its element is another.
#[test]
fn a_group_cut_and_pasted_keeps_its_fill_its_title_and_its_glue_point() {
    for unit in UNITS {
        let what = format!("members in {}", unit.0);
        let mut drawing = Opened::new(file(&format!("{NAMED}{STYLED}"), unit, true));
        assert_eq!(seen(drawing.group()).0.as_deref(), Some("#FF0000"));
        assert_eq!(seen(drawing.group()).3, 5, "the four of every shape, and the glue point");
        drawing.cut_and_paste();
        drawing.saves_once(&what);
        reads_as_the_drawing(&mut drawing, &what);
        assert!(part(&drawing.bytes, "content.xml").contains("<svg:title>A pump</svg:title>"), "{what}: the title");
        // The copy stays as it is when another edit follows.
        drawing.move_group();
        drawing.saves_once(&what);
        reads_as_the_drawing(&mut drawing, &what);
    }
}

/// **A group with no name that is given words can be saved again**: what the file gives it with them is not taken for data that a person gave a group with no key. Its look is the markup's, and
/// the words are the face's, with their rows.
#[test]
fn a_group_with_no_name_that_is_given_words_is_saved_again() {
    for unit in UNITS {
        for (style, points) in [("", false), ("", true), (STYLED, false), (STYLED, true)] {
            for (bold, opened) in [(false, false), (false, true), (true, false), (true, true)] {
                let what = format!("members in {}, style {style:?}, a glue point {points}, bold {bold}, opened again {opened}", unit.0);
                let mut drawing = Opened::new(file(style, unit, points));
                drawing.type_words("A pump");
                if bold {
                    drawing.embolden();
                }
                drawing.saves_once(&what);
                let back = reads_as_the_drawing(&mut drawing, &what);
                if opened {
                    drawing = back;
                }
                drawing.move_group();
                drawing.saves_once(&what);
                let mut back = reads_as_the_drawing(&mut drawing, &what);
                let characters = back.group().sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.rows.first().cloned());
                let style = characters.and_then(|row| row.cells.get("Style").and_then(|cell| cell.value.as_ref()?.number()));
                assert_eq!(style == Some(1.0), bold, "{what}: the look of the words");
            }
        }
    }
}

/// **The unit of one group with no name is no data of another**: the entry that names it has a place among the groups with no name, and says nothing of the look that the next one has from its markup.
#[test]
fn a_group_with_no_name_is_saved_beside_one_whose_unit_the_file_names() {
    let page = format!("{}{}", group_at(5.0, "", UNITS[1], false), group_at(12.0, STYLED, UNITS[1], false));
    let mut drawing = Opened::new(Drawing::a4().auto(GR1).page(&page).bytes());
    drawing.type_words("A pump");
    drawing.saves_once("words on the first");
    assert!(part(&drawing.bytes, "DiaCraft/document.xml").contains(r#"nth="1""#), "the first group has an entry for its unit");
    drawing.page().name = Arc::from("Pumps");
    drawing.saves_once("the page has another name");
    reads_as_the_drawing(&mut drawing, "the page has another name");
}

/// **Words that are deleted again leave the group as it was**, with the unit it is shown in: the reader measures the group by its first member once the face is gone. A drawing that was opened with the
/// words holds the margins of the face for them after that, which are no data while the group has the same without them, at this save and at each one after it.
#[test]
fn a_group_whose_words_are_deleted_again_is_saved_once() {
    for unit in UNITS {
        for (attrs, points) in [("", false), ("", true), (STYLED, false), (STYLED, true), (NAMED, true)] {
            for opened in [false, true] {
                let what = format!("members in {}, attributes {attrs:?}, a glue point {points}, opened again {opened}", unit.0);
                words_come_and_go(file(attrs, unit, points), opened, &what);
            }
        }
    }
}

/// Gives the first group of the file `bytes` words, saves it, deletes them, saves it again and then moves the group, each saved once. With `opened` the drawing is opened between the two.
fn words_come_and_go(bytes: Vec<u8>, opened: bool, what: &str) -> Opened {
    let mut drawing = Opened::new(bytes);
    drawing.type_words("A pump");
    drawing.saves_once(what);
    if opened {
        drawing = Opened::new(drawing.bytes);
    }
    drawing.group().text = None;
    drawing.saves_once(what);
    reads_as_the_drawing(&mut drawing, what);
    drawing.move_group();
    drawing.saves_once(what);
    reads_as_the_drawing(&mut drawing, what);
    drawing
}

/// **The margins that the style sheets of the file give its groups are no data either**: they are on the face with the words, and the group has them from its style sheet when the words are gone. So it
/// is in a flat drawing, which has no place for data of a group. A margin of the group's own is refused in both as it was. (A flat drawing takes no new face on a style sheet other than the default.)
#[test]
fn the_margins_of_a_style_sheet_are_no_data_of_a_group_whose_words_are_deleted() {
    let own = GR1.replace(r#"style:name="gr1""#, r#"style:name="gr1" style:parent-style-name="padded""#);
    for (auto, parent, flat) in [(GR1, "the default style", true), (own.as_str(), "a style sheet of its own", false)] {
        for (attrs, points) in [("", false), (STYLED, false), (STYLED, true)] {
            let drawing = Drawing::a4().common(PADDED).auto(auto).page(&group_at(5.0, attrs, UNITS[1], points));
            let package = [(drawing.bytes(), "package", "a group with no name")];
            let flat = flat.then(|| (Flat::of(&drawing).bytes(), "flat", "a flat file keeps none of it"));
            for (bytes, form, refusal) in package.into_iter().chain(flat) {
                for opened in [false, true] {
                    let what = format!("{form}, margins of {parent}, attributes {attrs:?}, a glue point {points}, opened again {opened}");
                    let mut drawing = words_come_and_go(bytes.clone(), opened, &what);
                    drawing.set("LeftMargin", Value::from_number(0.2).expect("a number"));
                    let said = drawing.try_save().map_err(|e| e.to_string()).unwrap_err();
                    assert!(said.contains(refusal), "{what}: {said}");
                }
            }
        }
    }
}

/// **A margin that a person gave the words of a group in a flat drawing is on the face, and goes with it**: the save that deletes the words is refused, since no place is left for the margin, and is made
/// once the group has the margin of its style sheet again.
#[test]
fn a_margin_of_words_that_are_deleted_in_a_flat_drawing_is_refused_at_once() {
    for (attrs, opened) in [("", false), ("", true), (STYLED, false), (STYLED, true), (NAMED, true)] {
        let what = format!("attributes {attrs:?}, opened again {opened}");
        let mut drawing = Opened::new(Flat::of(&Drawing::a4().auto(GR1).page(&group_at(5.0, attrs, UNITS[1], false))).bytes());
        drawing.type_words("A pump");
        drawing.set("LeftMargin", Value::from_number(0.2).expect("a number"));
        drawing.saves_once(&what);
        if opened {
            drawing = Opened::new(drawing.bytes);
        }
        drawing.group().text = None;
        let said = drawing.try_save().map_err(|e| e.to_string()).unwrap_err();
        assert!(said.contains("a flat file keeps none of it"), "{what}: {said}");
        let usual = drawing.doc.styles.get(0).and_then(|root| root.sheet.cell("LeftMargin").cloned()).expect("the margin of the root");
        Arc::make_mut(&mut drawing.group().sheet).cells.insert(CellName::new("LeftMargin"), usual);
        drawing.saves_once(&what);
        drawing.move_group();
        drawing.saves_once(&what);
    }
}

/// **What is refused is refused at the save that would lose it, and never at one after it**: the bold of words that are gone has no face to ride on, and a group with no name has no entry for it. A fill
/// and a margin that a person gave it are refused as they were.
#[test]
fn data_that_a_group_with_no_name_cannot_keep_is_refused_at_once() {
    let with_words = || {
        let mut drawing = Opened::new(file(STYLED, UNITS[1], false));
        drawing.type_words("A pump");
        drawing
    };
    let mut bold = with_words();
    bold.embolden();
    bold.saves_once("bold words");
    bold.group().text = None;
    let mut filled = with_words();
    filled.saves_once("words");
    let mut margins = Opened::new(filled.bytes.clone());
    filled.set("FillForegnd", Value::from_text(FILL));
    margins.set("LeftMargin", Value::from_number(0.2).expect("a number"));
    for (what, mut drawing) in [("the words of bold rows are deleted", bold), ("a fill", filled), ("a margin", margins)] {
        let was = drawing.bytes.clone();
        let said = drawing.try_save().map_err(|e| e.to_string()).unwrap_err();
        assert!(said.contains("a group with no name that is unique among the page's groups"), "{what}: {said}");
        assert_eq!(drawing.bytes, was, "{what}: the file is as it was");
    }
}
