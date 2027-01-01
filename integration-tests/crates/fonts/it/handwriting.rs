//! The handwriting face DiaCraft carries: Caveat, the upstream file unchanged, listed with the
//! other faces under its own name; and its place in the search for a face that has a letter the named faces lack, which is the very last.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{AddReport, FontDb, HANDWRITING_FAMILY, MatchKind};

use crate::{BOLD, REGULAR, bundled, only};

/// The committed file, the upstream one (the xtask test of holds its size and digest).
const UPSTREAM: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/faces/handwriting/Caveat-Regular.ttf"));
/// A currency sign Caveat has (DejaVu Sans has it too).
const LIRA: char = '\u{20BA}';
/// A letter Caveat has and the other built-in faces (Ubuntu Light, Hack, DejaVu Sans and DejaVu Sans Bold) lack: Cyrillic capital shha
/// with descender.
const SHHA: char = '\u{0526}';

#[test]
fn the_desktop_database_lists_the_handwriting_face_and_draws_it_by_name() {
    assert_eq!(HANDWRITING_FAMILY, "Caveat");
    let db = bundled();
    assert!(db.families().iter().any(|f| f == HANDWRITING_FAMILY), "{:?}", db.families());
    let found = db.resolve(HANDWRITING_FAMILY, REGULAR);
    assert_eq!((found.kind, found.face.family()), (MatchKind::Named, HANDWRITING_FAMILY));
    assert!(!found.synthetic_bold && !found.synthetic_italic);
    assert_eq!(found.face.data(), UPSTREAM, "the upstream file, unchanged: no subset and no rewrite");
    assert!(found.face.may_embed(), "its OS/2 table allows a PDF to carry a subset");
    // The face has no bold of its own: a bold label is made up, as for every face without one.
    assert!(db.resolve("caveat", BOLD).synthetic_bold);
}

#[test]
fn no_name_that_does_not_ask_for_it_is_drawn_in_it() {
    let db = bundled();
    for name in ["", "0", "Calibri", "Courier New", "Times New Roman", "Zapfino", "Comic Sans MS", "Segoe Script"] {
        assert_ne!(db.resolve(name, REGULAR).face.family(), HANDWRITING_FAMILY, "{name:?}");
    }
}

/// The hand faces of an Excalidraw scene keep their names, and where the machine has none of that name the handwriting face draws them.
#[test]
fn the_hand_faces_of_a_scene_are_drawn_in_the_handwriting_face() {
    let db = bundled();
    for name in ["Virgil", "Excalifont"] {
        let found = db.resolve(name, REGULAR);
        assert_eq!((found.kind, found.face.family()), (MatchKind::StandIn, HANDWRITING_FAMILY), "{name:?}");
        assert!(!db.has_family(name), "a stand-in is no face of that name: {name:?}");
    }
    // A machine that has the face draws in it.
    let mut db = bundled();
    db.add_font_data(SynthFont::new("Virgil").ascii(600).build());
    assert_eq!(db.resolve("Virgil", REGULAR).face.family(), "Virgil");
}

/// The two code faces of an Excalidraw scene keep their names, and where the machine has none of that name a face whose letters
/// share one width draws them.
#[test]
fn the_code_faces_of_a_scene_are_drawn_in_a_face_of_one_width() {
    let db = only(&["Carlito", "Caveat", "Liberation Mono"].map(|name| SynthFont::new(name).ascii(500)));
    for name in ["Cascadia", "Comic Shanns", "comic  shanns"] {
        let found = db.resolve(name, REGULAR);
        assert_eq!((found.kind, found.face.family()), (MatchKind::StandIn, "Liberation Mono"), "{name:?}");
    }
    assert_eq!(only(&[SynthFont::new("Cousine").ascii(600)]).resolve("Cascadia", REGULAR).face.family(), "Cousine");
    // A machine with neither has a face of one width all the same.
    let db = only(&["Mystery", "Other Mono"].map(|name| SynthFont::new(name).ascii(600)));
    for name in ["Cascadia", "Comic Shanns"] {
        assert_eq!(db.resolve(name, REGULAR).face.family(), "Other Mono", "{name:?}");
    }
}

#[test]
fn a_letter_only_the_handwriting_face_has_is_drawn_by_it_and_not_left_out() {
    let db = bundled();
    assert_eq!(db.covering(&[SHHA]).map(|f| f.family().to_owned()), Some(HANDWRITING_FAMILY.to_owned()));
    // A sign another built-in face has is drawn by that face: DejaVu Sans has the lira sign.
    assert_eq!(db.covering(&[LIRA]).map(|f| f.family().to_owned()), Some("DejaVu Sans".to_owned()));
    // A letter an older built-in face has stays with that face: the handwriting face is never ahead of it.
    assert_ne!(db.covering(&['a']).map(|f| f.family().to_owned()), Some(HANDWRITING_FAMILY.to_owned()));
}

