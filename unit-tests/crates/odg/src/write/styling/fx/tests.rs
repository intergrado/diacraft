use super::*;
use crate::write::styling::fx::gradient_key::GRADIENT_PREFIX;
use crate::write::styling::fx::hatch_key::HATCH_PREFIX;

pub(super) fn gradient(dir: u8, angle: u16, stops: &[(u32, i16)]) -> GradientKey {
    let mut list = [Stop::default(); MOST_STOPS];
    for (slot, (rgb, pos)) in list.iter_mut().zip(stops) {
        *slot = Stop { rgb: *rgb, pos: *pos };
    }
    GradientKey { dir, angle, n: stops.len() as u8, stops: list }
}

/// The names of the keys this module makes are read back as the keys, and every name that is not the canonical one of a key is no key.
#[test]
fn a_name_is_made_from_the_key_and_the_key_from_the_name() {
    let keys = [
        gradient(0, 0, &[(0xff0000, 0), (0x0000ff, 1000)]),
        gradient(0, 900, &[(0xff0000, 0), (0x00ff00, 250), (0x0000ff, 1000)]),
        gradient(3, 0, &[(0x102030, 0), (0xffffff, 1000)]),
        gradient(12, 0, &[(0x000000, 0), (0x000001, 333), (0x0a0b0c, 334), (0xffffff, 1000)]),
        // (The most stops, two at each place: no more may stand at one.)
        gradient(0, 3599, &std::array::from_fn::<_, MOST_STOPS, _>(|at| (0xabcdef, i16::try_from(at / 2 * 100).unwrap_or(0)))),
    ];
    for key in keys {
        let name = key.name();
        assert_eq!(GradientKey::of_name(&name), Some(key), "{name}");
        assert_eq!(Fx::of_name(&name), Some(Fx::Gradient(key)));
    }
    assert_eq!(gradient(0, 900, &[(0xff0000, 0), (0x0000ff, 1000)]).name(), "DiaCraft_20_gradient_20_0_20_900_20_ff0000p0_20_0000ffp1000");
    for bad in [
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p0",
        "DiaCraft_20_gradient_20_00_20_900_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_FF0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p00_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p1000_20_0000ffp0",
        "DiaCraft_20_gradient_20_14_20_0_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_3_20_900_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_3600_20_ff0000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_900_20_ff0000p0_20_0000ffp2001",
        "DiaCraft_20_gradient_20_0_20_900_20_ff000p0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_",
        "gradient",
        "",
    ] {
        assert_eq!(GradientKey::of_name(bad), None, "{bad:?}");
    }
    // More stops than a gradient has.
    let long = format!("{GRADIENT_PREFIX}0{SEP}0{}", (0..11).map(|i| format!("{SEP}000000p{}", i * 10)).collect::<String>());
    assert_eq!(GradientKey::of_name(&long), None);
}

/// Between the quarter turns a linear gradient of a shape that is no rectangle has places below 0 and above 1, down to -1 and up to 2; a layout with a centre has none.
#[test]
fn a_linear_gradient_has_places_beyond_its_ends_and_a_layout_with_a_centre_none() {
    let key = gradient(0, 716, &[(0xff0000, -171), (0x0000ff, 1171)]);
    let name = key.name();
    assert_eq!(name, "DiaCraft_20_gradient_20_0_20_716_20_ff0000p-171_20_0000ffp1171");
    assert_eq!(GradientKey::of_name(&name), Some(key));
    let element = key.element("draw", "svg", "");
    assert!(element.contains("svg:offset=\"-0.171\"") && element.contains("svg:offset=\"1.171\""), "{element}");
    let widest = gradient(0, 0, &[(0, -1000), (1, 2000)]);
    assert_eq!(GradientKey::of_name(&widest.name()), Some(widest));
    assert!(widest.element("draw", "svg", "").contains("svg:offset=\"-1\""), "a whole number below 0");
    for bad in [
        "DiaCraft_20_gradient_20_0_20_0_20_ff0000p-0_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_0_20_ff0000p+5_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_0_20_ff0000p-05_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_0_20_ff0000p-1001_20_0000ffp1000",
        "DiaCraft_20_gradient_20_0_20_0_20_ff0000p0_20_0000ffp2001",
        "DiaCraft_20_gradient_20_3_20_0_20_ff0000p-1_20_0000ffp1000",
        "DiaCraft_20_gradient_20_3_20_0_20_ff0000p0_20_0000ffp1001",
    ] {
        assert_eq!(GradientKey::of_name(bad), None, "{bad:?}");
    }
}

/// A name of a file may be as long as the file: a part that is no colour, no number or no place is refused by its length, before any digit of it is read.
#[test]
fn a_name_as_long_as_a_file_is_refused_and_not_read_to_its_end() {
    let long = "0".repeat(2_000_000);
    for name in [
        format!("{GRADIENT_PREFIX}0{SEP}0{SEP}{long}p0{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}0{SEP}0{SEP}ff0000p{long}{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}{long}{SEP}0{SEP}ff0000p0{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}0{SEP}{long}{SEP}ff0000p0{SEP}00ff00p1000"),
        format!("{GRADIENT_PREFIX}0{SEP}0{}", format!("{SEP}00ff00p1").repeat(200_000)),
        format!("{HATCH_PREFIX}4{SEP}{long}"),
        format!("{HATCH_PREFIX}{long}{SEP}202020"),
    ] {
        assert_eq!(Fx::of_name(&name), None, "{}", &name[..40]);
    }
}

