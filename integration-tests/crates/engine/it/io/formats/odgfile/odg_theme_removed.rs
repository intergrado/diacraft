//! **A drawing whose theme was taken away again is right in another program**: its shapes stand on the `Theme` style still, whose cells are `THEMEVAL()` and which the file leaves empty, so the
//! markup of each says the fill, the line and the words as they are drawn. DiaCraft opens the file with the shapes on the style, and a theme chosen later reaches them.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_theme_look::{save_as, shapes, shown};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of};

/// The elements of a shape in a page of the markup.
const ELEMENTS: [&str; 7] =
    ["<draw:custom-shape ", "<draw:connector ", "<draw:line ", "<draw:frame ", "<draw:path ", "<draw:polyline ", "<draw:rect "];

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A new drawing, with the theme `theme` when one is named, and then a drawn rectangle, a drawn line, a dropped master, a connector and a text box, each with words.
fn drawing(theme: Option<&str>) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    if let Some(theme) = theme {
        run(&mut s, "theme.apply", json!({ "theme": theme }));
    }
    let rectangle = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 8.0], [3.0, 9.0]] })));
    let line = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "line", "points": [[1.0, 6.0], [3.0, 6.5]] })));
    let master = id_of(&run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "basic", "master": "rectangle", "x": 5.0, "y": 8.0 })));
    let connector = id_of(&run(&mut s, "connector.add", json!({ "page": 1, "from": { "id": rectangle }, "to": { "id": master } })));
    for (id, words) in [(rectangle, "Drawn"), (line, "Line"), (master, "Master"), (connector, "Joined")] {
        run(&mut s, "shape.set_text", json!({ "page": 1, "id": id, "text": words }));
    }
    run(&mut s, "text.box", json!({ "page": 1, "x": 5.0, "y": 6.0, "text": "Box" }));
    s
}

/// [`drawing`] under a theme that is then taken away.
fn removed() -> Session {
    let mut s = drawing(Some("tidepool"));
    run(&mut s, "theme.apply", json!({ "theme": "none" }));
    s
}

/// The style `name` of `content`, its start tag and what it holds.
fn style(content: &str, name: &str) -> String {
    let from = content.find(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}"));
    let tag = content[from..].split_inclusive('>').next().unwrap();
    if tag.ends_with("/>") { tag.to_owned() } else { content[from..].split("</style:style>").next().unwrap().to_owned() }
}

/// For each shape element of the pages of `content`, in their order: its graphic style, and the styles of its words.
fn looks(content: &str) -> Vec<(String, String)> {
    let page = &content[content.find("<draw:page ").expect("a page")..];
    let mut places: Vec<usize> = ELEMENTS.iter().flat_map(|tag| page.match_indices(tag)).map(|(from, _)| from).collect();
    places.sort_unstable();
    places
        .iter()
        .enumerate()
        .map(|(at, from)| {
            let element = &page[*from..places.get(at + 1).copied().unwrap_or(page.len())];
            let named = |attribute: &str| {
                let names = element.split(attribute).skip(1).filter_map(|rest| rest.split('"').next());
                names.map(|name| style(content, name)).collect::<String>()
            };
            let graphic = element.split("draw:style-name=\"").nth(1).and_then(|rest| rest.split('"').next()).map(|name| style(content, name));
            (graphic.unwrap_or_default(), named("text:style-name=\""))
        })
        .collect()
}

/// The first value of the attribute `name` in `style`.
fn value<'a>(style: &'a str, name: &str) -> Option<&'a str> {
    style.split_once(&format!(" {name}=\""))?.1.split_once('"').map(|(value, _)| value)
}

/// Whether a graphic style stands on the `Theme` style, which the file leaves empty.
fn on_theme(graphic: &str) -> bool {
    value(graphic, "style:parent-style-name") == Some("Theme")
}

/// Each element of `content` that stands on the `Theme` style says its look: a white fill and a black line of a width where it has either, and black words of a face and a size. The rectangle, the line,
/// the dropped master and the connector stand on it.
fn assert_says_the_look(content: &str, what: &str) {
    let all = looks(content);
    assert_eq!(all.len(), 5, "{what}: {content}");
    for at in [0, 1, 2, 3] {
        assert!(on_theme(&all[at].0), "{what}, element {at} stands on Theme: {}", all[at].0);
    }
    for (at, (graphic, words)) in all.iter().enumerate().filter(|(_, (graphic, _))| on_theme(graphic)) {
        if value(graphic, "draw:fill") != Some("none") {
            assert_eq!(value(graphic, "draw:fill-color"), Some("#ffffff"), "{what}, element {at}: {graphic}");
        }
        if value(graphic, "draw:stroke") != Some("none") {
            assert_eq!(value(graphic, "svg:stroke-color"), Some("#000000"), "{what}, element {at}: {graphic}");
            assert!(value(graphic, "svg:stroke-width").is_some(), "{what}, element {at}: {graphic}");
        }
        let whole = format!("{graphic}{words}");
        assert_eq!(value(&whole, "fo:color"), Some("#000000"), "{what}, element {at}: {whole}");
        assert!(value(&whole, "style:font-name").is_some(), "{what}, element {at}: no face: {whole}");
        assert!(value(&whole, "fo:font-size").is_some(), "{what}, element {at}: no size: {whole}");
    }
}

