//! **Another program draws no word that DiaCraft hides**: the text of a shape whose `HideText` is not 0 stands in no paragraph of the markup and comes back from DiaCraft's
//! data. So for the own text of a group, which its face would hold; for a member at any depth; and for a text that is hidden after the file was written, whoever wrote the file. A text that is
//! shown again is in the markup again.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, write_with};

use crate::ext::carry::repack;
use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, custom, move_by, open, open_bytes, part, part_bytes};
use crate::write::shapes::write_groups::{group, member};
use crate::write::shapes::write_new::{push_shape, rectangle};

/// The words that are hidden. No other text of the drawings holds one of them.
const QUIET: &str = "quiet label";

/// The styles of [`foreign`]: a graphic style for each shape, a paragraph style that sets its words to the right, a bold run and a list.
const STYLES: &str = concat!(
    r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#,
    r#"<style:style style:name="gr2" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#,
    r#"<style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
    r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#,
    r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="●"/></text:list-style>"#,
);

/// The drawing part of a content part: what a program that knows nothing of DiaCraft draws. (The data of a shape is on its style, which stands before it.)
fn body(content: &str) -> &str {
    &content[content.find("<office:body").expect("a body")..]
}

fn body_of(file: &Open) -> String {
    body(&part(&file.bytes, "content.xml")).to_owned()
}

/// `body` without the names of the graphic styles and with an empty paragraph in one form, whichever way it was written: what is left is the file's own.
fn unstyled(body: &str) -> String {
    let mut parts = body.split(" draw:style-name=\"");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str(part.split_once('"').map_or("", |(_, rest)| rest));
    }
    out.replace("></text:p>", "/>")
}

fn words(text: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() })
}

/// The characters the own text of `shape` shows.
fn plain(shape: &Shape) -> String {
    shape.text.iter().flat_map(|text| text.parts.iter()).filter_map(|part| if let TextPart::Chars(c) = part { Some(&**c) } else { None }).collect()
}

/// The shape called `name`, at any depth of the first page.
#[track_caller]
fn named<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    fn find<'s>(shapes: impl IntoIterator<Item = &'s Arc<Shape>>, name: &str) -> Option<&'s Shape> {
        shapes.into_iter().find_map(|s| if s.name_u.as_deref() == Some(name) { Some(&**s) } else { find(s.children.iter(), name) })
    }
    find(doc.pages.get(0).unwrap().shapes.iter(), name).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The top-level shape called `name` of the first page, to change.
#[track_caller]
fn named_mut<'d>(doc: &'d mut Document, name: &str) -> &'d mut Shape {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"));
    Arc::make_mut(page.shapes.get_mut(at).unwrap())
}

/// Hides the text of `shape`, or takes the cell that hides it away.
fn hide(shape: &mut Shape, hidden: bool) {
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    if hidden {
        cells.insert(CellName::new("HideText"), Cell::constant(Value::from_text("1")));
    } else {
        cells.remove("HideText");
    }
}

/// Whether the own `HideText` cell of `shape` is there and not 0.
fn hidden(shape: &Shape) -> bool {
    shape.sheet.cell("HideText").and_then(|c| c.value.as_ref()?.number()).is_some_and(|n| n != 0.0)
}

/// The `Size` of each `Character` row of `shape`, in points.
fn sizes(shape: &Shape) -> Vec<f64> {
    let rows = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Character").flat_map(|s| s.rows.iter());
    rows.filter_map(|row| row.cells.get("Size")?.value.as_ref()?.number()).map(|inches| (inches * 72.0).round()).collect()
}

/// `doc` saved into the file `over`, or as a file of its own, read again; and what was read, saved with no edit, is the same file.
#[track_caller]
fn saved(what: &str, over: Option<&Open>, doc: &Document, options: &WriteOptions) -> Open {
    let original = over.map(|o| OriginalPackage { bytes: &o.bytes, index: &o.index });
    let written = write_with(doc, original.as_ref(), options).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
    let back = open_bytes(written.bytes);
    let again = OriginalPackage { bytes: &back.bytes, index: &back.index };
    let again = write_with(&back.doc, Some(&again), options).unwrap_or_else(|e| panic!("{what}: saved again: {e}"));
    assert!(!again.edited && again.bytes == back.bytes, "{what}: what was read is saved as no edit");
    back
}

