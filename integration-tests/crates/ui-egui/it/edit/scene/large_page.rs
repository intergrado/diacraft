//! The pointer on a page of more shapes than a scene reads at once: every shape on view, and every member of a group on view, is found by a click, wherever it is in the page's order and
//! wherever the view goes; what a selection takes is kept through the next edit; and a frame reads a bounded number of shapes, whatever the page holds.

use diacraft_engine::draw::MAX_SHAPES_NAMED;
use diacraft_ui_egui::edit::scene::{MAX_MEMBERS, Scene};
use diacraft_ui_egui::work;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, drag_with, edit_window_on, frame_of, key};
use crate::files::fixture::{boxed, group, page_with, placed, write};
use crate::support::large_page::{COLUMNS, LargePage};
use crate::support::{Rest, TempDir, Window, move_to, run_command};

/// A window at 100% on the page `made`, and where its shapes are: the page's own session goes to the window.
fn window_on(made: &mut LargePage) -> Window {
    let session = std::mem::take(&mut made.session);
    edit_window_on(session, [1280.0, 900.0])
}

/// Moves the view so that the point `p` of the page is in the middle of it.
fn look_at(w: &mut Window, p: (f64, f64)) {
    let (here, middle) = (at(w, p.0, p.1), w.state().canvas_middle().expect("the page has been drawn"));
    run_command(w, "view.pan", json!({"dx": middle.x - here.x, "dy": middle.y - here.y}));
}

/// Half a second of frames: the next click is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..30 {
        w.step();
    }
}

/// Clicks the name of a Task twice, slowly: the first click takes the Task, the second the member that holds the name.
fn click_into(w: &mut Window, p: (f64, f64), task: u32, name: u32, what: &str) {
    w.state_mut().select(&[]);
    pause(w);
    click_at(w, p.0, p.1);
    assert_eq!(w.state().selection(), [task], "{what}: a click on the name takes the Task");
    pause(w);
    click_at(w, p.0, p.1);
    assert_eq!(w.state().selection(), [name], "{what}: a second click takes the member that holds the name");
}

