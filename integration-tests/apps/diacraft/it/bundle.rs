//! The macOS app bundle: the program inside `DiaCraft.app` is named `DiaCraft`. winit's app menu names its items after the
//! running program's file name ("About …", "Hide …", "Quit …"), so a program named `diacraft` gave "Quit diacraft" in lower case.
//! The name is written in three places that must agree: the bundle's `Info.plist` (`CFBundleExecutable`), the script that builds the
//! download (`packaging/package.sh`), and the release workflow's check of what is in it (`.github/workflows/release.yml`).

use std::path::PathBuf;

/// The name of the program inside the bundle, which the app menu shows.
const PROGRAM: &str = "DiaCraft";

fn repo_file(path: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The `<string>` after `<key>KEY</key>` in a property list.
fn plist_string(plist: &str, key: &str) -> Option<String> {
    let after = plist.split_once(&format!("<key>{key}</key>"))?.1;
    let value = after.trim_start().strip_prefix("<string>")?;
    Some(value.split_once("</string>")?.0.to_owned())
}

/// The strings of the `<array>` after `<key>KEY</key>` in a property list; empty when the key is not there.
fn plist_strings(plist: &str, key: &str) -> Vec<String> {
    let Some((_, after)) = plist.split_once(&format!("<key>{key}</key>")) else { return Vec::new() };
    let Some(array) = after.trim_start().strip_prefix("<array>") else { return Vec::new() };
    let Some((body, _)) = array.split_once("</array>") else { return Vec::new() };
    body.split("<string>").skip(1).filter_map(|rest| rest.split_once("</string>").map(|(value, _)| value.trim().to_owned())).collect()
}

/// The codes of the languages of `i18n/languages.toml` whose `app` is `"offered"`, in the order of the tables.
fn offered_languages(table: &str) -> Vec<String> {
    let mut offered = Vec::new();
    let mut code = "";
    for line in table.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
            code = name;
        } else if line == r#"app = "offered""# && !code.is_empty() {
            offered.push(code.to_owned());
        }
    }
    offered
}

/// Whether `tag` has Apple's form: a region in capitals (`pt-BR`) and a script that begins with one (`zh-Hans`).
fn apple_casing(tag: &str) -> bool {
    tag.split('-').skip(1).all(|part| match part.len() {
        2 => part.bytes().all(|b| b.is_ascii_uppercase()),
        4 => part.bytes().next().is_some_and(|b| b.is_ascii_uppercase()),
        _ => true,
    })
}

/// Every name a file gives a program in the bundle's `Contents/MacOS` folder.
fn bundle_programs(text: &str) -> Vec<String> {
    text.split("Contents/MacOS/")
        .skip(1)
        .map(|rest| rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '.').collect())
        .collect()
}

#[test]
fn the_program_inside_the_app_is_named_as_the_app_so_its_menu_reads_quit_diacraft() {
    let plist = repo_file("packaging/macos/Info.plist");
    assert_eq!(plist_string(&plist, "CFBundleName").as_deref(), Some(PROGRAM));
    assert_eq!(plist_string(&plist, "CFBundleExecutable").as_deref(), Some(PROGRAM), "the menu says \"Quit\" and the program's file name");

    for path in ["packaging/package.sh", ".github/workflows/release.yml"] {
        let names = bundle_programs(&repo_file(path));
        assert!(!names.is_empty(), "{path} names no program in Contents/MacOS");
        assert!(names.iter().all(|n| n == PROGRAM), "{path} names {names:?} in Contents/MacOS, where the bundle's program is {PROGRAM}");
    }
}

#[test]
fn the_command_line_beside_the_app_keeps_its_name() {
    let package = repo_file("packaging/package.sh");
    assert!(package.contains(r#"join_bin diacraft-cli "$dir/diacraft-cli""#), "the CLI stays diacraft-cli, beside the app");
    // The app's program is built as `diacraft` and only renamed in the bundle.
    assert!(package.contains(&format!(r#"join_bin diacraft "$app/Contents/MacOS/{PROGRAM}""#)));
}

#[test]
fn the_bundle_names_every_language_the_window_is_offered_in() {
    let listed = plist_strings(&repo_file("packaging/macos/Info.plist"), "CFBundleLocalizations");
    let mut wanted = vec!["en".to_owned()];
    wanted.extend(offered_languages(&repo_file("i18n/languages.toml")));

    for tag in &listed {
        assert!(
            apple_casing(tag),
            "packaging/macos/Info.plist: CFBundleLocalizations entry `{tag}` is not in Apple's form: a region is in capitals (`pt-BR`) and a script begins with a capital (`zh-Hans`)"
        );
    }

    let mut found: Vec<String> = listed.iter().map(|tag| tag.to_ascii_lowercase()).collect();
    let mut missing = Vec::new();
    for code in &wanted {
        let lower = code.to_ascii_lowercase();
        if let Some(at) = found.iter().position(|tag| *tag == lower) {
            found.remove(at);
        } else {
            missing.push(code.as_str());
        }
    }
    assert!(
        missing.is_empty() && found.is_empty(),
        "packaging/macos/Info.plist: CFBundleLocalizations is missing {missing:?} and has too much {found:?}; list `en` and the languages i18n/languages.toml offers, and change packaging/macos/Info.plist"
    );
}