#[test]
fn every_shape_of_a_drawing_whose_theme_is_gone_says_its_look() {
    let dir = Dir::new();
    save_as(&mut removed(), &dir, "none.odg");
    assert_says_the_look(&content_of(&dir.read("none.odg")), "saved");
}

#[test]
fn the_file_opens_with_the_shapes_on_the_theme_style_still() {
    let dir = Dir::new();
    let mut first = removed();
    let cells = shown(&mut first);
    let links = |s: &Session| shapes(s.document().unwrap()).iter().map(|shape| (shape.id, shape.sheet.links)).collect::<Vec<_>>();
    let linked = links(&first);
    save_as(&mut first, &dir, "none.odg");
    let mut back = opened(&dir.path("none.odg"));
    assert_eq!((shown(&mut back), links(&back)), (cells, linked), "every shape as before");
    run(&mut back, "theme.apply", json!({ "theme": "tidepool" }));
    let mut start = drawing(Some("tidepool"));
    assert_eq!(shown(&mut back), shown(&mut start), "the theme chosen again gives the picture of the start");
}

#[test]
fn a_save_into_the_file_after_an_edit_says_the_same_look() {
    let dir = Dir::new();
    save_as(&mut removed(), &dir, "none.odg");
    let mut back = opened(&dir.path("none.odg"));
    let first = shapes(back.document().unwrap())[0].id;
    run(&mut back, "shape.set_text", json!({ "page": 1, "id": first, "text": "Drawn again" }));
    run(&mut back, "shape.move", json!({ "ids": [first], "dx": 0.25, "dy": 0.0 }));
    run(&mut back, "file.save", json!({}));
    assert_says_the_look(&content_of(&dir.read("none.odg")), "saved into the file");
}

#[test]
fn a_shape_edited_and_saved_again_in_the_session_that_saved_it_says_the_same_look() {
    let dir = Dir::new();
    let mut s = removed();
    save_as(&mut s, &dir, "none.odg");
    let first = shapes(s.document().unwrap())[0].id;
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": first, "text": "Drawn again" }));
    run(&mut s, "file.save", json!({}));
    assert_says_the_look(&content_of(&dir.read("none.odg")), "saved twice");
}

/// The shapes of the drawing are those of an `.odg`, and the file is written from the drawing alone: it has no file of its own to be written into.
#[test]
fn a_file_written_from_a_drawing_of_an_odg_with_no_file_of_its_own_says_the_same_look() {
    let dir = Dir::new();
    save_as(&mut removed(), &dir, "none.odg");
    save_as(&mut opened(&dir.path("none.odg")), &dir, "none.diacraft");
    save_as(&mut opened(&dir.path("none.diacraft")), &dir, "again.odg");
    assert_says_the_look(&content_of(&dir.read("again.odg")), "by way of .diacraft");

    save_as(&mut removed(), &dir, "none.otg");
    let mut made = Session::isolated();
    run(&mut made, "file.new", json!({ "template": dir.path("none.otg") }));
    save_as(&mut made, &dir, "made.odg");
    assert_says_the_look(&content_of(&dir.read("made.odg")), "made from a template");
}

#[test]
fn a_drawing_with_a_theme_on_one_page_and_none_on_the_other_says_the_look_of_each() {
    let dir = Dir::new();
    let mut s = drawing(Some("tidepool"));
    let second = id_of(&run(&mut s, "page.add", json!({})));
    run(&mut s, "shape.draw", json!({ "page": second, "tool": "rectangle", "points": [[1.0, 8.0], [3.0, 9.0]] }));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "page": second }));
    run(&mut s, "theme.apply", json!({ "theme": "none", "page": second }));
    save_as(&mut s, &dir, "two.odg");
    let content = content_of(&dir.read("two.odg"));
    let pages: Vec<&str> = content.split("<draw:page ").skip(1).collect();
    assert_eq!(pages.len(), 2);
    let rectangle = |page: &str| {
        let from = page.find("<draw:custom-shape ").expect("a shape");
        style(&content, page[from..].split("draw:style-name=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap())
    };
    let colors = |graphic: &str| (value(graphic, "draw:fill-color").map(str::to_owned), value(graphic, "svg:stroke-color").map(str::to_owned));
    let white_and_black = (Some("#ffffff".to_owned()), Some("#000000".to_owned()));
    assert_eq!(colors(&rectangle(pages[1])), white_and_black, "the page with no theme: {}", rectangle(pages[1]));
    assert_ne!(colors(&rectangle(pages[0])), white_and_black, "the themed page: {}", rectangle(pages[0]));
}
