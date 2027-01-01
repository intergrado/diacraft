//! What the files keep of a join, and what a file may hold in place of one.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_frame;
use serde_json::json;

use super::{
    NEAR, act, assert_free, assert_held, choose, data, drop, drop_on, end, formula, id, meet, move_by, near, pin, put, tee, us, user, write,
};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The parts beside a pipe: a tee with a bend on its branch, and one with a trap on its smaller branch.
fn stacks(s: &mut Session) -> [u32; 5] {
    let first = tee(s);
    let bend = put(s, "quarter-bend", 99.6, 60.6);
    let second = put(s, "sanitary-tee", 40.0, 60.0);
    choose(s, second, "Branch", "2 in");
    let trap = id(&drop_on(s, "p-trap", second, 2));
    let pipe = id(&drop_on(s, "pipe", second, 0));
    [first, bend, second, trap, pipe]
}

/// Saves the drawing as a file of the type `extension` and opens it.
fn again(s: &mut Session, dir: &Dir, extension: &str) -> Session {
    let path = dir.path(&format!("stacks.{extension}"));
    run(s, "file.save_as", json!({ "path": path }));
    opened(&path)
}

/// A `.vsdx` and a `.diacraft` keep the formulas, the numbers and the data of the parts, and the joins go on.
#[test]
fn a_vsdx_and_a_diacraft_file_keep_the_joins() {
    for extension in ["vsdx", "diacraft"] {
        let mut s = us();
        let ids = stacks(&mut s);
        let mut read = again(&mut s, &Dir::new(), extension);
        for id in ids {
            for cell in ["PinX", "PinY", "Angle"] {
                assert_eq!(formula(&read, id, cell), formula(&s, id, cell), "{extension}: {cell} of {id}");
            }
            assert_eq!(user(&read, id, "JoinEnd"), user(&s, id, "JoinEnd"), "{extension}");
            assert_eq!(data(&read, id, "Part"), data(&s, id, "Part"), "{extension}");
            near(pin(&read, id), pin(&s, id), extension);
        }
        let [tee, bend, second, trap, pipe] = ids;
        move_by(&mut read, &[tee, second], 0.0, 6.0);
        assert!(meet(&read, (bend, 0), (tee, 2)) && meet(&read, (trap, 0), (second, 2)) && meet(&read, (pipe, 1), (second, 0)), "{extension}");
        assert_held(&read, bend, 0, tee);
        act(&mut read, tee, "SwapSides");
        assert!(meet(&read, (bend, 0), (tee, 2)), "{extension}: a join of a file is written again");
    }
}

/// An `.odg` keeps places and sizes as numbers. A part of it is free, the next change of its size or its view sizes it again, and a move joins it again.
#[test]
fn an_odg_keeps_the_places_and_a_move_joins_the_parts_again() {
    let mut s = us();
    let [tee, bend, ..] = stacks(&mut s);
    let mut read = again(&mut s, &Dir::new(), "odg");
    for id in [tee, bend] {
        near(pin(&read, id), pin(&s, id), "the place");
        let (was, now) = (shape_frame(s.document().unwrap(), 1, id).unwrap(), shape_frame(read.document().unwrap(), 1, id).unwrap());
        near((now.width, now.height), (was.width, was.height), "the size");
    }
    assert!(meet(&read, (bend, 0), (tee, 2)));
    // A change of the size sizes the part again, as in a drawing that was never saved.
    for session in [&mut s, &mut read] {
        choose(session, bend, "Size", "2 in");
    }
    let (want, got) = (shape_frame(s.document().unwrap(), 1, bend).unwrap(), shape_frame(read.document().unwrap(), 1, bend).unwrap());
    near((got.width, got.height), (want.width, want.height), "the size after a change");
    // Moved to the end again it is joined again.
    let (outlet, branch) = (end(&read, bend, 0).0, end(&read, tee, 2).0);
    move_by(&mut read, &[bend], 0.0, 12.0);
    let answer = move_by(&mut read, &[bend], branch.0 - outlet.0, branch.1 - outlet.1 - 12.0);
    assert_eq!(answer["fitted"][0]["to"], tee, "{answer}");
    assert_held(&read, bend, 0, tee);
    move_by(&mut read, &[tee], 3.0, 0.0);
    assert!(meet(&read, (bend, 0), (tee, 2)));
}

