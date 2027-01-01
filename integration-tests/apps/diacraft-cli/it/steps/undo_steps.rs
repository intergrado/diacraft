//! Several steps of Undo in one step of `diacraft-cli run`.

use serde_json::json;

use crate::{cli, json_lines, text};

#[test]
fn run_takes_back_two_steps_with_one_step_of_the_run() {
    let steps = br#"[{"command": "file.new"}, {"command": "page.add", "params": {"name": "B"}}, {"command": "page.add", "params": {"name": "C"}}, {"command": "edit.undo", "params": {"steps": 2}}, {"command": "edit.history"}]"#;
    let out = cli(&["run", "--commands", "-"], Some(steps));
    assert!(out.status.success(), "{}", text(&out.stderr));
    let lines = json_lines(&out.stdout);
    assert_eq!(lines.len(), 5, "{lines:?}");
    assert_eq!(lines[3]["result"], json!({"label": "New Page", "steps": 2}));
    assert_eq!(lines[4]["result"], json!({"undo": [], "redo": ["New Page", "New Page"]}));
}
