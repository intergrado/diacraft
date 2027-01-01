//! **The look that a theme gives a shape is in the markup of an `.odg`, and the shape goes on following the theme**: another program reads the fill, the line and the words from the file, and DiaCraft, which
//! opens it again, has the very shapes that were saved, so that another theme moves them.

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, content_of, package, part_bytes, part_of};

/// The themes, each with a variant that has a fill, a gradient or a shadow of its own.
pub(super) const LOOKS: [(&str, u32); 5] = [("tidepool", 0), ("tidepool", 1), ("fernwood", 3), ("cinderglow", 2), ("inkstone", 1)];

/// A new drawing with a shape of a stencil and one of the basic shapes that holds a fill of its own, both with words, a connector between them with an arrow and a label, and a line of a stencil.
fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": 2.0, "y": 9.0 }));
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": 1, "text": "Hello" }));
    run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "basic", "master": "rectangle", "x": 5.0, "y": 9.0 }));
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": 2, "text": "Own" }));
    run(&mut s, "shape.format", json!({ "ids": [2], "fill": "#ff0000" }));
    run(&mut s, "connector.add", json!({ "page": 1, "from": { "id": 1 }, "to": { "id": 2 } }));
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": 3, "text": "label" }));
    run(&mut s, "shape.format", json!({ "ids": [3], "end_arrow": 4 }));
    s
}

/// [`drawing`] with the theme `look`.
pub(super) fn themed((theme, variant): (&str, u32)) -> Session {
    let mut s = drawing();
    run(&mut s, "theme.apply", json!({ "theme": theme, "variant": variant }));
    s
}

/// Every shape of the page, members after their group.
pub(super) fn shapes(doc: &Document) -> Vec<&Shape> {
    let mut out = Vec::new();
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        out.push(&**shape);
        stack.extend(shape.children.iter().rev());
    }
    out
}

/// What DiaCraft shows of the look of every shape.
pub(super) fn shown(s: &mut Session) -> Value {
    let doc = s.document().unwrap();
    let (page, ids) = (doc.pages.get(0).unwrap().id, shapes(doc).iter().map(|shape| shape.id).collect::<Vec<u32>>());
    run(s, "shape.formatting", json!({ "page": page, "ids": ids }))["shapes"].clone()
}

/// Saves the drawing as `name` and gives what the check found and what it warned of.
pub(super) fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Value {
    let said = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    assert_eq!(said["checked"]["classes"], json!([]), "{name}: {said}");
    with_the_look(&said);
    said
}

/// The save said the look of the theme: it is not one that was made without it because the writer refused it.
pub(super) fn with_the_look(said: &Value) {
    let warned = said["warnings"]
        .as_array()
        .is_some_and(|words| words.iter().filter_map(Value::as_str).any(|words| words.contains("other programs, which may show older")));
    assert!(!warned, "made without the look: {said}");
}

/// The attributes of the graphic style of the `at`-th element of the page that is a shape or a connector, and the styles of its words.
fn styles(content: &str, at: usize) -> (String, String) {
    let page = &content[content.find("<draw:page ").expect("a page")..];
    let element = ["<draw:custom-shape ", "<draw:connector ", "<draw:line "].iter().flat_map(|tag| page.match_indices(tag)).map(|(from, _)| from);
    let mut places: Vec<usize> = element.collect();
    places.sort_unstable();
    let from = places[at];
    let element = &page[from..places.get(at + 1).copied().unwrap_or(page.len())];
    let style = |name: &str| {
        let from = content.find(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}"));
        let tag = content[from..].split_inclusive('>').next().unwrap();
        if tag.ends_with("/>") { tag.to_owned() } else { content[from..].split("</style:style>").next().unwrap().to_owned() }
    };
    let named = |attribute: &str| element.split(attribute).skip(1).filter_map(|rest| rest.split('"').next()).map(style).collect::<String>();
    (style(element.split("draw:style-name=\"").nth(1).unwrap().split('"').next().unwrap()), named("text:style-name=\""))
}

fn colour(look: &Value, name: &str) -> String {
    look[name].as_str().unwrap_or_else(|| panic!("{name} in {look}")).to_owned()
}

/// **The values are in the markup, and nothing of them is the shape's**: the fill, the line, the arrow, the place of the words, their color and face, for a shape, a connector and its label. The file opened again
/// has the shapes that were saved, with no cell more.
#[test]
fn the_look_of_a_theme_is_in_the_markup_and_none_of_it_is_the_shapes_own() {
    for look in LOOKS {
        let dir = Dir::new();
        let mut s = themed(look);
        let was = shown(&mut s);
        save_as(&mut s, &dir, "a.odg");
        let content = content_of(&dir.read("a.odg"));
        for (at, shape) in was.as_array().unwrap().iter().enumerate() {
            let (graphic, words) = styles(&content, at);
            assert!(graphic.contains("style:parent-style-name=\"Theme\""), "{look:?}, {at}: {graphic}");
            let says = |what: &str| assert!(graphic.contains(what), "{look:?}, shape {at}: {what} in {graphic}");
            says(&format!("svg:stroke-color=\"{}\"", colour(shape, "line")));
            says("draw:stroke=\"solid\"");
            if at < 2 {
                says(&format!("draw:fill-color=\"{}\"", colour(shape, "fill")));
                says(if shape["gradient"].is_null() { "draw:fill=\"solid\"" } else { "draw:fill=\"gradient\"" });
                says("draw:textarea-vertical-align=\"middle\"");
            } else {
                says("draw:marker-end=");
            }
            assert_eq!(graphic.contains("draw:shadow=\"visible\""), !shape["shadow"].is_null(), "{look:?}, shape {at}: {graphic}");
            assert!(words.contains(&format!("fo:color=\"{}\"", colour(shape, "color"))), "{look:?}, shape {at}: {words}");
            assert!(words.contains(&format!("style:font-name=\"{}\"", colour(shape, "font"))), "{look:?}, shape {at}: {words}");
        }
        let mut back = opened(&dir.path("a.odg"));
        assert_eq!(shown(&mut back), was, "{look:?}: the file opened again");
        let doc = back.document().unwrap();
        for shape in shapes(doc) {
            let inherited = |cells: &diacraft_doc::Cells| cells.iter().any(|(_, cell)| cell.formula == diacraft_doc::FormulaSlot::Inherit);
            let rows = shape.sheet.sections.iter().flat_map(|section| section.rows.iter());
            assert!(!inherited(&shape.sheet.cells) && !rows.into_iter().any(|row| inherited(&row.cells)), "{look:?}: {:?}", shape.sheet);
            let look_of_its_own = |name: &str| shape.sheet.cell(name).is_some();
            assert_eq!(look_of_its_own("FillForegnd"), shape.id == 2, "{look:?}, shape {}", shape.id);
            assert!(!look_of_its_own("LineColor") && !look_of_its_own("VerticalAlign"), "{look:?}, shape {}: {:?}", shape.id, shape.sheet);
        }
        // A save with nothing changed is the file as it is, in either session.
        let bytes = dir.read("a.odg");
        dir.write("b.odg", &bytes);
        let mut again = opened(&dir.path("b.odg"));
        for (s, file) in [(&mut s, "a.odg"), (&mut again, "b.odg")] {
            assert_eq!(run(s, "file.save", json!({}))["edited"], false, "{look:?}, {file}");
            assert_eq!(dir.read(file), bytes, "{look:?}, {file}");
        }
    }
}

