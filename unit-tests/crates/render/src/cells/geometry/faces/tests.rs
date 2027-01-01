use super::*;

/// `#729fcf` and what 20 per cent darker makes of it, see-through as they are.
const BLUE: Rgba = Rgba { r: 0x72, g: 0x9f, b: 0xcf, a: 0x80 };
const DARKER: Rgba = Rgba { r: 0x5b, g: 0x7f, b: 0xa6, a: 0x80 };
const WHITE: Rgba = Rgba { r: 0xff, g: 0xff, b: 0xff, a: 0xff };
const GREY: Rgba = Rgba { r: 0xcc, g: 0xcc, b: 0xcc, a: 0xff };

fn darker() -> PaintedSet {
    PaintedSet { path: BezPath::new(), shade: Shade { percent: -20, by_letter: false } }
}

#[test]
fn every_colour_of_a_gradient_is_shaded_and_no_other_part_of_it_changes() {
    let of = |from, to| {
        FillLook::Gradient(GradientSpec {
            dir: 3,
            angle: 1.5,
            stops: vec![Stop { pos: 0.0, color: from }, Stop { pos: 0.75, color: to }],
            rotate_with_shape: true,
            square_bands: true,
        })
    };
    assert_eq!(darker().shaded(&of(BLUE, WHITE)), of(DARKER, GREY));
}

#[test]
fn the_lines_of_a_hatch_are_shaded_and_the_ground_behind_them_is_not() {
    let hatch = |fore| FillLook::Pattern { number: 5, fore, back: WHITE };
    assert_eq!(darker().shaded(&hatch(BLUE)), hatch(DARKER));
}

#[test]
fn a_plain_colour_keeps_its_transparency_and_a_shape_with_no_fill_has_none() {
    assert_eq!(darker().shaded(&FillLook::Solid(BLUE)), FillLook::Solid(DARKER));
    assert_eq!(darker().shaded(&FillLook::None), FillLook::None);
}