/// A group `G` of the members A and B whose own text is [`QUIET`] at 18 points, with a rectangle for its own figure when `figure`.
fn worded(first: u32, figure: bool) -> Shape {
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut g = group(first + 2, (3.0, 12.0, 11.0, 18.0), members);
    (g.name, g.name_u) = (Some(Arc::from("G")), Some(Arc::from("G")));
    g.text = Some(words(QUIET));
    let sheet = Arc::make_mut(&mut g.sheet);
    if figure {
        sheet.sections = rectangle(first, "", (0.0, 0.0, 8.0, 6.0)).sheet.sections.clone();
    }
    let mut characters = Section::new("Character", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Size"), Cell::read(None, Some("0.25"), Some("PT"), None, &mut 1_000));
    characters.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(characters));
    g
}

/// How many faces of a group `content` has: those that hold a figure, and those that hold words alone.
fn faces(content: &str) -> (usize, usize) {
    (content.matches(":face=\"1\"").count(), content.matches(":face=\"text\"").count())
}

/// The group `G` reads back with its words, their row, its members and no shape of a face.
#[track_caller]
fn assert_worded(what: &str, file: &Open, is_hidden: bool) {
    let g = named(&file.doc, "G");
    assert_eq!((plain(g).as_str(), hidden(g), g.children.len()), (QUIET, is_hidden, 2), "{what}: the words, whether hidden, the members");
    assert_eq!(sizes(g), [18.0], "{what}: the row of the words");
}

/// **A group that hides its own text writes none of it**: its face has the figure alone, and there is no face when the words were all it would hold. The words come back hidden; shown, they are in
/// the markup and no longer in the group's entry; hidden again, they leave the face.
#[test]
fn a_group_that_hides_its_own_text_writes_none_of_it_until_it_is_shown() {
    for (figure, new_file) in [(false, true), (false, false), (true, true), (true, false)] {
        let what = format!("a figure {figure}, a new file {new_file}");
        let plain_options = WriteOptions::default();
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let mut g = worded(o.index.next_id(0).unwrap(), figure);
        hide(&mut g, true);
        push_shape(&mut o.doc, g);
        let made = saved(&what, (!new_file).then_some(&o), &o.doc, &plain_options);
        assert_hidden(&what, &made, figure);

        let mut doc = made.doc.clone();
        hide(named_mut(&mut doc, "G"), false);
        let shown = saved(&format!("{what}: shown"), Some(&made), &doc, &plain_options);
        let content = part(&shown.bytes, "content.xml");
        assert_eq!(body(&content).matches(QUIET).count(), 1, "{what}: shown: {content}");
        assert_eq!(faces(&content), if figure { (1, 0) } else { (0, 1) }, "{what}: shown: one face: {content}");
        assert_worded(&format!("{what}: shown"), &shown, false);

        let mut doc = shown.doc.clone();
        hide(named_mut(&mut doc, "G"), true);
        let again = saved(&format!("{what}: hidden again"), Some(&shown), &doc, &plain_options);
        assert_hidden(&format!("{what}: hidden again"), &again, figure);
    }
}

/// The markup of `file` holds none of the hidden words of its group `G`, whose face has the `figure` alone; the document file has the words.
#[track_caller]
fn assert_hidden(what: &str, file: &Open, figure: bool) {
    let content = part(&file.bytes, "content.xml");
    assert!(!content.contains("quiet"), "{what}: no word in the content part: {content}");
    assert_eq!(faces(&content), (usize::from(figure), 0), "{what}: the face has the figure alone: {content}");
    let ours = part(&file.bytes, "DiaCraft/document.xml");
    assert_eq!(ours.matches(QUIET).count(), 1, "{what}: the words are DiaCraft's data: {ours}");
    assert_worded(what, file, true);
}

/// **What the caller names as hidden is hidden in a group too**: the `HideText` of a group that takes the cell from its master is no cell of its own.
#[test]
fn a_group_the_caller_says_hides_its_text_writes_none_of_it() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let g = worded(o.index.next_id(0).unwrap(), true);
    let page = o.doc.pages.get(0).unwrap().id;
    let options = WriteOptions { hidden_text: Arc::new([(page, g.id)].into_iter().collect()), ..WriteOptions::default() };
    push_shape(&mut o.doc, g);
    let made = saved("named by the caller", Some(&o), &o.doc, &options);
    let content = part(&made.bytes, "content.xml");
    assert!(!content.contains("quiet") && faces(&content) == (1, 0), "{content}");
    assert_worded("named by the caller", &made, false);
}

