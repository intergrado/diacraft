use super::*;

/// Keys as the registry writes them: what is checked is which key each system gets, and the window writes it.
fn plain(key: &str) -> String {
    key.to_owned()
}

/// The topic read with no problem: the pane draws what the parser accepts.
fn read(id: &str, os: OperatingSystem) -> Topic {
    let body = match id {
        "keyboard-shortcuts" => shortcuts(os, false, &plain),
        _ => commands(os, false, &plain),
    };
    let source = format!("---\nid: {id}\ntitle: T\nsummary: S.\nkeywords: k\nsite: no\n---\n{body}");
    let parsed = diacraft_help::parse(&source).expect("a header and a body");
    assert!(parsed.problems.is_empty(), "{id} on {os:?}: {:?}", parsed.problems);
    assert!(!parsed.topic.doc.cut_short);
    assert!(topic(id, os, false, &plain).is_some());
    parsed.topic
}

fn lines(topic: &Topic) -> Vec<String> {
    topic.doc.blocks.iter().flat_map(|b| b.texts().into_iter().map(|t| t.source.clone())).collect()
}

#[test]
fn the_shortcuts_topic_reads_cleanly_and_lists_each_systems_own_keys() {
    for (os, fit) in [(OperatingSystem::Nix, "`Cmd+Shift+W`"), (OperatingSystem::Windows, "`Cmd+Shift+W`"), (OperatingSystem::Mac, "`Cmd+0`")] {
        let all = lines(&read("keyboard-shortcuts", os)).join("\n");
        assert!(all.contains(fit), "{os:?}: Fit to Window is {fit}");
        assert!(all.contains("`F1`"), "{os:?}: F1 is listed");
    }
    assert!(!lines(&read("keyboard-shortcuts", OperatingSystem::Mac)).join("\n").contains("`Cmd+Shift+W`"));
    // A key is not named by the "More ..." row of a menu that runs the same thing.
    let all = lines(&read("keyboard-shortcuts", OperatingSystem::Nix)).join("\n");
    assert!(all.contains("Page Setup: `Shift+F5`") && !all.contains("More Page Sizes"), "{all}");
}

#[test]
fn the_shortcuts_topic_says_what_tab_does_on_the_drawing_and_how_to_leave_it() {
    let nix = lines(&read("keyboard-shortcuts", OperatingSystem::Nix)).join("\n");
    assert!(nix.contains("`Tab`") && nix.contains("`F6`") && nix.contains("`F10`"), "{nix}");
    let mac = lines(&read("keyboard-shortcuts", OperatingSystem::Mac)).join("\n");
    assert!(mac.contains("`F6`") && !mac.contains("`F10`"), "a Mac shows no KeyTips with F10: {mac}");
}

#[test]
fn the_all_commands_topic_reads_cleanly_and_holds_what_can_be_run() {
    let all = lines(&read("all-commands", OperatingSystem::Nix)).join("\n");
    assert!(all.contains("Format Painter") && all.contains("`Cmd+Shift+P`"));
    // A row of a menu inside a menu is named with its menu.
    assert!(all.contains("**Weight: 1/4 pt**") && !all.contains("**1/4 pt**"), "the line weights say what they are");
    // A command that needs a value is not listed with the commands no control reaches.
    assert!(!all.contains("**Rename Page**"));
    for id in diacraft_help::host::GENERATED_TOPICS {
        assert!(title(id).is_some(), "{id} has a title");
    }
}

#[test]
fn runnable_means_nothing_has_to_be_typed() {
    assert!(runnable("none"));
    assert!(runnable("on: true or false, and without it the box is toggled"));
    assert!(runnable("close: true, optional; tab: text, optional"));
    assert!(runnable("close: true to close the dialog"));
    assert!(!runnable("name: text, the new name, compared without regard to case"));
    assert!(!runnable("name: text, the new name; id: whole number, optional"));
}

/// The browser version holds the short form of each `params` text and no prose, and lists the same commands as the desktop program.
#[test]
fn the_short_form_of_the_browser_version_leaves_the_same_commands_runnable() {
    let engine = command_specs().iter().map(|c| (c.id, c.params, diacraft_engine::ParamsBytes::<{ 1 << 16 }>::of(c.params).as_str().to_owned()));
    let window = ui_commands().zip(&crate::commands::browser_rows::ROWS).map(|(c, short)| (c.id, c.params, short.params.to_owned()));
    for (id, whole, short) in engine.chain(window) {
        assert_eq!(runnable(&short), runnable(whole), "{id}: {short:?}");
    }
}

#[test]
fn a_key_that_runs_a_command_with_a_value_has_the_windows_name_for_it() {
    let all = lines(&read("keyboard-shortcuts", OperatingSystem::Nix));
    for name in ["All Caps", "Small Caps", "Double Underline", "Subscript", "Superscript", "Double Connection Points", "Halve Connection Points"] {
        assert!(all.iter().any(|line| line.starts_with(&format!("{name}: `"))), "{name}: {all:#?}");
    }
    // A value as a program writes it, such as `small_caps`, is no word of the window: no key is named by one.
    for os in [OperatingSystem::Nix, OperatingSystem::Windows, OperatingSystem::Mac] {
        for key in crate::commands::shortcuts::key_list(os, false).into_iter().filter(|key| known(key.command) && !key.params.is_empty()) {
            let name = name_of(key.command, key.params);
            assert!(!name.contains(": "), "{os:?}, {}: {name}", key.key);
        }
    }
}