/// **The file opened again follows the theme** as the drawing that was never saved does: another variant, another theme and none give both one look, on the screen and in the markup of the next save, and
/// so do they in the session that saved the file. What the shape holds itself stays its own.
#[test]
fn a_drawing_opened_again_follows_another_theme() {
    let changes: [(&str, Value); 4] = [
        ("theme.variant", json!({ "variant": 1 })),
        ("theme.variant", json!({ "variant": 0 })),
        ("theme.apply", json!({ "theme": "inkstone", "variant": 3 })),
        ("theme.apply", json!({ "theme": "none" })),
    ];
    for look in LOOKS {
        let dir = Dir::new();
        let mut saved = themed(look);
        save_as(&mut saved, &dir, "a.odg");
        let bytes = dir.read("a.odg");
        for (at, (command, params)) in changes.iter().enumerate() {
            let what = format!("{look:?}, then {command} {params}");
            let mut never = themed(look);
            run(&mut never, command, params.clone());
            let wanted = shown(&mut never);
            assert_eq!(wanted[1]["fill"], "#ff0000", "{what}: the fill that the shape holds itself");
            save_as(&mut never, &dir, "never.odg");
            let markup = |name: &str| {
                let content = content_of(&dir.read(name));
                (0..3).map(|at| styles(&content, at)).map(|(graphic, words)| (said_of(&graphic), said_of(&words))).collect::<Vec<_>>()
            };
            let name = format!("open{at}.odg");
            std::fs::write(dir.path(&name), &bytes).unwrap();
            let mut back = opened(&dir.path(&name));
            run(&mut back, command, params.clone());
            assert_eq!(shown(&mut back), wanted, "{what}: on the screen");
            let said = run(&mut back, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
            if params["theme"] == "none" {
                // A drawing with no theme says nothing of it, for the empty style draws as its shapes do; a file that had one says what they show now.
                let (graphic, words) = styles(&content_of(&dir.read(&name)), 0);
                assert!(graphic.contains("draw:fill-color=\"#ffffff\"") && graphic.contains("svg:stroke-color=\"#000000\""), "{what}: {graphic}");
                assert!(words.contains("fo:color=\"#000000\""), "{what}: {words}");
            } else {
                assert_eq!(markup(&name), markup("never.odg"), "{what}: the markup of the file saved into itself");
            }
            assert_eq!(shown(&mut opened(&dir.path(&name))), wanted, "{what}: opened once more");
            assert_eq!(run(&mut back, "file.save", json!({}))["edited"], false, "{what}: a second save");
        }
        // The session that saved the file, one change after the other.
        for (command, params) in &changes {
            run(&mut saved, command, params.clone());
            let wanted = shown(&mut saved);
            let said = run(&mut saved, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{look:?}, {command} {params}: {said}");
            // (A page that has no theme any more still names the cells of the effects its shapes had from one; the file does not.)
            let bare = |mut look: Value| {
                for shape in look.as_array_mut().unwrap() {
                    shape.as_object_mut().unwrap().retain(|name, _| !name.ends_with("_theme"));
                }
                look
            };
            assert_eq!(bare(shown(&mut opened(&dir.path("a.odg")))), bare(wanted), "{look:?}, {command} {params}");
        }
    }
}

/// The file `bytes` as another program saves it: with this `content.xml`, and with DiaCraft's document file or without it.
pub(super) fn saved_by_another(bytes: &[u8], content: String, with_data: bool) -> Vec<u8> {
    let kept = ["styles.xml", "meta.xml", "DiaCraft/document.xml"].into_iter().filter(|name| with_data || !name.starts_with("DiaCraft/"));
    let others = kept.filter_map(|name| Some((name.to_owned(), part_bytes(bytes, name)?)));
    package(DRAWING, std::iter::once(("content.xml".to_owned(), content.into_bytes())).chain(others).collect())
}

/// `content` with the value of each attribute `name` made `value`.
fn with_each(content: &str, name: &str, value: &str) -> String {
    let attribute = format!(" {name}=\"");
    let mut parts = content.split(&attribute);
    let mut out = parts.next().unwrap().to_owned();
    for part in parts {
        out.push_str(&format!("{attribute}{value}{}", &part[part.find('"').unwrap()..]));
    }
    out
}

/// **A color that another program gives a shape is the shape's own**: the file opened again shows it, and another theme leaves it.
#[test]
fn a_color_of_another_program_stands() {
    for look in LOOKS {
        let dir = Dir::new();
        save_as(&mut themed(look), &dir, "a.odg");
        let bytes = dir.read("a.odg");
        let filled = with_each(&content_of(&bytes), "draw:fill-color", "#00ff00").replace("draw:fill=\"gradient\"", "draw:fill=\"solid\"");
        let recolored = with_each(&with_each(&filled, "svg:stroke-color", "#0000ff"), "fo:color", "#112233");
        dir.write("b.odg", &saved_by_another(&bytes, recolored, true));
        let mut s = opened(&dir.path("b.odg"));
        for then in [json!({ "variant": 2 }), json!({ "variant": 0 })] {
            for shape in shown(&mut s).as_array().unwrap() {
                assert!(shape["id"] == 3 || shape["fill"] == "#00ff00" && shape["gradient"].is_null(), "{look:?}: {shape}");
                assert!(shape["line"] == "#0000ff" && shape["color"] == "#112233", "{look:?}: {shape}");
            }
            run(&mut s, "theme.variant", then);
        }
        assert_eq!(run(&mut s, "file.save", json!({}))["checked"]["classes"], json!([]), "{look:?}");
    }
}

/// **A file that another program saved keeps its look in DiaCraft.** Such a program drops DiaCraft's document file, and with it what the theme and its style are; the shapes show what the markup says. A theme
/// that is applied again gives them its fill and lines, as it does the shapes of a drawing that was never saved.
#[test]
fn a_file_without_diacrafts_document_file_shows_the_look_of_its_markup() {
    for look in LOOKS {
        let dir = Dir::new();
        let mut first = themed(look);
        let of = |s: &mut Session, name: &str| {
            let ids = json!({ "page": s.document().unwrap().pages.get(0).unwrap().id, "ids": [1, 2, 3] });
            let shapes = run(s, "shape.formatting", ids)["shapes"].clone();
            let value = |shape: &Value| {
                let mut value = shape[name].clone();
                // (No cell is read from the blur of a shadow in the markup.)
                if let Some(shadow) = value.as_object_mut() {
                    shadow.remove("blur");
                }
                value
            };
            shapes.as_array().unwrap().iter().map(value).collect::<Vec<_>>()
        };
        const SEEN: [&str; 6] = ["fill", "line", "weight", "shadow", "gradient", "color"];
        let was: Vec<_> = SEEN.into_iter().map(|name| of(&mut first, name)).collect();
        save_as(&mut first, &dir, "a.odg");
        let bytes = dir.read("a.odg");
        dir.write("b.odg", &saved_by_another(&bytes, content_of(&bytes), false));
        let mut s = opened(&dir.path("b.odg"));
        for (name, was) in SEEN.into_iter().zip(&was) {
            assert_eq!(&of(&mut s, name), was, "{look:?}: {name}");
        }
        let bytes = dir.read("b.odg");
        assert_eq!(run(&mut s, "file.save", json!({}))["edited"], false, "{look:?}");
        assert_eq!(dir.read("b.odg"), bytes, "{look:?}: a save with nothing changed");
        for s in [&mut s, &mut first] {
            run(s, "theme.apply", json!({ "theme": "fernwood", "variant": 1 }));
        }
        for name in ["fill", "line", "shadow"] {
            assert_eq!(of(&mut s, name), of(&mut first, name), "{look:?}: {name} of another theme");
        }
        // (The steps of the gradient that the file had are the shape's own, and the check says that they are not as they were once another theme has a gradient.)
        let said = run(&mut s, "file.save", json!({}))["checked"]["classes"].clone();
        let others: Vec<_> = said.as_array().unwrap().iter().filter(|class| class["class"] != "gradients").collect();
        assert!(others.is_empty(), "{look:?}: the other theme saved: {said}");
    }
}

/// A shape that follows the `Theme` style on a page that has no theme says the look it is drawn with, for the file leaves the style empty and another program has defaults of its own, and DiaCraft's
/// data names the cells said, so that the file opens with the shape on the style.
#[test]
fn a_page_with_no_theme_states_the_look_too() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 3.0], [4.0, 4.0]] }));
    save_as(&mut s, &dir, "themed.odg");
    run(&mut s, "theme.apply", json!({ "theme": "none" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("none.diacraft") }));
    save_as(&mut opened(&dir.path("none.diacraft")), &dir, "none.odg");
    let says = |file: &str| styles(&content_of(&dir.read(file)), 0).0;
    for file in ["themed.odg", "none.odg"] {
        assert!(says(file).contains("style:parent-style-name=\"Theme\""), "{file}: {}", says(file));
        assert!(says(file).contains("draw:fill-color=") && says(file).contains("c.FillForegnd"), "{file}: {}", says(file));
    }
}

