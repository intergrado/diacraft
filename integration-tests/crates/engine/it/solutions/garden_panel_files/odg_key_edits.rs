//! What a person does to the plants of a garden saved as `.odg`: a save then writes the planting key of the new state.

use diacraft_testkit_base::parts::Part;
use serde_json::json;

use super::{Garden, KEY_EDITS, assert_no_faults, compare, garden, key_members, key_words, one};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// Whatever a person does to the plants of a garden saved as `.odg`, before or after a reopen, Save saves it and the file read again holds the key of the new
/// state, outline for outline.
fn an_edit_of_the_plants_of_an_odg_garden_saves_the_key_of_the_new_state(part: Part) {
    let mut faults = Vec::new();
    let cases = [true, false].into_iter().flat_map(|reopen| KEY_EDITS.into_iter().map(move |(what, edit)| (reopen, what, edit)));
    for (reopen, what, edit) in part.of(cases) {
        let what = format!("{what}, {}", if reopen { "after a reopen" } else { "in the session that saved it" });
        let Garden { mut s, .. } = garden();
        let Garden { s: mut fresh, key: fresh_key, .. } = garden();
        let dir = Dir::new();
        let path = dir.path("garden.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = if reopen { opened(&path) } else { s };
        edit(&mut again);
        edit(&mut fresh);
        match again.execute("file.save", &json!({})) {
            Ok(_) => {
                let last = opened(&path);
                let key_read = one(&last, "planting-key");
                assert_eq!(key_words(&last, key_read), key_words(&fresh, fresh_key), "{what}: the words of the key");
                assert_eq!(key_members(&last, key_read).len(), key_members(&fresh, fresh_key).len(), "{what}: the members of the key");
                compare(&mut faults, again.document().unwrap(), last.document().unwrap(), &what);
            }
            Err(e) => faults.push(format!("{what}: {e}")),
        }
    }
    assert_no_faults(&faults);
}
diacraft_testkit_base::in_parts!(an_edit_of_the_plants_of_an_odg_garden_saves_the_key_of_the_new_state: part_1, part_2, part_3, part_4);
