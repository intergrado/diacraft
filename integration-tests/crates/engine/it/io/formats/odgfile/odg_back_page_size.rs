//! **Each page of an `.odg` keeps its own size when another one changes.** Pages of one size share a page layout of the file, a background page among them, and a save that changes the size of one of them writes it into that
//! layout only when no other page is on it afterwards. Each drawing here is built, saved, opened and edited; it is saved three times with an edit between, and read back after each save.

use diacraft_doc::{Shape, Sheet, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{Dir, opened};

/// The sides of two papers, in inches.
const A3: (f64, f64) = (11.692913386, 16.535433071);
const A4: (f64, f64) = (8.267716535, 11.692913386);

/// A case: its name, the steps before the file is saved and opened, and those after it.
struct Case {
    name: &'static str,
    start: Vec<Call>,
    steps: Vec<Call>,
}

/// A command and what it is given.
type Call = (&'static str, Value);

fn case(name: &'static str, start: &[&[Call]], steps: &[&[Call]]) -> Case {
    let joined = |lists: &[&[Call]]| lists.iter().flat_map(|list| list.iter().cloned()).collect();
    Case { name, start: joined(start), steps: joined(steps) }
}

fn sized(page: u32, (width, height): (f64, f64)) -> [Call; 1] {
    [("page.size", json!({ "page": page, "width": width, "height": height }))]
}

fn turned(page: u32) -> [Call; 1] {
    [("page.orientation", json!({ "page": page, "orientation": "landscape" }))]
}

fn added(background: bool) -> [Call; 1] {
    [("page.add", json!({ "background": background }))]
}

/// A page with a shape on it that holds words: the page `page`, which is the next one of the drawing.
fn added_with_words(page: u32, background: bool) -> [Call; 3] {
    let [add] = added(background);
    let drawn = ("shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1, 8], [3, 9]] }));
    [add, drawn, ("shape.set_text", json!({ "page": page, "id": 1, "text": format!("Seite {page}") }))]
}

/// The characters of the words of a shape.
fn words_of(shape: &Shape) -> String {
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    parts.filter_map(|part| if let TextPart::Chars(words) = part { Some(words.to_string()) } else { None }).collect()
}

/// What the page `page` of a drawing is said to be by number, its sizes to a millionth of an inch, and the same of each of its shapes.
fn page_of(s: &mut Session, page: u32) -> (String, Value) {
    let setup = run(s, "page.setup", json!({ "page": page }));
    let round = |value: f64| (value * 1e6).round() / 1e6;
    let number = |value: &Value| round(value.as_f64().unwrap());
    let doc = s.document().unwrap();
    let name = |id: &Value| id.as_u64().and_then(|id| doc.page(u32::try_from(id).ok()?)).map(|page| page.name.to_string());
    let held = doc.page(page).unwrap();
    let cell = |sheet: &Sheet, name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).map(round);
    let shape = |shape: &Shape| {
        let place = ["PinX", "PinY", "Width", "Height"].map(|name| cell(&shape.sheet, name));
        json!({ "place": place, "words": words_of(shape) })
    };
    let said = json!({
        "background": setup["background"],
        "back": name(&setup["back_page"]),
        "size": [number(&setup["width"]), number(&setup["height"])],
        "orientation": setup["orientation"],
        "margin": cell(&held.sheet, "PageLeftMargin"),
        "scale": [cell(&held.sheet, "PageScale"), cell(&held.sheet, "DrawingScale")],
        "shapes": held.shapes.iter().map(|one| shape(one)).collect::<Vec<_>>(),
    });
    (held.name.to_string(), said)
}

/// The pages of a drawing by their names: a file holds the background pages after the others, and no numbers.
fn pages_of(s: &mut Session) -> Vec<(String, Value)> {
    let ids: Vec<u32> = s.document().unwrap().pages.iter().map(|page| page.id).collect();
    let mut pages: Vec<(String, Value)> = ids.into_iter().map(|id| page_of(s, id)).collect();
    pages.sort_by(|one, other| one.0.cmp(&other.0));
    pages
}

/// Three saves of the drawing of `case` into the file `file`, with an edit of page 1 between them: each is read back as the drawing is, and the check of the save names no class.
fn is_saved_three_times(case: &Case, file: &str, is_opened: bool) {
    let of = format!("{}, {file}, opened {is_opened}", case.name);
    let (dir, mut s) = (Dir::new(), Session::isolated());
    run(&mut s, "file.new", json!({ "units": "metric" }));
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1, 4], [3, 5]] }));
    for (command, params) in sized(1, A4).iter().chain(&case.start) {
        run(&mut s, command, params.clone());
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path(file) }));
    if is_opened {
        s = opened(&dir.path(file));
    }
    for (command, params) in &case.steps {
        run(&mut s, command, params.clone());
    }
    is_saved_and_read_back(&mut s, &dir, file, &of);
}

