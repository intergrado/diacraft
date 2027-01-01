//! The look of the words of a shape added to an `.odg`: a save into the file writes the runs, the paragraphs, the lists and the fields as markup,
//! so that another program shows them, and DiaCraft reads each cell back as it was. An automatic style is found by what it says or is new, and a copied text keeps its links and its marks.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, RowKey, SectionKey, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::pictures::pictures::real_png;
use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, four, look, save, save_loose};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in};

const BOLD: &str = "fo:font-weight=\"bold\"";
const RED: &str = "fo:color=\"#ff0000\"";

/// The style of the paragraphs of the second drawing, called as an empty style of [`four`] is.
const OTHER_P1: &str = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#;

const PLAN: &str = "href=\"https://example.org/plan\">the plan</text:a><text:bookmark text:name=\"here\"/>";

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The drawing of four rectangles, opened from a package (`a.odg`) or from a flat file (`a.fodg`).
fn open_four(dir: &Dir, name: &str) -> Session {
    let bytes = if name.ends_with(".fodg") { four().flat_bytes() } else { four().bytes() };
    open_bytes_in(dir, name, &bytes)
}

/// The content of the file `name`: the part of a package, or the flat file itself.
fn content(dir: &Dir, name: &str) -> String {
    let bytes = dir.read(name);
    if name.ends_with(".fodg") { String::from_utf8(bytes).unwrap() } else { content_of(&bytes) }
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn id(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().unwrap_or_else(|| panic!("no id: {made}"))).unwrap()
}

/// A rectangle put on the page `page` at (`x`, 5), with the words `text`: dropped from a stencil, and drawn in a flat drawing, which has no place for the master that a drop brings.
fn rectangle_on(s: &mut Session, page: u32, x: f64, text: &str) -> u32 {
    let flat = s.path().is_some_and(|path| path.extension().is_some_and(|ext| ext == "fodg"));
    let made = if flat {
        run(s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[x - 1.0, 4.5], [x + 1.0, 5.5]] }))
    } else {
        run(s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": x, "y": 5.0 }))
    };
    run(s, "shape.set_text", json!({ "id": id(&made), "page": page, "text": text }));
    id(&made)
}

/// [`rectangle_on`] the first page.
fn rectangle(s: &mut Session, text: &str) -> u32 {
    let page = page_of(s);
    rectangle_on(s, page, 4.0, text)
}

fn bold_and_red(s: &mut Session, id: u32) {
    let page = page_of(s);
    run(s, "text.format", json!({ "ids": [id], "page": page, "bold": true, "size": 24, "color": "#ff0000" }));
}

/// The automatic style `name` of `family`.
#[track_caller]
fn style<'c>(content: &'c str, family: &str, name: &str) -> &'c str {
    let head = format!("<style:style style:name=\"{name}\" style:family=\"{family}\"");
    let from = content.find(&head).unwrap_or_else(|| panic!("no {family} style {name}: {content}"));
    &content[from..from + content[from..].find("</style:style>").unwrap_or(content.len() - from)]
}

/// The style of the innermost span round exactly `words`.
#[track_caller]
fn run_style<'c>(content: &'c str, words: &str) -> &'c str {
    let at = content.find(&format!("\">{words}</text:span>")).unwrap_or_else(|| panic!("no span of {words:?}: {content}"));
    style(content, "text", content[..at].rsplit_once("text:style-name=\"").unwrap().1)
}

/// Where `words` stand on the pages, and not in the data that a style carries.
#[track_caller]
fn on_a_page(content: &str, words: &str) -> usize {
    let pages = content.find("<draw:page ").unwrap();
    pages + content[pages..].find(words).unwrap_or_else(|| panic!("no {words:?}: {content}"))
}

/// The start tag of the paragraph that holds `words`.
#[track_caller]
fn paragraph<'c>(content: &'c str, words: &str) -> &'c str {
    let at = on_a_page(content, words);
    let from = content[..at].rfind("<text:p").unwrap();
    &content[from..from + content[from..].find('>').unwrap()]
}

