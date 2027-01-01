//! The faces the machine has, which synthetic ones can't stand in for: what `covers` says against what the cmap gives, and what the
//! search for a fallback face answers. A test that finds none of the faces it wants says `SKIPPED` and why, on standard error.

use std::sync::OnceLock;

use diacraft_fonts::{Cover, Face, FontDb, Outline, ShapeParams};
use kurbo::Shape as _;

use crate::{BOLD, REGULAR};

fn machine() -> &'static FontDb {
    static DB: OnceLock<FontDb> = OnceLock::new();
    DB.get_or_init(FontDb::system_and_bundled)
}

/// Up to a dozen faces of different kinds: whichever of these families the machine has, and the bundled ones.
fn some_faces() -> Vec<Face> {
    let mut faces: Vec<Face> = Vec::new();
    for name in [
        "DejaVu Sans",
        "Noto Sans CJK JP",
        "Droid Sans Fallback",
        "FreeSans",
        "Liberation Sans",
        "Symbola",
        "Noto Sans Arabic",
        "Noto Sans Khmer",
        "Ubuntu",
        "Hack",
    ] {
        if machine().has_family(name) {
            faces.push(machine().pick(name, REGULAR));
        }
    }
    faces
}

#[test]
fn covers_is_what_the_cmap_says_on_every_code_point_of_the_basic_plane_and_a_sample_beyond() {
    let faces = some_faces();
    assert!(faces.len() >= 2, "the bundled faces at least");
    for face in &faces {
        for cp in (0..0x1_0000u32).chain((0x1_0000..0x3_1400).step_by(7)) {
            let Some(c) = char::from_u32(cp) else { continue };
            assert_eq!(face.covers(c), face.glyph_for(c) != 0, "{} U+{cp:04X}", face.family());
        }
    }
}

#[test]
fn what_the_search_finds_has_the_letters_and_is_the_same_whichever_faces_were_used_before() {
    let samples = ['中', '한', 'ก', 'ក', 'ب', 'א', 'न', 'é', 'я', 'Ω'];
    let cold = FontDb::system_and_bundled();
    let warm = FontDb::system_and_bundled();
    for face in some_faces() {
        let _ = warm.pick(face.family(), REGULAR).glyph_for('a');
    }
    let mut found = 0;
    for ch in samples {
        let (a, b) = (cold.covering_checked(&[ch]), warm.covering_checked(&[ch]));
        match (a, b) {
            (Cover::Found(x), Cover::Found(y)) => {
                assert!(x.covers(ch), "{} has {ch}", x.family());
                assert_eq!((x.family(), x.style_name()), (y.family(), y.style_name()), "{ch}");
                found += 1;
            }
            (Cover::Missing, Cover::Missing) => {}
            (a, b) => panic!("{ch}: {a:?} against {b:?}"),
        }
    }
    if found == 0 {
        eprintln!("SKIPPED the search: no face on this machine has any of the letters tried");
    }
}

/// Some systems ship this font as a variable one that is 100 with nothing set. What it measures at a weight is not known here, so it is
/// held against itself: a bold stroke is thicker than a regular one, and a Han letter is as wide as the em at every weight.
#[test]
fn a_thin_variable_font_of_the_machine_is_drawn_at_the_weight_asked_for() {
    let family = "Noto Sans CJK JP";
    let regular = machine().pick(family, REGULAR);
    if !machine().has_family(family) || !regular.table_tags().iter().any(|tag| tag == "fvar") {
        eprintln!("SKIPPED the variable font: this machine has no variable {family}");
        return;
    }
    let bold = machine().resolve(family, BOLD);
    assert_eq!((regular.weight(), bold.face.weight(), bold.synthetic_bold), (400, 700, false));
    // The one stroke of this letter is a bar, which is as high as the font is heavy.
    let bar = |face: &Face| match face.outline_glyph(face.glyph_for('一')) {
        Outline::Drawn(path) => path.bounding_box().height(),
        other => panic!("{face:?} draws the letter one as {other:?}"),
    };
    assert!(bar(&regular) > 40.0 && bar(&bold.face) > bar(&regular) * 1.3, "{} and {}", bar(&regular), bar(&bold.face));
    for face in [&regular, &bold.face] {
        assert_eq!(face.advance(face.glyph_for('一')), face.units_per_em());
        assert_eq!(face.shape("一", &ShapeParams::default()).iter().map(|g| g.x_advance).sum::<i32>(), 1000);
    }
}