/// The three saves of `s`, which has a shape on page 1.
fn is_saved_and_read_back(s: &mut Session, dir: &Dir, file: &str, of: &str) {
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().next().unwrap().id;
    for words in ["Eins", "Zwei", "Drei"] {
        let said = s.execute("file.save", &json!({})).unwrap_or_else(|error| panic!("{of}, before {words}: {error}"));
        assert_eq!(said["checked"]["classes"], json!([]), "{of}, before {words}");
        assert_eq!(pages_of(&mut opened(&dir.path(file))), pages_of(s), "{of}, before {words}");
        run(s, "shape.set_text", json!({ "page": 1, "id": shape, "text": words }));
    }
}

/// Saves each case from a file that was opened, and in the session that made it.
fn are_saved(cases: &[Case]) {
    for case in cases {
        for is_opened in [true, false] {
            is_saved_three_times(case, "a.odg", is_opened);
        }
    }
}

/// The ways in which page 1 comes to another layout: its orientation, its size, its margins, its scale and a shape that makes it grow.
fn changes_of_page_1() -> Vec<(&'static str, Call)> {
    let grows = ("shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[7.5, 4], [10, 5]] }));
    vec![
        ("turned", turned(1)[0].clone()),
        ("another size", sized(1, A3)[0].clone()),
        ("other margins", ("sheet.set_cell", json!({ "page": 1, "cell": "PageLeftMargin", "formula": "1 in" }))),
        ("another scale", ("page.scale", json!({ "page": 1, "paper": 1, "drawing": 2 }))),
        ("grown", grows),
    ]
}

/// A design of the gallery on page 2, which puts a background page under it, in the same save as a change of page 1: an ordinary way to work.
#[test]
fn a_design_on_page_2_is_saved_when_page_1_changes() {
    for (name, change) in changes_of_page_1() {
        for (command, design) in [("page.design_border", "pond-gate"), ("page.design_background", "firth-fan")] {
            let (change, design) = ([change.clone()], [(command, json!({ "page": 2, "design": design }))]);
            let two = added_with_words(2, false);
            let cases = [case(name, &[&two], &[&change, &design]), case(name, &[&two], &[&design, &change])];
            are_saved(&cases);
        }
    }
}

/// A new background page of page 1's size, with and without one that the size was given to, where page 1 alone is on its layout and where another page shares it.
#[test]
fn a_new_background_page_keeps_its_size_when_page_1_changes() {
    for (name, change) in changes_of_page_1() {
        let change = [change];
        let cases = [
            case(name, &[], &[&added_with_words(2, true), &change]),
            case(name, &[], &[&added_with_words(2, true), &sized(2, A4), &change]),
            case(name, &[&added(false), &added(false)], &[&added_with_words(4, true), &change]),
            case(name, &[&added_with_words(2, false)], &[&added_with_words(3, true), &sized(3, A4), &change]),
        ];
        are_saved(&cases);
    }
}

/// The pages of the file that were on page 1's layout: one that is a copy of page 1 and one that is made a background page.
#[test]
fn a_page_that_shared_the_layout_of_page_1_keeps_its_size() {
    let copy = [("page.duplicate", json!({ "id": 1 }))];
    let made_one = [("page.type", json!({ "page": 2, "type": "background" }))];
    for (name, change) in changes_of_page_1() {
        let change = [change];
        are_saved(&[case(name, &[], &[&copy, &change])]);
        let made = [
            case(name, &[&added_with_words(2, false)], &[&made_one, &change]),
            case(name, &[&added_with_words(2, false), &sized(2, A4)], &[&made_one, &change]),
        ];
        are_saved(&made);
    }
}

/// A drawing whose background page no page names: page 1 changes and a page is added, in either order, or page 1 is copied.
#[test]
fn a_page_is_added_beside_an_unused_background_page_when_page_1_changes() {
    let copy = [("page.duplicate", json!({ "id": 1 }))];
    for (name, change) in changes_of_page_1() {
        let change = [change];
        let unused = added_with_words(2, true);
        let cases = [
            case(name, &[&unused], &[&change, &added(false)]),
            case(name, &[&unused], &[&added(false), &change]),
            case(name, &[&unused], &[&change, &copy]),
            case(name, &[&unused], &[&copy, &change]),
            case(name, &[&added(true), &sized(2, A3)], &[&added(false), &sized(3, A4), &change]),
            case(name, &[&added_with_words(2, false), &added(true)], &[&change, &added(false), &added(false)]),
        ];
        are_saved(&cases);
    }
}

/// A new background page that page 1 shows, which is then turned: the file holds the background page and a copy of it for page 1's size.
#[test]
fn a_background_page_that_page_1_shows_keeps_its_size_when_page_1_changes() {
    for (name, change) in changes_of_page_1() {
        let change = [change];
        let shown = [("page.background", json!({ "page": 1, "background": 2 }))];
        let cases = [
            case(name, &[], &[&added_with_words(2, true), &shown, &change]),
            case(name, &[&added_with_words(2, true), &shown], &[&change]),
            case(name, &[&added_with_words(2, true), &shown], &[&change, &added(false)]),
        ];
        are_saved(&cases);
    }
}

/// A background page of the file, whose shape is edited or whose fields say how many pages there are now, in the save that puts master pages before it.
#[test]
fn a_background_page_is_edited_when_the_save_adds_master_pages() {
    let design = |command: &'static str, page: u32, design: &str| [(command, json!({ "page": page, "design": design }))];
    let drawn_on_3 = [("shape.draw", json!({ "page": 3, "tool": "rectangle", "points": [[1, 8], [3, 9]] }))];
    let moved = [("shape.move", json!({ "page": 2, "ids": [1], "dx": 0.5, "dy": 0.0 }))];
    for (name, change) in changes_of_page_1() {
        let change = [change];
        let back = added_with_words(2, true);
        let on_page_2 = design("page.design_background", 2, "salt-ladder");
        let cases = [
            case(name, &[&back], &[&moved, &change, &added(false)]),
            case(name, &[&back], &[&moved, &added_with_words(3, true), &change]),
            case(name, &[&added(false), &on_page_2], &[&added(false), &change, &design("page.design_border", 4, "pond-gate")]),
            case(name, &[&design("page.design_background", 1, "firth-fan")], &[&change, &added(true)]),
            case(name, &[&design("page.design_background", 1, "firth-fan")], &[&change]),
            case(name, &[&added(false), &added(true)], &[&change, &drawn_on_3]),
            case(
                name,
                &[&added(false), &design("page.design_border", 2, "pond-gate")],
                &[&design("page.design_border", 1, "pond-gate"), &change, &added(false)],
            ),
        ];
        are_saved(&cases);
    }
}

/// Two pages that change in one save, of which one is given the size that the other leaves.
#[test]
fn a_page_is_not_given_a_layout_that_the_same_save_changes() {
    let (back, other) = (added_with_words(2, true), added_with_words(3, true));
    let cases = [
        case("a background page takes the size of the next one", &[&back, &other, &sized(3, A3)], &[&sized(2, A3), &sized(3, (20.0, 20.0))]),
        case("a background page takes the size of the one before", &[&back, &other, &sized(3, A3)], &[&sized(3, A4), &sized(2, (20.0, 20.0))]),
        case("a new one takes the size that another leaves", &[&back, &sized(2, A3)], &[&sized(2, (20.0, 20.0)), &other, &sized(3, A3)]),
        case("both pages turned", &[&added_with_words(2, false)], &[&other, &turned(1), &turned(2)]),
        case("the background page turned", &[&back], &[&turned(2)]),
        case("the background page and page 1 turned", &[&back], &[&turned(2), &turned(1)]),
        case("page 2 taken away", &[&added_with_words(2, false)], &[&other, &turned(1), &[("page.delete", json!({ "id": 2 }))]]),
    ];
    are_saved(&cases);
}

/// A drawing that was saved with a page of another size than it was opened with, and is changed and saved again.
#[test]
fn the_sizes_are_kept_when_the_drawing_was_saved_before() {
    let saved = [("file.save", json!({}))];
    let made_one = [("page.type", json!({ "page": 1, "type": "background" }))];
    for (name, change) in changes_of_page_1() {
        let change = [change];
        are_saved(&[case(name, &[], &[&turned(1), &saved, &added_with_words(2, true), &sized(2, (A4.1, A4.0)), &change])]);
    }
    are_saved(&[case("page 1 goes to the background", &[&added_with_words(2, false)], &[&added(true), &saved, &made_one, &turned(2)])]);
}
