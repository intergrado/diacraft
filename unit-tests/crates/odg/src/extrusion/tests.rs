use diacraft_doc::{Cell, CellName, Value};

use super::*;

fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    sheet
}

fn value<'a>(e: &'a Extrusion, local: &str) -> Option<&'a str> {
    e.attrs.iter().find(|((_, l), _)| *l == local).map(|(_, v)| v.as_str())
}

#[test]
fn a_plain_decimal_has_no_exponent_no_trailing_zero_and_no_negative_zero() {
    assert_eq!(decimal(18.000_000_000_1, 4), "18");
    assert_eq!(decimal(-0.000_000_1, 4), "0");
    assert_eq!(decimal(-0.5, 6), "-0.5");
    assert_eq!(decimal(1.732_050_807_568_877, 6), "1.732051");
    assert_eq!(decimal(f64::NAN, 4), "0");
    assert_eq!(decimal(MOST, 4), "1000000");
}

/// A word of a few characters may be a number of 309 digits: it is counted in its short form, so that a value of many of them costs about what it is long.
#[test]
fn a_number_far_past_any_drawing_is_counted_in_a_few_characters() {
    for word in ["1e308", "-1e308", "1e308%", "9e99"] {
        let counted = canonical(&format!("{word} ").repeat(1_000));
        assert!(counted.len() <= 8_000, "{word}: {} bytes for 1,000 words", counted.len());
    }
    assert!(canonical(&format!("1{}cm", "0".repeat(300))).len() <= 30, "a length of 301 digits");
    assert!(decimal(f64::MIN, 6).len() <= 24);
    // The numbers of a drawing are counted as they were.
    assert_eq!(canonical("(50000 0 1000000.5) 45% 2cm"), "50000 0 1000000.5 45% 2000hmm");
    assert_eq!(decimal(999_999_999_999_999.0, 2), "999999999999999");
}

/// The viewpoint of a perspective stands where DiaCraft's eye does, 6.25 in of paper over the tangent of half the field, for a shape of any size; in a drawing ten times its paper it is ten times
/// as many lengths of the drawing.
#[test]
fn the_viewpoint_of_a_perspective_is_at_the_distance_of_the_eye() {
    let written = |width: &str| {
        let cells = [("RotationType", "2"), ("Perspective", "1.0471975511965976"), ("BevelDepthSize", "0.1"), ("Width", width), ("Height", "1")];
        value(&Extrusion::of(&sheet(&cells), None).unwrap(), "extrusion-viewpoint").map(str::to_owned)
    };
    for width in ["1", "6", "0"] {
        assert_eq!(written(width).as_deref(), Some("(0in 0in 10.825318in)"), "{width} in wide");
    }
    let _scales = crate::paper::InForce::new(None, crate::paper::Scale::of(1.0, 10.0));
    assert_eq!(written("1").as_deref(), Some("(0in 0in 108.253175in)"));
}

/// The x and y of a viewpoint the file holds stay; any other form of text is left for the provisional ones.
#[test]
fn a_viewpoint_keeps_the_x_and_y_of_the_file() {
    assert_eq!(viewpoint(2.0, None), "(0in 0in 2in)");
    assert_eq!(viewpoint(2.0, Some("(1cm -2cm 25cm)")), "(1cm -2cm 2in)");
    for odd in ["1cm -2cm 25cm", "(1cm 2cm)", "(1cm 2cm 3cm 4cm)", ""] {
        assert_eq!(viewpoint(2.0, Some(odd)), "(0in 0in 2in)", "{odd:?}");
    }
}

/// No bevel and no turn make none; a lighting angle that says its unit is degrees holds radians.
#[test]
fn the_switches_make_the_extrusion_and_the_lighting_angle_reads_its_unit() {
    assert_eq!(Extrusion::of(&sheet(&[("BevelDepthSize", "1"), ("BevelTopType", "0")]), None), None);
    for switch in SWITCHES {
        assert!(Extrusion::of(&sheet(&[(switch, "1"), ("BevelDepthSize", "1")]), None).is_some(), "{switch}");
    }
    let mut turned = sheet(&[("BevelTopType", "1"), ("BevelTopHeight", "0.1"), ("BevelLightingType", "1")]);
    turned
        .cells
        .insert(CellName::new("BevelLightingAngle"), Cell::constant(Value::from_text(&std::f64::consts::FRAC_PI_2.to_string())).with_unit("DEG"));
    let radians = Extrusion::of(&turned, None).unwrap();
    let degrees =
        Extrusion::of(&sheet(&[("BevelTopType", "1"), ("BevelTopHeight", "0.1"), ("BevelLightingType", "1"), ("BevelLightingAngle", "90")]), None)
            .unwrap();
    assert_eq!(value(&radians, "extrusion-first-light-direction"), value(&degrees, "extrusion-first-light-direction"));
    assert_eq!(value(&degrees, "extrusion-first-light-direction"), Some("(0.5 -0.5 0.707107)"));
}

