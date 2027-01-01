//! The rows of the stencils' masters, which the browser's program is without until its page hands them over (`stencil::store::rows`): each question that needs one,
//! before and after.
//!
//! A test makes what it opens or pastes as a program that has every row, and is a program that came without them from `alone` on. Each test has a process of its own.

use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::stencil::store::{self, LoadState, Provider, Why, rows, with_provider};
use diacraft_engine::stencil::{Units, files, find_master};
use diacraft_engine::test_support::first_rows;
use diacraft_engine::{ClipboardOffer, EngineError, Received, Session, recovery, template};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::io::formats::drawiofile::drawio_paste::model;
use crate::support::native_common::Dir;
use crate::{Snapshot, run, snapshot};

/// A shape of a stencil whose rows are fetched, and its stencil.
const ARROW: &str = "arrows.simple";
const ARROWS: &str = "arrows";

/// Runs `body` as the browser's program does before the page has handed over anything.
fn alone(body: impl FnOnce()) {
    first_rows::come_alone();
    assert_eq!((rows::are_here(), rows::state()), (false, LoadState::Loading));
    with_provider(&Provider::fetched(), body);
}

fn provide() {
    rows::provide(&first_rows::file()).unwrap();
    assert_eq!((rows::are_here(), rows::state()), (true, LoadState::Ready));
}

fn supply(id: &str) {
    store::supply(id, files::build(id).unwrap_or_else(|e| panic!("{id}: {e}")).bytes).unwrap();
}

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    s
}

fn arrow_at(x: f64) -> Value {
    json!({ "master": ARROW, "page": 1, "x": x, "y": 4.0 })
}

/// What `outcome` waits for; a test fails on any other answer.
fn waits_for<T: std::fmt::Debug>(outcome: Result<T, EngineError>) -> String {
    match outcome {
        Err(EngineError::NotLoaded { stencil, .. }) => stencil,
        other => panic!("this waits for nothing: {other:?}"),
    }
}

/// The masters of the drawing, each with its name.
fn masters(s: &Session) -> Vec<String> {
    s.document().unwrap().masters.iter().map(|master| master.name.as_deref().unwrap_or_default().to_owned()).collect()
}

/// A drawing with one arrow in it.
fn with_an_arrow() -> Session {
    let mut s = drawing();
    run(&mut s, "shape.drop", arrow_at(3.0));
    s
}

fn same(s: &Session, before: &Snapshot) {
    assert_eq!(&snapshot(s), before, "nothing changed");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a shape by its id

/// A drop by an id or a name no row here holds waits for the rows and changes nothing. With them it goes on: it waits for the stencil's file and is made, and an id that is
/// nobody's is refused in words.
#[test]
fn a_drop_of_a_shape_whose_row_has_not_come_waits_for_the_rows() {
    alone(|| {
        let mut s = drawing();
        let before = snapshot(&s);
        for named in [ARROW, "Simple Arrow", "no.such.shape"] {
            assert_eq!(waits_for(s.execute("shape.drop", &json!({ "master": named, "page": 1, "x": 3.0, "y": 4.0 }))), rows::ID, "{named}");
        }
        same(&s, &before);
        let words = s.execute("shape.drop", &arrow_at(3.0)).unwrap_err().to_string();
        assert!(words.contains("The list of shapes is not loaded yet."), "{words}");
        provide();
        assert_eq!(waits_for(s.execute("shape.drop", &arrow_at(3.0))), ARROWS);
        supply(ARROWS);
        run(&mut s, "shape.drop", arrow_at(3.0));
        assert_eq!(masters(&s).len(), 1);
        let unknown = s.execute("shape.drop", &json!({ "master": "no.such.shape", "page": 1, "x": 3.0, "y": 4.0 })).unwrap_err();
        assert!(!matches!(unknown, EngineError::NotLoaded { .. }), "{unknown}");
    });
}

/// Drawing with the two built-in stencils asks for no row: a person who starts at once is not held.
#[test]
fn the_two_built_in_stencils_need_no_row() {
    alone(|| {
        let mut s = drawing();
        let mut ids = Vec::new();
        for (at, master) in ["rectangle", "ellipse", "process", "decision"].into_iter().enumerate() {
            let made = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 2.0 * (at as f64 + 1.0), "y": 4.0 }));
            ids.push(made["id"].as_u64().unwrap());
        }
        run(&mut s, "connector.add", json!({ "from": { "id": ids[0] }, "to": { "id": ids[1] } }));
        run(&mut s, "shape.set_text", json!({ "id": ids[2], "text": "Start" }));
        run(&mut s, "edit.copy", json!({ "ids": [ids[2]] }));
        run(&mut s, "edit.paste", json!({}));
        run(&mut s, "edit.undo", json!({}));
        let quick = run(&mut s, "stencil.quick", json!({}));
        assert!(!quick["stencils"][0]["masters"].as_array().unwrap().is_empty(), "{quick}");
        assert!(!rows::are_here());
    });
}

