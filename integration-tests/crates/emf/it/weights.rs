//! A run in a variable font: its font record names the weight it is drawn at with its family.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, FontStyle, Resolved};
use diacraft_render::{Target as _, TextRun};
use kurbo::Affine;

use crate::support::{records, target};
use crate::text::{laid, run};

/// A font from the weight 100 up to `most`, as a text that is `bold` or is not takes it.
fn resolved(most: i16, bold: bool) -> Resolved {
    let mut db = FontDb::empty();
    assert_eq!(db.add_font_data(SynthFont::new("Thin Han").chars("Ab", 600).weights(100, 100, most).build()).added, 1);
    db.resolve("Thin Han", FontStyle { bold, italic: false })
}

/// The weight and the family of the font of the one run `Ab`, or `None` where the run is left to its outlines.
fn written(most: i16, bold: bool) -> Option<(u32, String)> {
    let found = resolved(most, bold);
    let l = laid(&found.face, "Ab", &[0.0, 0.1], 0.1);
    let mut t = target(2.0, 0.5);
    let embolden = if found.synthetic_bold { 0.005 } else { 0.0 };
    let as_text = t.text_run(&TextRun { embolden, ..run(&found.face, &l, Affine::translate((0.25, 0.25))) });
    if !as_text {
        return None;
    }
    let bytes = t.finish().unwrap();
    let recs = records(&bytes);
    let font = recs.iter().find(|r| r.ty == 82).expect("a font record");
    let units: Vec<u16> = font.body[32..96].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|u| *u != 0).collect();
    Some((font.words()[5], String::from_utf16(&units).unwrap()))
}

#[test]
fn a_plain_run_names_400_and_a_bold_one_700() {
    assert_eq!(written(900, false), Some((400, "Thin Han".to_owned())));
    assert_eq!(written(900, true), Some((700, "Thin Han".to_owned())));
}

#[test]
fn a_font_whose_axis_ends_below_the_bold_weights_leaves_a_bold_run_to_its_outlines() {
    assert_eq!(written(500, false), Some((400, "Thin Han".to_owned())));
    assert_eq!(written(500, true), None);
}