/// What a style says of a fill, a line and words: its attributes but those that count or name something, and DiaCraft's own.
fn said_of(style: &str) -> Vec<String> {
    const LOOK: [&str; 11] = [
        "draw:fill=",
        "draw:fill-color=",
        "draw:opacity=",
        "draw:stroke=",
        "svg:stroke-color=",
        "svg:stroke-width=",
        "draw:shadow=\"visible",
        "draw:textarea-vertical-align=",
        "fo:color=",
        "fo:font-size=",
        "style:font-name=",
    ];
    let mut said: Vec<String> = style
        .split(' ')
        .filter(|word| LOOK.iter().any(|name| word.starts_with(name)))
        .map(|word| word.trim_end_matches(['/', '>']).to_owned())
        .collect();
    // What says nothing: a shape that is not seen through.
    said.retain(|word| word != "draw:opacity=\"100%\"");
    said.sort();
    said.dedup();
    said
}

/// A drawing made from a template that has a theme (Basic Flowchart) says the look of the shapes put into it.
#[test]
fn a_shape_of_a_template_with_a_theme_says_its_look() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "basic_flowchart", "units": "us" }));
    let id = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "decision", "x": 2.0, "y": 8.0 }))["id"].clone();
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": id, "text": "Ready?" }));
    let was = shown(&mut s);
    save_as(&mut s, &dir, "a.odg");
    let (graphic, words) = styles(&content_of(&dir.read("a.odg")), 0);
    assert!(graphic.contains(&format!("draw:fill-color=\"{}\"", colour(&was[0], "fill"))), "{graphic}");
    assert!(graphic.contains(&format!("svg:stroke-color=\"{}\"", colour(&was[0], "line"))), "{graphic}");
    assert!(words.contains(&format!("fo:color=\"{}\"", colour(&was[0], "color"))), "{words}");
    assert_ne!(was[0]["fill"], "#ffffff", "the template has a theme");
    assert_eq!(shown(&mut opened(&dir.path("a.odg"))), was);
}

/// A container, a swimlane, a class of a stencil that is a group, and a second page with another theme: each shape that is drawn says its look, and the file opened again shows what the drawing did.
#[test]
fn groups_containers_and_pages_with_themes_of_their_own_keep_their_look() {
    let dir = Dir::new();
    let mut s = themed(("tidepool", 0));
    run(&mut s, "container.add", json!({ "page": 1, "heading": "Team", "ids": [1] }));
    run(&mut s, "swimlane.create", json!({ "page": 1, "lanes": 2 }));
    run(&mut s, "shape.group", json!({ "page": 1, "ids": [2, 1] }));
    let page = run(&mut s, "page.add", json!({ "name": "Dark" }))["id"].clone();
    run(&mut s, "theme.apply", json!({ "theme": "inkstone", "variant": 1, "page": page }));
    run(&mut s, "shape.drop", json!({ "page": page, "stencil": "flowchart", "master": "process", "x": 2.0, "y": 8.0 }));
    run(&mut s, "shape.set_text", json!({ "page": page, "id": 1, "text": "Dark" }));
    let was = shown(&mut s);
    save_as(&mut s, &dir, "a.odg");
    let content = content_of(&dir.read("a.odg"));
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!(shown(&mut back), was);
    // Every figure of either page follows the style and says its colors: the frame and the headings of the container and of the lanes, and the members of the group.
    for (page, least) in content.split("<draw:page ").skip(1).zip([6, 1]) {
        let figures: Vec<&str> = page.split("<draw:custom-shape ").skip(1).collect();
        assert!(figures.len() >= least, "{}", figures.len());
        for figure in figures {
            let name = figure.split("draw:style-name=\"").nth(1).unwrap().split('"').next().unwrap();
            let style = content.split("<style:style style:name=\"").find(|style| style.starts_with(&format!("{name}\""))).unwrap();
            for says in [
                "style:parent-style-name=\"Theme\"",
                "draw:fill-color=\"#",
                "svg:stroke-color=\"#",
                "svg:stroke-width=\"",
                "draw:textarea-vertical-align=",
            ] {
                assert!(style.contains(says), "{says} of {name}: {style}");
            }
        }
    }
    let of_page_2 = content.rsplit("<draw:page ").next().unwrap();
    let dark = run(&mut s, "shape.formatting", json!({ "page": page, "ids": [1] }))["shapes"][0].clone();
    let (graphic, words) = styles(&format!("{}<draw:page {of_page_2}", &content[..content.find("<draw:page ").unwrap()]), 0);
    assert!(graphic.contains(&format!("draw:fill-color=\"{}\"", colour(&dark, "fill"))), "the theme of the second page: {graphic}");
    assert!(words.contains(&format!("fo:color=\"{}\"", colour(&dark, "color"))), "the words of the second page: {words}");
    assert_eq!(run(&mut back, "file.save", json!({}))["edited"], false);
    run(&mut back, "theme.variant", json!({ "variant": 2, "page": 1 }));
    run(&mut s, "theme.variant", json!({ "variant": 2, "page": 1 }));
    assert_eq!(shown(&mut back), shown(&mut s), "another variant after it is opened again");
}