/// A member with a hidden text and a group with one, inside another group: no word of either is in the markup, and the words of the group round them are.
#[test]
fn the_hidden_words_of_members_at_any_depth_are_in_no_paragraph() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let mut a = member(first, "A", (4.0, 2.0), (2.0, 1.0));
    a.text = Some(words("quiet member"));
    hide(&mut a, true);
    let mut inner = group(first + 2, (1.0, 1.0, 7.0, 5.0), vec![a, member(first + 1, "B", (2.0, 2.0), (4.5, 2.5))]);
    (inner.name, inner.name_u, inner.text) = (Some(Arc::from("Inner")), Some(Arc::from("Inner")), Some(words("quiet group")));
    hide(&mut inner, true);
    let mut outer = group(first + 4, (3.0, 12.0, 15.0, 20.0), vec![inner, member(first + 3, "C", (3.0, 2.0), (10.0, 6.0))]);
    (outer.name, outer.name_u, outer.text) = (Some(Arc::from("Outer")), Some(Arc::from("Outer")), Some(words("Loud")));
    push_shape(&mut o.doc, outer);
    let made = saved("members", Some(&o), &o.doc, &WriteOptions::default());
    let drawn = body_of(&made);
    assert!(!drawn.contains("quiet"), "a hidden text in the markup: {drawn}");
    assert_eq!(drawn.matches(">Loud<").count(), 1, "the words that show: {drawn}");
    for (name, text, is_hidden) in [("A", "quiet member", true), ("Inner", "quiet group", true), ("Outer", "Loud", false)] {
        let read = named(&made.doc, name);
        assert_eq!((plain(read).as_str(), hidden(read)), (text, is_hidden), "{name}");
    }
}

/// A drawing that another program wrote: the custom shape `Q` with the paragraphs `quiet`, and the shape `N` with a text that stays.
fn foreign(quiet: &str) -> Drawing {
    let shape = |style: &str, name: &str, y: u32, paragraphs: &str| {
        format!(
            r#"<draw:custom-shape draw:style-name="{style}" draw:name="{name}" svg:x="1cm" svg:y="{y}cm" svg:width="6cm" svg:height="2cm">{paragraphs}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
        )
    };
    Drawing::a4().auto(STYLES).page(&format!("{}\n  {}", shape("gr1", "Q", 3, quiet), shape("gr2", "N", 7, "<text:p>Loud</text:p>")))
}

