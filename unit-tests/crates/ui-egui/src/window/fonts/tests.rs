//! The two typefaces the program carries, when one of them has no bytes: what a browser build gives for a packed copy that cannot be read.

use diacraft_fonts::synth::SynthFont;
use egui::FontId;

use super::*;

const EMPTY: &[u8] = &[];

/// Lays text out in every family of `definitions`. egui panics on a file that is no font, and on a chain that names a face it was not given.
fn lay_out(definitions: FontDefinitions) {
    let context = egui::Context::default();
    context.set_fonts(definitions);
    let output = context.run_pass(egui::RawInput::default(), |context| {
        for family in [FontFamily::Proportional, FontFamily::Monospace, strong_family()] {
            let galley = context.fonts_mut(|fonts| fonts.layout_no_wrap("Undo \u{2192}".to_owned(), FontId::new(14.0, family), egui::Color32::BLACK));
            assert!(galley.size().x > 0.0);
        }
    });
    output.drop_without_applying_deltas();
}

#[test]
fn a_typeface_with_no_bytes_is_left_out_and_the_other_stands_alone() {
    let (hack, light) = (epaint_default_fonts::hack_regular(), epaint_default_fonts::ubuntu_light());
    for (definitions, left) in [(bundled(EMPTY, light), UBUNTU_LIGHT), (bundled(hack, EMPTY), HACK)] {
        assert_eq!(definitions.font_data.keys().collect::<Vec<_>>(), [left]);
        for family in [FontFamily::Proportional, FontFamily::Monospace, strong_family()] {
            assert_eq!(definitions.families.get(&family).unwrap(), &[left], "{family:?}");
        }
        lay_out(definitions);
    }
}

#[test]
fn a_face_of_the_machine_stands_before_the_one_typeface_that_is_left() {
    let mut db = FontDb::empty();
    assert_eq!(db.add_font_data(SynthFont::new("Inter").chars("Undo", 550).build()).added, 1);
    let definitions = with_faces_of(&db, bundled(EMPTY, epaint_default_fonts::ubuntu_light()));
    for family in [FontFamily::Proportional, strong_family()] {
        assert_eq!(definitions.families.get(&family).unwrap(), &["Inter-UI-Regular", UBUNTU_LIGHT], "{family:?}");
    }
    lay_out(definitions);
}

#[test]
fn with_neither_typeface_the_window_still_lays_its_text_out() {
    let definitions = bundled(EMPTY, EMPTY);
    assert!(definitions.font_data.is_empty(), "{:?}", definitions.font_data.keys());
    lay_out(definitions);
}
