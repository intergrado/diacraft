//! The styles of a themed drawing and the new numbers that a drawing of an older DiaCraft gets at the save, in each kind of file.

use diacraft_container::zip::{Archive, ArchiveWriter, Method};
use diacraft_container::{Limits, Work};
use diacraft_doc::{Document, Links, RawNode, Sheet, local_name};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use serde_json::{Value, json};

use super::own_style::{drawn, give, links, weight};
use super::style_numbers::{all, named, numbers, own_styles, saved};
use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::native_common::{Dir, opened, pinned};
use crate::{run, snapshot};

/// The styles of a themed drawing, in the order they are made.
const FORM: [(u32, &str); 4] = [(6, "Theme"), (3, "Normal"), (1, "Text Only"), (2, "None")];

/// The default styles for text, lines and fill, and the one for guides, that the settings of the drawing state.
fn defaults(d: &Document) -> [Option<String>; 4] {
    let settings = d.passthrough.iter().find_map(|placed| match &placed.node {
        RawNode::Element(el) if local_name(&el.name) == "DocumentSettings" => Some(el),
        _ => None,
    });
    ["DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"]
        .map(|name| settings.and_then(|el| el.attrs.get(name)).map(str::to_owned))
}

fn stated(style: &str) -> [Option<String>; 4] {
    [style, style, style, "0"].map(|value| Some(value.to_owned()))
}

/// The links and the cells of each style after the root.
fn sheets(d: &Document) -> Vec<(Links, Vec<(String, String)>)> {
    let cells = |sheet: &Sheet| {
        let mut cells: Vec<(String, String)> =
            sheet.cells.iter().map(|(name, cell)| (name.as_str().to_owned(), format!("{:?} {:?}", cell.value, cell.formula))).collect();
        cells.sort();
        cells
    };
    d.styles.iter().skip(1).map(|style| (style.sheet.links, cells(&style.sheet))).collect()
}

/// A themed drawing with a drawn rectangle and one of a stencil on page 1, and one drawn on page 2. → the two of page 1.
fn themed(s: &mut Session) -> [u32; 2] {
    run(s, "theme.apply", json!({ "theme": "tidepool" }));
    let of_a_tool = id_of(&run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] })));
    let of_a_stencil = drop_shape(s, "circle", 5.0, 3.0);
    let page = run(s, "page.add", json!({}))["id"].clone();
    run(s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] }));
    [of_a_tool, of_a_stencil]
}

/// The parts of the package `bytes`, in their order.
fn parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = Archive::read(bytes, &Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|entry| entry.name.clone()).collect();
    names.into_iter().enumerate().map(|(at, name)| (name, archive.inflate(at, &mut Work::default()).unwrap())).collect()
}

fn with_parts(parts: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    let mut writer = ArchiveWriter::new();
    for (name, data) in parts {
        writer.add(&name, &data, Method::Deflated).unwrap();
    }
    writer.finish().unwrap()
}

/// The file `bytes` as an older DiaCraft made it: each style of `now` under its number of `then`, no style beside *Theme* and no default style.
fn as_before(bytes: &[u8], then: &[(u32, u32)]) -> Vec<u8> {
    let old = parts(bytes).into_iter().map(|(name, data)| {
        if !name.ends_with(".xml") || name.starts_with("docProps") {
            return (name, data);
        }
        let mut text = String::from_utf8(data).unwrap();
        for id in [1, 2, 3] {
            if let Some(from) = text.find(&format!("<StyleSheet ID=\"{id}\"")) {
                let to = from + text[from..].find("</StyleSheet>").unwrap() + "</StyleSheet>".len();
                text.replace_range(from..to, "");
            }
        }
        for family in ["Text", "Line", "Fill"] {
            text = text.replace(&format!("Default{family}Style=\"3\""), &format!("Default{family}Style=\"0\""));
            for (now, then) in then {
                text = text.replace(&format!(" {family}Style=\"{now}\""), &format!(" {family}Style=\"@{then}\""));
            }
            text = text.replace(&format!(" {family}Style=\"@"), &format!(" {family}Style=\""));
        }
        for (now, then) in then {
            text = text.replace(&format!("<StyleSheet ID=\"{now}\""), &format!("<StyleSheet ID=\"@{then}\""));
        }
        (name, text.replace("<StyleSheet ID=\"@", "<StyleSheet ID=\"").into_bytes())
    });
    with_parts(old.collect())
}

