//! **The text of the root style can be edited, and the file saved.** The file states a face and a language on its root that the drawing does not hold, so a save has to find them in the file, leave those that the
//! edit said nothing of, and write the ones that it did.
//!
//! Every input is built here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{a_new_drawing_saved, opened, root_row, save};
use crate::run;
use crate::support::native_common::Dir;

const EDITS: [Edit; 9] = [
    Edit { label: "a size", command: "style.set", params: || json!({ "id": 0, "text_format": { "size": 18 } }), changes: &[("Size", "0.25")] },
    Edit {
        label: "bold, and a size",
        command: "style.set",
        params: || json!({ "id": 0, "text_format": { "bold": true, "size": 18 } }),
        changes: &[("Size", "0.25"), ("Style", "17")],
    },
    Edit {
        label: "another font",
        command: "style.set",
        params: || json!({ "id": 0, "text_format": { "font": "Carlito" } }),
        changes: &[("Font", "Carlito")],
    },
    Edit {
        label: "the font that the file states",
        command: "style.set",
        params: || json!({ "id": 0, "text_format": { "font": "Calibri" } }),
        changes: &[],
    },
    Edit {
        label: "a language",
        command: "style.set",
        params: || json!({ "id": 0, "text_format": { "language": "de-DE" } }),
        changes: &[("LangID", "de-DE")],
    },
    Edit {
        label: "a color",
        command: "style.set",
        params: || json!({ "id": 0, "text_format": { "color": "#FF0000" } }),
        changes: &[("Color", "#ff0000")],
    },
    Edit { label: "the cell of the size", command: "sheet.set_cell", params: || cell("Char.Size", "18 pt"), changes: &[("Size", "0.25")] },
    Edit {
        label: "the cell of the language",
        command: "sheet.set_cell",
        params: || cell("Char.LangID", "\"de-DE\""),
        changes: &[("LangID", "de-DE")],
    },
    Edit { label: "the cell of the font", command: "sheet.set_cell", params: || cell("Char.Font", "\"Carlito\""), changes: &[("Font", "Carlito")] },
];

/// An edit of the root style: its command and params, and the cells of its first row of letters that the file holds another value of after it.
struct Edit {
    label: &'static str,
    command: &'static str,
    params: fn() -> Value,
    /// The name of each cell with the value that is expected.
    changes: &'static [(&'static str, &'static str)],
}

fn cell(name: &str, formula: &str) -> Value {
    json!({ "style": 0, "cell": name, "formula": formula })
}

/// What `style.list` and the sheet say of the root, as a person reads them.
fn said_of_the_root(s: &mut Session) -> Vec<Value> {
    ["Char.Size", "Char.Style", "Char.Font", "Char.Color"]
        .map(|name| run(s, "sheet.cell", json!({ "style": 0, "cell": name }))["value"].clone())
        .to_vec()
}

/// Each edit right after the first save, and after an opening; then another, and a save again.
#[test]
fn an_edited_root_style_is_saved_into_the_file() {
    for Edit { label, command, params, changes } in &EDITS {
        for is_opened in [false, true] {
            let case = format!("{label}, {}", if is_opened { "after an opening" } else { "after the first save" });
            let dir = Dir::new();
            let mut s = a_new_drawing_saved(&dir, true);
            let path = dir.path("new.vsdx");
            let mut wanted = root_row(&path);
            if is_opened {
                s = opened(&dir, "new.vsdx");
            }
            run(&mut s, command, params());
            save(&mut s);
            wanted.extend(changes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())));
            assert_eq!(root_row(&path), wanted, "{case}");
            dir.write("again.vsdx", &dir.read("new.vsdx"));
            let mut again = opened(&dir, "again.vsdx");
            if label != &"the font that the file states" {
                assert_eq!(said_of_the_root(&mut again), said_of_the_root(&mut s), "{case}: the root as it is opened");
            }
            // And another edit of the root, in the session that saved and in the one that opened the file.
            for (s, path) in [(&mut s, path), (&mut again, dir.path("again.vsdx"))] {
                run(s, "style.set", json!({ "id": 0, "text_format": { "italic": true } }));
                save(s);
                // Bold is 1 and 16, for letters of complex scripts, and italic is 2 and 32.
                let style = if *label == "bold, and a size" { "51" } else { "34" };
                wanted.insert("Style".to_owned(), style.to_owned());
                assert_eq!(root_row(&path), wanted, "{case}: italic too, {path}");
            }
        }
    }
}

/// An edit of the root that is undone leaves the file as it was.
#[test]
fn an_edit_of_the_root_style_that_is_undone_leaves_the_file_as_it_was() {
    let dir = Dir::new();
    a_new_drawing_saved(&dir, true);
    let (path, before) = (dir.path("new.vsdx"), root_row(&dir.path("new.vsdx")));
    let mut s = opened(&dir, "new.vsdx");
    run(&mut s, "style.set", json!({ "id": 0, "text_format": { "size": 18, "language": "de-DE" } }));
    save(&mut s);
    assert_ne!(root_row(&path), before);
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(root_row(&path), before);
}