/// A master the program gave out before the rows came is as good after.
#[test]
fn a_master_held_from_before_stays_what_it_was() {
    alone(|| {
        let (held, stencil) = (find_master("rectangle").unwrap(), diacraft_engine::stencil::find_stencil(ARROWS).unwrap());
        let (id, name) = (held.id, stencil.name);
        assert!(find_master(ARROW).is_none());
        provide();
        assert_eq!((held.id, stencil.name), (id, name));
        assert_eq!(find_master("rectangle").unwrap().id, id);
        assert_eq!(find_master(ARROW).unwrap().id, ARROW);
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ lists and searches

/// The first line of every stencil is in the program: the same stencils are offered and open, by the same names, in the same order, with the same number of shapes.
#[test]
fn the_list_of_stencils_is_the_same_before_and_after() {
    let listed = |s: &mut Session| {
        let list = run(s, "stencil.list", json!({}));
        let mut stencils = Vec::new();
        for key in ["stencils", "available"] {
            for one in list[key].as_array().unwrap() {
                let total = one["masters_total"].as_u64().or_else(|| one["masters"].as_array().map(|m| m.len() as u64));
                stencils.push((key, one["id"].as_str().unwrap().to_owned(), one["name"].clone(), one["category"].clone(), total));
            }
        }
        stencils
    };
    let whole = listed(&mut drawing());
    assert!(whole.len() > 200, "{}", whole.len());
    alone(|| {
        let mut s = drawing();
        assert_eq!(listed(&mut s), whole);
        provide();
        assert_eq!(listed(&mut s), whole);
    });
}

/// A stencil opened before the rows is open at once, with its title and its number of shapes, and says that its shapes are still to come.
#[test]
fn a_stencil_opened_before_the_rows_has_its_shapes_after() {
    alone(|| {
        let mut s = drawing();
        let opened = run(&mut s, "stencil.open", json!({ "id": ARROWS }));
        let total = opened["masters_total"].as_u64().unwrap();
        assert!(total > 10, "{opened}");
        let entry = |s: &mut Session| {
            let list = run(s, "stencil.list", json!({}));
            list["stencils"].as_array().unwrap().iter().find(|one| one["id"] == ARROWS).cloned().unwrap()
        };
        let before = entry(&mut s);
        assert_eq!((&before["masters"], &before["masters_total"], &before["not_loaded"]), (&json!([]), &json!(total), &json!(true)));
        store::request(ARROWS);
        assert_eq!(store::load_state(ARROWS), LoadState::Loading, "its file waits for the rows");
        provide();
        let after = entry(&mut s);
        assert_eq!((after["masters"].as_array().unwrap().len() as u64, &after["not_loaded"]), (total, &Value::Null));
    });
}

/// A stencil whose shapes are all in its file waits for the rows, which name the file, and then for the file.
#[test]
fn a_bundled_stencil_waits_for_the_rows_and_then_for_its_file() {
    alone(|| {
        let mut s = drawing();
        assert_eq!(waits_for(s.execute("stencil.open", &json!({ "id": "crops-flowers" }))), rows::ID);
        provide();
        assert_eq!(waits_for(s.execute("stencil.open", &json!({ "id": "crops-flowers" }))), "crops-flowers");
        supply("crops-flowers");
        run(&mut s, "stencil.open", json!({ "id": "crops-flowers" }));
        assert!(s.stencils().bundled_open("crops-flowers").is_some());
    });
}

/// A search looks at what is here and says that it lacks the rest; with the rows it is the search every other program makes.
#[test]
fn a_search_before_the_rows_finds_the_basic_set_and_says_what_it_lacks() {
    let query = json!({ "text": "arrow" });
    let whole = run(&mut drawing(), "stencil.search", query.clone());
    assert_eq!((&whole["complete"], &whole["not_loaded"]), (&json!(true), &Value::Null));
    alone(|| {
        let mut s = drawing();
        let before = run(&mut s, "stencil.search", query.clone());
        assert_eq!((&before["complete"], &before["not_loaded"]), (&json!(false), &json!(true)), "{before}");
        assert_eq!(before["total"], whole["searched"], "how many shapes a search looks at is known");
        let note = before["notes"][0].as_str().unwrap();
        assert!(note.contains("only the stencils this program came with were searched"), "{note}");
        let homes =
            |answer: &Value| answer["results"].as_array().unwrap().iter().map(|one| one["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
        assert!(homes(&before).iter().all(|id| store::BASIC_SET.contains(&id.as_str())), "{before}");
        let found = run(&mut s, "stencil.search", json!({ "text": "rectangle" }));
        assert!(found["matches"].as_u64().unwrap() > 0, "{found}");
        provide();
        assert_eq!(run(&mut s, "stencil.search", query.clone()), whole);
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what comes from outside

/// A drawing is not opened before the rows are here, and nothing changes; opened then, its shape of a built-in stencil is known for one: the same shape dropped again uses its
/// master.
#[test]
fn a_drawing_opened_in_the_first_moment_waits_and_keeps_its_shapes_known() {
    let dir = Dir::new();
    let mut made = with_an_arrow();
    let paths = ["arrow.diacraft", "arrow.vsdx"].map(|name| dir.path(name));
    for path in &paths {
        run(&mut made, "file.save_as", json!({ "path": path }));
    }
    alone(|| {
        let mut s = drawing();
        let before = snapshot(&s);
        for path in &paths {
            assert_eq!(waits_for(s.execute("file.open", &json!({ "path": path }))), rows::ID, "{path}");
        }
        same(&s, &before);
        provide();
        supply(ARROWS);
        for path in &paths {
            run(&mut s, "file.open", json!({ "path": path }));
            let held = masters(&s);
            assert_eq!(held.len(), 1, "{path}");
            run(&mut s, "shape.drop", arrow_at(6.0));
            assert_eq!(masters(&s), held, "{path}: the drawing's own master is the built-in one");
        }
    });
}

/// Shapes copied in another program wait too, and join the built-in stencil's master once the rows are here.
#[test]
fn shapes_pasted_in_the_first_moment_wait_and_stay_known() {
    let mut source = with_an_arrow();
    let id = source.document().unwrap().first_foreground_page().unwrap().shapes.get(0).unwrap().id;
    run(&mut source, "edit.copy", json!({ "ids": [id] }));
    let bytes = fragment_of(&source);
    alone(|| {
        let mut s = drawing();
        let before = snapshot(&s);
        assert_eq!(waits_for(s.receive_clipboard(ClipboardOffer::Shapes(&bytes))), rows::ID);
        same(&s, &before);
        provide();
        assert_eq!(s.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap(), Received::Replaced);
        run(&mut s, "edit.paste", json!({}));
        supply(ARROWS);
        run(&mut s, "shape.drop", arrow_at(6.0));
        assert_eq!(masters(&s).len(), 1, "one master for both");
    });
}

/// A pasted diagram of another program, whose shapes are looked up among the built-in ones, waits for the rows and not for a file it cannot name yet.
#[test]
fn a_pasted_diagram_waits_for_the_rows() {
    let cell = r#"<mxCell id="n" value="A" style="rounded=0;html=1;" vertex="1" parent="1"><mxGeometry x="100" y="100" width="80" height="40" as="geometry"/></mxCell>"#;
    let text = model(cell);
    alone(|| {
        assert_eq!(external::read(Kind::Text, text.as_bytes()), Ok(Read::Waits(vec![rows::ID])));
        provide();
        assert!(matches!(external::read(Kind::Text, text.as_bytes()), Ok(Read::Content(_))));
    });
}

/// A recovery copy is not read before the rows are here, in words; it is read then.
#[test]
fn a_recovery_copy_waits_for_the_rows() {
    let bytes = with_an_arrow().recovery_capture().expect("a drawing with unsaved changes gives a copy").to_bytes().unwrap();
    alone(|| {
        assert_eq!(recovery::read_bytes(bytes.clone()).err().as_deref(), Some("The list of shapes is not loaded yet."));
        provide();
        assert!(recovery::read_bytes(bytes).is_ok());
    });
}

/// A template with shapes of its own waits for the rows, with nothing changed; what it needs then is what it needs in any program. A blank drawing never waits.
#[test]
fn a_template_waits_for_the_rows_and_then_for_its_files() {
    let needs = template::needs("organization_chart", Units::Us);
    alone(|| {
        let mut s = drawing();
        let before = snapshot(&s);
        assert_eq!(waits_for(s.execute("file.new", &json!({ "template": "organization_chart", "units": "us" }))), rows::ID);
        same(&s, &before);
        provide();
        assert_eq!(template::needs("organization_chart", Units::Us), needs);
        for id in needs {
            supply(id);
        }
        run(&mut s, "file.new", json!({ "template": "organization_chart", "units": "us" }));
        assert_eq!(s.document().unwrap().first_foreground_page().unwrap().shapes.len(), 1, "the Executive");
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the rows themselves

/// The rows are taken once. A second time is refused and changes nothing.
#[test]
fn the_rows_are_taken_once() {
    alone(|| {
        provide();
        assert_eq!(rows::provide(&first_rows::file()), Err(rows::NotTaken::Here));
        assert_eq!(rows::provide(b"other bytes"), Err(rows::NotTaken::Here));
        assert_eq!(rows::state(), LoadState::Ready);
    });
}

/// A program that has every row, as all but the browser's, takes none.
#[test]
fn a_program_with_every_row_takes_none() {
    assert_eq!((rows::are_here(), rows::state()), (true, LoadState::Ready));
    assert_eq!(rows::provide(&first_rows::file()), Err(rows::NotTaken::Here));
}

/// Rows that are damaged, cut or of another version are refused in words, and the basic set goes on working. What needs them says why, and asks for them once more.
#[test]
fn damaged_rows_are_refused_and_the_basic_set_works() {
    let whole = first_rows::file();
    let mut damaged = whole.clone();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 1;
    alone(|| {
        for text in [&damaged[..], &whole[..middle], b"", b"<!doctype html><title>404</title>"] {
            let Err(rows::NotTaken::Unavailable(refused)) = rows::provide(text) else { panic!("{} bytes were taken", text.len()) };
            assert_eq!((refused.stencil, &refused.why), (rows::ID, &Why::OtherVersion));
            assert_eq!(
                refused.to_string(),
                "The list of shapes could not be opened: its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft."
            );
            assert_eq!(rows::state(), LoadState::Failed(refused));
        }
        let mut s = drawing();
        run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 4.0 }));
        assert!(matches!(rows::state(), LoadState::Failed(_)), "what needs no row asks for none");
        assert!(matches!(store::load_state(ARROWS), LoadState::Failed(_)), "a stencil's file cannot be had without its row");
        let found = run(&mut s, "stencil.search", json!({ "text": "rectangle" }));
        assert_eq!(found["not_loaded"], json!(true));
        assert_eq!(waits_for(s.execute("shape.drop", &arrow_at(3.0))), rows::ID);
        assert_eq!(rows::state(), LoadState::Loading, "asked for once more");
        rows::provide(&whole).unwrap();
        assert_eq!(waits_for(s.execute("shape.drop", &arrow_at(3.0))), ARROWS);
    });
}

/// A page that cannot get the rows says so, and Try Again asks for them again.
#[test]
fn rows_that_could_not_be_fetched_are_asked_for_again() {
    alone(|| {
        rows::fail(Why::NotFetched);
        let LoadState::Failed(failure) = store::load_state(rows::ID) else { panic!("{:?}", rows::state()) };
        assert_eq!(failure.to_string(), "The list of shapes could not be loaded. Check the connection and try again, or reload the page.");
        store::retry(rows::ID);
        assert_eq!(store::load_state(rows::ID), LoadState::Loading);
    });
}

/// A stencil asked for before the rows is fetched when they are here: its row says what its file is. One asked for again after both failed is fetched too.
#[test]
fn a_stencil_asked_for_before_the_rows_is_fetched_after() {
    alone(|| {
        store::request(ARROWS);
        assert!(store::take_wanted().is_empty(), "nobody knows its file yet");
        assert_eq!(store::load_state(ARROWS), LoadState::Loading);
        rows::fail(Why::NotFetched);
        store::retry(ARROWS);
        assert_eq!((rows::state(), store::load_state(ARROWS)), (LoadState::Loading, LoadState::Loading));
        provide();
        assert_eq!(store::take_wanted().iter().map(|want| want.id).collect::<Vec<_>>(), [ARROWS]);
        supply(ARROWS);
        assert_eq!(store::load_state(ARROWS), LoadState::Ready);
    });
}