/// **A text hidden after the file was written leaves the markup with that save**, and the save that shows it again writes it where it was. All else of the drawing is the file's own.
#[test]
fn a_text_hidden_in_a_file_of_another_program_leaves_its_paragraph_and_comes_back_to_it() {
    let file = open(&foreign(r#"<text:p text:style-name="P2">quiet label</text:p>"#));
    let was = body_of(&file);
    let mut doc = file.doc.clone();
    hide(named_mut(&mut doc, "Q"), true);
    let quiet = saved("hidden", Some(&file), &doc, &WriteOptions::default());
    assert_eq!(unstyled(&body_of(&quiet)), unstyled(&was.replace(QUIET, "")), "the words are gone, and nothing else");
    assert_eq!((plain(named(&quiet.doc, "Q")).as_str(), hidden(named(&quiet.doc, "Q"))), (QUIET, true), "the shape has its words, hidden");

    let mut doc = quiet.doc.clone();
    hide(named_mut(&mut doc, "Q"), false);
    let shown = saved("shown", Some(&quiet), &doc, &WriteOptions::default());
    assert_eq!(unstyled(&body_of(&shown)), unstyled(&was), "the paragraph as at first, and all else the file's own");
    assert!(!hidden(named(&shown.doc, "Q")) && plain(named(&shown.doc, "Q")) == QUIET);
    for step in [&quiet, &shown] {
        assert_eq!(part_bytes(&step.bytes, "styles.xml"), part_bytes(&file.bytes, "styles.xml"), "the styles part is the file's own");
    }
}

/// Words of more than one paragraph and more than one look are hidden and come back with their rows.
#[test]
fn the_look_of_a_hidden_text_comes_back_with_its_words() {
    let file =
        open(&foreign(r#"<text:p text:style-name="P2">quiet <text:span text:style-name="T1">bold</text:span></text:p><text:p>second</text:p>"#));
    let look = |doc: &Document| {
        let shape = named(doc, "Q");
        let rows = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Character").flat_map(|s| s.rows.iter());
        let styles: Vec<Option<f64>> = rows.map(|row| row.cells.get("Style")?.value.as_ref()?.number()).collect();
        (shape.text.as_ref().map(|text| text.parts.clone()), styles)
    };
    let mut doc = file.doc.clone();
    hide(named_mut(&mut doc, "Q"), true);
    let quiet = saved("hidden", Some(&file), &doc, &WriteOptions::default());
    let drawn = body_of(&quiet);
    for word in ["quiet", "bold", "second"] {
        assert!(!drawn.contains(word), "the word {word:?} of a hidden text: {drawn}");
    }
    assert_eq!(look(&quiet.doc), look(&file.doc), "the words and their rows, hidden");
    let mut doc = quiet.doc.clone();
    hide(named_mut(&mut doc, "Q"), false);
    let shown = saved("shown", Some(&quiet), &doc, &WriteOptions::default());
    let drawn = body_of(&shown);
    // (The space that ends a run is an element of its own.)
    for word in [">quiet<text:s/><", ">bold<", ">second<", ">Loud<"] {
        assert!(drawn.contains(word), "the word {word:?} of a shown text: {drawn}");
    }
    assert_eq!(look(&shown.doc), look(&file.doc), "the words and their rows, shown");
}

/// Words typed while the text is hidden are in no paragraph: those of a shape with an empty one, of a shape with none, and of one whose words the file has. Shown, they are in the markup.
#[test]
fn words_typed_while_the_text_is_hidden_are_in_no_paragraph_until_it_is_shown() {
    for paragraphs in ["<text:p/>", "", "<text:p>quiet label</text:p>"] {
        let file = open(&foreign(paragraphs));
        let mut doc = file.doc.clone();
        let q = named_mut(&mut doc, "Q");
        hide(q, true);
        q.text = Some(words("quiet and new"));
        let quiet = saved(paragraphs, Some(&file), &doc, &WriteOptions::default());
        assert!(!body_of(&quiet).contains("quiet"), "{paragraphs:?}: {}", body_of(&quiet));
        assert_eq!(plain(named(&quiet.doc, "Q")), "quiet and new", "{paragraphs:?}");
        let mut doc = quiet.doc.clone();
        hide(named_mut(&mut doc, "Q"), false);
        let shown = saved(paragraphs, Some(&quiet), &doc, &WriteOptions::default());
        assert_eq!(body_of(&shown).matches(">quiet and new<").count(), 1, "{paragraphs:?}: {}", body_of(&shown));
    }
}

/// **A hidden list leaves no line in a list**, whose mark another program may draw though the line has no word. Shown, its lines are in a list again.
#[test]
fn the_lines_of_a_hidden_list_leave_no_mark() {
    let item = |line: &str| format!("<text:list-item><text:p>{line}</text:p></text:list-item>");
    let list = format!(r#"<text:list text:style-name="L1">{}{}</text:list>"#, item("quiet one"), item("quiet two"));
    let file = open(&foreign(&list));
    let mut doc = file.doc.clone();
    hide(named_mut(&mut doc, "Q"), true);
    let quiet = saved("hidden", Some(&file), &doc, &WriteOptions::default());
    let drawn = body_of(&quiet);
    assert!(!drawn.contains("quiet") && !drawn.contains("<text:list"), "neither a word nor a mark: {drawn}");
    assert_eq!(plain(named(&quiet.doc, "Q")), "quiet one\nquiet two");
    let mut doc = quiet.doc.clone();
    hide(named_mut(&mut doc, "Q"), false);
    let drawn = body_of(&saved("shown", Some(&quiet), &doc, &WriteOptions::default()));
    assert_eq!((drawn.matches("<text:list-item").count(), drawn.matches(">quiet ").count()), (2, 2), "two lines of a list: {drawn}");
}

/// The words of a group whose face another program wrote leave the face when the group hides them, and come back to it.
#[test]
fn the_words_of_a_face_in_the_file_leave_it_when_the_group_hides_them() {
    let style = |mark: &str| {
        format!(
            r#"<style:style style:name="gr8" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:face="{mark}"/></style:style>"#
        )
    };
    for (mark, figures) in [("text", 0), ("1", 1)] {
        let face = r#"<draw:custom-shape draw:style-name="gr8" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="4cm"><text:p>quiet label</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#;
        let member = r#"<draw:rect draw:name="m" svg:x="2cm" svg:y="2cm" svg:width="2cm" svg:height="1cm"/>"#;
        let file = open(&Drawing::a4().auto(&style(mark)).page(&format!(r#"<draw:g draw:name="G">{member}{face}</draw:g>"#)));
        assert_eq!(plain(named(&file.doc, "G")), QUIET, "{mark}: the face's words are the group's");
        let mut doc = file.doc.clone();
        hide(named_mut(&mut doc, "G"), true);
        let quiet = saved(mark, Some(&file), &doc, &WriteOptions::default());
        let content = part(&quiet.bytes, "content.xml");
        assert!(!content.contains(QUIET), "{mark}: {content}");
        assert_eq!(faces(&content), (figures, 0), "{mark}: {content}");
        assert_eq!((plain(named(&quiet.doc, "G")).as_str(), hidden(named(&quiet.doc, "G"))), (QUIET, true), "{mark}");
        let mut doc = quiet.doc.clone();
        hide(named_mut(&mut doc, "G"), false);
        let shown = saved(mark, Some(&quiet), &doc, &WriteOptions::default());
        assert_eq!(body_of(&shown).matches(QUIET).count(), 1, "{mark}: shown again");
        assert_eq!(plain(named(&shown.doc, "G")), QUIET, "{mark}: shown again");
    }
}

/// **A file that an older version saved keeps its words until the shape is edited**: with no edit the save is the file's bytes, and the save after an edit of that shape empties its paragraph.
#[test]
fn a_hidden_text_that_stands_in_the_file_leaves_it_with_the_next_edit_of_its_shape() {
    let cells = "&lt;Sheet&gt;&lt;Cell N=&quot;HideText&quot; V=&quot;1&quot;/&gt;&lt;/Sheet&gt;";
    let old = foreign("<text:p>quiet label</text:p>").bytes();
    let old = repack(&old, "content.xml", |content| {
        content.replacen(r#"draw:fill="none""#, &format!(r#"draw:fill="none" diacraft:version="1" diacraft:cells="{cells}""#), 1)
    });
    let file = open_bytes(old);
    let options = WriteOptions::default();
    let q = named(&file.doc, "Q");
    assert!(hidden(q) && plain(q) == QUIET, "the shape hides its words");
    let same = write_with(&file.doc, Some(&OriginalPackage { bytes: &file.bytes, index: &file.index }), &options).unwrap();
    assert!(!same.edited && same.bytes == file.bytes, "no edit, no change");
    let mut doc = file.doc.clone();
    move_by(&mut doc, 0, named(&file.doc, "N").id, 1.0, 0.0);
    assert!(body_of(&saved("the other", Some(&file), &doc, &options)).contains(QUIET), "an edit of another shape");
    let mut doc = file.doc.clone();
    move_by(&mut doc, 0, q.id, 1.0, 0.0);
    let moved = saved("moved", Some(&file), &doc, &options);
    assert!(!body_of(&moved).contains(QUIET), "{}", body_of(&moved));
    assert_eq!(plain(named(&moved.doc, "Q")), QUIET, "the words are the shape's");
    let pin = |doc: &Document| named(doc, "Q").sheet.cell("PinX").and_then(|c| c.value.as_ref()?.number()).unwrap();
    assert!((pin(&moved.doc) - pin(&file.doc) - cm(1.0)).abs() < 1e-6, "and the edit itself is saved");
}

/// `DisplayMode` 0 hides the figure of a group and none of its words, and `HideText` 0 hides nothing: the words are in the markup.
#[test]
fn a_group_that_shows_its_words_keeps_them_in_the_markup() {
    for (name, value) in [("DisplayMode", "0"), ("HideText", "0")] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let mut g = worded(o.index.next_id(0).unwrap(), true);
        Arc::make_mut(&mut g.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
        push_shape(&mut o.doc, g);
        let made = saved(name, Some(&o), &o.doc, &WriteOptions::default());
        assert_eq!(body_of(&made).matches(QUIET).count(), 1, "{name} {value}: {}", body_of(&made));
        assert_worded(name, &made, false);
    }
}