/// The style of the paragraph that holds `words`.
#[track_caller]
fn paragraph_style<'c>(content: &'c str, words: &str) -> &'c str {
    let tag = paragraph(content, words);
    let name = tag.split_once("text:style-name=\"").unwrap_or_else(|| panic!("{words:?} names no style: {tag}")).1;
    style(content, "paragraph", name.split('"').next().unwrap())
}

/// What a row of the text of the shape `id` gives for `cell`: a number to four places, a text in lower case.
fn cell(doc: &Document, page: u32, id: u32, (section, ix, cell): (&str, u32, &str)) -> String {
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let found = Resolver::new(doc).resolve(&at, &CellAddr::in_row(section, None, RowKey::Ix(ix), cell));
    let value = found.and_then(|found| found.value.cell?.value.clone());
    value.map_or_else(|| "-".to_owned(), |v| v.number().map_or_else(|| v.text().to_ascii_lowercase(), |n| format!("{n:.4}")))
}

/// The words of the shape `id`, stretch by stretch, with what its rows give each and whether it is a field. Characters of one look are one stretch, whatever marks stand among them.
fn told(s: &Session, id: u32) -> Vec<String> {
    let doc = s.document().unwrap();
    let page = page_of(s);
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    let (mut run, mut para) = (0, 0);
    let mut out: Vec<(String, String)> = Vec::new();
    for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
        let (words, field) = match part {
            TextPart::Cp(ix) => {
                run = *ix;
                continue;
            }
            TextPart::Pp(ix) => {
                para = *ix;
                continue;
            }
            TextPart::Chars(words) => (words, String::new()),
            TextPart::Fld { ix, text } => (text, format!(" field {}", field_formula(doc, page, id, *ix))),
            _ => continue,
        };
        let of_the_run = ["Style", "Size", "Color", "Case"].map(|name| cell(doc, page, id, ("Character", run, name)));
        let of_the_paragraph = ["HorzAlign", "Bullet", "IndLeft"].map(|name| cell(doc, page, id, ("Paragraph", para, name)));
        let how = format!("{field} {of_the_run:?} {of_the_paragraph:?}");
        match out.last_mut().filter(|(_, last)| field.is_empty() && *last == how) {
            Some((last, _)) => last.push_str(words),
            None => out.push((words.to_string(), how)),
        }
    }
    out.into_iter().map(|(words, how)| format!("{words:?}{how}")).collect()
}

fn field_formula(doc: &Document, page: u32, id: u32, ix: u32) -> String {
    let shape = doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::in_row("Field", None, RowKey::Ix(ix), "Value")) {
        Lookup::Found(cell) => cell.formula.text().unwrap_or("").to_owned(),
        _ => String::new(),
    }
}

/// Saves the session, whose check names nothing, and gives the content of its file `name`. The file holds the words of the shapes `ids` as the session does, and saved again it is no edit.
#[track_caller]
fn saved_with(dir: &Dir, s: &mut Session, name: &str, ids: &[u32]) -> String {
    let saved = save(s);
    assert_eq!(saved["edited"], true, "{saved}");
    let again = opened(&dir.path(name));
    for id in ids {
        assert_eq!(told(&again, *id), told(s, *id), "{name}: the words of shape {id}: {}", content(dir, name));
    }
    assert_saves_again_as_no_edit(dir, s, name);
    let (mut again, before) = (opened(&dir.path(name)), dir.read(name));
    assert_eq!(save(&mut again)["edited"], false, "{name}: opened and saved, it is no edit");
    assert_eq!(dir.read(name), before);
    content(dir, name)
}

/// **The four ways a drawing is an `.odg` already**: one opened, one that was saved as one in this session, one saved from an `.odg` to another, and a flat one. The look of the words added is in
/// the markup of each.
#[test]
fn the_look_of_an_added_shapes_words_is_in_the_file_whichever_way_the_drawing_became_an_odg() {
    for way in ["opened", "saved in this session", "saved to another", "flat"] {
        let dir = Dir::new();
        let name = if way == "flat" { "a.fodg" } else { "a.odg" };
        let mut s = if way == "saved in this session" {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({}));
            rectangle(&mut s, "first");
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            s
        } else {
            open_four(&dir, name)
        };
        let made = rectangle(&mut s, "Big red bold");
        bold_and_red(&mut s, made);
        let file = if way == "saved to another" {
            run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
            assert_eq!(told(&opened(&dir.path("b.odg")), made), told(&s, made), "{way}");
            content(&dir, "b.odg")
        } else {
            saved_with(&dir, &mut s, name, &[made])
        };
        let found = run_style(&file, "Big red bold");
        assert!(found.contains(BOLD) && found.contains(RED) && found.contains("fo:font-size=\"24pt\""), "{way}: {found}");
    }
}

