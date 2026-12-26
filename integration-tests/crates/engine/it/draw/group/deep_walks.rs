//! **The engine's walks of the deepest drawing that is read run on a small stack** ([`diacraft_testkit_base::stack`]): a command calls itself once for each level of groups as a reader does, and a
//! window's thread for a file has no more than a few megabytes of it.

use diacraft_engine::Session;
use diacraft_testkit_base::stack::on_stack;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, rect};

/// The stack of the walk's thread, in bytes. A command holds its own frames under the reader's: in a debug build with no incremental cache the deepest, a save as a `.diacraft` file, needs 510 KiB, and the
/// open 446 KiB. This is half as much again, and far less than the 2 MiB of a thread that Rust starts.
const STACK: usize = 768 * 1024;

/// The deepest nesting the reader of a `.odg` takes.
const DEPTH: usize = 190;

/// The first page of a drawing read from a `.odg`: the reader numbers pages from 0.
const PAGE: u32 = 0;

/// The id of the shape at the top of the first page, and that of the innermost shape in it.
fn top_and_innermost(s: &Session) -> (u32, u32) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let mut shape = page.shapes.get(0).unwrap();
    let top = shape.id;
    while let Some(member) = shape.children.get(0) {
        shape = member;
    }
    (top, shape.id)
}

#[test]
fn the_deepest_group_is_opened_edited_copied_and_saved_on_a_small_stack() {
    let dir = Dir::new();
    let body = format!("{}{}{}", "<draw:g>".repeat(DEPTH), rect("m", (2.0, 2.0, 1.0, 1.0), ""), "</draw:g>".repeat(DEPTH));
    let path = dir.write("deep.odg", &Drawing::new().page(&body).bytes());
    let saved: Vec<String> = ["a.odg", "a.diacraft", "a.vsdx", "a.svg", "a.png"].iter().map(|name| dir.path(name)).collect();
    on_stack(STACK, || {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        let (top, innermost) = top_and_innermost(&s);
        run(&mut s, "shape.move", json!({ "ids": [top], "dx": 0.5, "dy": 0.5, "page": PAGE }));
        run(&mut s, "shape.move", json!({ "ids": [innermost], "dx": 0.5, "dy": 0.0, "page": PAGE }));
        run(&mut s, "shape.rotate", json!({ "ids": [top], "by": 10, "page": PAGE }));
        run(&mut s, "shape.flip", json!({ "ids": [top], "axis": "horizontal", "page": PAGE }));
        run(&mut s, "edit.copy", json!({ "ids": [top], "page": PAGE }));
        run(&mut s, "edit.paste", json!({ "page": PAGE }));
        run(&mut s, "shape.duplicate", json!({ "ids": [top] }));
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.redo", json!({}));
        // A group this deep is not resized, and a file of another format may not hold it: each is made or refused in words.
        let _ = s.execute("shape.resize", &json!({ "id": top, "x": 1.0, "y": 1.0, "width": 2.0, "height": 2.0 }));
        for path in &saved[..3] {
            let _ = s.execute("file.save_as", &json!({ "path": path }));
        }
        for path in &saved[3..] {
            run(&mut s, "file.export", json!({ "path": path }));
        }
        run(&mut s, "shape.delete", json!({ "ids": [top], "page": PAGE }));
        run(&mut s, "edit.undo", json!({}));
    });
}
