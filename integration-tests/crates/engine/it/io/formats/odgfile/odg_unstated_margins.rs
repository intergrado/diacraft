//! Margins of words whose styles name none, through the engine: a drawing of another program shows LibreOffice's, a drawing that
//! DiaCraft saved keeps its own, and what a session shows stands after a save.

use diacraft_engine::{ClipboardOffer, Session};
use serde_json::json;

use crate::support::odg_build::{Dir, Drawing, open_drawing};
use crate::{check_session, run};

const SIDES: [&str; 4] = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];
const DIACRAFT: [f64; 4] = [4.0 / 72.0; 4];
const UNSTATED: [f64; 4] = [0.125 / 2.54, 0.125 / 2.54, 0.25 / 2.54, 0.25 / 2.54];

/// What each shape of the first page shows for its margins, in the order of `SIDES`, by the shape's `ID`.
fn margins(s: &Session) -> Vec<(u32, [f64; 4])> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let resolver = diacraft_doc::Resolver::new(doc);
    page.shapes
        .iter()
        .enumerate()
        .map(|(at, shape)| {
            let owner = diacraft_doc::Owner::Page(page.id);
            let path = diacraft_doc::SheetRef::Shape(diacraft_doc::ShapeRef { owner, path: vec![u32::try_from(at).unwrap()] });
            let number = |name| {
                let found = resolver.resolve(&path, &diacraft_doc::CellAddr::direct(name)).expect(name);
                found.value.cell.and_then(|cell| cell.value.as_ref()?.number()).expect(name)
            };
            (shape.id, SIDES.map(number))
        })
        .collect()
}

#[track_caller]
fn same(made: &[(u32, [f64; 4])], expected: &[(u32, [f64; 4])], what: &str) {
    assert_eq!(made.len(), expected.len(), "{what}: {made:?} and not {expected:?}");
    for ((id, sides), (expected_id, expected_sides)) in made.iter().zip(expected) {
        let near = sides.iter().zip(expected_sides).all(|(made, expected)| (made - expected).abs() < 1e-6);
        assert!(id == expected_id && near, "{what}: {made:?} and not {expected:?}");
    }
}

/// The session saved as `name` and opened again.
fn saved(dir: &Dir, s: &mut Session, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    check_session(&t).unwrap();
    t
}

fn draw(s: &mut Session, tool: &str, points: serde_json::Value, words: &str) -> u32 {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let drawn = run(s, "shape.draw", json!({ "page": page, "tool": tool, "points": points }));
    let id = u32::try_from(drawn["id"].as_u64().unwrap()).unwrap();
    run(s, "shape.set_text", json!({ "id": id, "text": words }));
    id
}

/// A rectangle with words and an empty one, in a drawing of another program with no common style.
fn foreign() -> Drawing {
    let own = r#"<style:style style:name="B" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#;
    let at = |x: u32| format!(r#"draw:style-name="B" svg:x="{x}cm" svg:y="2cm" svg:width="4cm" svg:height="6cm""#);
    let shapes = format!(r#"<draw:rect {}><text:p>Alpha beta</text:p></draw:rect><draw:rect {}><text:p/></draw:rect>"#, at(2), at(8));
    Drawing { auto: own.to_owned(), ..Drawing::new() }.page(&shapes)
}

#[test]
fn odg_unstated_margins_do_not_change_a_drawing_that_diacraft_saved() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    draw(&mut s, "rectangle", json!([[1, 1], [3, 2]]), "box");
    draw(&mut s, "line", json!([[1, 4], [3, 5]]), "on a line");
    draw(&mut s, "arc", json!([[4, 3], [5, 4]]), "on an arc");
    let session = margins(&s);
    let of_diacraft: Vec<_> = session.iter().map(|(id, _)| (*id, DIACRAFT)).collect();
    same(&session, &of_diacraft, "drawn");
    let t = saved(&dir, &mut s, "new.odg");
    same_sides(&margins(&t), &session, "read again");
    assert_eq!(session.len(), 3);
}

#[test]
fn odg_unstated_margins_of_new_and_changed_shapes_of_a_foreign_drawing_stand_after_a_save() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign());
    let opened = margins(&s);
    same(&opened[..1], &[(opened[0].0, UNSTATED)], "the words of the file");
    draw(&mut s, "rectangle", json!([[1, 1], [3, 2]]), "drawn");
    draw(&mut s, "line", json!([[1, 4], [3, 5]]), "a drawn line");
    run(&mut s, "shape.set_text", json!({ "id": opened[1].0, "text": "typed" }));
    run(&mut s, "shape.duplicate", json!({ "ids": [opened[0].0] }));
    let session = margins(&s);
    let typed: Vec<_> = session.iter().copied().filter(|(id, _)| *id == opened[1].0).collect();
    same(&typed, &[(opened[1].0, DIACRAFT)], "words typed into a shape that had none");
    let t = saved(&dir, &mut s, "b.odg");
    let read = margins(&t);
    assert_eq!(read.len(), session.len());
    for ((_, made), (_, expected)) in read.iter().zip(&session) {
        assert!(made.iter().zip(expected).all(|(made, expected)| (made - expected).abs() < 1e-6), "{read:?} and not {session:?}");
    }
}

