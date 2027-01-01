//! The lists of a text that an undo brings back after a save took its shape out of the file: the lines stand in the lists they were read in, and the list styles that
//! these name say what the file said, with the styles that they name themselves.

use std::sync::Arc;

use diacraft_container::xml::{El, Node, parse};
use diacraft_doc::Document;
use diacraft_odg::SaveNote;

use crate::support::drawing::Drawing;
use crate::write::package::write_picture::{entry_names, named, save};
use crate::write::plan::deleted_entries::without;
use crate::write::plan::write_core::{Open, PNG, open, part, part_bytes, shape_mut};

const RED: &str = r##"<style:style style:name="T9" style:family="text"><style:text-properties fo:color="#cc0000"/></style:style>"##;

/// The styles of a package: the automatic ones of `content.xml` and the common ones.
struct Styles(Vec<El>);

impl Styles {
    fn of(bytes: &[u8]) -> Styles {
        let holds_styles = |el: &&El| matches!(el.name.as_str(), "office:automatic-styles" | "office:styles");
        let of = |name: &str| parse(part(bytes, name).as_bytes()).unwrap();
        let (content, styles) = (of("content.xml"), of("styles.xml"));
        let automatic = content.elements().filter(holds_styles);
        let common = styles.elements().filter(|el| el.name == "office:styles");
        Styles(automatic.chain(common).flat_map(El::elements).cloned().collect())
    }

    /// `el` as it says things: a style that it names is what that style says, a name of its own and a declaration are nothing, and a paragraph is its characters.
    fn said(&self, el: &El) -> String {
        let style = |list: bool, name: &str| {
            let named = |el: &&El| attr(el, "style:name") == Some(name) && (el.name == "text:list-style") == list;
            self.0.iter().find(named).map_or_else(|| format!("no {name}"), |style| self.said(style))
        };
        if el.name == "text:p" {
            let words = |el: &El| {
                el.children.iter().filter_map(|node| if let Node::Text(text) = node { Some(text.clone()) } else { None }).collect::<String>()
            };
            return format!("({})", every(el).into_iter().map(words).collect::<String>());
        }
        let mut says = el.name.clone();
        for (name, value) in el.attrs.iter().filter(|(name, _)| !matches!(name.as_str(), "xml:id" | "style:name") && !name.starts_with("xmlns:")) {
            let value = if name == "text:style-name" { style(el.name == "text:list", value) } else { value.clone() };
            says += &format!(" {name}={value}");
        }
        el.elements().fold(says, |all, inner| format!("{all} [{}]", self.said(inner)))
    }
}

/// The box `name`, `x` cm from the left, with the text `words`.
fn a_box(name: &str, x: u32, words: &str) -> String {
    format!(
        r#"<draw:custom-shape draw:name="{name}" svg:x="{x}cm" svg:y="2cm" svg:width="4cm" svg:height="3cm">{words}<draw:enhanced-geometry draw:type="rectangle"/></draw:custom-shape>"#
    )
}

/// A bullet in a color, with the indent and the text style of a level of its own.
fn bullet(level: u32, color: &str) -> String {
    format!(
        r##"<text:list-level-style-bullet text:level="{level}" text:style-name="T9" text:bullet-char="●"><style:list-level-properties text:min-label-width="0.{level}cm"/><style:text-properties fo:color="{color}"/></text:list-level-style-bullet>"##
    )
}

fn list_style(name: &str, levels: &str) -> String {
    format!(r#"<text:list-style style:name="{name}">{levels}</text:list-style>"#)
}

/// A list of the style `style` with the items `items`.
fn list(style: &str, items: &[&str]) -> String {
    let items: String = items.iter().map(|item| format!("<text:list-item>{item}</text:list-item>")).collect();
    format!(r#"<text:list xml:id="list1" text:style-name="{style}">{items}</text:list>"#)
}

fn every(el: &El) -> Vec<&El> {
    let mut all = vec![el];
    for inner in el.elements() {
        all.extend(every(inner));
    }
    all
}

fn attr<'e>(el: &'e El, name: &str) -> Option<&'e str> {
    el.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
}

/// What each outermost list of `content.xml` says, in the order of the file.
fn lists(bytes: &[u8]) -> Vec<String> {
    fn outermost<'e>(el: &'e El, out: &mut Vec<&'e El>) {
        if el.name == "text:list" {
            return out.push(el);
        }
        el.elements().for_each(|inner| outermost(inner, out));
    }
    let content = parse(part(bytes, "content.xml").as_bytes()).unwrap();
    let mut found = Vec::new();
    outermost(&content, &mut found);
    let styles = Styles::of(bytes);
    found.into_iter().map(|el| styles.said(el)).collect()
}

