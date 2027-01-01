//! The ShapeSheet window names a page in a formula by its tab (of `docs/commands/sheet.md`): in the formula bar and the cells, after a rename as before it, and in what is typed.

use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::sheet::sheet_window::{flow_window, open_shape, painted, sheet};
use crate::support::{Rest, Window, run_command};

fn typed(w: &mut Window, text: &str) {
    w.input_mut().events.push(Event::Text(text.to_owned()));
    w.step();
    w.rest();
}

fn enter(w: &mut Window) {
    for pressed in [true, false] {
        w.input_mut().events.push(Event::Key { key: Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The formula of the bar, and the one the cell's box shows.
fn shown(w: &Window, cell: &str) -> (Value, Value) {
    let state = sheet(w);
    (state["bar"]["formula"].clone(), painted(&state, cell)["text"].clone())
}

#[test]
fn a_page_renamed_is_named_by_its_tab_in_the_bar_and_the_cells_and_in_what_is_typed() {
    let (mut w, process, _, _) = flow_window([1400.0, 900.0]);
    run_command(&mut w, "page.add", json!({"name": "Plan"}));
    for (page, width) in [(1, "9 in"), (2, "7 in")] {
        run_command(&mut w, "sheet.set_cell", json!({"page": page, "cell": "PageWidth", "formula": width}));
    }
    open_shape(&mut w, process);
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Height"}));
    typed(&mut w, "=Pages[Plan]!PageWidth");
    enter(&mut w);
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Height"}));
    let both = |text: &str| (json!(text), json!(text));
    assert_eq!(shown(&w, "Height"), both("Pages[Plan]!ThePage!PageWidth"));

    // Two renames later Plan is the name of the tab of the first page.
    run_command(&mut w, "page.rename", json!({"id": 2, "name": "Ground floor"}));
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Plan"}));
    assert_eq!(shown(&w, "Height"), both("Pages[Ground floor]!ThePage!PageWidth"));
    assert_eq!(sheet(&w)["bar"]["value"], json!("7.0000 in"));

    // The value shown while a text is typed is that of the page whose tab is named, and so is the cell's.
    typed(&mut w, "=Pages[Plan]!PageWidth");
    let edit = sheet(&w)["edit"].clone();
    assert_eq!(edit["live"]["value"], json!("9.0000 in"), "the first page and not the second: {edit}");
    enter(&mut w);
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Height"}));
    assert_eq!(shown(&w, "Height"), both("Pages[Plan]!ThePage!PageWidth"));
    let held = w.state_mut().execute("sheet.cell", &json!({"page": 1, "id": process, "cell": "Height"})).unwrap();
    assert_eq!(held["formula_u"], json!("Pages[Page-1]!ThePage!PageWidth"), "{held}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shown(&w, "Height"), both("Pages[Ground floor]!ThePage!PageWidth"));
}