/// A word that is bold and red, one of another size and face, a second line in the middle, a list and a page number: the markup says each, and each cell comes back.
#[test]
fn each_look_of_a_text_is_in_the_markup_and_each_cell_comes_back() {
    for name in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = open_four(&dir, name);
        let page = page_of(&s);
        let made = rectangle(&mut s, "bold large plain\nmiddle\nitem\npage ");
        let mut format = |start: u32, end: u32, how: Value| {
            let mut p = json!({ "ids": [made], "page": page, "start": start, "end": end });
            p.as_object_mut().unwrap().extend(how.as_object().unwrap().clone());
            run(&mut s, "text.format", p);
        };
        format(0, 4, json!({ "bold": true, "color": "#ff0000" }));
        format(5, 10, json!({ "size": 30, "font": "DejaVu Sans" }));
        format(17, 23, json!({ "align": "right" }));
        format(24, 28, json!({ "bullet": 1 }));
        run(&mut s, "text.insert_field", json!({ "id": made, "page": page, "category": "page", "field": "page_number" }));
        let file = saved_with(&dir, &mut s, name, &[made]);
        let bold = run_style(&file, "bold");
        assert!(bold.contains(BOLD) && bold.contains(RED), "{name}: {bold}");
        let large = run_style(&file, "large");
        assert!(large.contains("fo:font-size=\"30pt\"") && large.contains("style:font-name=\"DejaVu Sans\""), "{name}: {large}");
        assert!(file.contains("svg:font-family=\"'DejaVu Sans'\""), "{name}: the face is declared: {file}");
        assert!(paragraph_style(&file, "middle").contains("fo:text-align=\"right\""), "{name}: {}", paragraph_style(&file, "middle"));
        let item = on_a_page(&file, ">item<");
        assert!(file[..item].rfind("<text:list ").is_some_and(|list| file[list..item].contains("<text:list-item>")), "{name}: a list: {file}");
        assert!(file.contains("text:bullet-char=\"\u{25CF}\""), "{name}: {file}");
        assert!(file.contains("<text:page-number>1</text:page-number>"), "{name}: a page number is a field: {file}");
    }
}

/// The label of a connector and of a line, a text box and the words of a picture.
#[test]
fn the_look_of_the_words_of_a_connector_a_line_a_text_box_and_a_picture_is_in_the_markup() {
    for name in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = open_four(&dir, name);
        let page = page_of(&s);
        let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
        let joined = id(&run(&mut s, "connector.add", json!({ "page": page, "from": { "id": a }, "to": { "id": b } })));
        let drawn = id(&run(&mut s, "shape.draw", json!({ "page": page, "tool": "line", "points": [[1.0, 1.0], [5.0, 1.5]] })));
        let boxed = id(&run(&mut s, "text.box", json!({ "page": page, "x": 4.0, "y": 2.0, "width": 2.0, "height": 0.5, "text": "of a box" })));
        std::fs::write(dir.path("p.png"), real_png(8, 8)).unwrap();
        let pictured = id(&run(&mut s, "insert.picture", json!({ "path": dir.path("p.png"), "page": page, "x": 6.0, "y": 8.0 })));
        for (id, words) in [(joined, "of a connector"), (drawn, "of a line"), (pictured, "of a picture")] {
            run(&mut s, "shape.set_text", json!({ "id": id, "page": page, "text": words }));
        }
        let all = [joined, drawn, boxed, pictured];
        for id in all {
            bold_and_red(&mut s, id);
        }
        let file = saved_with(&dir, &mut s, name, &all);
        for words in ["of a connector", "of a line", "of a box", "of a picture"] {
            let found = run_style(&file, words);
            assert!(found.contains(BOLD) && found.contains(RED), "{name}: {words}: {found}");
        }
    }
}

