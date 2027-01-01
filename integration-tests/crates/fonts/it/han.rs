//! The Japanese and Simplified Chinese faces DiaCraft carries (`faces/cjk/`): cuts of Noto Sans JP and Noto Sans SC to the characters of
//! JIS X 0208 and GB 2312. A desktop build holds them among the bundled faces; a search for a letter looks at them after every other face
//! but the handwriting one.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{AddReport, Face, FontDb, MatchKind, carried_han_faces};

use crate::{REGULAR, bundled};

const JAPANESE: &str = "Noto Sans JP";
const CHINESE: &str = "Noto Sans SC";
/// The committed files: Japanese, then Chinese.
const FILES: [&[u8]; 2] = [
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/cjk/NotoSansJP-Regular-cut.otf")),
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/cjk/NotoSansSC-Regular-cut.otf")),
];
/// What each face was cut to, a code point to a line: the character set, and the blocks of the punctuation and the full-width forms.
const JIS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/cjk/jis-x-0208.txt"));
const GB: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/cjk/gb-2312.txt"));
/// A face file of this size or more would not be a cut face.
const MOST_BYTES: usize = 1_600_000;

fn listed(list: &str) -> Vec<char> {
    list.lines().map(|l| char::from_u32(u32::from_str_radix(l.trim_start_matches("U+"), 16).expect("a code point")).expect("a character")).collect()
}

fn family_of(face: Option<Face>) -> Option<String> {
    face.map(|f| f.family().to_owned())
}

#[test]
fn the_two_carried_faces_have_every_character_of_their_national_set() {
    let db = bundled();
    // The upstream faces have no glyph for these: U+2252 is one sign of JIS X 0208, and U+FFA0 a Korean filler of the full-width block.
    let sets = [(JAPANESE, JIS, 7_054, &['\u{2252}', '\u{FFA0}'][..]), (CHINESE, GB, 7_616, &['\u{FFA0}'][..])];
    for (family, list, count, not_upstream) in sets {
        let found = db.resolve(family, REGULAR);
        assert_eq!((found.kind, found.face.family()), (MatchKind::Named, family));
        let wanted = listed(list);
        assert_eq!(wanted.len(), count, "{family}: the list the face was cut to");
        let lacking: Vec<char> = wanted.into_iter().filter(|c| !found.face.covers(*c)).collect();
        assert_eq!(lacking, not_upstream, "{family}");
    }
}

#[test]
fn a_desktop_build_carries_the_two_cut_faces_as_they_are_committed() {
    assert_eq!(carried_han_faces(), FILES, "Japanese, then Chinese, byte for byte");
    for (family, file) in [(JAPANESE, FILES[0]), (CHINESE, FILES[1])] {
        assert!(file.len() <= MOST_BYTES, "{family}: {} bytes", file.len());
        assert_eq!(bundled().resolve(family, REGULAR).face.data(), file, "{family} is listed with the built-in faces");
    }
}

#[test]
fn a_face_of_the_machine_is_taken_before_the_carried_one() {
    // A face of a font folder that declares no script, against the carried faces that declare theirs.
    let dir = std::env::temp_dir().join(format!("diacraft-fonts-han-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    std::fs::write(dir.join("plain.ttf"), SynthFont::new("Plain Han").chars("\u{4E2D}", 500).build()).expect("write");
    std::fs::write(dir.join("named.ttf"), SynthFont::new(JAPANESE).chars("\u{4E2D}", 500).build()).expect("write");
    let db = FontDb::with_font_dirs(std::slice::from_ref(&dir));
    let found = family_of(db.covering(&['\u{4E2D}']));
    let named = db.resolve(JAPANESE, REGULAR).face;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(matches!(found.as_deref(), Some("Plain Han" | JAPANESE)), "{found:?}");
    assert_ne!(named.data(), FILES[0], "a face of the machine under the same name comes first too");
}

#[test]
fn a_character_only_the_chinese_face_has_is_found() {
    // The simplified form of "this" is in GB 2312 and not in JIS X 0208.
    let db = bundled();
    assert_eq!(family_of(db.covering(&['\u{8FD9}'])).as_deref(), Some(CHINESE));
}

#[test]
fn a_character_both_faces_have_is_drawn_by_the_japanese_one() {
    let db = bundled();
    assert_eq!(family_of(db.covering(&['\u{4E2D}'])).as_deref(), Some(JAPANESE));
}

#[test]
fn a_search_looks_at_the_carried_faces_after_every_other_and_before_the_handwriting_face() {
    let db = bundled();
    let trace = db.explain_cover(&['\u{4E2D}']);
    let families: Vec<&str> = trace.steps.iter().map(|s| s.family.as_str()).collect();
    let last: Vec<&str> = families.iter().rev().take(3).rev().copied().collect();
    assert_eq!(last, [JAPANESE, CHINESE, diacraft_fonts::HANDWRITING_FAMILY], "{families:?}");
    assert_eq!(trace.steps.len(), db.face_count(), "each face is looked at once");
}

#[test]
fn a_latin_letter_is_not_drawn_by_a_carried_face() {
    let db = bundled();
    assert!(!db.resolve(JAPANESE, REGULAR).face.covers('a'), "the Latin letters stay the window's own");
    assert_ne!(family_of(db.covering(&['a'])).as_deref(), Some(JAPANESE));
    assert_ne!(db.default_family().as_deref(), Some(JAPANESE), "no drawing without a face is drawn in it");
}

#[test]
fn a_face_a_window_fetched_is_looked_at_where_the_carried_ones_are() {
    let [_, chinese] = FILES;
    let mut db = FontDb::bundled();
    let faces = db.face_count();
    assert_eq!(db.add_carried_han(chinese.to_vec()), AddReport { added: 1, rejected: 0 });
    // The Japanese face of the build is before it in the same round of a search. In the round of the other faces it would take the letter.
    assert_eq!(family_of(db.covering(&['\u{4E2D}'])).as_deref(), Some(JAPANESE));
    assert_eq!(db.add_carried_han(b"<!DOCTYPE html>".to_vec()), AddReport { added: 0, rejected: 1 });
    assert_eq!(db.face_count(), faces + 1);
}