/// The file of `o` after a save of it as `doc`, and the notes of that save.
#[track_caller]
fn saved(doc: &Document, o: &Open) -> (Open, Vec<SaveNote>) {
    let done = save(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    (Open { bytes: done.bytes, doc: doc.clone(), index: done.index }, done.notes)
}

/// Takes the box `a` of `drawing` away and saves, and brings it back and saves: the lists say what they said, no note is made, and a save after it changes nothing. Gives the file.
#[track_caller]
fn comes_back(what: &str, drawing: &Drawing) -> Vec<u8> {
    let o = open(drawing);
    let (gone, _) = saved(&without(&o.doc, &["a"]), &o);
    let (back, notes) = saved(&o.doc, &gone);
    let content = part(&back.bytes, "content.xml");
    let sorted = |bytes: &[u8]| {
        let mut said = lists(bytes);
        said.sort();
        said
    };
    assert_eq!(sorted(&back.bytes), sorted(&o.bytes), "{what}: {content}");
    assert_eq!(notes, [], "{what}: {content}");
    assert!(!save(&o.doc, &back.bytes, &back.index).unwrap().edited, "{what}: the drawing is the file's again");
    back.bytes
}

#[test]
fn a_list_that_an_undo_brought_back_has_the_style_it_was_read_with() {
    let auto = RED.to_owned() + &list_style("L1", &bullet(1, "#00aa00"));
    let bytes = comes_back("a bullet", &Drawing::a4().auto(&auto).page(&a_box("a", 2, &list("L1", &["<text:p>Lighthouse</text:p>"]))));
    let content = part(&bytes, "content.xml");
    assert!(content.contains(&list_style("L1", &bullet(1, "#00aa00"))) && content.contains(RED), "under their own names: {content}");
    assert_eq!(content.matches("<text:list-style ").count(), 1, "{content}");
}

#[test]
fn every_kind_of_list_comes_back() {
    let words = |words: &str| format!("<text:p>{words}</text:p>");
    let number = r#"<text:list-level-style-number text:level="1" style:num-format="i" style:num-prefix="(" style:num-suffix=")" text:start-value="3" text:display-levels="1"><style:list-level-properties text:space-before="0.4cm" text:min-label-width="0.9cm" fo:text-align="end"/></text:list-level-style-number>"#;
    let one = |style: &str| a_box("a", 2, &list(style, &[&words("Lighthouse"), &words("Pier")]));
    let of = |levels: &str, shapes: &str| Drawing::a4().auto(&(RED.to_owned() + &list_style("L1", levels))).page(shapes);
    comes_back("numbers", &of(number, &one("L1")));

    let deep = list("L1", &[&(words("Coast") + &list("L1", &[&(words("Harbour") + &list("L1", &[&words("Pier")]))])), &words("Sea")])
        .replace(r#" xml:id="list1""#, "");
    let levels = bullet(1, "#00aa00") + &bullet(2, "#0000aa") + &bullet(3, "#aa00aa");
    comes_back("three levels", &of(&levels, &a_box("a", 2, &deep)));

    let two = one("L1") + &a_box("b", 9, &list("L1", &[&words("Harbour")]).replace("list1", "list2"));
    let bytes = comes_back("two boxes on one style", &of(&bullet(1, "#00aa00"), &two));
    assert_eq!(part(&bytes, "content.xml").matches("<text:list-style ").count(), 1);

    comes_back(
        "a common style",
        &Drawing::a4().auto(RED).common(&list_style("Dots", &bullet(1, "#00aa00").replace(r#" text:style-name="T9""#, ""))).page(&one("Dots")),
    );

    let start = one("L1").replacen("<text:list-item>", r#"<text:list-item text:start-value="7">"#, 1);
    comes_back("a start value", &of(number, &start));
}

/// The picture that a level shows is a part of the package, which goes with the style and is back with it.
#[test]
fn a_list_with_a_picture_for_its_mark_comes_back_with_the_picture() {
    let level = r#"<text:list-level-style-image text:level="1" xlink:href="Pictures/dot.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"><style:list-level-properties style:vertical-pos="middle" style:vertical-rel="line" fo:width="0.3cm" fo:height="0.3cm"/></text:list-level-style-image>"#;
    let mut drawing = Drawing::a4().auto(&list_style("L1", level)).page(&a_box("a", 2, &list("L1", &["<text:p>Lighthouse</text:p>"])));
    drawing.files.push(("Pictures/dot.png".to_owned(), PNG.to_vec()));
    let bytes = comes_back("a picture", &drawing);
    assert_eq!(part_bytes(&bytes, "Pictures/dot.png"), PNG, "{:?}", entry_names(&bytes));
}

/// The name that the list style had is another style's by the time the box is back.
#[test]
fn a_list_style_whose_name_is_taken_is_written_under_another() {
    let auto = RED.to_owned() + &list_style("L1", &bullet(1, "#00aa00"));
    let o = open(
        &Drawing::a4().auto(&auto).page(&(a_box("a", 2, &list("L1", &["<text:p>Lighthouse</text:p>"])) + &a_box("b", 9, "<text:p>Pier</text:p>"))),
    );
    let (gone, _) = saved(&without(&o.doc, &["a"]), &o);
    let other = list_style("L1", r#"<text:list-level-style-number text:level="1" style:num-format="A"/>"#);
    let content = part(&gone.bytes, "content.xml").replace("</office:automatic-styles>", &format!("{other}</office:automatic-styles>"));
    let content = content.replace("<text:p>Pier</text:p>", &list("L1", &["<text:p>Pier</text:p>"]));
    let mut drawing = crate::write::plan::write_core::open_bytes(with_content(&gone.bytes, &content));
    let mut doc = drawing.doc.clone();
    let id = drawing.index.next_id(0).unwrap();
    let mut shape = named(&o.doc, "a").clone();
    shape.id = id;
    crate::write::shapes::write_new::push_shape(&mut doc, shape);
    // (The styles that the drawing keeps of its file are those of the drawing the box is of.)
    doc.ext.make_mut().odf.styles = o.doc.ext.get().unwrap().odf.styles.clone();
    drawing.doc = doc.clone();
    let (back, notes) = saved(&doc, &drawing);
    let content = part(&back.bytes, "content.xml");
    let said = lists(&back.bytes);
    assert!(content.contains(&other), "{content}");
    assert!(said.iter().any(|list| *list == lists(&o.bytes)[0]), "{said:?}");
    assert_eq!(notes, [], "{content}");
}

/// A line that is given another mark by the time it is back is in a list of its own, and what the mark of the file said beside it is counted, once.
#[test]
fn a_line_with_another_mark_leaves_the_list_and_the_note_says_so() {
    let auto = RED.to_owned() + &list_style("L1", &bullet(1, "#00aa00"));
    let o = open(&Drawing::a4().auto(&auto).page(&a_box("a", 2, &list("L1", &["<text:p>Lighthouse</text:p>", "<text:p>Pier</text:p>"]))));
    let (gone, _) = saved(&without(&o.doc, &["a"]), &o);
    let mut doc = o.doc.clone();
    let id = named(&doc, "a").id;
    let sheet = Arc::make_mut(&mut shape_mut(&mut doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Paragraph").unwrap();
    for row in Arc::make_mut(section).rows.iter_mut() {
        let row = Arc::make_mut(row);
        row.cells
            .insert(diacraft_doc::CellName::new("BulletStr"), diacraft_doc::Cell::with_formula("\"-\"", Some(diacraft_doc::Value::from_text("-"))));
    }
    let (back, notes) = saved(&doc, &gone);
    let content = part(&back.bytes, "content.xml");
    assert!(content.contains(r#"text:bullet-char="-""#) && !content.contains("#00aa00"), "{content}");
    let left: Vec<&SaveNote> = notes.iter().filter(|note| matches!(note, SaveNote::StyleAttributesNotWritten { .. })).collect();
    assert_eq!(left.len(), 1, "{notes:?}");
}

/// Boxes that share one list style have it once, however many of them come back, and the work of the save is linear in them.
#[test]
fn a_list_style_of_many_boxes_is_written_once() {
    let auto = RED.to_owned() + &list_style("L1", &bullet(1, "#00aa00"));
    let many = |count: usize| {
        let boxes: String = (0..count)
            .map(|at| a_box(&format!("b{at}"), 2, &list("L1", &["<text:p>Lighthouse</text:p>"]).replace("list1", &format!("list{at}"))))
            .collect();
        let o = open(&Drawing::a4().auto(&auto).page(&boxes));
        let names: Vec<String> = (0..count).map(|at| format!("b{at}")).collect();
        let (gone, _) = saved(&without(&o.doc, &names.iter().map(String::as_str).collect::<Vec<_>>()), &o);
        let done = save(&o.doc, &gone.bytes, &gone.index).unwrap();
        let content = part(&done.bytes, "content.xml");
        assert_eq!((content.matches("<text:list-style ").count(), content.matches(r#"text:style-name="L1""#).count()), (1, count));
        done.work.cells_compared
    };
    let (few, more) = (many(20), many(80));
    assert!(more < few * 5, "{few} steps for 20 boxes and {more} for 80");
}

/// The package `bytes` with `content` for its content.
fn with_content(bytes: &[u8], content: &str) -> Vec<u8> {
    let files = entry_names(bytes).into_iter().filter(|name| name != "mimetype").map(|name| {
        let held = if name == "content.xml" { content.as_bytes().to_vec() } else { part_bytes(bytes, &name) };
        (name, held)
    });
    crate::support::build::write(Some(crate::support::build::DRAWING), &files.collect::<Vec<_>>())
}