/// A shape put on a page of a file that was opened, and a theme given to a drawing that had none: the save into the file says the look of both.
#[test]
fn a_save_into_an_opened_file_says_the_look_of_a_new_shape_and_of_a_new_theme() {
    let dir = Dir::new();
    let mut plain = drawing();
    save_as(&mut plain, &dir, "plain.odg");
    let mut s = opened(&dir.path("plain.odg"));
    run(&mut s, "theme.apply", json!({ "theme": "fernwood" }));
    let id = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "decision", "x": 2.0, "y": 5.0 }))["id"].clone();
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": id, "text": "New" }));
    let was = shown(&mut s);
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let content = content_of(&dir.read("plain.odg"));
    for (at, shape) in was.as_array().unwrap().iter().enumerate() {
        let (graphic, words) = styles(&content, at);
        assert!(graphic.contains(&format!("svg:stroke-color=\"{}\"", colour(shape, "line"))), "shape {at}: {graphic}");
        assert!(words.contains(&format!("fo:color=\"{}\"", colour(shape, "color"))), "shape {at}: {words}");
    }
    assert_eq!(shown(&mut opened(&dir.path("plain.odg"))), was);
}

/// **An edit of a shape of the file leaves the rest of its look in the markup**, in the session that made the file and in the file opened again: words made bold keep the face, the size and the color of the
/// theme, a fill or other words change nothing else, and another variant leaves the words their size. The two sessions show the same after each.
#[test]
fn an_edited_shape_of_a_saved_file_keeps_the_look_in_the_markup() {
    let edits: [(&str, Value); 4] = [
        ("text.format", json!({ "ids": [1, 3], "bold": true, "italic": true })),
        ("shape.set_text", json!({ "page": 1, "id": 2, "text": "Other words" })),
        ("shape.format", json!({ "ids": [1], "fill": "#336699" })),
        ("theme.variant", json!({ "variant": 2 })),
    ];
    for look in LOOKS {
        let dir = Dir::new();
        let mut same = themed(look);
        save_as(&mut same, &dir, "same.odg");
        dir.write("open.odg", &dir.read("same.odg"));
        let mut open = opened(&dir.path("open.odg"));
        for (command, params) in &edits {
            let mut looks = Vec::new();
            for (s, file) in [(&mut same, "same.odg"), (&mut open, "open.odg")] {
                let what = format!("{file}, {look:?}, {command} {params}");
                run(s, command, params.clone());
                let was = shown(s);
                let said = run(s, "file.save", json!({}));
                assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
                let content = content_of(&dir.read(file));
                for (at, shape) in was.as_array().unwrap().iter().enumerate() {
                    let (graphic, words) = styles(&content, at);
                    assert!(graphic.contains(&format!("svg:stroke-color=\"{}\"", colour(shape, "line"))), "{what}, shape {at}: {graphic}");
                    assert!(words.contains(&format!("fo:color=\"{}\"", colour(shape, "color"))), "{what}, shape {at}: {words}");
                    assert!(words.contains(&format!("style:font-name=\"{}\"", colour(shape, "font"))), "{what}, shape {at}: {words}");
                    assert!(words.contains("fo:font-size=\""), "{what}, shape {at}: {words}");
                }
                assert_eq!(shown(&mut opened(&dir.path(file))), was, "{what}: opened once more");
                assert_eq!(run(s, "file.save", json!({}))["edited"], false, "{what}: a second save");
                looks.push(was);
            }
            assert_eq!(looks[0], looks[1], "{look:?}, {command} {params}: the two sessions");
        }
    }
}

/// **The words keep their size, face and color through a `.diacraft` file**, in every way from one to an `.odg`: a new drawing, one opened from an `.odg`, and one whose words were edited between. The label of
/// the connector has no size of its own.
#[test]
fn the_words_keep_their_size_through_a_diacraft_file() {
    for look in LOOKS {
        let dir = Dir::new();
        let native = |s: &mut Session, name: &str| {
            run(s, "file.save_as", json!({ "path": dir.path(name) }));
            opened(&dir.path(name))
        };
        let mut new = themed(look);
        save_as(&mut new, &dir, "first.odg");
        let mut of_new = native(&mut themed(look), "new.diacraft");
        let mut of_odg = native(&mut opened(&dir.path("first.odg")), "odg.diacraft");
        let mut edited = opened(&dir.path("odg.diacraft"));
        run(&mut edited, "text.format", json!({ "ids": [1, 3], "italic": true }));
        for (s, file) in [(&mut of_new, "of_new.odg"), (&mut of_odg, "of_odg.odg"), (&mut edited, "edited.odg")] {
            let was = shown(s);
            save_as(s, &dir, file);
            for (at, shape) in was.as_array().unwrap().iter().enumerate() {
                let (_, words) = styles(&content_of(&dir.read(file)), at);
                let points = format!("fo:font-size=\"{:.0}pt\"", shape["size"].as_f64().unwrap());
                let sized = words.contains(&points) || words.contains("fo:font-size=\"7.99") || words.contains("fo:font-size=\"10.00");
                assert!(sized, "{look:?}, {file}, shape {at}: {points} in {words}");
                assert!(words.contains(&format!("fo:color=\"{}\"", colour(shape, "color"))), "{look:?}, {file}, shape {at}: {words}");
                assert!(words.contains(&format!("style:font-name=\"{}\"", colour(shape, "font"))), "{look:?}, {file}, shape {at}: {words}");
            }
        }
    }
}

/// The color that `params` of `shape.format` give.
fn color_of(params: &Value) -> &str {
    params["fill"].as_str().or(params["line"].as_str()).unwrap()
}

