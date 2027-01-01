use std::collections::HashMap;
use std::path::Path;

use serde_json::json;

use super::*;

#[test]
fn every_window_command_has_a_parameter_doc_the_engine_can_read() {
    for c in ui_commands() {
        param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
    }
    let mut ids: Vec<_> = ui_commands().map(|c| c.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), ui_commands().count(), "an id is listed twice");
}

/// A label being typed is sent before a shape operation changes the drawing, as it is before every command that changes it.
#[test]
fn a_shape_operation_ends_the_text_edit_that_is_open() {
    for op in crate::operations::OPERATIONS {
        assert!(ends_text_edit(crate::operations::command_of(op)), "{}", crate::operations::command_of(op));
    }
    assert!(!ends_text_edit("view.zoomIn"), "zoom leaves the box open");
}

#[test]
fn no_window_command_shares_an_id_with_an_engine_command() {
    for c in ui_commands() {
        assert!(find_command(c.id).is_none(), "{} is in both registries", c.id);
    }
}

/// A command of the window with no parameters says `none` alone, never `none: ...` that reads as a key named `none`.
#[test]
fn every_window_command_that_takes_no_parameters_says_none() {
    for c in ui_commands() {
        let keys = param_keys(c.params).unwrap_or_else(|e| panic!("{}: {e}", c.id));
        if c.params.starts_with("none") || keys.is_empty() {
            assert_eq!(c.params, "none", "{}", c.id);
        }
    }
}

/// `window.languagePreferences` takes no parameters, so a key is refused as it is for every other command with none.
#[test]
fn the_language_preferences_command_refuses_a_key_named_none() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    for id in ["window.languagePreferences", "window.spelling"] {
        let refused = app.execute(id, &json!({"none": 1})).unwrap_err().to_string();
        assert!(refused.contains("unknown parameter `none`") && refused.contains("takes no parameters"), "{id}: {refused}");
    }
}

/// The verdict of a window command is the first area's that answers, so an id that two areas answered for would hide the second one's verdict.
#[test]
fn no_window_command_has_a_verdict_in_two_areas() {
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let mut answered = 0;
    for c in ui_commands() {
        let areas = ENABLED_AREAS.iter().filter_map(|area| area(&app, c.id)).count();
        assert!(areas <= 1, "{}: {areas} areas answer", c.id);
        answered += areas;
    }
    // A table that answered for nothing would pass the check above: most window commands have an area.
    assert!(answered >= 150, "only {answered} window commands have an area");
}

/// Each area's apply function is one `match`, so the compiler does not report an id named twice or a command with no arm: every window command is an
/// arm of exactly one of them. The sources are read, because asking a function would run the command.
#[test]
fn every_window_command_is_run_by_one_area() {
    let mut arms: HashMap<String, usize> = HashMap::new();
    let mut functions = 0;
    for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let mut inside = false;
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if line.ends_with("-> Result<Option<Value>> {") {
                inside = true;
                functions += 1;
            } else if line == "    }" {
                inside = false;
            } else if inside && let Some(arm) = line.strip_prefix("            ").filter(|arm| arm.starts_with('"') || arm.starts_with("| \"")) {
                // `rustfmt` puts the patterns of the function's `match` at this depth, one or several on a line, with `=>` after the last.
                let patterns = arm.split("=>").next().unwrap_or_default().split('|');
                for id in patterns.filter_map(|pattern| pattern.trim().strip_prefix('"')?.strip_suffix('"')) {
                    *arms.entry(id.to_owned()).or_default() += 1;
                }
            }
        }
    }
    assert_eq!(functions, APPLY_AREAS.len(), "every apply function of `commands/` is in the table");
    for c in ui_commands() {
        assert_eq!(arms.get(c.id), Some(&1), "{}: arms in the areas", c.id);
    }
    assert_eq!(arms.len(), ui_commands().count(), "an arm names an id that is no window command");
}

/// Each window command's row as the sources hold it: the area it stands in, which is the file or folder of `commands/` that has it, and its id.
fn rows_by_area() -> Vec<(String, String)> {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands");
    let mut folders = vec![top.clone()];
    let mut rows = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let first = path.strip_prefix(&top).unwrap().iter().next().unwrap();
            let area = Path::new(first).file_stem().unwrap().to_string_lossy().into_owned();
            for line in std::fs::read_to_string(&path).unwrap().lines() {
                // A row names its id first, on the line of `UiCommand {` or on the line after it. The blank row that the browser version fills its table from has none.
                if let Some(id) = line.split("id: \"").nth(1).and_then(|rest| rest.split('"').next()).filter(|id| !id.is_empty()) {
                    rows.push((area.clone(), id.to_owned()));
                }
            }
        }
    }
    rows
}

/// An area's rows stand beside the check that serves them: no id stands in two rows, and an area's check answers for its own rows and for no other's.
#[test]
fn each_area_answers_for_the_rows_it_holds_and_for_no_other() {
    let areas: [(&str, EnabledCheck); 15] = [
        ("viewing", DiacraftApp::view_enabled),
        ("data", DiacraftApp::data_enabled),
        ("sheet", DiacraftApp::sheet_enabled),
        ("shapes_window", DiacraftApp::shapes_window_enabled),
        ("panes", DiacraftApp::panes_enabled),
        ("help", DiacraftApp::help_enabled),
        ("format_arrange", DiacraftApp::format_arrange_enabled),
        ("page_print", DiacraftApp::page_print_enabled),
        ("app_views", DiacraftApp::app_views_enabled),
        ("insert", DiacraftApp::insert_enabled),
        ("diagrams", DiacraftApp::diagrams_enabled),
        ("tools", DiacraftApp::tools_enabled),
        ("review", DiacraftApp::review_enabled),
        ("repeat", DiacraftApp::repeat_enabled),
        ("patterns", DiacraftApp::patterns_enabled),
    ];
    assert_eq!(areas.len(), ENABLED_AREAS.len(), "every enabled check of `commands/` is named here");
    let mut holds: HashMap<String, String> = HashMap::new();
    for (area, id) in rows_by_area() {
        assert!(holds.insert(id.clone(), area).is_none(), "{id} stands in two rows");
    }
    assert_eq!(holds.len(), ui_commands().count(), "the sources of `commands/` hold the row of every window command");
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    for c in ui_commands() {
        let home = &holds[c.id];
        for (area, check) in areas {
            assert!(area == home || check(&app, c.id).is_none(), "`{area}` answers for {}, whose row stands in `{home}`", c.id);
        }
    }
}