#[test]
fn any_other_face_with_the_letter_comes_before_the_handwriting_face_whatever_it_declares() {
    // The synthetic face declares no script ranges, and Caveat declares the Cyrillic blocks: the ordinary search order would take the
    // face that declares the block first, and a handwritten letter would appear in an ordinary label that another face could draw.
    let mut db = bundled();
    db.add_font_data(SynthFont::new("Silent Shha").chars("\u{0526}", 600).build());
    assert_eq!(db.covering(&[SHHA]).map(|f| f.family().to_owned()), Some("Silent Shha".to_owned()));
    // The diagnostic walk says the same, and looks at the handwriting face last.
    let trace = db.explain_cover(&[SHHA]);
    assert_eq!(trace.chosen.and_then(|i| trace.steps.get(i)).map(|s| s.family.as_str()), Some("Silent Shha"));
    assert_eq!(trace.steps.last().map(|s| s.family.as_str()), Some(HANDWRITING_FAMILY));
    assert_eq!(trace.steps.len(), db.face_count(), "each face is looked at once");
}

#[test]
fn a_handwriting_face_installed_on_the_machine_is_looked_at_last_too() {
    // Two faces of a font folder with the same letter, neither declaring a script range: the folder's order would take the first file.
    let dir = std::env::temp_dir().join(format!("diacraft-fonts-handwriting-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    std::fs::write(dir.join("a-script.ttf"), SynthFont::new(HANDWRITING_FAMILY).chars("\u{4E2D}", 500).build()).expect("write");
    std::fs::write(dir.join("b-plain.ttf"), SynthFont::new("Plain Han").chars("\u{4E2D}", 500).build()).expect("write");
    let db = FontDb::with_font_dirs(std::slice::from_ref(&dir));
    let found = db.covering(&['\u{4E2D}']).map(|f| f.family().to_owned());
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(found, Some("Plain Han".to_owned()));
}

#[test]
fn a_handwriting_face_handed_in_at_run_time_is_looked_at_last_too() {
    // The browser fetches the face and hands it in with `add_font_data`, where a caller's face ranks first for its name.
    let db = only(&[SynthFont::new(HANDWRITING_FAMILY).chars("ab", 500), SynthFont::new("Plain").chars("a", 500)]);
    assert_eq!(db.covering(&['a']).map(|f| f.family().to_owned()), Some("Plain".to_owned()));
    assert_eq!(db.covering(&['b']).map(|f| f.family().to_owned()), Some(HANDWRITING_FAMILY.to_owned()), "and drawn where it alone can");
    assert_eq!(db.resolve(HANDWRITING_FAMILY, REGULAR).face.family(), HANDWRITING_FAMILY, "by name it is still found");
    let mut web = FontDb::empty();
    web.add_font_data(SynthFont::new(HANDWRITING_FAMILY).chars("a", 500).build());
    assert!(web.has_family(HANDWRITING_FAMILY));
}

#[test]
fn the_carried_face_is_the_programs_own_whatever_else_has_its_name() {
    // A caller's face of the name goes first for the name, and a handwritten page still takes the one DiaCraft carries.
    let mut db = bundled();
    db.add_font_data(SynthFont::new(HANDWRITING_FAMILY).chars("a", 900).build());
    assert_ne!(db.pick(HANDWRITING_FAMILY, REGULAR).data(), UPSTREAM);
    assert_eq!(db.handwriting().expect("the carried face").data(), UPSTREAM);
    // One a caller hands in is not the carried one, and a database without faces carries none.
    assert!(only(&[SynthFont::new(HANDWRITING_FAMILY).chars("a", 500)]).handwriting().is_none());
    assert!(FontDb::empty().handwriting().is_none());
}

#[test]
fn a_face_whose_codes_are_signs_says_so() {
    let db = only(&[SynthFont::new("Signs").chars("\u{F0FC}", 1000).symbols(), SynthFont::new("Letters").chars("\u{FC}\u{F0FC}", 1000)]);
    let signs = db.pick("Signs", REGULAR);
    assert!(signs.is_symbol());
    assert_ne!(signs.glyph_for('\u{FC}'), 0, "the letter of a text stands for the sign");
    assert!(!db.pick("Letters", REGULAR).is_symbol(), "a sign among letters makes no symbol face");
    assert!(!bundled().handwriting().expect("the carried face").is_symbol());
    assert!(!diacraft_fonts::Face::null().is_symbol());
}

/// The web module holds no handwriting face: the window that fetches it hands it in, and it stands where the carried one stands.
#[test]
fn a_database_without_the_face_takes_the_fetched_file_as_the_carried_one() {
    let mut db = FontDb::bundled_without_handwriting();
    assert_eq!(db.face_count(), bundled().face_count() - 1, "every built-in face but the one");
    assert!(!db.has_family(HANDWRITING_FAMILY) && db.handwriting().is_none());
    assert_eq!(db.add_handwriting(UPSTREAM.to_vec()), AddReport { added: 1, rejected: 0 });
    assert_eq!(db.handwriting().expect("the fetched face").data(), UPSTREAM);
    assert_eq!(db.resolve("Virgil", REGULAR).face.family(), HANDWRITING_FAMILY);
    assert_eq!(db.explain_cover(&[SHHA]).steps.last().map(|s| s.family.as_str()), Some(HANDWRITING_FAMILY), "looked at after every other face");
}

#[test]
fn a_file_that_is_not_the_handwriting_face_is_not_taken_for_it() {
    for data in [b"<!DOCTYPE html>".to_vec(), SynthFont::new("Another Hand").ascii(500).build()] {
        let mut db = FontDb::bundled_without_handwriting();
        let before = db.face_count();
        assert_eq!(db.add_handwriting(data), AddReport { added: 0, rejected: 1 });
        assert_eq!(db.face_count(), before);
        assert!(db.handwriting().is_none() && !db.has_family("Another Hand"));
    }
}
