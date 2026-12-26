use super::*;

const fn tone(r: u8, g: u8, b: u8) -> Tone {
    Tone { r, g, b }
}

#[test]
fn a_colour_reads_as_black_as_light_or_as_paper_by_how_bright_it_is() {
    for (colour, black, light, paper) in [
        (tone(0, 0, 0), true, false, false),
        (tone(0x22, 0x2c, 0x36), true, false, false),
        // The blue of a cloud icon's badge, and a mid grey.
        (tone(0x2c, 0x73, 0x96), false, false, false),
        (tone(0x80, 0x84, 0x8e), false, false, false),
        (tone(0xb3, 0xce, 0xe8), false, true, false),
        (tone(0xfc, 0xfb, 0xf8), false, true, true),
        (Tone::PAPER, false, true, true),
    ] {
        assert_eq!((colour.is_near_black(), colour.is_light(), colour.is_paper()), (black, light, paper), "{colour:?}");
    }
}

#[test]
fn a_colour_has_a_hue_and_a_grey_has_none() {
    assert_eq!(tone(255, 0, 0).hue(), Some(0.0));
    assert!((tone(0, 255, 0).hue().unwrap() - 1.0 / 3.0).abs() < 1.0e-9);
    assert!((tone(0, 0, 255).hue().unwrap() - 2.0 / 3.0).abs() < 1.0e-9);
    // Just under red on the wheel, not below nothing.
    assert!(tone(255, 0, 64).hue().unwrap() > 0.9);
    // The pale blue-grey of a wireframe is a grey.
    assert_eq!(tone(0xe8, 0xea, 0xee).hue(), None);
    assert_eq!(tone(0, 0, 0).hue(), None);
}

#[test]
fn a_see_through_colour_is_what_it_makes_of_white_paper() {
    assert_eq!(tone(0, 0, 0).on_paper(1.0), tone(0, 0, 0));
    assert_eq!(tone(0, 0, 0).on_paper(0.0), Tone::PAPER);
    assert_eq!(tone(0, 100, 200).on_paper(0.5), tone(128, 178, 228));
    assert!(tone(10, 20, 30).is(tone(12, 18, 30)) && !tone(10, 20, 30).is(tone(13, 20, 30)));
}
