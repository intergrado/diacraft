use super::*;
use crate::site::app::tests::Dir;

/// The file of the repository's pictures holds every file of `crates/ui-egui/previews/`, each as it is, and is within what the program takes.
#[test]
fn the_file_holds_every_picture_of_the_folder() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/ui-egui/previews");
    let packed = file(&folder, 1 << 20).unwrap();
    let mut held = 0;
    for entry in std::fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        assert_eq!(pack::find(&packed, &name), Some(std::fs::read(&path).unwrap().as_slice()), "{name}");
        held += 1;
    }
    assert!(held > 90, "the folder has the pictures of the templates: {held}");
}

#[test]
fn a_folder_with_no_picture_a_wrong_name_or_a_file_over_the_limit_is_refused() {
    let empty = Dir::new("no-previews");
    empty.write("notes.txt", "none");
    assert!(file(empty.path(), 1 << 20).unwrap_err().contains("no picture"));
    let odd = Dir::new("odd-preview");
    odd.write("Not A Template.png", b"png");
    assert!(file(odd.path(), 1 << 20).unwrap_err().contains("not the name of a template's picture"));
    let big = Dir::new("big-previews");
    big.write("one.png", [0u8; 600]);
    big.write("two.png", [0u8; 600]);
    assert!(file(big.path(), 1024).unwrap_err().contains("at most 1024"), "together over the limit");
    assert!(file(big.path(), 500).unwrap_err().contains("may be read"), "one over the limit");
    assert!(file(&big.path().join("missing"), 1024).is_err());
}