/// **A color that is set by a formula is in the markup of the save into the file**, in the session that made the file and in the file opened again, with a theme and with none: a color a person
/// picks is `RGB(…)`, and one of the theme's comes back with its formula, so that it follows the theme.
#[test]
fn a_color_set_after_a_save_is_in_the_markup_of_the_next_one() {
    let edits: [(Value, &str, &str, &str); 4] = [
        (json!({ "ids": [1], "fill": "#ff0000" }), "fill", "draw:fill-color", "FillForegnd"),
        (json!({ "ids": [2], "fill": "theme:accent2" }), "fill", "draw:fill-color", "FillForegnd"),
        (json!({ "ids": [2], "line": "#00aa00" }), "line", "svg:stroke-color", "LineColor"),
        (json!({ "ids": [3], "line": "theme:accent3" }), "line", "svg:stroke-color", "LineColor"),
    ];
    for themed_too in [true, false] {
        let dir = Dir::new();
        let mut same = if themed_too { themed(("tidepool", 1)) } else { drawing() };
        save_as(&mut same, &dir, "same.odg");
        dir.write("open.odg", &dir.read("same.odg"));
        let mut open = opened(&dir.path("open.odg"));
        for (params, name, attribute, cell) in &edits {
            for (s, file) in [(&mut same, "same.odg"), (&mut open, "open.odg")] {
                let what = format!("{file}, themed {themed_too}, {params}");
                run(s, "shape.format", params.clone());
                let at = usize::try_from(params["ids"][0].as_u64().unwrap()).unwrap() - 1;
                let color = colour(&shown(s)[at], name);
                let said = run(s, "file.save", json!({}));
                assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
                let (graphic, _) = styles(&content_of(&dir.read(file)), at);
                assert!(graphic.contains(&format!("{attribute}=\"{color}\"")), "{what}: {color} in {graphic}");
                let mut again = opened(&dir.path(file));
                assert_eq!(colour(&shown(&mut again)[at], name), color, "{what}: opened once more");
                let formula =
                    |s: &Session| shapes(s.document().unwrap())[at].sheet.cell(cell).and_then(|cell| cell.formula.text().map(str::to_owned));
                if color_of(params).starts_with("theme:") {
                    assert_eq!(formula(&again), formula(s), "{what}: the color follows the theme");
                }
                assert_eq!(run(s, "file.save", json!({}))["edited"], false, "{what}: a second save");
            }
        }
    }
}

/// A drawing with no theme has no style called `Theme`, and nothing of a look that is not its own.
#[test]
fn a_drawing_with_no_theme_is_written_as_before() {
    let dir = Dir::new();
    let mut s = drawing();
    save_as(&mut s, &dir, "a.odg");
    let content = content_of(&dir.read("a.odg"));
    assert!(!content.contains("\"Theme\"") && !part_of(&dir.read("a.odg"), "styles.xml").contains("\"Theme\""), "{content}");
    let (graphic, _) = styles(&content, 0);
    assert!(graphic.contains("draw:fill-color=\"#ffffff\"") && !graphic.contains("c.FillForegnd"), "{graphic}");
}

/// Saves the drawing into its file and gives what the check found, for the edit `what`.
pub(super) fn save_into(s: &mut Session, what: &str) {
    let said = run(s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
    with_the_look(&said);
    assert_eq!(run(s, "file.save", json!({}))["edited"], false, "{what}: a second save");
}

/// **A shape that holds the pattern of its fill itself, under a gradient of the theme, is saved after an edit and in a group.** The gradient stays the one the file has, and the color of the fill beside it makes
/// it no plain fill (the save was refused: the switch of the gradient, said to be gone, was in the file).
#[test]
fn a_shape_with_a_pattern_of_its_own_under_a_gradient_is_saved_after_an_edit_and_in_a_group() {
    for opens in [false, true] {
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        for (at, master) in ["mainframe", "fax"].into_iter().enumerate() {
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "network", "master": master, "x": 2.0 + 3.0 * at as f64, "y": 8.0 }));
        }
        run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
        save_as(&mut s, &dir, "a.odg");
        if opens {
            s = opened(&dir.path("a.odg"));
        }
        let was = shown(&mut s)[0]["gradient"].clone();
        assert!(!was.is_null(), "the shape shows a gradient");
        run(&mut s, "shape.format", json!({ "ids": [1], "line": "#ff0000" }));
        save_into(&mut s, "a line");
        run(&mut s, "shape.move", json!({ "page": 1, "ids": [2], "dx": 0.5, "dy": 0.25 }));
        save_into(&mut s, "a move");
        run(&mut s, "theme.variant", json!({ "variant": 1 }));
        run(&mut s, "shape.group", json!({ "page": 1, "ids": [1, 2] }));
        save_into(&mut s, "a group");
        let mut back = opened(&dir.path("a.odg"));
        assert_eq!(shown(&mut back), shown(&mut s), "opened: {opens}");
        assert!(shown(&mut back).as_array().unwrap().iter().any(|shape| shape["gradient"] == was), "the gradient stays");
    }
}

/// **A part of a text that is formatted alone in a drawing with a theme is saved**: its row stands for the theme's color and face, which the markup says as what they show. The row comes back as it was, so the
/// words follow another theme, and the next edit of them is saved too.
#[test]
fn a_part_of_a_text_formatted_alone_is_saved_with_a_theme() {
    for look in LOOKS {
        let dir = Dir::new();
        let mut same = themed(look);
        save_as(&mut same, &dir, "same.odg");
        dir.write("open.odg", &dir.read("same.odg"));
        let mut open = opened(&dir.path("open.odg"));
        for (s, file) in [(&mut same, "same.odg"), (&mut open, "open.odg")] {
            let what = format!("{look:?}, {file}");
            for params in [
                json!({ "ids": [1], "start": 0, "end": 2, "underline": true }),
                json!({ "ids": [1], "start": 3, "end": 5, "color": "#cc0000" }),
                json!({ "ids": [1], "start": 0, "end": 2, "bold": true }),
            ] {
                run(s, "text.format", params.clone());
                save_into(s, &format!("{what}, {params}"));
            }
            let color = colour(&shown(s)[0], "color");
            let (_, words) = styles(&content_of(&dir.read(file)), 0);
            assert!(words.contains(&format!("fo:color=\"{color}\"")) && words.contains("fo:color=\"#cc0000\""), "{what}: {words}");
            run(s, "theme.variant", json!({ "variant": 2 }));
            save_into(s, &format!("{what}, another variant"));
            assert_eq!(shown(&mut opened(&dir.path(file))), shown(s), "{what}");
        }
    }
}