/// The words of a new group and those of its members, and then the group's words changed in the file.
#[test]
fn the_look_of_the_words_of_a_group_and_of_a_shape_in_it_is_in_the_markup() {
    for name in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = open_four(&dir, name);
        let page = page_of(&s);
        let (one, two) = (rectangle(&mut s, "a member"), rectangle(&mut s, ""));
        run(&mut s, "shape.move", json!({ "ids": [two], "page": page, "dx": 2.0, "dy": 1.0 }));
        bold_and_red(&mut s, one);
        let group = id(&run(&mut s, "shape.group", json!({ "page": page, "ids": [one, two] })));
        run(&mut s, "shape.set_text", json!({ "id": group, "page": page, "text": "of the group" }));
        run(&mut s, "text.format", json!({ "ids": [group], "page": page, "start": 0, "end": 12, "bold": true }));
        let file = saved_with(&dir, &mut s, name, &[group, one]);
        assert!(run_style(&file, "a member").contains(RED), "{name}: {file}");
        assert!(run_style(&file, "of the group").contains(BOLD), "{name}: {file}");
        // The words changed in the file, by another session.
        let mut s = opened(&dir.path(name));
        run(&mut s, "shape.set_text", json!({ "id": group, "page": page, "text": "changed words" }));
        run(&mut s, "text.format", json!({ "ids": [group], "page": page, "start": 0, "end": 13, "italic": true, "color": "#ff0000" }));
        let file = saved_with(&dir, &mut s, name, &[group]);
        let found = run_style(&file, "changed words");
        assert!(found.contains("fo:font-style=\"italic\"") && found.contains(RED), "{name}: {found}");
    }
}

/// A look that another program gives the words afterwards is read, for a shape and for a group's words.
#[test]
fn a_look_another_program_gives_the_words_of_an_added_shape_is_read() {
    let dir = Dir::new();
    let mut s = open_four(&dir, "a.fodg");
    let page = page_of(&s);
    let (made, one, two) = (rectangle(&mut s, "of a shape"), rectangle(&mut s, ""), rectangle(&mut s, ""));
    run(&mut s, "shape.move", json!({ "ids": [two], "page": page, "dx": 2.0, "dy": 1.0 }));
    let group = id(&run(&mut s, "shape.group", json!({ "page": page, "ids": [one, two] })));
    run(&mut s, "shape.set_text", json!({ "id": group, "page": page, "text": "of a group" }));
    for id in [made, group] {
        run(&mut s, "text.format", json!({ "ids": [id], "page": page, "start": 0, "end": 10, "color": "#ff0000" }));
    }
    let file = saved_with(&dir, &mut s, "a.fodg", &[made, group]);
    let written = run_style(&file, "of a shape").to_owned();
    assert!(written.contains(RED), "{written}");
    dir.write("b.fodg", file.replace(&written, &written.replace(RED, "fo:color=\"#00ff00\"")).as_bytes());
    let again = opened(&dir.path("b.fodg"));
    for id in [made, group] {
        let now = told(&again, id);
        assert!(now.iter().all(|stretch| stretch.contains("#00ff00")), "shape {id}: {now:?}");
    }
}

/// A page put before the one the shapes are on: each text is stamped with the look of its own words, and not with that of the shape of its number on the other page.
#[test]
fn a_page_added_in_the_same_save_leaves_each_text_its_own_look() {
    let dir = Dir::new();
    let mut s = open_four(&dir, "a.odg");
    let made = rectangle(&mut s, "of the first page");
    bold_and_red(&mut s, made);
    let added = id(&run(&mut s, "page.add", json!({ "name": "Before" })));
    run(&mut s, "page.move", json!({ "id": added, "to": 0 }));
    for k in 0..5 {
        let made = rectangle_on(&mut s, added, 2.0 + f64::from(k), "of the page before");
        run(&mut s, "text.format", json!({ "ids": [made], "page": added, "color": "#00aa00" }));
    }
    save(&mut s);
    let again = opened(&dir.path("a.odg"));
    let mut found = Vec::new();
    for doc in [s.document().unwrap(), again.document().unwrap()] {
        let mut looks = Vec::new();
        for page in doc.pages.iter() {
            for shape in page.shapes.iter().filter(|shape| shape.text.is_some() && shape.sheet.section(&SectionKey::new("Character", None)).is_some())
            {
                let colour = shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"));
                let formula = if let Lookup::Found(cell) = colour { cell.formula.text().map(str::to_owned) } else { None };
                looks.push((page.name.clone(), cell(doc, page.id, shape.id, ("Character", 0, "Style")), formula));
            }
        }
        found.push(looks);
    }
    assert!(found[0].len() >= 6, "{found:?}");
    assert_eq!(found[0], found[1], "the formula of each colour and each weight come back");
}

