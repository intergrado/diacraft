//! The faces the start reads for a `convert` to a drawing, which measures the text it opens.

use diacraft_fonts::FontDb;

use crate::args::{Action, ConvertArgs, ConvertTo, FontChoice};

#[test]
fn a_convert_to_a_drawing_reads_the_faces_at_the_start() {
    let action = Action::Convert(ConvertArgs {
        file: "d.vsdx".to_owned(),
        out: "a.vsdx".to_owned(),
        to: ConvertTo::Drawing("vsdx"),
        drop_macros: false,
        drop_objects: false,
        compressed: false,
        drop_unread: false,
    });
    crate::measure::set_measure_fonts(None);
    crate::start_fonts(&action, FontChoice::Bundled);
    let converted = crate::measure::measure_fonts().expect("a convert reads the faces");
    assert_eq!(converted.face_count(), FontDb::bundled().face_count(), "nothing was read from the machine");
}
