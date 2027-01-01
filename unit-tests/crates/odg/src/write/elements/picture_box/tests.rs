use diacraft_doc::{Cell, CellName};

use super::*;

const WIDE: [(&str, &str, f64); 4] =
    [("ImgWidth", "Width*1.25", 5.0), ("ImgOffsetX", "Width*-0.1", -0.4), ("ImgHeight", "Height*1", 2.0), ("ImgOffsetY", "", 0.0)];

const CLIP: &str = "rect(0cm, 0.3048cm, 0cm, 0.2032cm)";

/// The size of a picture of 96 by 48 pixels at 96 dots an inch.
fn size() -> Option<[u32; 2]> {
    Some([25_400, 12_700])
}

/// A sheet of a frame 4 by 2 inches with the cells given, each a formula (empty: a constant) and a number.
fn sheet(cells: &[(&str, &str, f64)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, formula, value) in [("Width", "", 4.0), ("Height", "", 2.0)].iter().chain(cells) {
        let formula = (!formula.is_empty()).then_some(*formula);
        let cell = Cell::read(formula, Some(&value.to_string()), Some("IN"), None, &mut 1_000);
        sheet.cells.insert(CellName::new(name), cell);
    }
    sheet
}

/// What is written: the text, `-` for the attribute taken away, nothing to leave it.
fn written(said: &BoxSaid) -> Option<String> {
    said.op.as_ref().map(|op| match &op.val {
        Val::Text(text) => text.clone(),
        _ => "-".to_owned(),
    })
}

#[test]
fn a_box_is_said_as_a_clip_and_its_cells_are_given_back() {
    let said = box_said(&sheet(&WIDE), None, size, LenUnit::Cm);
    assert_eq!(written(&said).as_deref(), Some(CLIP));
    assert_eq!(said.given, ["ImgWidth", "ImgOffsetX", "ImgHeight", "ImgOffsetY"]);
    let kept = box_said(&sheet(&WIDE), Some(CLIP), size, LenUnit::Cm);
    assert_eq!((written(&kept), kept.given.len()), (None, 4));
    let inches = box_said(&sheet(&WIDE), None, size, LenUnit::In);
    assert_eq!(written(&inches).as_deref(), Some("rect(0in, 0.12in, 0in, 0.08in)"));
}

#[test]
fn a_box_that_is_the_frame_takes_an_old_clip_away() {
    let whole = sheet(&[("ImgWidth", "Width*1", 4.0), ("ImgHeight", "Height*1", 2.0)]);
    let taken = box_said(&whole, Some(CLIP), size, LenUnit::Cm);
    assert_eq!((written(&taken).as_deref(), taken.given), (Some("-"), vec!["ImgWidth", "ImgHeight"]));
    let none = box_said(&whole, None, || panic!("no size is read for a picture that fills its frame"), LenUnit::Cm);
    assert_eq!((written(&none), none.given.len()), (None, 0));
    // An attribute that is passed over stays, and gives nothing back.
    let passed = box_said(&whole, Some("rect(auto, 0cm, 0cm, 0cm)"), size, LenUnit::Cm);
    assert_eq!((written(&passed), passed.given.len()), (None, 0));
}

#[test]
fn a_formula_of_its_own_and_a_picture_of_no_known_size_keep_their_cells() {
    let own = sheet(&[WIDE[0], ("ImgOffsetX", "(Width-ImgWidth)*0.4", -0.4), WIDE[2], ("ImgOffsetY", "Width*0", 0.0)]);
    assert_eq!(box_said(&own, None, size, LenUnit::Cm).given, ["ImgWidth", "ImgHeight"]);
    let unknown = box_said(&sheet(&WIDE), None, || None, LenUnit::Cm);
    assert_eq!((written(&unknown), unknown.given.len()), (None, 0));
}

/// The attribute holds its lengths to the micrometre, so a box can read back near the model's and not as it is. Such a cell stays in DiaCraft's data.
#[test]
fn a_number_the_clip_does_not_give_back_as_it_is_keeps_its_cell() {
    let inset =
        sheet(&[("ImgWidth", "Width*1", 4.0), ("ImgOffsetX", "", 0.0), ("ImgHeight", "Height*0.84", 1.68), ("ImgOffsetY", "Height*0.08", 0.16)]);
    let said = box_said(&inset, None, || Some([25_400, 15_875]), LenUnit::Cm);
    assert!(written(&said).is_some(), "the attribute still says the box for other programs");
    assert_eq!(said.given, ["ImgWidth", "ImgOffsetX"]);
}

#[test]
fn a_share_of_the_frame_is_a_formula_that_is_the_frame_times_a_number() {
    for formula in ["Width", "Width*1.25", "Width*-0.1", "-Width*0.5", "-Width"] {
        assert!(is_share(formula, "Width"), "{formula}");
    }
    for formula in ["Height*1", "Width+1", "Width*Height", "GUARD(Width)", "Width*1*2"] {
        assert!(!is_share(formula, "Width"), "{formula}");
    }
}