/// The names of the parts that `after` holds otherwise than `before`, but for the properties.
fn rewritten(before: &[u8], after: &[u8]) -> Vec<String> {
    let was = parts(before);
    let now = parts(after).into_iter().filter(|(name, _)| !name.starts_with("docProps"));
    now.filter(|part| !was.contains(part)).map(|(name, _)| name.rsplit('/').next().unwrap().to_owned()).collect()
}

fn save(s: &mut Session) -> Value {
    let saved = run(s, "file.save", json!({}));
    // (A `.diacraft` file is the drawing itself, and nothing is checked.)
    assert!(saved["checked"].is_null() || saved["checked"]["classes"] == json!([]), "{saved}");
    saved
}

fn move_shape(s: &mut Session, id: u32) {
    run(s, "shape.move", json!({ "page": 1, "ids": [id], "dx": 0.5, "dy": 0.25 }));
}

#[test]
fn a_chosen_theme_gives_the_drawing_its_styles_in_one_step() {
    let mut s = pinned();
    let blank = snapshot(&s);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    assert_eq!(numbers(doc(&s)), named(&FORM));
    let parents = |id: u32| doc(&s).style(id).unwrap().sheet.links;
    assert_eq!([6, 3, 1, 2].map(parents), [all(0), all(6), all(3), all(3)]);
    assert_eq!(snapshot(&s).undo_steps, blank.undo_steps + 1);
    // Another theme, no theme and the theme taken off its shapes leave the styles as they are.
    let held = doc(&s).styles.clone();
    for (id, params) in [
        ("theme.apply", json!({ "theme": "fernwood" })),
        ("theme.apply", json!({ "theme": "none" })),
        ("theme.apply", json!({ "theme": "tidepool" })),
    ] {
        run(&mut s, id, params);
        assert!(doc(&s).styles == held, "{id}");
    }
    for _ in 0..4 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(s.document().cloned() == blank.document, "undone to the bit");
}

#[test]
fn a_themed_drawing_has_its_styles_in_each_kind_of_file_and_is_the_same_when_it_is_opened() {
    let dir = Dir::new();
    let mut s = pinned();
    let shapes = themed(&mut s);
    assert_eq!(shapes.map(|id| links(doc(&s), id).fill), [Some(6), None], "the shapes follow Theme, and none Normal");
    let picture = drawn(doc(&s));
    for name in ["themed.diacraft", "themed.odg", "themed.vsdx"] {
        saved(&mut s, &dir, name);
        let mut read = opened(&dir.path(name));
        assert_eq!(numbers(doc(&read)), named(&FORM), "{name}");
        assert_eq!(sheets(doc(&read)), sheets(doc(&s)), "{name}: the styles");
        assert!(drawn(doc(&read)) == picture, "{name}: the picture");
        let bytes = dir.read(name);
        save(&mut read);
        assert!(dir.read(name) == bytes, "{name}: a save with no edit");
        // Each of them saved as another kind.
        let other = format!("{name}.vsdx");
        saved(&mut read, &dir, &other);
        let read = opened(&dir.path(&other));
        assert_eq!((numbers(doc(&read)), defaults(doc(&read))), (named(&FORM), stated("3")), "{other}");
        assert!(drawn(doc(&read)) == picture, "{other}: the picture");
    }
}