/// 600 Tasks hold more members than are read at once. The name of the last one is found where the page opens on it, after the view goes to the first Task and comes back, and at another zoom.
#[test]
fn a_click_on_the_name_of_the_last_of_600_tasks_finds_it_wherever_the_view_has_been() {
    let mut made = LargePage::of_tasks(600);
    let last = made.len() - 1;
    let (first_name, last_name) = ((made.name_at(0), made.name_of(0)), (made.name_at(last), made.name_of(last)));
    let mut w = window_on(&mut made);
    look_at(&mut w, last_name.0);
    click_into(&mut w, last_name.0, made.shapes[last], last_name.1, "the last Task");
    look_at(&mut w, first_name.0);
    click_into(&mut w, first_name.0, made.shapes[0], first_name.1, "the first Task, after a scroll");
    look_at(&mut w, last_name.0);
    click_into(&mut w, last_name.0, made.shapes[last], last_name.1, "the last Task, after a scroll back");
    run_command(&mut w, "view.zoom", json!({"percent": 40}));
    look_at(&mut w, last_name.0);
    click_into(&mut w, last_name.0, made.shapes[last], last_name.1, "the last Task at 40%");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A rubber band round the last ten Tasks takes the ten, and an arrow key moves the ten and no other.
#[test]
fn a_rubber_band_over_the_last_ten_of_600_tasks_takes_the_ten_and_a_key_moves_them() {
    let mut made = LargePage::of_tasks(600);
    let (from, to) = (made.middle(590), made.middle(599));
    let mut w = window_on(&mut made);
    look_at(&mut w, ((from.0 + to.0) / 2.0, from.1));
    run_command(&mut w, "view.zoom", json!({"percent": 60}));
    look_at(&mut w, ((from.0 + to.0) / 2.0, from.1));
    drag_with(&mut w, (from.0 - 0.7, from.1 + 0.6), (to.0 + 0.7, to.1 - 0.6), Modifiers::NONE);
    let taken: Vec<u32> = w.state().selection().iter().copied().filter(|id| made.shapes.contains(id)).collect();
    assert_eq!(taken, made.shapes[590..], "the ten Tasks");
    let before: Vec<f64> = made.shapes[588..].iter().map(|id| frame_of(&w, *id).0).collect();
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    let moved: Vec<bool> = made.shapes[588..].iter().zip(&before).map(|(id, x)| frame_of(&w, *id).0 > x + 1e-6).collect();
    assert_eq!(moved, [[false; 2].as_slice(), &[true; 10]].concat(), "the ten moved and the two before them did not");
}

/// The last of 6,000 plain shapes is found by a click, and what a rubber band takes there is moved by a key: it is in the pointer's reach after the edit too.
#[test]
fn the_last_of_6000_rectangles_is_found_by_a_click_and_a_rubber_band_that_a_key_moves() {
    let mut made = LargePage::of_rectangles(6_000);
    let (from, to) = (made.middle(5_996), made.middle(5_999));
    let mut w = window_on(&mut made);
    look_at(&mut w, from);
    click_at(&mut w, to.0, to.1);
    assert_eq!(w.state().selection(), [made.shapes[5_999]], "a click on the last shape finds it");
    w.state_mut().select(&[]);
    pause(&mut w);
    drag_with(&mut w, (from.0 - 0.7, from.1 + 0.6), (to.0 + 0.7, to.1 - 0.6), Modifiers::NONE);
    assert_eq!(w.state().selection(), &made.shapes[5_996..]);
    let before = frame_of(&w, made.shapes[5_999]).0;
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    assert!(frame_of(&w, made.shapes[5_999]).0 > before + 1e-6, "the key moves what the rubber band took");
    assert_eq!(w.state().selection(), &made.shapes[5_996..], "and it stays selected");
}

/// Select All takes as many shapes as a command takes, the first of the page, and the window says how many it left out; the next command takes them.
#[test]
fn select_all_on_a_page_of_6000_shapes_takes_what_a_command_takes_and_says_so() {
    let mut made = LargePage::of_rectangles(6_000);
    let mut w = window_on(&mut made);
    key(&mut w, Key::A, Modifiers::COMMAND);
    assert_eq!(w.state().selection(), &made.shapes[..MAX_SHAPES_NAMED]);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert_eq!(said, "The first 5000 shapes of the page are selected, as many as a command takes; 1000 are left out.");
}

/// The pointer that comes to rest on a page of 1,700 Tasks reads the page a share a frame: no frame reads more than its share, the page is read to its end, and after an edit the shapes it wrote
/// alone are read.
#[test]
fn no_frame_of_a_page_of_1700_tasks_reads_more_than_its_share_of_shapes() {
    let mut made = LargePage::of_tasks(1_700);
    let (at_last, tops) = (made.len() - 1, made.len() + made.len() / COLUMNS * (COLUMNS - 1));
    let (last, name, p) = (made.shapes[at_last], made.name_of(at_last), made.name_at(at_last));
    let mut w = window_on(&mut made);
    look_at(&mut w, p);
    let pos = at(&w, p.0, p.1);
    let mut frames = Vec::new();
    for _ in 0..40 {
        work::reset();
        move_to(&mut w, pos);
        frames.push(work::work().scene_shapes_read);
    }
    // The Tasks and the flows, the members of the groups nearest the pointer, 5,000 at the most, and those of the Task under it.
    let read: usize = frames.iter().sum();
    assert!(read >= tops && read <= tops + MAX_MEMBERS + 12, "{read} shapes read of {tops} and their members: {frames:?}");
    // A share is 20,000 shapes and looks at members, and a Task is one shape and as many looks as it has members.
    assert!(frames.iter().filter(|read| **read > 0).count() > 1, "more than one frame's share: {frames:?}");
    assert!(frames.iter().all(|read| *read < tops + MAX_MEMBERS / 2), "{frames:?}");
    assert_eq!(frames.last(), Some(&0), "read to its end: {frames:?}");
    click_into(&mut w, p, last, name, "the last of 1,700 Tasks");
    work::reset();
    run_command(&mut w, "shape.move", json!({"ids": [last], "dx": 0.125, "dy": 0}));
    let after = work::work().scene_shapes_read;
    assert!(after <= 100, "{after} shapes read after a move of one Task");
}

/// A page of groups of thousands of members each, all in one place: it opens, a click finds the front-most, and what the pointer read of it is no more than its limits let it hold.
#[test]
fn a_page_of_huge_groups_in_one_place_opens_and_a_click_takes_the_front_most() {
    let dir = TempDir::new("huge-groups");
    let (groups, members) = (10_u32, 3_000_u32);
    let shapes: String = (0..groups)
        .map(|g| {
            let first = 100 + g * (members + 1);
            let inside: String = (1..=members).map(|i| boxed(first + i, f64::from(i % 50) * 0.04, f64::from(i / 50) * 0.04, 0.04, 0.04)).collect();
            group(first, &placed(3.0, 3.0, 2.0, 2.4), "", &inside)
        })
        .collect();
    let path = write(dir.path(), "huge.vsdx", &page_with(&shapes));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let doc = session.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, session.revision()).unwrap();
    assert_eq!((scene.items.len(), scene.unread), (groups as usize, 0));
    assert!(scene.members.len() <= MAX_MEMBERS, "{} members are read with nothing asking for them", scene.members.len());
    let front = 100 + (groups - 1) * (members + 1);
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    click_at(&mut w, 3.5, 3.5);
    assert_eq!(w.state().selection(), [front]);
    pause(&mut w);
    // Each group is entered in turn: far more members in all than the pointer's scene holds.
    for g in 0..groups {
        let first = 100 + g * (members + 1);
        w.state_mut().select(&[first + 1]);
        w.rest();
        assert_eq!(w.state().selection(), [first + 1], "a member of group {g} is found by its ID");
        let held = w.state().scene_members_held();
        assert!(held <= 20_000 + members as usize, "{held} members held after group {g}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}
