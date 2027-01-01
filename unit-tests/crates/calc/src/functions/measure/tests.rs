//! Which face a measure takes for the twin of a name, so that a cell measured in it is not marked as measured in a stand-in.

use super::is_twin;

#[test]
fn a_face_made_to_the_widths_of_a_name_is_its_twin() {
    for (name, face) in [
        ("Albany", "Liberation Sans"),
        ("Thorndale", "Liberation Serif"),
        ("Cumberland", "Liberation Mono"),
        ("Nimbus Sans L", "Arial"),
        ("Century Gothic", "URW Gothic"),
        ("Palatino Linotype", "TeX Gyre Pagella"),
        ("Georgia", "Gelasio"),
        ("Bookman Old Style", "TeX Gyre Bonum"),
        ("Arial Narrow", "Liberation Sans Narrow"),
        ("Bitstream Vera Sans", "DejaVu Sans"),
    ] {
        assert!(is_twin(name, face), "{name} in {face}");
    }
}

#[test]
fn a_stand_in_whose_widths_only_come_near_is_not_a_twin() {
    for (name, face) in [
        ("Segoe UI", "Liberation Sans"),
        ("Segoe UI Semibold", "Arial"),
        ("Tahoma", "Arimo"),
        ("Trebuchet MS", "Liberation Sans"),
        ("Microsoft Sans Serif", "Liberation Sans"),
        ("Verdana", "DejaVu Sans"),
        ("Century Gothic", "Liberation Sans"),
        ("Palatino Linotype", "Caladea"),
        ("Book Antiqua", "Cambria"),
        ("Georgia", "p052"),
        ("Georgia", "Caladea"),
        ("Helvetica Neue", "Liberation Sans"),
    ] {
        assert!(!is_twin(name, face), "{name} in {face}");
    }
}