/// What the markup cannot say rides in DiaCraft's data beside what it can: a colour of the theme is its value there, and its formula comes back, as a tab stop does.
#[test]
fn a_formula_a_tab_stop_and_a_face_of_the_theme_ride_beside_the_look() {
    let dir = Dir::new();
    let mut s = open_four(&dir, "a.odg");
    let page = page_of(&s);
    let made = rectangle(&mut s, "one\ttwo");
    run(&mut s, "text.format", json!({ "ids": [made], "page": page, "color": "theme:accent2", "tabs": [{ "position": 1.0, "alignment": "left" }] }));
    let rows = |s: &Session| {
        let doc = s.document().unwrap();
        let shape = doc.shape(&doc.find_shape(Owner::Page(page), made).unwrap()).unwrap().clone();
        let tabs = shape.sheet.section(&SectionKey::new("Tabs", None)).map(|tabs| tabs.rows.len());
        let colour = match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")) {
            Lookup::Found(cell) => cell.formula.text().map(str::to_owned),
            _ => None,
        };
        (colour, tabs)
    };
    let held = rows(&s);
    assert!(held.0.is_some() && held.1.is_some(), "a formula and a stop: {held:?}");
    let file = saved_with(&dir, &mut s, "a.odg", &[made]);
    let from = file.find("one<text:tab/>two").unwrap_or_else(|| panic!("{file}"));
    let name = file[..from].rsplit_once("text:style-name=\"").unwrap().1.split('"').next().unwrap();
    assert!(style(&file, "text", name).contains("fo:color=\"#"), "the value of the colour: {}", style(&file, "text", name));
    assert_eq!(rows(&opened(&dir.path("a.odg"))), held);
}

/// The page number, the page count and the file name of an added shape are fields for another program too, and the save says nothing of them. Any other field is its text there, and the save says so.
#[test]
fn a_page_number_a_page_count_and_a_file_name_of_an_added_shape_are_fields() {
    let dir = Dir::new();
    let mut s = open_four(&dir, "a.odg");
    let page = page_of(&s);
    let made = rectangle(&mut s, "of ");
    for (category, field) in [("page", "page_number"), ("page", "page_count"), ("document", "filename")] {
        run(&mut s, "text.insert_field", json!({ "id": made, "page": page, "category": category, "field": field }));
    }
    let saved = save(&mut s);
    assert_eq!(saved["warnings"], json!([]), "{saved}");
    let file = content(&dir, "a.odg");
    for element in ["<text:page-number>", "<text:page-count>", "<text:file-name>"] {
        assert_eq!(file.matches(element).count(), 1, "{element}: {file}");
    }
    assert_eq!(told(&opened(&dir.path("a.odg")), made), told(&s, made));
    let other = rectangle(&mut s, "wide ");
    run(&mut s, "text.insert_field", json!({ "id": other, "page": page, "category": "custom", "formula": "Width*2" }));
    let said = save(&mut s)["warnings"].to_string();
    assert!(said.contains("1 new field written as the text it shows"), "{said}");
}

/// A drawing whose one shape has a link, with a name of its own, and a bookmark among its words.
fn linked(auto: &str, xlink: (&str, &str)) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(auto);
    let (declared, prefix) = xlink;
    drawing.page(&format!(
        "<draw:custom-shape draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"L\" svg:width=\"6cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"2cm\">\
         <text:p text:style-name=\"P1\">Go to <text:a{declared} xml:id=\"link1\" {prefix}:type=\"simple\" {prefix}:href=\"https://example.org/plan\">the plan</text:a>\
         <text:bookmark text:name=\"here\"/> now</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"non-primitive\" \
         draw:enhanced-path=\"M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N\"/></draw:custom-shape>"
    ))
}

