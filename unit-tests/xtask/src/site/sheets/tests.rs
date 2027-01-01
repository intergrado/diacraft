use std::fs;
use std::path::Path;

use super::*;
use crate::site::app::tests::Dir;

/// The bytes of a PNG's start that say it is `width` by `height` pixels, and `more` bytes after.
fn png(width: u32, height: u32, more: usize) -> Vec<u8> {
    let mut bytes = PNG_START.to_vec();
    bytes.extend(13_u32.to_be_bytes());
    bytes.extend(SIZE_CHUNK);
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend(vec![0; more]);
    bytes
}

/// A pages' folder with a page for the stencils `ids`, each picture said to be 640 by 999, and a page with none.
fn pages(ids: &[&str]) -> (Dir, Vec<String>) {
    let out = Dir::new("sheets-out");
    let pictures: String = ids
        .iter()
        .map(|id| format!("<p><img class=\"shape-sheet\" src=\"/shapes/{id}.png\" alt=\"x\" width=\"640\" height=\"999\" loading=\"lazy\" /></p>\n"))
        .collect();
    out.write("help/stencils-a.html", format!("<main>\n{pictures}<img src=\"/art.png\" width=\"8\" height=\"8\" /></main>"));
    out.write("index.html", "<main></main>");
    (out, vec!["help/stencils-a.html".to_owned(), "index.html".to_owned()])
}

fn text(out: &Dir) -> String {
    fs::read_to_string(out.path().join("help/stencils-a.html")).unwrap()
}

#[test]
fn the_pictures_the_pages_name_are_copied_and_the_pages_take_their_sizes() {
    let (out, names) = pages(&["a", "b"]);
    let from = Dir::new("sheets-from");
    from.write("a.png", png(640, 214, 0));
    from.write("b.png", png(640, 100, 10));
    let summary = copy(from.path(), out.path(), &names).unwrap();
    assert_eq!(summary, Summary { pictures: 2, bytes: 58, largest: 34 });
    assert_eq!(fs::read(out.path().join("shapes/b.png")).unwrap(), png(640, 100, 10));
    let page = text(&out);
    assert!(page.contains("src=\"/shapes/a.png\" alt=\"x\" width=\"640\" height=\"214\""), "{page}");
    assert!(page.contains("src=\"/shapes/b.png\" alt=\"x\" width=\"640\" height=\"100\""), "{page}");
    assert!(page.contains("<img src=\"/art.png\" width=\"8\" height=\"8\" />"), "{page}");
}

#[test]
fn a_picture_that_is_missing_left_over_too_large_or_no_picture_is_refused_and_nothing_is_written() {
    let refused = |files: &[(&str, Vec<u8>)], ids: &[&str], words: &str| {
        let (out, names) = pages(ids);
        let from = Dir::new("sheets-refused");
        for (name, bytes) in files {
            from.write(name, bytes);
        }
        let before = text(&out);
        let why = copy(from.path(), out.path(), &names).unwrap_err();
        assert!(why.contains(words), "{words}: {why}");
        assert!(!out.path().join("shapes").exists() && text(&out) == before, "{words}");
    };
    refused(&[("a.png", png(640, 1, 0))], &["a", "b"], "does not hold it");
    refused(&[("a.png", png(640, 1, 0)), ("c.png", png(640, 1, 0))], &["a"], "no page names this picture");
    refused(&[("a.png", png(640, 1, sheet::MAX_BYTES))], &["a"], "a.png");
    refused(&[("a.png", b"not a picture, but long enough to be read".to_vec())], &["a"], "not a PNG picture");
}

#[test]
fn a_folder_with_no_pictures_is_none_for_pages_that_name_none() {
    let (out, names) = pages(&[]);
    assert_eq!(copy(Path::new("no/such/folder"), out.path(), &names).unwrap(), Summary::default());
    assert!(!out.path().join("shapes").exists());
}