/// [`drawing`] through a `.vsdx` file in whose page each `from` is `to`, for what no command makes.
pub(super) fn of_another_vsdx(dir: &Dir, changes: &[(&str, &str)]) -> Session {
    run(&mut drawing(), "file.save_as", json!({ "path": dir.path("made.vsdx") }));
    let bytes = dir.read("made.vsdx");
    let archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let name = archive.entries().iter().map(|entry| &*entry.name).find(|name| name.ends_with("/pages/page1.xml")).unwrap().to_owned();
    let mut page = entry_text(&bytes, &name);
    for (from, to) in changes {
        assert!(page.contains(from), "{from} in {page}");
        page = page.replacen(from, to, 1);
    }
    dir.write("other.vsdx", &with_entry(&bytes, &name, page.as_bytes()));
    opened(&dir.path("other.vsdx"))
}

/// **A shape that says it is a group and lists no member**, as a VSDX file has one of a master, is written as the plain shape it draws, and an edit of its look is saved: with a theme and with none.
#[test]
fn a_group_with_no_members_is_saved_after_an_edit_of_its_look() {
    for themed_too in [false, true] {
        let dir = Dir::new();
        let mut s = of_another_vsdx(
            &dir,
            &[("Name=\"Rectangle\" NameU=\"Rectangle\" Type=\"Shape\"", "Name=\"Rectangle\" NameU=\"Rectangle\" Type=\"Group\"")],
        );
        if themed_too {
            run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
        }
        // (The file has the shape as a plain one, and the check says so.)
        let of_another_kind = |said: &Value| said["checked"]["classes"].as_array().unwrap().iter().all(|class| class["class"] == "shapes");
        let said = run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        assert!(of_another_kind(&said), "{said}");
        for (name, attribute) in [("fill", "draw:fill-color"), ("line", "svg:stroke-color")] {
            run(&mut s, "shape.format", json!({ "ids": [2], name: "#00aa00" }));
            let said = run(&mut s, "file.save", json!({}));
            assert!(of_another_kind(&said), "themed {themed_too}, {name}: {said}");
            let (graphic, _) = styles(&content_of(&dir.read("a.odg")), 1);
            assert!(graphic.contains(&format!("{attribute}=\"#00aa00\"")), "themed {themed_too}, {name}: {graphic}");
        }
        assert_eq!(shown(&mut opened(&dir.path("a.odg"))), shown(&mut s), "themed {themed_too}");
    }
}

/// **A text with the marker of a tab stop, which only a VSDX file gives, is saved after a theme and an edit**: DiaCraft's data has the marker, and the words are written again without it.
#[test]
fn a_text_with_the_marker_of_a_tab_stop_is_saved_after_a_theme_and_an_edit() {
    let dir = Dir::new();
    let mut s = of_another_vsdx(&dir, &[("<Text>Hello</Text>", "<Text><cp IX=\"0\"/><pp IX=\"0\"/><tp IX=\"0\"/>Hello</Text>")]);
    let marked = |s: &Session| {
        let parts = &shapes(s.document().unwrap())[0].text.as_ref().unwrap().parts;
        parts.iter().any(|part| matches!(part, diacraft_doc::TextPart::Tp(_)))
    };
    assert!(marked(&s), "the marker is read");
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
    save_as(&mut s, &dir, "a.odg");
    for (command, params) in [
        ("shape.format", json!({ "ids": [1], "line": "#00aa00" })),
        ("text.format", json!({ "ids": [1], "bold": true })),
        ("theme.variant", json!({ "variant": 2 })),
    ] {
        run(&mut s, command, params);
        save_into(&mut s, command);
        assert!(marked(&opened(&dir.path("a.odg"))), "{command}: the marker comes back");
    }
    assert_eq!(shown(&mut opened(&dir.path("a.odg"))), shown(&mut s));
}

/// **A one-dimensional shape that is drawn as a path goes into a group with the look of the theme**: the group is measured by the two ends of the shape and not by the path, which stands on the grid of its
/// element, so the file made has the group and its members where the drawing has them. The page is in millimeters.
#[test]
fn a_path_with_two_ends_goes_into_a_group_with_a_theme() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "cause_and_effect_diagram" }));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 0 }));
    for (master, x, y) in [("fish-frame", 2.51, 8.84), ("category-2", 5.74, 4.71)] {
        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "cause-effect", "master": master, "x": x, "y": y }));
    }
    save_as(&mut s, &dir, "a.odg");
    run(&mut s, "shape.group", json!({ "page": 1, "ids": [2, 1] }));
    let in_place = |s: &mut Session| {
        let said = run(s, "file.save", json!({}));
        let classes: Vec<&str> = said["checked"]["classes"].as_array().unwrap().iter().filter_map(|class| class["class"].as_str()).collect();
        assert!(classes.is_empty(), "{said}");
        with_the_look(&said);
    };
    in_place(&mut s);
    run(&mut s, "shape.format", json!({ "ids": [2], "line": "#ff0000" }));
    in_place(&mut s);
    let end = |s: &Session| {
        shapes(s.document().unwrap())
            .iter()
            .find(|shape| shape.id == 2)
            .unwrap()
            .sheet
            .cell("BeginX")
            .unwrap()
            .value
            .as_ref()
            .unwrap()
            .number()
            .unwrap()
    };
    assert!((end(&opened(&dir.path("a.odg"))) - end(&s)).abs() < 1e-6, "the end is where it was");
}

/// **A one-dimensional path whose box in the markup is larger than its frame goes into a group**: the box of the group is larger there too, and the save is made (it was refused) with the members where they were.
#[test]
fn a_path_that_is_larger_than_its_frame_goes_into_a_group() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "value_stream_map", "units": "us" }));
    for (master, x, y) in [("signal-kanban", 1.59, 6.17), ("pull-arrow-3", 3.28, 2.14)] {
        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "value-stream", "master": master, "x": x, "y": y }));
    }
    save_as(&mut s, &dir, "a.odg");
    run(&mut s, "shape.group", json!({ "page": 1, "ids": [2, 1] }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    with_the_look(&said);
    let back = opened(&dir.path("a.odg"));
    let (read, held) = (shapes(back.document().unwrap()), shapes(s.document().unwrap()));
    assert_eq!((read.len(), held.len()), (3, 3));
    let place = |shape: &Shape, name: &str| shape.sheet.cell(name)?.value.as_ref()?.number();
    for (read, held) in read.into_iter().zip(held) {
        for name in ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"] {
            let (read, held) = (place(read, name), place(held, name));
            assert!(held.is_none() || read.zip(held).is_some_and(|(read, held)| (read - held).abs() < 0.0008), "{name}: {read:?} against {held:?}");
        }
    }
}