/// The first save states the default styles of the file, which the drawing in the window does not hold: a theme chosen after it, and taken back by Undo, says them anew.
#[test]
fn a_theme_chosen_or_undone_after_a_save_changes_the_default_styles_of_the_file() {
    let dir = Dir::new();
    let mut s = pinned();
    drop_shape(&mut s, "rectangle", 2.0, 3.0);
    saved(&mut s, &dir, "a.vsdx");
    let of_the_file = |dir: &Dir| {
        let read = opened(&dir.path("a.vsdx"));
        (numbers(doc(&read)), defaults(doc(&read)))
    };
    assert_eq!(of_the_file(&dir), (Vec::new(), stated("0")));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    save(&mut s);
    assert_eq!(of_the_file(&dir), (named(&FORM), stated("3")));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(of_the_file(&dir), (Vec::new(), stated("0")));
    // The same in a drawing that was opened, which holds what its file states.
    let mut read = opened(&dir.path("a.vsdx"));
    run(&mut read, "theme.apply", json!({ "theme": "tidepool" }));
    save(&mut read);
    assert_eq!(of_the_file(&dir), (named(&FORM), stated("3")));
    let bytes = dir.read("a.vsdx");
    save(&mut read);
    assert!(dir.read("a.vsdx") == bytes, "a save after it with no edit");
    run(&mut read, "edit.undo", json!({}));
    save(&mut read);
    assert_eq!(of_the_file(&dir), (Vec::new(), stated("0")));
}

#[test]
fn an_older_drawing_with_own_styles_gets_new_numbers_with_the_first_edit_that_is_saved() {
    let dir = Dir::new();
    let mut s = pinned();
    let [first, second] = [2.0, 5.0].map(|x| drop_shape(&mut s, "rectangle", x, 3.0));
    let [one, _, three, _] = own_styles(&mut s);
    give(&mut s, three, &[first], false);
    give(&mut s, one, &[second], false);
    let page = run(&mut s, "page.add", json!({}))["id"].clone();
    let drawn_there = id_of(&run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] })));
    run(&mut s, "style.apply", json!({ "id": three, "ids": [drawn_there], "page": page }));
    saved(&mut s, &dir, "new.vsdx");
    let old = as_before(&dir.read("new.vsdx"), &[(7, 1), (8, 2), (9, 3), (10, 4)]);
    dir.write("old.vsdx", &old);
    let was = named(&[(1, "Own 1"), (2, "Own 2"), (3, "Own 3"), (4, "Loud")]);
    let now = named(&[(7, "Own 1"), (8, "Own 2"), (9, "Own 3"), (10, "Loud")]);

    let mut read = opened(&dir.path("old.vsdx"));
    assert_eq!((numbers(doc(&read)), links(doc(&read), first)), (was.clone(), all(3)));
    save(&mut read);
    assert_eq!(rewritten(&old, &dir.read("old.vsdx")), Vec::<String>::new(), "a save with no edit");
    assert_eq!(numbers(doc(&opened(&dir.path("old.vsdx")))), was);

    move_shape(&mut read, second);
    let (picture, steps) = (drawn(doc(&read)), snapshot(&read).undo_steps);
    save(&mut read);
    let bytes = dir.read("old.vsdx");
    let of_the_file = opened(&dir.path("old.vsdx"));
    let d = doc(&of_the_file);
    assert_eq!((numbers(d), links(d, first), links(d, second)), (now.clone(), all(9), all(7)));
    assert_eq!((d.style(10).unwrap().sheet.links, weight(d, first)), (all(7), 6.0));
    let other_page = d.pages.get(1).unwrap().shapes.get(0).unwrap().sheet.links;
    assert_eq!(other_page, all(9), "the page that nobody touched");
    assert!(drawn(d) == picture, "the picture");
    // The drawing in the window keeps its numbers, and there is no step for them.
    assert_eq!((numbers(doc(&read)), snapshot(&read).undo_steps), (was, steps));

    save(&mut read);
    assert!(dir.read("old.vsdx") == bytes, "a save after it with no edit");
    move_shape(&mut read, first);
    save(&mut read);
    assert_eq!(rewritten(&bytes, &dir.read("old.vsdx")), ["page1.xml"], "an edit of one page");
    // A style added and one deleted: the others keep the numbers of the file.
    let added = id_of(&run(&mut read, "style.add", json!({ "name": "Added" })));
    run(&mut read, "style.delete", json!({ "id": 2 }));
    save(&mut read);
    let again = opened(&dir.path("old.vsdx"));
    assert_eq!((added, numbers(doc(&again))), (7, named(&[(7, "Own 1"), (9, "Own 3"), (10, "Loud"), (11, "Added")])));
    assert_eq!((links(doc(&again), first), links(doc(&again), second)), (all(9), all(7)));

    // The file opened again has the new numbers, and an edit leaves them.
    let mut again = opened(&dir.path("old.vsdx"));
    let (held, bytes) = (numbers(doc(&again)), dir.read("old.vsdx"));
    move_shape(&mut again, first);
    save(&mut again);
    assert_eq!(rewritten(&bytes, &dir.read("old.vsdx")), ["page1.xml"]);
    assert_eq!(numbers(doc(&opened(&dir.path("old.vsdx")))), held);
}

