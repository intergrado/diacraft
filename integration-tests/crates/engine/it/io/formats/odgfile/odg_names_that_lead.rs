//! **A shape that is written again names nothing that its file does not hold**. A save takes out what no shape of the drawing names, and Undo brings back a shape whose
//! style is gone from the file by then: the style is written again as the file said it, under its own name where that is free.

use diacraft_container::xml::{El, Node, parse};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::pictures::pictures::real_png;
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, open_bytes_in, package, part_names, part_of};

const NUMBER: &str = r#"xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0""#;
const PRESENTATION: &str = r#"xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0""#;
const TABLE: &str = r#"xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0""#;
/// The name of a common style, and of what it is made of.
const STANDARD: &str = r#"<style:style style:name="standard" style:family="graphic"/>"#;
const WORDS: &str = "<text:p>Lighthouse</text:p>";
/// A picture of vectors.
const VECTORS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30"><rect width="40" height="30" fill="#1e78c8"/></svg>"##;
/// The attributes of a style that name something of `office:styles`, with the element that defines it.
const PARTS_OF_A_LOOK: [(&str, &str); 7] = [
    ("draw:stroke-dash", "draw:stroke-dash"),
    ("draw:fill-gradient-name", "draw:gradient"),
    ("draw:fill-hatch-name", "draw:hatch"),
    ("draw:fill-image-name", "draw:fill-image"),
    ("draw:opacity-name", "draw:opacity"),
    ("draw:marker-start", "draw:marker"),
    ("draw:marker-end", "draw:marker"),
];

/// A drawing whose first shape uses one kind of name.
#[derive(Default)]
struct Case {
    kind: &'static str,
    automatic: String,
    common: String,
    shapes: String,
    pictures: &'static [&'static str],
    /// The shape is no one that Change Shape takes.
    stays: bool,
}

/// The two parts of a package that name styles, and the common styles.
struct Parts {
    content: El,
    styles: El,
    entries: Vec<String>,
}

