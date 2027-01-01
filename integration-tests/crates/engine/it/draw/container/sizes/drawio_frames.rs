//! The frames of a draw.io file that hold no cell, which open as containers: one that a shape in it stands out of keeps the size the file gives it, by the Automatic Resize None, and any other grows as
//! needed (`docs/commands/containers.md`). Lengths are inches.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::drawings::{Frame, all, frame, is_same, labelled, opened, opened_frames, same_sizes, sizes, told};
use crate::draw::container::container::members;
use crate::draw::shapes::edit::doc;
use crate::support::native_common::status;
use crate::{check_session, run, snapshot};

/// The frames a shape in them stands out of, with that shape and the size the file gives the frame.
const FULL: [(&str, &str, [f64; 2]); 3] = [("small", "large", [1.9, 0.6]), ("half", "over the side", [1.9, 0.6]), ("inner", "tall", [0.8, 0.6])];

/// The frames that hold what is in them, and their sizes.
const ROOMY: [(&str, [f64; 2]); 2] = [("outer", [2.0, 1.0]), ("ordinary", [1.9, 1.6])];

/// An edit of the shape of the given number, which has the given size and middle: its command and what it is given.
type Edit = fn(u32, Frame) -> (&'static str, Json);

fn size_of(s: &Session, label: &str) -> [f64; 2] {
    frame(doc(s), 1, labelled(s, label)).0
}

fn assert_size(what: &str, s: &Session, label: &str, want: [f64; 2]) {
    let got = size_of(s, label);
    assert!(is_same(got, want), "{what}: {label} is {got:?}, want {want:?}");
}

/// Every frame as the file has it, and what the Automatic Resize menu marks for each.
fn assert_as_filed(what: &str, s: &mut Session) {
    for (label, _, size) in FULL {
        assert_size(what, s, label, size);
        let id = labelled(s, label);
        assert_eq!(told(s, id)["resize"], "none", "{what}: {label}");
    }
    for (label, size) in ROOMY {
        assert_size(what, s, label, size);
        let id = labelled(s, label);
        assert_eq!(told(s, id)["resize"], "expand", "{what}: {label}");
    }
    // A frame that holds a cell of its own is a group, whatever stands outside it.
    assert_size(what, s, "holder", [1.9, 0.6]);
    let holder = labelled(s, "holder");
    assert_eq!(told(s, holder), Json::Null, "{what}");
}

#[test]
fn a_frame_that_a_shape_stands_out_of_opens_with_the_setting_that_keeps_its_size() {
    let (mut s, _dir) = opened_frames();
    assert_as_filed("opened", &mut s);
    let said = status(&mut s);
    assert_eq!(said["dirty"], false, "an open is no edit: {said}");
    assert_eq!(snapshot(&s).undo_steps, 0);
    assert_eq!(check_session(&s), Ok(()));
}

/// No edit of a shape in such a frame changes the frame: a move of it by itself, a longer text, another size.
#[test]
fn an_edit_of_a_shape_that_stands_out_of_a_frame_leaves_the_frame() {
    let edits: [Edit; 4] = [
        |id, _| ("shape.move", json!({"ids": [id], "dx": 0.01, "dy": 0.0})),
        |id, _| ("shape.set_text", json!({"id": id, "text": "a longer text than the shape had before"})),
        |id, (_, [x, y])| ("shape.resize", json!({"id": id, "x": x - 1.8, "y": y - 2.0, "width": 3.6, "height": 4.0})),
        |id, _| ("shape.rotate", json!({"ids": [id], "by": 30})),
    ];
    for (label, shape, size) in FULL {
        let (mut s, _dir) = opened_frames();
        let (container, id) = (labelled(&s, label), labelled(&s, shape));
        for edit in edits {
            let (command, params) = edit(id, frame(doc(&s), 1, id));
            run(&mut s, command, params);
            assert!(is_same(frame(doc(&s), 1, container).0, size), "{label} after {command}: {:?}", frame(doc(&s), 1, container));
        }
        assert_eq!(members(&mut s, container), [id], "{label}: it is a member all the same");
    }
}

/// A member that is moved by itself in a frame that holds it is fitted for, as in any container that grows as needed.
#[test]
fn an_ordinary_frame_beside_them_grows_for_its_member() {
    let (mut s, _dir) = opened_frames();
    let member = labelled(&s, "member");
    let before = snapshot(&s);
    run(&mut s, "shape.move", json!({"ids": [member], "dx": 0.01, "dy": 0.0}));
    // The member's left side is 0.21 in from the frame's, and the margin is 0.25 in.
    assert_size("the member moved", &s, "ordinary", [1.94, 1.6]);
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document().cloned() == before.document);
    run(&mut s, "edit.redo", json!({}));
    assert_size("moved again", &s, "ordinary", [1.94, 1.6]);
}