#[test]
fn an_older_themed_drawing_gets_the_styles_beside_the_theme_with_the_first_edit_that_is_saved() {
    let dir = Dir::new();
    let mut s = pinned();
    let [shape, _] = themed(&mut s);
    saved(&mut s, &dir, "new.vsdx");
    let old = as_before(&dir.read("new.vsdx"), &[(6, 1)]);
    dir.write("old.vsdx", &old);
    let mut read = opened(&dir.path("old.vsdx"));
    let was = named(&[(1, "Theme")]);
    assert_eq!((numbers(doc(&read)), defaults(doc(&read)), links(doc(&read), shape)), (was.clone(), stated("0"), all(1)));
    save(&mut read);
    assert_eq!(rewritten(&old, &dir.read("old.vsdx")), Vec::<String>::new(), "a save with no edit");
    move_shape(&mut read, shape);
    let picture = drawn(doc(&read));
    save(&mut read);
    let bytes = dir.read("old.vsdx");
    let of_the_file = opened(&dir.path("old.vsdx"));
    let d = doc(&of_the_file);
    assert_eq!((numbers(d), defaults(d), links(d, shape)), (named(&FORM), stated("3"), all(6)));
    assert!(drawn(d) == picture, "the picture");
    assert_eq!(numbers(doc(&read)), was, "the drawing in the window");
    save(&mut read);
    assert!(dir.read("old.vsdx") == bytes, "a save after it with no edit");
    move_shape(&mut read, shape);
    save(&mut read);
    assert_eq!(rewritten(&bytes, &dir.read("old.vsdx")), ["page1.xml"], "an edit of one page");
    // A file of masters is given no style that they do not follow, and the theme its own number.
    saved(&mut read, &dir, "old.vssx");
    assert_eq!(numbers(doc(&opened(&dir.path("old.vssx")))), named(&[(6, "Theme")]));
}

