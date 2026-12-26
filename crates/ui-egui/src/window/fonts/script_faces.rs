//! Faces for the scripts the interface fonts may lack: Arabic and Hebrew.
//!
//! Hack, Ubuntu Light and most of `UI_FAMILIES` have neither, and egui lays out what a person types into a box in its own faces, so without one each
//! letter is a box (a shape's text box draws its letters as the drawing does). Each script gets one face behind the proportional faces: the face of
//! the machine that the drawing falls back on ([`FontDb::covering`]), else the first of a short list of open families, each held to the interface
//! faces' checks. A script no face of the machine serves takes the DejaVu Sans every build carries, as in a browser. It runs with
//! `font_definitions_with`: on the interface fonts' worker on the desktop, on the first frame in a browser.

use diacraft_fonts::{Face, FontDb, FontStyle, MatchKind};
use egui::{FontDefinitions, FontFamily};

use super::{LOGOS, MAX_UI_FACE_BYTES, insert_face, safe_interface_outlines, strong_family};

const SCRIPTS: [Script; 2] = [
    Script {
        name: "Arabic",
        // Alef, beh, lam, meem, yeh.
        letters: &['\u{627}', '\u{628}', '\u{644}', '\u{645}', '\u{64A}'],
        families: &["Noto Sans Arabic", "Noto Naskh Arabic", "DejaVu Sans", "Amiri", "Scheherazade New", "Vazirmatn", "Droid Arabic Kufi"],
    },
    Script {
        name: "Hebrew",
        // Alef, bet, gimel, lamed, shin.
        letters: &['\u{5D0}', '\u{5D1}', '\u{5D2}', '\u{5DC}', '\u{5E9}'],
        families: &["Noto Sans Hebrew", "DejaVu Sans", "Liberation Sans", "Noto Serif Hebrew", "Heebo", "Rubik", "Assistant"],
    },
];

/// A script the box must be able to show, the letters a face has to have for it, and open families to try when the database's own choice is not admitted.
struct Script {
    name: &'static str,
    letters: &'static [char],
    families: &'static [&'static str],
}

/// Puts a face for each script of [`SCRIPTS`] behind the proportional faces and the strong ones: the machine's first, then the carried one for a
/// script that none of them serves. A face that has both scripts is copied once.
pub(super) fn add_script_faces(db: &FontDb, definitions: &mut FontDefinitions) {
    let mut added: Vec<Face> = Vec::new();
    add_missing(&mut added, definitions, |script| face_for(db, script));
    add_missing(&mut added, definitions, |script| carried(db, script));
}

/// For each script that no face of `added` serves, adds the face `find` gives for it.
fn add_missing(added: &mut Vec<Face>, definitions: &mut FontDefinitions, find: impl Fn(&Script) -> Option<Face>) {
    for script in &SCRIPTS {
        if added.iter().any(|face| has_letters(face, script)) {
            continue;
        }
        let Some(face) = find(script) else { continue };
        let name = format!("{}-Script-{}", script.name, face.family());
        insert_face(definitions, &name, &face);
        for family in [FontFamily::Proportional, strong_family()] {
            definitions.families.entry(family).or_default().push(name.clone());
        }
        added.push(face);
    }
}

/// The face of the machine for `script` in `db`: the one the drawing falls back on if egui may take it, else the first of the open families that may be taken.
fn face_for(db: &FontDb, script: &Script) -> Option<Face> {
    if let Some(face) = db.covering(script.letters).filter(|face| admitted(face, script)) {
        return Some(face);
    }
    script.families.iter().find_map(|family| named(db, family).filter(|face| admitted(face, script)))
}

/// The DejaVu Sans Regular every build carries, where `db` answers its name with it: the face the drawing shows the words in, so a box takes it too.
/// Its outlines are not walked, so that a browser does no work for them on its first frame: it is the file the program is built with, and a test walks it.
fn carried(db: &FontDb, script: &Script) -> Option<Face> {
    named(db, "DejaVu Sans").filter(|face| diacraft_fonts::is_carried_dejavu_sans(face) && has_letters(face, script))
}

/// The face `db` answers `family` with, regular and upright, when it is that family's own. A name `db` lacks is not asked for: it would get a stand-in.
fn named(db: &FontDb, family: &str) -> Option<Face> {
    if !db.has_family(family) {
        return None;
    }
    let resolved = db.resolve(family, FontStyle { bold: false, italic: false });
    (resolved.kind == MatchKind::Named && resolved.face.family().eq_ignore_ascii_case(family)).then_some(resolved.face)
}

/// Whether egui may take `face` of the machine for text in `script`: not the DejaVu Sans the program carries ([`carried`] takes that last), and [`fits`].
fn admitted(face: &Face, script: &Script) -> bool {
    !diacraft_fonts::is_carried_dejavu_sans(face) && fits(face, script)
}

/// The checks a face egui takes for text in `script` passes: upright, of ordinary weight, with the script's letters, and passing the checks of the interface faces.
fn fits(face: &Face, script: &Script) -> bool {
    !face.is_null()
        && !face.is_broken()
        && !face.is_italic()
        && (300..=600).contains(&face.weight())
        && face.data().len() <= MAX_UI_FACE_BYTES
        && has_letters(face, script)
        && LOGOS.iter().all(|&logo| face.glyph_for(logo) == 0)
        && safe_interface_outlines(face)
}

fn has_letters(face: &Face, script: &Script) -> bool {
    script.letters.iter().all(|&letter| face.glyph_for(letter) != 0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/fonts/script_faces/tests.rs"]
mod tests;