/// Fit to Contents and another choice in the Automatic Resize menu are a person's: the frame follows its shapes then.
#[test]
fn a_person_can_have_the_frame_follow_its_shapes() {
    // The shape goes to 8.25 to 9.25 in, in a frame from 7.0 to 8.9, and the margin is 0.25 in.
    for (command, params, want) in [("container.fit", json!({}), [1.5, 0.9]), ("container.auto_resize", json!({"mode": "expand"}), [2.5, 0.9])] {
        let (mut s, _dir) = opened_frames();
        let (container, id) = (labelled(&s, "half"), labelled(&s, "over the side"));
        run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.05, "dy": 0.0}));
        assert_size("a member moved", &s, "half", [1.9, 0.6]);
        let before = snapshot(&s);
        let mut params = params;
        params["ids"] = json!([container]);
        run(&mut s, command, params);
        assert_size(command, &s, "half", want);
        run(&mut s, "edit.undo", json!({}));
        assert!(s.document().cloned() == before.document, "{command}");
    }
}

/// A shape that stood out of the frame and is put into it is a member as any other: it goes with the frame, and moved out it leaves.
#[test]
fn a_shape_moved_into_the_frame_is_an_ordinary_member() {
    let (mut s, _dir) = opened_frames();
    let (container, id) = (labelled(&s, "half"), labelled(&s, "over the side"));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -0.6, "dy": 0.0}));
    assert_eq!(members(&mut s, container), [id]);
    assert_size("moved in", &s, "half", [1.9, 0.6]);
    let at = frame(doc(&s), 1, id).1;
    run(&mut s, "shape.move", json!({"ids": [container], "dx": 0.5, "dy": 0.25}));
    let now = frame(doc(&s), 1, id).1;
    assert!(is_same([now[0] - at[0], now[1] - at[1]], [0.5, 0.25]), "it went along: {at:?} to {now:?}");
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": 3.0}));
    assert_eq!(members(&mut s, container), Vec::<u32>::new());
    assert_size("moved out", &s, "half", [1.9, 0.6]);
}

/// A save as a draw.io file holds nothing of the setting, and the file opens with the same frames. An open and a save make no edit.
#[test]
fn a_save_as_drawio_holds_nothing_of_the_setting() {
    let (mut s, dir) = opened_frames();
    let path = dir.path("saved.drawio");
    let said = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_eq!(status(&mut s)["dirty"], false, "{said}");
    assert!(!String::from_utf8_lossy(&dir.read("saved.drawio")).contains("ContainerResize"));
    let mut again = opened(&path);
    assert_as_filed("saved and opened", &mut again);
}

/// After Select All and a small move the frames are as large in every format a drawing is saved in.
#[test]
fn a_moved_drawing_keeps_the_sizes_in_every_format() {
    for ext in ["drawio", "vsdx", "odg", "diacraft"] {
        let (mut s, dir) = opened_frames();
        let was = sizes(&s, 1);
        let ids = all(doc(&s), 1);
        run(&mut s, "shape.move", json!({"ids": ids, "dx": 0.01, "dy": 0.0}));
        same_sizes(ext, &sizes(&s, 1), &was);
        let path = dir.path(&format!("moved.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = opened(&path);
        assert_eq!(status(&mut again)["dirty"], false, "{ext}");
        assert_as_filed(ext, &mut again);
        let ids = all(doc(&again), 1);
        run(&mut again, "shape.move", json!({"ids": ids, "dx": -0.01, "dy": 0.0}));
        assert_as_filed(ext, &mut again);
    }
}