/// **The look of a theme that is gone is on no copy and in no file made after it**: an opened file takes another theme or none; a duplicate, a file made from the drawing and one made through a `.diacraft` file show
/// what the drawing shows. The markup of the opened file has the shadow, the gradient and the colors of the theme before, and they are not kept as the shapes' own.
#[test]
fn the_look_of_a_theme_that_is_gone_is_on_no_copy_and_in_no_file_made_after_it() {
    let bare = |mut look: Value| {
        for shape in look.as_array_mut().unwrap() {
            shape.as_object_mut().unwrap().retain(|name, _| !name.ends_with("_theme"));
        }
        look
    };
    // (A shape whose corners the theme before rounded has another outline, and the check names the element that the file had.)
    let saves = |s: &mut Session, command: &str, params: Value, what: &str| {
        let said = run(s, command, params);
        assert!(said["checked"]["classes"].as_array().unwrap().iter().all(|class| class["class"] == "kept-data"), "{what}: {said}");
    };
    for look in LOOKS {
        for (command, params) in [
            ("theme.variant", json!({ "variant": 0 })),
            ("theme.apply", json!({ "theme": "inkstone", "variant": 3 })),
            ("theme.apply", json!({ "theme": "none" })),
        ] {
            let what = format!("{look:?}, then {command} {params}");
            let dir = Dir::new();
            save_as(&mut themed(look), &dir, "a.odg");
            let mut s = opened(&dir.path("a.odg"));
            run(&mut s, command, params.clone());
            run(&mut s, "file.save_as", json!({ "path": dir.path("through.diacraft") }));
            let mut through = opened(&dir.path("through.diacraft"));
            saves(&mut through, "file.save_as", json!({ "path": dir.path("through.odg") }), &what);
            assert_eq!(bare(shown(&mut opened(&dir.path("through.odg")))), bare(shown(&mut through)), "{what}: through a .diacraft file");
            let mut s = opened(&dir.path("a.odg"));
            run(&mut s, command, params.clone());
            run(&mut s, "shape.duplicate", json!({ "page": 1, "ids": [1, 2], "dx": 1.0, "dy": 1.0 }));
            saves(&mut s, "file.save", json!({}), &format!("{what}: a duplicate"));
            assert_eq!(run(&mut s, "file.save", json!({}))["edited"], false, "{what}: a second save");
            assert_eq!(bare(shown(&mut opened(&dir.path("a.odg")))), bare(shown(&mut s)), "{what}: a duplicate");
            saves(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }), &format!("{what}: saved as new"));
            assert_eq!(bare(shown(&mut opened(&dir.path("new.odg")))), bare(shown(&mut s)), "{what}: saved as new");
        }
    }
}

/// **A text whose rows hold what no style of a run says, as a VSDX file has it, is saved after a theme and an edit**: the transparency of its color and its size for complex scripts ride in DiaCraft's data, and the
/// words are written again without them. So does the word for the theme's value in a cell of a paragraph that no style says. The save was refused from the theme on.
#[test]
fn a_text_with_cells_that_no_style_says_is_saved_after_a_theme() {
    const ROW: &str = "<Section N=\"Character\"><Row IX=\"0\"><Cell N=\"ColorTrans\" V=\"0.25\"/><Cell N=\"ComplexScriptSize\" V=\"0.2\"/></Row></Section>\
        <Section N=\"Paragraph\"><Row IX=\"0\"><Cell N=\"TextPosAfterBullet\" V=\"Themed\" F=\"THEMEVAL()\"/></Row></Section>";
    let text = format!("{ROW}<Text><cp IX=\"0\"/>Hello</Text>");
    let dir = Dir::new();
    let mut made = of_another_vsdx(&dir, &[("<Text>Hello</Text>", &text)]);
    save_as(&mut made, &dir, "a.odg");
    let mut s = opened(&dir.path("a.odg"));
    let held = |s: &Session| {
        let sheet = shapes(s.document().unwrap())[0].sheet.clone();
        let rows = sheet.sections.iter().flat_map(|section| section.rows.iter().cloned().collect::<Vec<_>>());
        rows.map(|row| ["ColorTrans", "ComplexScriptSize", "TextPosAfterBullet"].iter().filter(|name| row.cells.contains_key(**name)).count())
            .sum::<usize>()
    };
    assert_eq!(held(&s), 3, "the cells are in the file");
    for (command, params) in [
        ("theme.apply", json!({ "theme": "inkstone", "variant": 3 })),
        ("theme.apply", json!({ "theme": "fernwood", "variant": 0 })),
        ("shape.format", json!({ "ids": [1], "line": "#00aa00" })),
        ("text.format", json!({ "ids": [1], "bold": true })),
    ] {
        run(&mut s, command, params);
        save_into(&mut s, command);
        let back = opened(&dir.path("a.odg"));
        assert_eq!(held(&back), 3, "{command}: the cells come back");
    }
    assert_eq!(shown(&mut opened(&dir.path("a.odg"))), shown(&mut s));
}

/// **The shapes of a file that are put into a group keep the look of the theme**: another theme, and a color given to the group, are in the markup of each member, whether the group was made
/// before the last save or after it. (A new theme was not in the markup. The save after a color was refused: the callout has no fill in the theme, and the markup gave it a plain one.)
#[test]
fn the_shapes_of_a_file_keep_the_look_of_the_theme_in_a_group() {
    let edits = [("theme.apply", json!({ "theme": "cinderglow", "variant": 2 })), ("shape.format", json!({ "ids": [3], "fill": "#ff0000" }))];
    for (command, params) in &edits {
        for (opens, saves) in [(false, false), (false, true), (true, false), (true, true)] {
            let what = format!("{command}, opened: {opens}, saved with the group: {saves}");
            let dir = Dir::new();
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({ "units": "us" }));
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "annotations", "master": "circle-callout", "x": 2.0, "y": 8.0 }));
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "basic", "master": "rectangle", "x": 5.0, "y": 8.0 }));
            run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
            save_as(&mut s, &dir, "a.odg");
            if opens {
                s = opened(&dir.path("a.odg"));
            }
            assert_eq!(run(&mut s, "shape.group", json!({ "page": 1, "ids": [1, 2] }))["id"], 3);
            if saves {
                save_into(&mut s, &what);
            }
            run(&mut s, command, params.clone());
            save_into(&mut s, &what);
            let was = shown(&mut s);
            assert_eq!(shown(&mut opened(&dir.path("a.odg"))), was, "{what}");
            let content = content_of(&dir.read("a.odg"));
            for (at, look) in was.as_array().unwrap().iter().filter(|look| look["id"] != 3).enumerate() {
                let (graphic, _) = styles(&content, at);
                let fill = Some(colour(look, "fill")).filter(|fill| fill != "none").map(|fill| format!("draw:fill-color=\"{fill}\""));
                for says in [fill.unwrap_or_else(|| "draw:fill=\"none\"".to_owned()), format!("svg:stroke-color=\"{}\"", colour(look, "line"))] {
                    assert!(graphic.contains(&says), "{what}: {says} of {look} in {graphic}");
                }
            }
        }
    }
}