type Step = (&'static str, Value);

impl Parts {
    fn of(bytes: &[u8]) -> Parts {
        let part = |name: &str| parse(part_of(bytes, name).as_bytes()).unwrap();
        Parts { content: part("content.xml"), styles: part("styles.xml"), entries: part_names(bytes) }
    }

    /// The style of `family` called `name` that a name in `part` finds.
    fn style<'p>(&'p self, part: &'p El, (of, name): (&str, &str)) -> Option<&'p El> {
        let automatic = part.elements().filter(|el| el.name == "office:automatic-styles");
        let common = self.styles.elements().filter(|el| el.name == "office:styles");
        automatic.chain(common).flat_map(El::elements).find(|el| family(el) == Some(of) && attr(el, "style:name") == Some(name))
    }

    /// Each name that leads to nothing the package holds.
    fn lost(&self) -> Vec<String> {
        let common: Vec<&El> = self.styles.elements().filter(|el| el.name == "office:styles").flat_map(El::elements).collect();
        let layers: Vec<&str> = every(&self.styles).into_iter().filter(|el| el.name == "draw:layer").filter_map(|el| attr(el, "draw:name")).collect();
        let mut lost = Vec::new();
        for part in [&self.content, &self.styles] {
            for el in every(part) {
                let mut note = |what: &str, name: &str| lost.push(format!("{}: {what} {name}", el.name));
                for (family, name) in named(el).into_iter().filter(|name| self.style(part, *name).is_none()) {
                    note(family, name);
                }
                let parent = family(el).zip(attr(el, "style:parent-style-name"));
                if let Some((of, name)) = parent
                    && !common.iter().any(|style| family(style) == Some(of) && attr(style, "style:name") == Some(name))
                {
                    note("parent", name);
                }
                for (key, definition) in PARTS_OF_A_LOOK.iter().filter(|_| el.name.ends_with("-properties")) {
                    if let Some(name) = attr(el, key).filter(|name| !name.is_empty())
                        && !common.iter().any(|made| made.name == *definition && attr(made, "draw:name") == Some(name))
                    {
                        note(key, name);
                    }
                }
                if let Some(name) = attr(el, "draw:layer").filter(|name| !layers.contains(name)) {
                    note("layer", name);
                }
                if let Some(name) =
                    attr(el, "xlink:href").filter(|name| name.starts_with("Pictures/") && !self.entries.iter().any(|entry| entry == name))
                {
                    note("picture", name);
                }
            }
        }
        lost
    }

    /// The side at which the paragraph style `name` puts words that run from left to right, where it says one.
    fn side(&self, name: &str) -> Option<&str> {
        let properties = self.style(&self.content, ("paragraph", name)).into_iter().flat_map(El::elements);
        let side = properties.filter(|el| el.name == "style:paragraph-properties").find_map(|el| attr(el, "fo:text-align"))?;
        Some(match side {
            "start" => "left",
            "end" => "right",
            _ => side,
        })
    }

    /// The side at which the words of the shape `el` begin: the one of its first paragraph, and else the one that the shape names a style for.
    fn side_of_words(&self, el: &El) -> Option<&str> {
        let first = every(el).into_iter().find(|el| el.name == "text:p").and_then(|el| attr(el, "text:style-name"));
        first.and_then(|name| self.side(name)).or_else(|| self.side(attr(el, "draw:text-style-name")?))
    }

    /// Where the words of the shapes stand, and all that the styles of a table, a link and a ruby text say, in the order of the file.
    fn said(&self) -> Vec<String> {
        let mut said = Vec::new();
        for el in every(&self.content) {
            // (A frame of words is written again as a shape, so its element is another one. A group and a page only hold others. A line that is written again names a style of the save's own for its
            // words: with no words, what its row says is in DiaCraft's data.)
            let has_words = || every(el).iter().flat_map(|el| &el.children).any(|node| matches!(node, Node::Text(_)));
            let is_silent = matches!(el.name.as_str(), "draw:line" | "draw:connector") && !has_words();
            if el.name.starts_with("draw:") && !is_silent && !matches!(el.name.as_str(), "draw:page" | "draw:g" | "draw:text-box") {
                said.extend(self.side_of_words(el).map(|side| format!("words: {side}")));
            }
            let is_kept = |of: &str| of.starts_with("table") || matches!(el.name.as_str(), "text:a" | "text:ruby");
            for (of, name) in named(el).into_iter().filter(|(of, _)| is_kept(of)) {
                let attrs = self.style(&self.content, (of, name)).into_iter().flat_map(El::elements).flat_map(|el| &el.attrs);
                let mut says: Vec<String> = attrs.map(|(key, value)| format!("{key}={value}")).collect();
                says.sort();
                said.push(format!("{} {of}: {}", el.name, says.join(" ")));
            }
        }
        said
    }

    /// The styles that shapes name for their texts and that put words at another side than the one of the first paragraph.
    fn at_another_side(&self) -> Vec<&str> {
        let all = every(&self.content).into_iter();
        let named = all.filter_map(|el| Some((el, attr(el, "draw:text-style-name")?)));
        named.filter(|(el, name)| self.side(name).is_some_and(|side| self.side_of_words(el) != Some(side))).map(|(_, name)| name).collect()
    }
}

/// The graphic style `own`, with the properties `more`.
fn look(more: &str) -> String {
    look_under("standard", more)
}

fn look_under(parent: &str, more: &str) -> String {
    format!(
        r#"<style:style style:name="own" style:family="graphic" style:parent-style-name="{parent}"><style:graphic-properties draw:textarea-vertical-align="middle" draw:auto-grow-height="false" {more}/></style:style>"#
    )
}

fn paragraph(name: &str, says: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="paragraph"><style:paragraph-properties {says}/></style:style>"#)
}

fn centred(name: &str) -> String {
    paragraph(name, r#"fo:text-align="center""#)
}

fn at_the_end(name: &str) -> String {
    paragraph(name, r#"fo:text-align="end""#)
}

fn letters(name: &str) -> String {
    format!(
        r##"<style:style style:name="{name}" style:family="text"><style:text-properties fo:color="#cc0000" fo:font-weight="bold"/></style:style>"##
    )
}

fn list(name: &str) -> String {
    format!(
        r##"<text:list-style style:name="{name}"><text:list-level-style-bullet text:level="1" text:bullet-char="●"><style:list-level-properties text:min-label-width="0.6cm"/><style:text-properties fo:color="#cc0000"/></text:list-level-style-bullet></text:list-style>"##
    )
}

/// A box with the attributes `named`, holding `words`.
fn a_box(named: &str, words: &str) -> String {
    box_at(3, named, words)
}

fn box_at(x: u32, named: &str, words: &str) -> String {
    format!(
        r#"<draw:custom-shape draw:style-name="own" {named} svg:width="4cm" svg:height="3cm" svg:x="{x}cm" svg:y="3cm">{words}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
    )
}

/// An element of the drawing called `name` in the frame of the box, with the attributes `named`, holding `inside`.
fn framed(name: &str, named: &str, inside: &str) -> String {
    format!(r#"<draw:{name} draw:style-name="own" {named} svg:width="4cm" svg:height="3cm" svg:x="3cm" svg:y="3cm">{inside}</draw:{name}>"#)
}

fn callout(named: &str) -> String {
    framed("caption", &format!(r#"{named} draw:caption-point-x="-1cm" draw:caption-point-y="3cm""#), WORDS)
}

fn image(name: &str) -> String {
    format!(r#"<draw:image xlink:href="{name}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#)
}

fn file(case: &Case) -> Vec<u8> {
    let mut drawing = Drawing::new().common(&format!("{STANDARD}{}", case.common));
    drawing.auto.clone_from(&case.automatic);
    let drawing = drawing.page(&case.shapes);
    let styles = drawing.styles_xml().replace("</draw:layer-set>", r#"<draw:layer draw:name="extra"/></draw:layer-set>"#);
    let mut files = vec![
        ("content.xml".to_owned(), drawing.content_xml().into_bytes()),
        ("styles.xml".to_owned(), styles.into_bytes()),
        ("meta.xml".to_owned(), drawing.meta_xml().into_bytes()),
    ];
    let picture = |size: u32, name: &str| if name.ends_with(".svg") { VECTORS.to_owned().into_bytes() } else { real_png(size, size) };
    files.extend((3..).zip(case.pictures).map(|(size, name)| ((*name).to_owned(), picture(size, name))));
    package(DRAWING, files)
}

/// What the page shows: each element of its picture with what is said of it, but the names that parts of the picture have in it. (A save names a group that comes back, and a group with a name stands
/// in a `g` of its own, which says nothing else.)
fn drawn(s: &mut Session) -> Vec<String> {
    let dir = Dir::new();
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    let mut shown = Vec::new();
    let picture = parse(&dir.read("page.svg")).unwrap();
    let mut waiting = vec![&picture];
    while let Some(el) = waiting.pop() {
        let said = el.attrs.iter().filter(|(name, value)| name != "id" && !value.contains('#') || value.len() == 7);
        let said = said.fold(el.name.clone(), |all, (name, value)| format!("{all} {name}={value}"));
        if said != "g" {
            shown.push(said);
        }
        for node in el.children.iter().rev() {
            match node {
                Node::El(inner) if !matches!(inner.name.as_str(), "title" | "desc") => waiting.push(inner),
                Node::Text(text) if !text.trim().is_empty() => shown.push(text.clone()),
                _ => {}
            }
        }
    }
    shown
}

fn attr<'e>(el: &'e El, name: &str) -> Option<&'e str> {
    el.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
}

/// `el` and everything in it, in the order of the file.
fn every(el: &El) -> Vec<&El> {
    let mut all = vec![el];
    for inner in el.elements() {
        all.extend(every(inner));
    }
    all
}

/// The styles that `el` names, each with its family.
fn named(el: &El) -> Vec<(&'static str, &str)> {
    let of_text = match el.name.as_str() {
        "text:p" | "text:h" => "paragraph",
        "text:list" => "list",
        "text:ruby" => "ruby",
        _ => "text",
    };
    let of_drawing = if el.name == "draw:page" { "drawing-page" } else { "graphic" };
    let of_table = match el.name.as_str() {
        "table:table" => "table",
        "table:table-column" => "table-column",
        "table:table-row" => "table-row",
        _ => "table-cell",
    };
    let names = [
        ("draw:style-name", of_drawing),
        ("draw:text-style-name", "paragraph"),
        ("text:style-name", of_text),
        ("text:visited-style-name", "text"),
        ("table:style-name", of_table),
        ("style:list-style-name", "list"),
        ("style:data-style-name", "data"),
    ];
    names.into_iter().filter_map(|(name, family)| Some((family, attr(el, name)?))).filter(|(_, name)| !name.is_empty()).collect()
}

fn family(style: &El) -> Option<&str> {
    match style.name.as_str() {
        "style:style" => attr(style, "style:family"),
        "text:list-style" => Some("list"),
        name if name.starts_with("number:") => Some("data"),
        _ => None,
    }
}

/// Makes the first shape of `case` another one or takes it away by `edit`, and saves; then takes that back and saves, makes it again and saves, and takes it back and saves. Each time, every name in the
/// file leads to something, the drawing in it shows what the session shows, and a shape that is back names styles that say what the file said.
#[track_caller]
fn names_lead(case: &Case, edit: &Step) {
    let what = |turn: usize| format!("{}, {}, save {turn}", case.kind, edit.0);
    let start = file(case);
    let said = Parts::of(&start).said();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &start);
    assert_eq!(Parts::of(&start).lost(), [""; 0], "{}", case.kind);
    let first = drawn(&mut s);
    run(&mut s, edit.0, edit.1.clone());
    let edited = drawn(&mut s);
    for (turn, step) in (1..).zip([None, Some("edit.undo"), Some("edit.redo"), Some("edit.undo")]) {
        if let Some(step) = step {
            run(&mut s, step, json!({}));
        }
        let is_back = turn % 2 == 0;
        save(&mut s);
        let bytes = dir.read("a.odg");
        let parts = Parts::of(&bytes);
        assert_eq!(parts.lost(), [""; 0], "{}: {}", what(turn), part_of(&bytes, "content.xml"));
        let shown = drawn(&mut open_bytes_in(&Dir::new(), "b.odg", &bytes));
        assert_eq!(shown, if is_back { &first[..] } else { &edited[..] }, "{}", what(turn));
        if is_back {
            assert_eq!(parts.said(), said, "{}: {}", what(turn), part_of(&bytes, "content.xml"));
            assert_eq!(parts.at_another_side(), [""; 0], "{}: {}", what(turn), part_of(&bytes, "content.xml"));
        }
    }
}

#[track_caller]
fn all_names_lead(cases: &[Case]) {
    for case in cases {
        if !case.stays {
            names_lead(case, &("shape.change", json!({ "ids": [1], "stencil": "basic", "master": "ellipse" })));
        }
        names_lead(case, &("shape.delete", json!({ "ids": [1] })));
    }
}

/// The box names a paragraph style for its text that centres the words, and its paragraph names none: the words keep to one line, and stand where that style puts them.
#[test]
fn words_stand_where_they_stood_when_a_shape_is_back_after_a_save() {
    let case = Case {
        automatic: look(r#"draw:auto-grow-width="true" fo:wrap-option="no-wrap""#) + &centred("P2"),
        shapes: a_box(r#"draw:text-style-name="P2""#, "<text:p><text:span>Lighthouse</text:span></text:p>"),
        ..Case::default()
    };
    all_names_lead(&[case]);
}

#[test]
fn the_style_that_a_shape_names_for_its_text_is_there_after_undo_and_redo() {
    let named = r#"draw:text-style-name="P2""#;
    let own_words = |style: &str| format!(r#"<text:p text:style-name="{style}">Lighthouse</text:p>"#);
    let case = |kind, automatic: String, shapes| Case { kind, automatic: look("") + &automatic, shapes, ..Case::default() };
    let line = r#"<draw:line draw:style-name="own" draw:text-style-name="P2" svg:x1="3cm" svg:y1="3cm" svg:x2="9cm" svg:y2="6cm"><text:p>Lighthouse</text:p></draw:line>"#;
    let path = r#"svg:viewBox="0 0 4000 3000" svg:d="M0 0h4000v3000h-3000z""#;
    let under = r#"<style:style style:name="P2" style:family="paragraph" style:parent-style-name="Words"><style:paragraph-properties fo:text-align="center"/></style:style>"#;
    let large = r#"<style:style style:name="Words" style:family="paragraph"><style:text-properties fo:font-size="30pt"/></style:style>"#;
    all_names_lead(&[
        case("the text's alone", centred("P2"), a_box(named, WORDS)),
        case(
            "a paragraph of its own",
            centred("P2") + &paragraph("P3", r#"fo:text-align="center" fo:text-indent="0cm""#),
            a_box(named, &own_words("P3")),
        ),
        case("a paragraph at the end", centred("P2") + &at_the_end("P3"), a_box(named, &own_words("P3"))),
        case("no words", centred("P2"), a_box(named, "")),
        case("a rectangle", at_the_end("P2"), framed("rect", named, WORDS)),
        Case { stays: true, ..case("a line", at_the_end("P2"), line.to_owned()) },
        case("a path", at_the_end("P2"), framed("path", &format!("{named} {path}"), WORDS)),
        Case { common: large.to_owned(), ..case("a style above it", under.to_owned(), a_box(named, WORDS)) },
        Case { common: centred("Middle"), ..case("a common style", String::new(), a_box(r#"draw:text-style-name="Middle""#, WORDS)) },
        case("two shapes", centred("P2"), a_box(named, WORDS) + &box_at(9, named, WORDS)),
    ]);
}

#[test]
fn the_styles_of_words_are_there_after_undo_and_redo() {
    let case = |kind, automatic: String, words: &str| Case { kind, automatic: look("") + &automatic, shapes: a_box("", words), ..Case::default() };
    let part = r#"<text:p>Light<text:span text:style-name="T1">house</text:span></text:p>"#;
    let item = |list: &str, paragraph: &str| {
        format!(r#"<text:list text:style-name="{list}"><text:list-item><text:p{paragraph}>Lighthouse</text:p></text:list-item></text:list>"#)
    };
    let of_a_list = r#"<style:style style:name="P3" style:family="paragraph" style:list-style-name="L1"/>"#;
    let ruby = r#"<style:style style:name="Ru1" style:family="ruby"><style:ruby-properties style:ruby-align="center"/></style:style>"#;
    let read_as = r#"<text:p>Light<text:ruby text:style-name="Ru1"><text:ruby-base>house</text:ruby-base><text:ruby-text text:style-name="T1">home</text:ruby-text></text:ruby></text:p>"#;
    let link = r#"<text:p>Light<text:a xlink:href="https://example.com/" xlink:type="simple" text:style-name="T1" text:visited-style-name="T2">house</text:a></text:p>"#;
    let year = format!(r#"<number:date-style {NUMBER} style:name="D1"><number:year number:style="long"/></number:date-style>"#);
    let date = r#"<text:p>On <text:date style:data-style-name="D1" text:date-value="2020-05-17" text:fixed="true">2020</text:date></text:p>"#;
    all_names_lead(&[
        case("a paragraph", paragraph("P3", r#"fo:text-align="end" fo:margin-left="0.3cm""#), r#"<text:p text:style-name="P3">Lighthouse</text:p>"#),
        case("letters", letters("T1"), part),
        case("a list", at_the_end("P3") + &list("L1"), &item("L1", r#" text:style-name="P3""#)),
        case("the list of a paragraph", format!("{of_a_list}{}", list("L1")), r#"<text:p text:style-name="P3">Lighthouse</text:p>"#),
        Case { common: list("Dots"), ..case("a common list", String::new(), &item("Dots", "")) },
        case("a ruby text", format!("{ruby}{}", letters("T1")), read_as),
        case("a link", letters("T1") + &letters("T2"), link),
        case("a date", year, date),
    ]);
}

#[test]
fn what_a_look_is_made_of_is_there_after_undo_and_redo() {
    let case =
        |kind, says: &str, common: &str| Case { kind, automatic: look(says), common: common.to_owned(), shapes: a_box("", WORDS), ..Case::default() };
    let line = r#"<draw:line draw:style-name="own" svg:x1="3cm" svg:y1="3cm" svg:x2="9cm" svg:y2="6cm"/>"#;
    let green = r##"draw:fill="solid" draw:fill-color="#00aa88""##;
    let arrows =
        r#"draw:stroke="solid" draw:marker-start="Tip" draw:marker-start-width="0.5cm" draw:marker-end="Block" draw:marker-end-width="0.4cm""#;
    let markers = r#"<draw:marker draw:name="Tip" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/><draw:marker draw:name="Block" svg:viewBox="0 0 20 20" svg:d="M0 0h20v20h-20z"/>"#;
    let near = format!(
        r#"<style:style style:name="Near" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {green}/></style:style>"#
    );
    all_names_lead(&[
        case("a color", green, ""),
        Case { automatic: look_under("Near", ""), ..case("a style above it", "", &near) },
        case(
            "a dash",
            r#"draw:stroke="dash" draw:stroke-dash="Short" svg:stroke-width="0.1cm""#,
            r#"<draw:stroke-dash draw:name="Short" draw:style="rect" draw:dots1="2" draw:dots1-length="0.3cm" draw:distance="0.15cm"/>"#,
        ),
        case(
            "a gradient",
            r#"draw:fill="gradient" draw:fill-gradient-name="Dusk""#,
            r##"<draw:gradient draw:name="Dusk" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="30deg" draw:border="0%"/>"##,
        ),
        case(
            "a hatch",
            r#"draw:fill="hatch" draw:fill-hatch-name="Lines""#,
            r##"<draw:hatch draw:name="Lines" draw:style="single" draw:color="#cc0000" draw:distance="0.2cm" draw:rotation="450"/>"##,
        ),
        Case {
            pictures: &["Pictures/tile.png"],
            ..case(
                "a tile",
                r#"draw:fill="bitmap" draw:fill-image-name="Tile" style:repeat="repeat""#,
                r#"<draw:fill-image draw:name="Tile" xlink:href="Pictures/tile.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#,
            )
        },
        case(
            "an opacity",
            &format!(r#"{green} draw:opacity-name="Fade""#),
            r#"<draw:opacity draw:name="Fade" draw:style="linear" draw:start="10%" draw:end="90%" draw:angle="0" draw:border="0%"/>"#,
        ),
        Case { shapes: line.to_owned(), stays: true, ..case("arrowheads", arrows, markers) },
        Case { shapes: a_box(r#"draw:layer="extra""#, WORDS), ..case("a layer", "", "") },
    ]);
}

#[test]
fn what_frames_and_groups_name_is_there_after_undo_and_redo() {
    let named = r#"draw:text-style-name="P2""#;
    let case = |kind, automatic: String, shapes| Case { kind, automatic: look("") + &automatic, shapes, stays: true, ..Case::default() };
    let words = r#"<draw:text-box><text:p text:style-name="P3">Light<text:span text:style-name="T1">house</text:span></text:p></draw:text-box>"#;
    let click = format!(
        r##"<office:event-listeners><presentation:event-listener {PRESENTATION} script:event-name="dom:click" presentation:action="show" xlink:href="#page1" xlink:type="simple"/></office:event-listeners>"##
    );
    let group = format!(r#"<draw:g draw:style-name="own">{}{}</draw:g>"#, a_box(named, WORDS), box_at(9, named, WORDS));
    let glued = r#"<draw:connector draw:style-name="own" draw:text-style-name="P2" svg:x1="7cm" svg:y1="4.5cm" svg:x2="12cm" svg:y2="9cm" draw:start-shape="id1" draw:start-glue-point="1"><text:p/></draw:connector>"#;
    all_names_lead(&[
        case("words in a frame", centred("P2") + &at_the_end("P3") + &letters("T1"), framed("frame", named, words)),
        Case { pictures: &["Pictures/one.png"], ..case("a picture", String::new(), framed("frame", "", &image("Pictures/one.png"))) },
        Case {
            pictures: &["Pictures/one.svg", "Pictures/two.png"],
            ..case(
                "a picture of vectors and its stand-in",
                String::new(),
                framed("frame", "", &(image("Pictures/one.svg") + &image("Pictures/two.png"))),
            )
        },
        case("a callout", centred("P2"), callout(named)),
        case("a click", String::new(), a_box("", &format!("{WORDS}{click}"))),
        case("a group", centred("P2"), group),
        case("a glued line", centred("P2"), a_box(r#"xml:id="id1" draw:id="id1" draw:text-style-name="P2""#, WORDS) + glued),
    ]);
}

/// A dashed line that the drawing gave a shape of the file, and a save wrote, has its form and its ends when the shape is taken away, the drawing saved, and the shape is back.
#[test]
fn a_look_given_after_the_file_was_opened_is_back_after_a_save() {
    let named = r#"draw:text-style-name="P2""#;
    for (kind, shape) in [
        ("a box", a_box(named, WORDS)),
        ("a callout", callout(named)),
        ("a frame", framed("frame", named, &format!("<draw:text-box>{WORDS}</draw:text-box>"))),
    ] {
        let case = Case { automatic: look("") + &centred("P2"), shapes: shape, ..Case::default() };
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &file(&case));
        run(&mut s, "shape.format", json!({ "ids": [1], "line": "#0000cc", "weight": 3, "pattern": 4 }));
        save(&mut s);
        let shown = drawn(&mut s);
        for step in ["shape.delete", "edit.undo"] {
            run(&mut s, step, if step == "edit.undo" { json!({}) } else { json!({ "ids": [1] }) });
            save(&mut s);
        }
        let bytes = dir.read("a.odg");
        assert_eq!(Parts::of(&bytes).lost(), [""; 0], "{kind}");
        assert_eq!(drawn(&mut open_bytes_in(&Dir::new(), "b.odg", &bytes)), shown, "{kind}: {}", part_of(&bytes, "content.xml"));
    }
}

/// A table is no shape of a master and takes no line of its own: it is taken away, and the words of its first cell are changed.
#[test]
fn the_styles_of_a_table_are_there_after_every_save() {
    let cells = r##"<style:style style:name="co1" style:family="table-column"><style:table-column-properties style:column-width="2cm"/></style:style><style:style style:name="ro1" style:family="table-row"><style:table-row-properties style:row-height="1cm"/></style:style><style:style style:name="ce1" style:family="table-cell"><style:graphic-properties draw:fill="solid" draw:fill-color="#ffcc00"/></style:style>"##;
    let table = format!(
        r#"<table:table {TABLE}><table:table-column table:style-name="co1" table:number-columns-repeated="2"/><table:table-row table:style-name="ro1"><table:table-cell table:style-name="ce1"><text:p text:style-name="P3">a</text:p></table:table-cell><table:table-cell table:style-name="ce1"><text:p>b</text:p></table:table-cell></table:table-row></table:table>"#
    );
    let case = Case { kind: "a table", automatic: look("") + &at_the_end("P3") + cells, shapes: framed("frame", "", &table), ..Case::default() };
    names_lead(&case, &("shape.delete", json!({ "ids": [1] })));
    names_lead(&case, &("shape.set_text", json!({ "id": 2, "text": "Pier" })));
}

/// The style of the first box is taken out with it, and a new box is given a style by its name's number: the first box, which is back, has a style that centres its words, and the new one has its own.
#[test]
fn a_name_that_another_style_has_taken_is_not_the_name_of_a_shape_that_is_back() {
    let case = Case { automatic: look("") + &centred("P1"), shapes: a_box(r#"draw:text-style-name="P1""#, WORDS), ..Case::default() };
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file(&case));
    run(&mut s, "shape.delete", json!({ "ids": [1] }));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    let new = run(&mut s, "shape.draw", json!({ "page": 0, "tool": "rectangle", "points": [[4.0, 5.0], [6.0, 6.0]] }));
    let id = new["ids"][0].as_u64().or_else(|| new["id"].as_u64()).unwrap();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Pier" }));
    run(&mut s, "text.format", json!({ "ids": [id], "align": "right" }));
    for _ in 0..2 {
        let shown = drawn(&mut s);
        save(&mut s);
        let bytes = dir.read("a.odg");
        let parts = Parts::of(&bytes);
        assert_eq!(parts.lost(), [""; 0]);
        assert!(parts.said().contains(&"words: center".to_owned()), "{:?}", parts.said());
        assert_eq!(drawn(&mut open_bytes_in(&Dir::new(), "b.odg", &bytes)), shown);
        run(&mut s, "shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.0 }));
    }
}

/// Two boxes name one style. One becomes an ellipse, and the words of the other are put to one side, in one save: each keeps what it shows.
#[test]
fn a_style_of_two_shapes_is_not_changed_for_the_one_that_is_written_again() {
    let named = r#"draw:text-style-name="P2""#;
    let words = r#"<text:p text:style-name="P2">Lighthouse</text:p>"#;
    let case = Case {
        automatic: look(r#"draw:auto-grow-width="true" fo:wrap-option="no-wrap""#) + &centred("P2"),
        shapes: a_box(named, words) + &box_at(9, named, words),
        ..Case::default()
    };
    for (changed, aligned) in [(1, 2), (2, 1)] {
        for align in ["left", "right"] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &file(&case));
            run(&mut s, "shape.change", json!({ "ids": [changed], "stencil": "basic", "master": "ellipse" }));
            run(&mut s, "text.format", json!({ "ids": [aligned], "align": align }));
            for undone in [false, true] {
                if undone {
                    run(&mut s, "edit.undo", json!({}));
                    run(&mut s, "edit.undo", json!({}));
                }
                let shown = drawn(&mut s);
                save(&mut s);
                let bytes = dir.read("a.odg");
                assert_eq!(Parts::of(&bytes).lost(), [""; 0]);
                assert_eq!(drawn(&mut open_bytes_in(&Dir::new(), "b.odg", &bytes)), shown, "{changed} changed, {aligned} at the {align}, {undone}");
            }
        }
    }
}

/// Two boxes name a style that the file does not have. One has its words put to the right and becomes an ellipse: the style that this makes is not the one that the other names.
#[test]
fn a_name_that_the_file_has_no_style_of_is_given_to_no_other_style() {
    for name in ["P7", "mine"] {
        let named = format!(r#"draw:text-style-name="{name}""#);
        let case = Case { automatic: look(""), shapes: a_box(&named, WORDS) + &box_at(9, &named, WORDS), ..Case::default() };
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &file(&case));
        run(&mut s, "text.format", json!({ "ids": [1], "align": "right" }));
        run(&mut s, "shape.change", json!({ "ids": [1], "stencil": "basic", "master": "ellipse" }));
        let shown = drawn(&mut s);
        save(&mut s);
        let bytes = dir.read("a.odg");
        assert_eq!(Parts::of(&bytes).lost().len(), 1, "{}", part_of(&bytes, "content.xml"));
        assert_eq!(drawn(&mut open_bytes_in(&Dir::new(), "b.odg", &bytes)), shown, "{}", part_of(&bytes, "content.xml"));
    }
}