#[test]
fn a_hatch_name_says_the_number_and_the_colour_and_no_other_name_is_a_hatch() {
    let key = HatchKey { pattern: 4, rgb: 0x202020 };
    assert_eq!(key.name(), "DiaCraft_20_hatch_20_4_20_202020");
    assert_eq!(HatchKey::of_name(&key.name()), Some(key));
    for pattern in 0..=255u8 {
        let key = HatchKey { pattern, rgb: 0xabcdef };
        assert_eq!(HatchKey::of_name(&key.name()).is_some(), hatch_form(pattern).is_some(), "{pattern}");
    }
    for bad in [
        "DiaCraft_20_hatch_20_4_20_20202",
        "DiaCraft_20_hatch_20_04_20_202020",
        "DiaCraft_20_hatch_20_8_20_202020",
        "DiaCraft_20_hatch_20_4_20_ABCDEF",
        "DiaCraft_20_hatch_20_4",
    ] {
        assert_eq!(HatchKey::of_name(bad), None, "{bad}");
    }
}

/// The angle is 90 degrees less DiaCraft's (measured: LibreOffice turns it counterclockwise from a start at the top), in tenths of a degree, and never 3600 or more.
#[test]
fn the_angle_of_the_file_is_ninety_degrees_less_the_angle_of_the_cell() {
    use std::f64::consts::{FRAC_PI_2, PI};
    for (radians, tenths) in [
        (0.0, 900),
        (FRAC_PI_2, 0),
        (PI, 2700),
        (3.0 * FRAC_PI_2, 1800),
        (-FRAC_PI_2, 1800),
        (1.0_f64.to_radians(), 890),
        (91.0_f64.to_radians(), 3590),
        (2.0 * PI, 900),
    ] {
        assert_eq!(odf_angle_tenths(radians), tenths, "{radians}");
    }
    assert_eq!(odf_angle_tenths(f64::NAN), 0);
    assert_eq!(odf_angle_tenths(f64::INFINITY), 0);
    assert!(odf_angle_tenths(1e300) < 3600);
}

/// A stipple is drawn as one flat mixture (`render`'s `pattern.rs`), so the file says that colour: the marks' share of each channel, rounded as `Rgba::lerp` rounds.
#[test]
fn a_stipple_is_the_flat_mixture_of_its_two_colours() {
    assert_eq!(mixture(0xffffff, 0x000000, 0.5), 0x808080);
    assert_eq!(mixture(0xfff0c0, 0xa02010, 0.5), 0xd0 << 16 | 0x88 << 8 | 0x68);
    assert_eq!(mixture(0x102030, 0xa0b0c0, 0.0), 0x102030);
    assert_eq!(mixture(0x102030, 0xa0b0c0, 1.0), 0xa0b0c0);
    for (pattern, share) in [(8, 0.85), (9, 0.5), (10, 0.35), (11, 0.2), (12, 0.1), (17, 0.5), (18, 0.6), (24, 0.5)] {
        assert_eq!(stipple_share(pattern), Some(share), "{pattern}");
    }
    for pattern in (0..=255u8).filter(|p| ![8, 9, 10, 11, 12, 17, 18, 24].contains(p)) {
        assert_eq!(stipple_share(pattern), None, "{pattern}");
    }
    // The lines of a hatch and the stipples are the 23 patterns from 2 to 24 between them.
    for pattern in 2..=24u8 {
        assert!(hatch_form(pattern).is_some() != stipple_share(pattern).is_some(), "{pattern}");
    }
}

/// Another program's hatch, named again: a reader gives the pattern that stands in for it, the colour of its lines and, for a solid one, the ground of `draw:fill-color`, both colours in capitals. A colour
/// held in lower case, as a save makes the colour of a copy, is carried against that, or the next read takes DiaCraft's data for stale.
#[test]
fn another_programs_hatch_is_read_again_with_the_pattern_and_both_colours() {
    let mut sheet = Sheet::default();
    for (name, value) in [("FillForegnd", "#3465a4"), ("FillBkgnd", "#FFFF00")] {
        sheet.cells.insert(diacraft_doc::CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    let pattern = Cell::constant(Value::from_number(2.0).unwrap());
    sheet.cells.insert(diacraft_doc::CellName::new("FillPattern"), pattern.clone());
    let op = |local: &'static str, value: &str| Op {
        prop: crate::write::styling::stylemap::GRAPHIC,
        ns: Ns::Draw,
        local,
        val: Val::Text(value.to_owned()),
    };
    let ops = [op("fill", "hatch"), op("fill-hatch-name", "Lines"), op("fill-hatch-solid", "true"), op("fill-color", "#ffff00")];
    let colour = |value| Some(Cell::constant(Value::from_text(value)));
    let lines_and_pattern = [("FillForegnd", colour("#3465A4")), ("FillPattern", Some(pattern))];
    assert_eq!(display_of(&sheet, &ops, true).native, [&lines_and_pattern[..], &[("FillBkgnd", colour("#FFFF00"))]].concat());
    // A hatch with no ground is drawn over nothing: nothing is said of the ground's colour.
    assert_eq!(display_of(&sheet, &ops[..2], true).native, lines_and_pattern);
}
