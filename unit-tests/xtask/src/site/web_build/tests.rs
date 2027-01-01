use serde_json::json;

use super::*;
use crate::site::app::tests::{EMPTY_WASM, out_dir_with};
use crate::site::{app, parts};

const CONFIG_TEXT: &str = "[alias]\nxtask = \"run\"\n[target.wasm32-unknown-unknown]\nrustflags = [\"-C\", \"link-arg=-zstack-size=8388608\"]\n";

/// The answer of cargo for a workspace of one crate that takes one crate of the registry, one of a repository of several crates and one that is a repository of its own.
fn metadata() -> Value {
    let package =
        |name: &str, source: Option<&str>, folder: &str| json!({"name": name, "source": source, "manifest_path": format!("{folder}/Cargo.toml")});
    json!({
        "workspace_root": "/home/ann/work/app",
        "target_directory": "/home/ann/work/app/target",
        "packages": [
            package("own", None, "/home/ann/work/app/crates/own"),
            package("dep", Some("registry+x"), "/home/ann/.cargo/registry/src/index-1/dep-1.2.0"),
            package("other", Some("registry+x"), "/home/ann/.cargo/registry/src/index-1/other-2.0.0"),
            package("part", Some("git+y"), "/home/ann/.cargo/git/checkouts/parts-1/abc1234/crates/part"),
            package("whole", Some("git+z"), "/home/ann/.cargo/git/checkouts/whole-1/def5678"),
        ],
    })
}

/// `path` as the compiler writes it with `folders`: what the last of them that begins it leaves, after what stands for that one.
fn written(folders: &[Folder], path: &str) -> String {
    let last = folders.iter().rev().find_map(|(folder, name)| Some((name, path.strip_prefix(folder.as_str())?.strip_prefix('/')?)));
    let (name, rest) = last.unwrap_or_else(|| panic!("no folder begins {path}"));
    if name.is_empty() { rest.to_owned() } else { format!("{name}/{rest}") }
}

#[test]
fn a_path_begins_at_the_crate() {
    let folders = folders(&metadata(), "/home/ann/.rustup/toolchains/one").unwrap();
    for (path, wanted) in [
        ("/home/ann/.cargo/registry/src/index-1/dep-1.2.0/src/a.rs", "dep-1.2.0/src/a.rs"),
        ("/home/ann/.cargo/git/checkouts/parts-1/abc1234/crates/part/src/b.rs", "part/src/b.rs"),
        ("/home/ann/.cargo/git/checkouts/whole-1/def5678/src/c.rs", "whole/src/c.rs"),
        ("/home/ann/work/app/crates/own/src/d.rs", "crates/own/src/d.rs"),
        ("/home/ann/work/app/target/web/build/own-1/out/e.rs", "target/web/build/own-1/out/e.rs"),
        ("/home/ann/.rustup/toolchains/one/lib/rustlib/src/rust/library/core/src/f.rs", "library/core/src/f.rs"),
    ] {
        assert_eq!(written(&folders, path), wanted);
    }
    assert!(folders.windows(2).all(|pair| pair[0].0.len() <= pair[1].0.len()), "the longer come later: {folders:?}");
}

#[test]
fn an_answer_of_cargo_with_a_part_missing_is_refused_by_name() {
    for key in ["workspace_root", "target_directory", "packages"] {
        let mut metadata = metadata();
        metadata.as_object_mut().unwrap().remove(key);
        let error = folders(&metadata, "/toolchain").unwrap_err();
        assert!(error.contains(&format!("no `{key}`")), "{error}");
    }
}

/// The variable takes the place of the file's flags, so the file's own (the size of the stack) are in it, and a folder with a space in its name is one flag.
#[test]
fn the_flags_are_those_of_the_file_and_one_for_each_folder() {
    let folders = [("/home/ann lee".to_owned(), String::new()), ("/home/ann lee/app/target".to_owned(), "target".to_owned())];
    let flags = flags(CONFIG_TEXT, &folders).unwrap();
    assert_eq!(
        flags.split('\u{1f}').collect::<Vec<_>>(),
        ["-C", "link-arg=-zstack-size=8388608", "--remap-path-prefix=/home/ann lee=", "--remap-path-prefix=/home/ann lee/app/target=target",]
    );
}

#[test]
fn a_file_with_no_flags_for_the_module_is_refused() {
    for text in ["", "[target.wasm32-unknown-unknown]\nrustflags = \"-C x\"\n", "[target.other]\nrustflags = []\n"] {
        let error = flags(text, &[]).unwrap_err();
        assert!(error.contains("no list of `rustflags` for wasm32-unknown-unknown"), "{error}");
    }
    assert!(flags("[target.wasm32-unknown-unknown]\nrustflags = [1]\n", &[]).unwrap_err().contains("is no text"));
    assert!(flags("[", &[]).unwrap_err().contains(CONFIG));
}

/// The repository's own file gives the module its stack, which the limits of the engine's recursion need.
#[test]
fn the_repositorys_flags_hold_the_size_of_the_stack() {
    let flags = flags(&std::fs::read_to_string(xtask::root().join(CONFIG)).unwrap(), &[]).unwrap();
    assert!(flags.contains("-zstack-size=8388608"), "{flags}");
}

/// A module of one custom section that holds `text`.
fn module_with(text: &[u8]) -> Vec<u8> {
    let mut bytes = EMPTY_WASM.to_vec();
    bytes.extend([0, u8::try_from(text.len() + 2).unwrap(), 1, b'x']);
    bytes.extend_from_slice(text);
    bytes
}

#[test]
fn a_module_with_a_folder_of_its_builder_is_refused_and_the_path_is_shown() {
    for path in ["/home/ann/.cargo/registry/src/index-1/dep-1.2.0/src/a.rs", "/Users/ann/app/a.rs", "C:\\Users\\ann\\app\\a.rs"] {
        let module = module_with(format!("text{path}\u{0}more").as_bytes());
        let error = app::check_wasm_bytes(&module).unwrap_err();
        assert!(error.contains("a folder of the machine that built it") && error.contains(path) && !error.contains("more"), "{error}");
    }
    app::check_wasm_bytes(&module_with(b"dep-1.2.0/src/a.rs library/core/src/f.rs")).unwrap();
}

/// The check of the site's folder reads the module that the parts make together, so a path that begins in one part and ends in the next is found.
#[test]
fn the_check_of_the_site_finds_a_folder_that_stands_across_two_parts() {
    let half = usize::try_from(parts::PART_LIMIT).unwrap() / 2 + 8;
    // The section's size as LEB128, in four bytes.
    let size = half * 2 - EMPTY_WASM.len() - 5;
    let mut module = EMPTY_WASM.to_vec();
    module.push(0);
    module.extend((0..4).map(|n| u8::try_from((size >> (7 * n)) & 0x7f).unwrap() | if n < 3 { 0x80 } else { 0 }));
    module.extend([1, b'x']);
    module.resize(half * 2, b' ');
    module[half - 3..half + 6].copy_from_slice(b"/home/ann");
    let out = out_dir_with(&module);
    let error = app::check_with(out.path(), &[]).unwrap_err();
    assert!(error.contains("a folder of the machine that built it, `/home/ann`"), "{error}");
    // The same module without the path is taken, in two parts.
    module[half - 3..half + 6].copy_from_slice(b"         ");
    assert_eq!(app::check_with(out_dir_with(&module).path(), &[]).unwrap().module.parts.len(), 2);
}