/// The margins of the shapes of `read` are those of `session`, whatever their `ID`s.
#[track_caller]
fn same_sides(read: &[(u32, [f64; 4])], session: &[(u32, [f64; 4])], what: &str) {
    assert_eq!(read.len(), session.len(), "{what}: {read:?} and not {session:?}");
    for ((_, made), (_, expected)) in read.iter().zip(session) {
        assert!(made.iter().zip(expected).all(|(made, expected)| (made - expected).abs() < 1e-6), "{what}: {read:?} and not {session:?}");
    }
}

#[test]
fn odg_unstated_margins_of_a_foreign_drawing_stand_under_a_theme_after_a_save() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign());
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let session = margins(&s);
    let t = saved(&dir, &mut s, "themed.odg");
    same_sides(&margins(&t)[..1], &session[..1], "under a theme");
}

#[test]
fn odg_unstated_margins_of_a_foreign_drawing_stand_through_a_vsdx() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &foreign());
    let mut through = saved(&dir, &mut s, "through.vsdx");
    let session = margins(&through);
    let t = saved(&dir, &mut through, "back.odg");
    same_sides(&margins(&t)[..1], &session[..1], "through a vsdx");
}

#[test]
fn odg_unstated_margins_of_other_shapes_stand_after_a_paste_that_brings_standard() {
    let (from, dir) = (Dir::new(), Dir::new());
    let standard = r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties fo:padding-left="1cm"/></style:style>"#;
    let shape = r#"<draw:rect svg:x="2cm" svg:y="12cm" svg:width="4cm" svg:height="3cm"><text:p>brought</text:p></draw:rect>"#;
    let mut source = open_drawing(&from, &Drawing::new().common(standard).page(shape));
    let id = margins(&source)[0].0;
    run(&mut source, "edit.copy", json!({ "ids": [id] }));
    let copied = source.clipboard_fragment().unwrap().unwrap();
    let mut s = open_drawing(&dir, &foreign());
    s.receive_clipboard(ClipboardOffer::Shapes(&copied.fragment)).unwrap();
    run(&mut s, "edit.paste", json!({}));
    let session = margins(&s);
    let t = saved(&dir, &mut s, "pasted.odg");
    same_sides(&margins(&t)[..1], &session[..1], "the words that stood there before");
}

#[test]
fn odg_unstated_margins_of_a_pasted_text_box_stand_on_both_after_a_save() {
    let dir = Dir::new();
    let own = r#"<style:style style:name="B" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#;
    let frame = r#"<draw:frame draw:style-name="B" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm"><draw:text-box><text:p>Alpha beta</text:p></draw:text-box></draw:frame>"#;
    let mut s = open_drawing(&dir, &Drawing { auto: own.to_owned(), ..Drawing::new() }.page(frame));
    let id = margins(&s)[0].0;
    run(&mut s, "edit.copy", json!({ "ids": [id] }));
    run(&mut s, "edit.paste", json!({}));
    let session = margins(&s);
    same(&session, &[(session[0].0, UNSTATED), (session[1].0, UNSTATED)], "the box and its copy");
    let t = saved(&dir, &mut s, "boxes.odg");
    same_sides(&margins(&t), &session, "read again");
}

#[test]
fn odg_unstated_margins_of_a_text_box_that_grows_with_its_words_stand_after_two_saves() {
    let dir = Dir::new();
    let own = r#"<style:style style:name="G" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" draw:auto-grow-height="true"/></style:style>"#;
    let shape = r#"<draw:frame draw:style-name="G" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="1cm"><draw:text-box fo:min-height="1cm"><text:p>Alpha</text:p></draw:text-box></draw:frame>"#;
    let mut s = open_drawing(&dir, &Drawing { auto: own.to_owned(), ..Drawing::new() }.page(shape));
    let id = margins(&s)[0].0;
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron" }));
    let (session, height, drawn) = (margins(&s), height_of(&s), letters(&dir, &mut s));
    let mut t = saved(&dir, &mut s, "grown.odg");
    same_sides(&margins(&t), &session, "margins");
    assert!((height_of(&t) - height).abs() < 1e-6, "{} and not {height}", height_of(&t));
    assert_eq!(letters(&dir, &mut t), drawn, "the words stand where the session showed them");
    let first = std::fs::read(dir.path("grown.odg")).unwrap();
    run(&mut t, "file.save", json!({}));
    assert_eq!(std::fs::read(dir.path("grown.odg")).unwrap(), first, "a second save writes the same bytes");
}

/// The text elements of the page's picture: what each line says and where.
fn letters(dir: &Dir, s: &mut Session) -> Vec<String> {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    let svg = String::from_utf8(dir.read("page.svg")).unwrap();
    let lines: Vec<String> = svg.split("<text ").skip(1).filter_map(|rest| Some(rest.split("</text>").next()?.to_owned())).collect();
    assert!(!lines.is_empty(), "the words are on the page");
    lines
}

fn height_of(s: &Session) -> f64 {
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    shape.sheet.cell("Height").and_then(|cell| cell.value.as_ref()?.number()).unwrap()
}