/// **What the markup states for a changed cell rests on what the master gives the shape too**, on a page with no theme, where the copy says no look: a fill color under the empty fill of a master
/// leaves the fill empty (the save was refused, for the markup gave it a plain one), and a size of the arrow that a master draws is in the file (it was lost without a word).
#[test]
fn a_cell_set_beside_what_the_master_gives_is_saved() {
    for (stencil, master, cell, formula) in [
        ("annotations", "Circle callout", "FillForegnd", "RGB(255,0,0)"),
        ("arrows", "Line Arrow", "EndArrowSize", "4"),
        ("arrows", "Line Arrow", "BeginArrow", "4"),
    ] {
        for template in ["floor_plan", ""] {
            let what = format!("{cell} of {master}, template {template:?}");
            let dir = Dir::new();
            let mut s = Session::isolated();
            run(&mut s, "file.new", if template.is_empty() { json!({ "units": "us" }) } else { json!({ "template": template, "units": "us" }) });
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": stencil, "master": master, "x": 2.0, "y": 8.0 }));
            save_as(&mut s, &dir, "a.odg");
            let mut s = opened(&dir.path("a.odg"));
            run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": cell, "formula": formula }));
            let was = shown(&mut s);
            save_into(&mut s, &what);
            let back = opened(&dir.path("a.odg"));
            // (A color of fixed numbers is saved as its value: `RGB(255,0,0)` comes back as #FF0000.)
            let held = |s: &Session| {
                shapes(s.document().unwrap())[0].sheet.cell(cell).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_lowercase())
            };
            assert_eq!(held(&back), held(&s), "{what}");
            assert!(held(&back).is_some(), "{what}");
            assert_eq!(shown(&mut { back }), was, "{what}");
        }
    }
}

/// **A quick style is in the markup of an opened file, and the save is made**: it gives a line the word for the theme's width, which the markup says as what it shows, and an arrow of the theme's size (that save was
/// refused, and the width of the line stayed the old one). The shape goes on following the theme.
#[test]
fn a_quick_style_after_the_file_is_opened_is_in_the_markup() {
    for row in [1, 4, 6] {
        for opens in [false, true] {
            let what = format!("row {row}, opened: {opens}");
            let dir = Dir::new();
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({ "units": "us" }));
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": 2.0, "y": 9.0 }));
            run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "arrows", "master": "Line Arrow", "x": 5.0, "y": 9.0 }));
            run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
            save_as(&mut s, &dir, "a.odg");
            if opens {
                s = opened(&dir.path("a.odg"));
            }
            run(&mut s, "shape.quick_style", json!({ "page": 1, "ids": [1, 2], "row": row, "column": 3 }));
            save_into(&mut s, &what);
            let mut back = opened(&dir.path("a.odg"));
            assert_eq!(shown(&mut back), shown(&mut s), "{what}");
            let content = content_of(&dir.read("a.odg"));
            for (at, look) in shown(&mut s).as_array().unwrap().iter().enumerate() {
                let (graphic, _) = styles(&content, at);
                let width = graphic.split("svg:stroke-width=\"").nth(1).unwrap().split('"').next().unwrap();
                let (number, unit) = width.split_at(width.find(|c: char| c.is_ascii_alphabetic()).unwrap());
                let points = number.parse::<f64>().unwrap() * if unit == "in" { 72.0 } else { 1.0 };
                assert!((points - look["weight"].as_f64().unwrap()).abs() < 0.01, "{what}: {width} of {look}");
            }
            if opens {
                let held = |s: &Session| shapes(s.document().unwrap())[1].sheet.cell("LineWeight").cloned();
                assert_eq!(held(&back), held(&s), "{what}: the width goes on following the theme");
                run(&mut s, "theme.apply", json!({ "theme": "fernwood", "variant": 3 }));
                save_into(&mut s, &what);
                assert_eq!(shown(&mut opened(&dir.path("a.odg"))), shown(&mut s), "{what}: another theme");
            }
        }
    }
}

/// **Words that are hidden stay in a file that another program saved**, which does not say the cells of the `Theme` style: they are in DiaCraft's data alone, and the markup that gives the shape its look has
/// none of them.
#[test]
fn hidden_words_stay_in_a_themed_file_that_another_program_saved() {
    let words = |shape: &&Shape| -> String {
        let parts = shape.text.iter().flat_map(|text| text.parts.iter());
        parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
    };
    let dir = Dir::new();
    let mut s = of_another_vsdx(&dir, &[("<Cell N=\"PinX\" V=\"5\"", "<Cell N=\"HideText\" V=\"1\"/><Cell N=\"PinX\" V=\"5\"")]);
    run(&mut s, "theme.apply", json!({ "theme": LOOKS[0].0, "variant": LOOKS[0].1 }));
    save_as(&mut s, &dir, "a.odg");
    let bytes = dir.read("a.odg");
    dir.write("b.odg", &saved_by_another(&bytes, content_of(&bytes), false));
    let back = opened(&dir.path("b.odg"));
    assert_eq!(shapes(back.document().unwrap()).iter().map(words).collect::<Vec<_>>(), ["Hello", "Own", "label"]);
}

/// **The words of a shape put on a page of an opened file have the look of the theme in the markup**, as the other shapes' words have: their color, face and size. That holds for a file saved with a
/// theme and for a theme given after the file was opened. The file opened again shows what the session showed.
#[test]
fn the_words_of_a_shape_put_into_an_opened_file_have_the_look_of_the_theme() {
    for look in LOOKS {
        for given_after in [false, true] {
            let what = format!("{look:?}, theme given after the file was opened: {given_after}");
            let dir = Dir::new();
            if given_after {
                save_as(&mut drawing(), &dir, "file.odg");
            } else {
                save_as(&mut themed(look), &dir, "file.odg");
            }
            let mut s = opened(&dir.path("file.odg"));
            if given_after {
                run(&mut s, "theme.apply", json!({ "theme": look.0, "variant": look.1 }));
            }
            let id = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "decision", "x": 2.0, "y": 5.0 }))["id"].clone();
            run(&mut s, "shape.set_text", json!({ "page": 1, "id": id, "text": "New" }));
            let was = shown(&mut s);
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
            with_the_look(&said);
            let content = content_of(&dir.read("file.odg"));
            let at = was.as_array().unwrap().iter().position(|shape| shape["id"] == id).expect("the new shape");
            let shape = &was[at];
            let (_, words) = styles(&content, at);
            assert!(words.contains(&format!("fo:color=\"{}\"", colour(shape, "color"))), "{what}: {words}");
            assert!(words.contains(&format!("style:font-name=\"{}\"", colour(shape, "font"))), "{what}: {words}");
            assert!(words.contains("fo:font-size=\""), "{what}: {words}");
            assert_eq!(shown(&mut opened(&dir.path("file.odg"))), was, "{what}: opened again");
        }
    }
}
