//! The DejaVu Sans the program carries, which the window takes for Arabic and Hebrew without walking its outlines.

use diacraft_fonts::FontDb;

use super::{SCRIPTS, carried, fits};

/// The window takes the carried face unchecked, so it is held here to every check a face of the machine passes.
#[test]
fn the_carried_face_passes_the_checks_of_a_face_of_the_machine() {
    let db = FontDb::bundled();
    for script in &SCRIPTS {
        let face = carried(&db, script).expect("the bundled faces hold the carried DejaVu Sans");
        assert!(fits(&face, script), "{}", script.name);
    }
}