/// A file of another program keeps its numbers and its names, also once DiaCraft has saved into it, and a style made in it is numbered from 7.
#[test]
fn a_file_of_another_program_keeps_the_numbers_of_its_styles() {
    let dir = Dir::new();
    let sheet = |id: u32, name: &str, inner: &str| {
        format!("<StyleSheet ID=\"{id}\" NameU=\"{name}\" LineStyle=\"0\" FillStyle=\"0\" TextStyle=\"0\">{inner}</StyleSheet>")
    };
    let styles = sheet(1, "Text Only", "")
        + &sheet(2, "Body", &cell("LineWeight", "0.05"))
        + &sheet(3, "Normal", "")
        + &sheet(4, "Guide", "")
        + &sheet(5, "Theme", "");
    let held: String = [("PinX", "2"), ("PinY", "2"), ("Width", "1"), ("Height", "1")].iter().map(|(name, value)| cell(name, value)).collect();
    let shapes = shape_with(1, r#" Type="Shape" LineStyle="2" FillStyle="2" TextStyle="2""#, &held);
    let file = VsdxBuilder::new().more_styles(&styles).page(PageSpec::new(1, "One").shapes(&shapes)).build();
    let mut read = opened(&dir.write("foreign.vsdx", &file));
    let theirs = [(1, "Text Only"), (2, "Body"), (3, "Normal"), (4, "Guide"), (5, "Theme")];
    assert_eq!(numbers(doc(&read)), named(&theirs));
    for _ in 0..2 {
        move_shape(&mut read, 1);
        save(&mut read);
        read = opened(&dir.path("foreign.vsdx"));
        assert_eq!((numbers(doc(&read)), links(doc(&read), 1)), (named(&theirs), all(2)));
    }
    assert_eq!(id_of(&run(&mut read, "style.add", json!({ "name": "Own" }))), 7);
    run(&mut read, "theme.apply", json!({ "theme": "tidepool" }));
    save(&mut read);
    let mut wanted = theirs.to_vec();
    wanted.push((7, "Own"));
    let again = opened(&dir.path("foreign.vsdx"));
    assert_eq!(numbers(doc(&again)), named(&wanted));
    assert_eq!(doc(&again).style(3).unwrap().sheet.links, all(0), "Normal stands on the style it stood on");
}

/// Two drawings whose numbers differ: the copy finds its style by name, and brings it where there is none.
#[test]
fn a_shape_with_an_own_style_is_pasted_between_drawings_whose_numbers_differ() {
    let dir = Dir::new();
    let mut s = pinned();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let [.., three, _] = own_styles(&mut s);
    give(&mut s, three, &[shape], false);
    saved(&mut s, &dir, "new.vsdx");
    dir.write("old.vsdx", &as_before(&dir.read("new.vsdx"), &[(7, 1), (8, 2), (9, 3), (10, 4)]));
    for (from, to, wanted) in [("old.vsdx", "new.vsdx", 9), ("new.vsdx", "old.vsdx", 3), ("old.vsdx", "", 7)] {
        let mut from_there = opened(&dir.path(from));
        run(&mut from_there, "edit.copy", json!({ "ids": [shape] }));
        let mut there = if to.is_empty() { pinned() } else { opened(&dir.path(to)) };
        let count = doc(&there).styles.len();
        let pasted = paste_from(&mut there, &fragment_of(&from_there));
        let id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
        assert_eq!((links(doc(&there), id), weight(doc(&there), id)), (all(wanted), 6.0), "{from} to {to}");
        assert_eq!(doc(&there).styles.len(), if to.is_empty() { count + 1 } else { count }, "{from} to {to}");
    }
}

/// The numbers and the styles that a save gave an older drawing are no change that a person made.
#[test]
fn an_older_drawing_and_its_save_differ_by_the_edit_alone_and_a_drawing_and_its_file_in_nothing() {
    let dir = Dir::new();
    let mut s = pinned();
    let [shape, _] = themed(&mut s);
    saved(&mut s, &dir, "new.vsdx");
    let compared = run(&mut s, "drawing.compare", json!({ "other": dir.path("new.vsdx") }));
    assert_eq!(compared["items"], json!([]), "{compared}");
    let old = as_before(&dir.read("new.vsdx"), &[(6, 1)]);
    let mut read = opened(&dir.write("old.vsdx", &old));
    move_shape(&mut read, shape);
    saved(&mut read, &dir, "saved.vsdx");
    for (this, other) in [("saved.vsdx", "old.vsdx"), ("old.vsdx", "saved.vsdx")] {
        let compared = run(&mut opened(&dir.path(this)), "drawing.compare", json!({ "other": dir.path(other) }));
        let kinds: Vec<&str> = compared["items"].as_array().unwrap().iter().map(|item| item["kind"].as_str().unwrap()).collect();
        assert_eq!(kinds, ["moved"], "{this} with {other}: {compared}");
    }
}
