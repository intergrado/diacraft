//! The Japanese and Chinese faces DiaCraft carries (`crates/fonts/faces/cjk/`): each is cut from one upstream face to the characters of the
//! list beside it, with the checksum of the cut in `docs/provenance.md`, its licence under `docs/licenses/fonts/`, its row in
//! `ATTRIBUTION.md` and its notice in `NOTICE`, which every download carries.

use std::path::{Path, PathBuf};

use xtask::release::assets::{attributed, is_asset};
use xtask::sha256;

/// Each cut face: its path, its size and the SHA-256 of its bytes.
const FACES: [(&str, usize, &str); 2] = [
    ("crates/fonts/faces/cjk/NotoSansJP-Regular-cut.otf", 1_506_744, "38306c7a9671169133cebc7868bfd4d3ff74f986f9e571c04844748e3fc8ebdb"),
    ("crates/fonts/faces/cjk/NotoSansSC-Regular-cut.otf", 1_588_200, "8e457ecdddeb3572f64ea0f6db05fc3548cc1d2744d9cc05a4575e3c57c57068"),
];
/// The upstream licence with the faces' copyright line before it, kept beside the faces and among the licence texts.
const LICENCE_COPIES: [&str; 2] = ["crates/fonts/faces/cjk/OFL.txt", "docs/licenses/fonts/NotoSansCJK-OFL.txt"];
const LICENCE_BYTES: usize = 4_346;
const LICENCE_SHA256: &str = "af55b908a0ccf969b7bdd0e6cac6f4866a7ed0d1aeb9c7b29516ca0d24422981";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn bytes(path: &str) -> Vec<u8> {
    std::fs::read(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn text(path: &str) -> String {
    String::from_utf8(bytes(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The table row of `page` whose first cell is `path`.
fn row_of(page: &str, path: &str) -> String {
    text(page).lines().find(|l| l.starts_with(&format!("| `{path}` |"))).unwrap_or_default().to_owned()
}

#[test]
fn each_face_is_the_committed_cut_and_its_provenance_row_names_its_checksum() {
    for (path, size, digest) in FACES {
        let face = bytes(path);
        assert_eq!((face.len(), sha256(&face).as_str()), (size, digest), "{path}");
        let row = row_of("docs/provenance.md", path);
        assert!(row.contains(&sha256(&face)), "docs/provenance.md lacks the checksum of {path}: {row}");
    }
}

#[test]
fn the_licence_is_the_upstream_one_with_the_copyright_line() {
    for path in LICENCE_COPIES {
        let licence = bytes(path);
        assert_eq!((licence.len(), sha256(&licence).as_str()), (LICENCE_BYTES, LICENCE_SHA256), "{path}");
        assert!(text(path).starts_with("\u{a9} 2014-2021 Adobe"), "{path}");
    }
}

#[test]
fn each_face_has_its_attribution_row_naming_the_source_and_the_licence() {
    let table = text("ATTRIBUTION.md");
    for (path, ..) in FACES {
        assert!(is_asset(path), "a font is an asset that needs a row");
        assert!(attributed(&table).iter().any(|p| p == path), "no row for {path}");
        let row = row_of("ATTRIBUTION.md", path);
        for needed in [
            "https://github.com/notofonts/noto-cjk",
            "523d033d6cb47f4a80c58a35753646f5c3608a78",
            "2.004",
            "SIL Open Font License 1.1",
            "docs/licenses/fonts/NotoSansCJK-OFL.txt",
            "cut to the characters of",
            "Adobe",
        ] {
            assert!(row.contains(needed), "the row lacks {needed}: {row}");
        }
    }
}

#[test]
fn the_notice_that_every_download_carries_holds_the_copyright_line_and_the_whole_licence() {
    let notice = text("NOTICE");
    let licence = text("docs/licenses/fonts/NotoSansCJK-OFL.txt");
    assert!(notice.contains(&licence), "NOTICE does not hold docs/licenses/fonts/NotoSansCJK-OFL.txt whole");
    for name in ["NotoSansJP-Regular-cut.otf", "NotoSansSC-Regular-cut.otf"] {
        assert!(notice.contains(name), "NOTICE does not name {name}");
    }
}