/// A solid of no thickness that is not turned is the face alone: it makes no extrusion. A depth, the height of a bevel that is on, or an angle of a turn that is on makes one.
#[test]
fn a_flat_solid_makes_no_extrusion() {
    let of = |cells: &[(&str, &str)]| Extrusion::of(&sheet(cells), None);
    for flat in [
        &[("RotationType", "7"), ("BevelMaterialType", "15"), ("BevelLightingType", "27")][..],
        &[("RotationType", "2"), ("Perspective", "1"), ("Width", "1")],
        &[("RotationType", "3"), ("RotationXAngle", "0"), ("RotationYAngle", "0.0000001")],
        &[("RotationType", "1"), ("RotationZAngle", "1")],
        &[("BevelTopType", "1"), ("BevelTopWidth", "0.1"), ("RotationXAngle", "1")],
        &[("BevelTopType", "1"), ("BevelTopHeight", "-1"), ("BevelBottomHeight", "1")],
    ] {
        assert_eq!(of(flat), None, "{flat:?}");
    }
    for solid in [
        &[("RotationType", "7"), ("BevelDepthSize", "0.05")][..],
        &[("RotationType", "1"), ("RotationYAngle", "-0.5")],
        &[("BevelBottomType", "1"), ("BevelBottomHeight", "0.05")],
    ] {
        assert!(of(solid).is_some(), "{solid:?}");
    }
}

/// Every attribute an extrusion makes is one a write takes out first, and every fingerprinted attribute but the style's colour is one of them.
#[test]
fn the_names_a_write_takes_out_cover_what_it_puts() {
    let made: Vec<Name> = made_names().collect();
    let all = sheet(&[
        ("RotationType", "2"),
        ("RotationXAngle", "1"),
        ("Perspective", "1"),
        ("Width", "1"),
        ("BevelLightingType", "13"),
        ("BevelMaterialType", "4"),
    ]);
    for (name, _) in Extrusion::of(&all, None).unwrap().attrs {
        assert!(made.contains(&name), "{}", name.1);
    }
    for (cell, names) in JUDGED {
        assert!(CELLS.contains(&cell), "{cell}");
        for name in names {
            assert!(made.contains(name) || name.1 == SECONDARY, "{}", name.1);
        }
    }
}

/// The editor writes onto an element of the file only what the ownership table owns: every attribute an extrusion says is on it.
#[test]
fn the_ownership_table_owns_every_attribute_an_extrusion_writes() {
    let perspective = sheet(&[("RotationType", "2"), ("Perspective", "1"), ("BevelDepthSize", "1")]);
    let origin = Extrusion::of(&perspective, None).unwrap().origin.map(|_| (Ns::Draw, "extrusion-origin"));
    assert!(origin.is_some());
    for (ns, local) in made_names().chain(origin) {
        let prefix = if ns == Ns::Dr3d { "dr3d" } else { "draw" };
        assert!(crate::write::elements::own::owns(&format!("{prefix}:{local}")).is_some(), "{prefix}:{local}");
    }
}

/// The digest of the light is of the angle its cell means: 0.5 is radians with or without the unit, and degrees with no unit only above a whole turn.
#[test]
fn the_digest_of_the_light_reads_its_angle_by_the_degree_rule() {
    let lit = |angle: &str, unit: Option<&str>| {
        let mut lit = sheet(&[("BevelTopType", "1"), ("BevelTopHeight", "0.1"), ("BevelLightingType", "1")]);
        let cell = Cell::constant(Value::from_text(angle));
        let cell = match unit {
            Some(unit) => cell.with_unit(unit),
            None => cell,
        };
        lit.cells.insert(CellName::new("BevelLightingAngle"), cell);
        lit
    };
    let direction = |sheet: &Sheet| value(&Extrusion::of(sheet, None).unwrap(), "extrusion-first-light-direction").map(str::to_owned);
    assert_eq!(cells_digest(Part::Light, &lit("0.5", None)), cells_digest(Part::Light, &lit("0.5", Some("DEG"))), "0.5 is radians either way");
    assert_eq!(direction(&lit("0.5", None)), direction(&lit("0.5", Some("DEG"))));
    let thirty = 30_f64.to_radians().to_string();
    assert_eq!(cells_digest(Part::Light, &lit("30", None)), cells_digest(Part::Light, &lit(&thirty, Some("DEG"))), "30 old degrees said two ways");
    assert_eq!(direction(&lit("30", None)), direction(&lit(&thirty, Some("DEG"))));
    let forty = 40_f64.to_radians().to_string();
    assert_eq!(cells_digest(Part::Light, &lit("400", None)), cells_digest(Part::Light, &lit(&forty, Some("DEG"))), "400 old degrees are 40");
    let six = 6_f64.to_radians().to_string();
    assert_eq!(cells_digest(Part::Light, &lit("6", None)), cells_digest(Part::Light, &lit(&six, Some("DEG"))), "6 with no unit is 6 degrees");
    let five = 5_f64.to_radians().to_string();
    assert_eq!(cells_digest(Part::Light, &lit("5", None)), cells_digest(Part::Light, &lit(&five, Some("DEG"))), "5 with no unit is 5 degrees");
    let half_turn = 5.5_f64.to_degrees().to_string();
    assert_eq!(cells_digest(Part::Light, &lit("5.5", None)), cells_digest(Part::Light, &lit("5.5", Some("DEG"))), "5.5 with no unit is radians");
    assert_eq!(cells_digest(Part::Light, &lit("5.5", None)), cells_digest(Part::Light, &lit(&half_turn, None)), "5.5 radians is 315.13 old degrees");
}