/// A file with a part of a size that is no number of the list and with a point that does not work out, one without points, and one that says it is held by an end it does not have
/// opens. A part dropped on a broken end stays free, one dropped on a whole end takes the nearest size there is, and nothing is written into the three.
#[test]
fn a_file_with_damaged_parts_opens_and_nothing_is_written_into_them() {
    let mut s = us();
    let huge = tee(&mut s);
    write(&mut s, huge, "User.N", "1E300");
    write(&mut s, huge, "Connections.X1", "1/0");
    let bare = put(&mut s, "wye", 40.0, 60.0);
    run(&mut s, "sheet.delete_section", json!({"id": bare, "page": 1, "section": "Connection"}));
    let odd = put(&mut s, "quarter-bend", 40.0, 100.0);
    write(&mut s, odd, "User.JoinEnd", "9");
    let mut read = again(&mut s, &Dir::new(), "vsdx");
    let was: Vec<_> = [huge, bare, odd].map(|id| cells(&read, id)).into();
    for (x, y) in [(94.7018, 56.0625), (38.0, 65.0), (38.0, 55.0)] {
        let answer = drop(&mut read, "cap", x, y);
        assert!(answer["fitted"].is_null(), "{answer}");
        assert_free(&read, id(&answer));
    }
    let answer = drop(&mut read, "cap", 94.7018, 63.9375);
    assert_eq!((&answer["fitted"]["to"], &answer["fitted"]["size"]), (&json!(huge), &json!("8 in")), "{answer}");
    // The ends of the third are whole, whatever it says of what holds it.
    let answer = drop_on(&mut read, "coupling", odd, 0);
    assert_eq!(answer["fitted"]["to"], odd, "{answer}");
    let now: Vec<_> = [huge, bare, odd].map(|id| cells(&read, id)).into();
    assert_eq!(now, was, "nothing is written into the three");
}

/// Every cell of a shape's own sheet, as it is written out.
fn cells(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    format!("{:?}", doc.shape(&at).unwrap().sheet)
}

/// A part whose formulas name a shape that the file does not hold is free, keeps the place the file gives and joins again.
#[test]
fn a_part_that_names_a_shape_that_is_not_there_is_free() {
    let mut s = us();
    let bend = put(&mut s, "quarter-bend", 40.0, 100.0);
    let was = pin(&s, bend);
    s.edit("as a file may hold it", |doc| {
        let page = doc.pages.get_mut(0).map(std::sync::Arc::make_mut).unwrap();
        let mut shape = diacraft_doc::Shape::clone(page.shapes.get(0).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        let cells = [("PinX", "Sheet.77!PinX+Sheet.77!Connections.X3", "40"), ("PinY", "Sheet.77!PinY", "100"), ("Angle", "Sheet.77!Angle", "0")];
        for (name, formula, value) in cells {
            let cell = diacraft_doc::Cell::with_formula(formula, Some(diacraft_doc::Value::from_text(value)));
            sheet.set_cell(&diacraft_doc::CellAddr::direct(name), cell).unwrap();
        }
        let held = diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name("JoinEnd"), "Value");
        sheet.set_cell(&held, diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1"))).unwrap();
        page.shapes = [std::sync::Arc::new(shape)].into_iter().collect();
        Ok(())
    })
    .unwrap();
    let answer = drop_on(&mut s, "cap", bend, 0);
    assert_eq!(answer["fitted"]["to"], bend, "its end is free: {answer}");
    assert!((pin(&s, bend).0 - was.0).abs() < NEAR && (pin(&s, bend).1 - was.1).abs() < NEAR, "it keeps its place: {:?}", pin(&s, bend));
}