/// A shape copied in its file keeps the link and the bookmark of its words, each time it is pasted, and the name of the link stays one element's. Once its words change they are words alone.
#[test]
fn a_shape_copied_in_the_file_keeps_the_links_and_the_marks_of_its_words() {
    for name in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let drawing = linked("", ("", "xlink"));
        let mut s = open_bytes_in(&dir, name, &if name == "a.odg" { drawing.bytes() } else { drawing.flat_bytes() });
        let page = page_of(&s);
        let from = id_of(s.document().unwrap(), 0, "L");
        run(&mut s, "edit.copy", json!({ "ids": [from], "page": page }));
        run(&mut s, "edit.paste", json!({ "page": page }));
        run(&mut s, "edit.paste", json!({ "page": page }));
        assert_eq!(save(&mut s)["edited"], true);
        let file = content(&dir, name);
        assert_eq!(file.matches(PLAN).count(), 3, "{name}: the shape and its two copies: {file}");
        assert_eq!(file.matches("xml:id=\"link1\"").count(), 1, "{name}: {file}");
        assert_saves_again_as_no_edit(&dir, &mut s, name);
        // (The check after that save names the link that the changed copy lost.)
        let changed = run(&mut s, "shape.duplicate", json!({ "ids": [from], "page": page }))["ids"][0].clone();
        run(&mut s, "shape.set_text", json!({ "id": changed, "page": page, "text": "other words" }));
        save_loose(&mut s);
        let file = content(&dir, name);
        assert_eq!((file.matches(PLAN).count(), file.matches(">other words</text:").count()), (3, 1), "{name}: {file}");
    }
}

/// A shape pasted from another `.odg`: its paragraph is at the right as it was there, though the style it named says nothing in this file, and a link whose prefix this file does not bind has the
/// prefix declared.
#[test]
fn a_shape_pasted_from_another_odg_brings_its_look_and_its_links_and_no_name_of_a_style() {
    for (declared, prefix) in [("", "xlink"), (" xmlns:web=\"http://www.w3.org/1999/xlink\"", "web")] {
        let dir = Dir::new();
        let mut source = linked("", (declared, prefix));
        source.auto = source.auto.replace(r#"<style:style style:name="P1" style:family="paragraph"/>"#, OTHER_P1);
        let mut from = open_bytes_in(&dir, "source.odg", &source.bytes());
        let copied = id_of(from.document().unwrap(), 0, "L");
        let page = page_of(&from);
        run(&mut from, "edit.copy", json!({ "ids": [copied], "page": page }));
        let mut s = open_four(&dir, "a.odg");
        paste_from(&mut s, &fragment_of(&from));
        let made = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
        let file = saved_with(&dir, &mut s, "a.odg", &[made]);
        assert!(paragraph_style(&file, "Go to ").contains("fo:text-align=\"right\""), "{}", paragraph_style(&file, "Go to "));
        assert_eq!(file.matches(PLAN).count(), 1, "{prefix}: {file}");
        let tag = &file[..file.find(&format!(" {prefix}:href=")).unwrap()];
        let tag = &tag[tag.rfind("<text:a").unwrap()..];
        assert_eq!(tag.contains("xmlns:web="), prefix == "web", "declared where this file does not bind it: {tag}");
        assert!(!tag.contains("xmlns:text") && !tag.contains("xml:id"), "{tag}");
    }
}

/// The window's formatting of the words is the file's too, for each shape of a file made in one save.
#[test]
fn the_formatting_the_window_shows_is_the_files() {
    let dir = Dir::new();
    let mut s = open_four(&dir, "a.odg");
    let made = rectangle(&mut s, "Shown");
    bold_and_red(&mut s, made);
    save(&mut s);
    let mut again = opened(&dir.path("a.odg"));
    let at = s.document().unwrap().pages.get(0).unwrap().shapes.iter().position(|shape| shape.id == made).unwrap();
    assert_eq!(look(&mut again, 0, at), look(&mut s, 0, at));
}
