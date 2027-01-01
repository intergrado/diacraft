//! **The parking and road masters on a US page**: they lay themselves out from their Shape Data, so
//! a US master holds a stall, a radius and a road in feet, and its size, its count of stalls and its words follow.

use serde_json::{Value, json};

use super::{drawing, drop, in_row, number, run, scale, text_of};
use crate::Session;

/// The scale of the US masters of both stencils: an inch on paper to forty feet.
const DENOMINATOR: f64 = 480.0;
/// How far a side may be from the reading, in inches of the drawing.
const NEAR: f64 = 0.01;
/// The list of the widths of a stall.
const WIDTHS: &str = "8 ft;9 ft;10 ft";

/// The masters whose size on a US page follows their data, and that size in inches of the drawing.
const SIZES: [(&str, &str, f64, f64); 14] = [
    ("parking-roads", "parking-stall-1", 167.8289, 213.2549),
    ("parking-roads", "parking-stall-2", 245.4474, 393.6759),
    ("parking-roads", "parking-strip-1", 372.1536, 213.2549),
    ("parking-roads", "parking-strip-2", 457.9488, 393.6759),
    ("parking-roads", "radial-strip-1", 96.0, 192.0),
    ("parking-roads", "radial-strip-2", 96.0, 384.0),
    ("parking-roads", "road-junction-1", 600.0, 840.0),
    ("parking-roads", "road-junction-2", 840.0, 840.0),
    ("parking-roads-classic", "parking-stall-1", 167.8289, 213.2549),
    ("parking-roads-classic", "parking-stall-2", 245.4474, 393.6759),
    ("parking-roads-classic", "parking-strip-1", 428.5433, 213.2549),
    ("parking-roads-classic", "parking-strip-2", 457.9488, 393.6759),
    ("parking-roads-classic", "radial-strip-1", 96.0, 192.0),
    ("parking-roads-classic", "radial-strip-2", 96.0, 384.0),
];

/// The other masters with a US size whose data hold a radius: its length in millimetres on a metric page and in feet on a US one. An island's and a driveway's is the nearest whole foot.
const RADII: [(&str, &[&str], f64, f64); 12] = [
    ("center-island-1", &TWO, 1500.0, 5.0),
    ("center-island-2", &TWO, 1500.0, 5.0),
    ("end-island-1", &TWO, 1500.0, 5.0),
    ("end-island-2", &TWO, 1500.0, 5.0),
    ("wrap-around-island", &TWO, 1500.0, 5.0),
    ("corner-curb-1", &TWO, 5000.0, 15.0),
    ("corner-curb-2", &TWO, 5000.0, 15.0),
    ("corner-curb-3", &["parking-roads"], 5000.0, 15.0),
    ("curb-with-ramp", &TWO, 5000.0, 15.0),
    ("curved-road", &["parking-roads"], 5000.0, 15.0),
    ("intersection", &TWO, 5000.0, 15.0),
    ("driveway-rounded", &["parking-roads-classic"], 600.0, 2.0),
];
/// Both stencils of parking.
const TWO: [&str; 2] = ["parking-roads", "parking-roads-classic"];

/// The master `master` of `stencil` on a page of `units` at the scale of the US masters.
fn dropped(units: &str, stencil: &str, master: &str) -> (Session, u32) {
    let mut s = drawing(units, stencil);
    scale(&mut s, DENOMINATOR);
    let id = drop(&mut s, stencil, &format!("{stencil}.{master}"));
    (s, id)
}

/// What `shapedata.list` says of the row `row` of the shape `id`.
fn field(s: &mut Session, id: u32, row: &str) -> Value {
    let answer = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    answer["fields"].as_array().unwrap().iter().find(|field| field["row"] == row).unwrap_or_else(|| panic!("no row {row}: {answer}")).clone()
}

/// The lengths in the Shape Data of `master`: the row and its inches on a US page.
fn lengths(master: &str) -> Vec<(&'static str, f64)> {
    match master.split_once('-').unwrap().0 {
        "parking" => vec![("SLen", 192.0)],
        "radial" => vec![("SLen", 192.0), ("Radius", 1200.0)],
        _ => vec![("Radius", 180.0), ("RoadWidth", 240.0)],
    }
}

#[test]
fn a_us_master_is_as_large_as_it_was_read() {
    let mut wrong = Vec::new();
    for (stencil, master, wide, high) in SIZES {
        let (mut s, id) = dropped("us", stencil, master);
        let (width, height) = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
        if !((width - wide).abs() < NEAR && (height - high).abs() < NEAR) {
            wrong.push(format!("{stencil}.{master}: {width:.4} by {height:.4} in, read {wide} by {high}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_lengths_in_the_data_are_in_feet_on_a_us_page_and_in_millimetres_on_a_metric_one() {
    let mut wrong = Vec::new();
    for (stencil, master, ..) in SIZES {
        let ((mut us, on_us), (mut metric, on_metric)) = (dropped("us", stencil, master), dropped("metric", stencil, master));
        for (row, inches) in lengths(master) {
            let held = in_row(&us, on_us, "Property", row, "Value");
            let units = (field(&mut us, on_us, row)["unit"].clone(), field(&mut metric, on_metric, row)["unit"].clone());
            if (held - inches).abs() > 1.0e-9 || units != (json!("FT"), json!("MM")) {
                wrong.push(format!("{stencil}.{master}.{row}: {held} in shown in {units:?}, not {inches} in"));
            }
        }
        if master.starts_with("road") {
            continue;
        }
        let list = |s: &mut Session, id| (field(s, id, "SWidth")["format"].clone(), text_of(s, id, "Property", "SWidth"));
        let lists = (list(&mut us, on_us), list(&mut metric, on_metric));
        let want = ((json!(WIDTHS), "8 ft".to_owned()), (json!("2500 mm;2750 mm;3000 mm"), "2500 mm".to_owned()));
        if lists != want {
            wrong.push(format!("{stencil}.{master}.SWidth: {lists:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each width of the list is the width the stall takes, on both pages.
#[test]
fn a_stall_is_as_wide_as_the_width_that_is_chosen() {
    for (units, widths) in
        [("us", [("8 ft", 96.0), ("9 ft", 108.0), ("10 ft", 120.0)]), ("metric", [("2500 mm", 2500.0), ("2750 mm", 2750.0), ("3000 mm", 3000.0)])]
    {
        let (mut s, id) = dropped(units, "parking-roads", "radial-strip-1");
        for (word, long) in widths {
            run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "values": [{"row": "SWidth", "value": word}]}));
            let want = if units == "us" { long } else { long / 25.4 };
            let width = number(&mut s, id, "Width");
            assert!((width - want).abs() < 1.0e-6, "{word}: {width} in");
        }
    }
}

#[test]
fn a_us_strip_holds_three_stalls_and_closes_on_them() {
    let (mut s, strip) = dropped("us", "parking-roads", "parking-strip-1");
    assert_eq!(in_row(&s, strip, "User", "StallCount", "Value"), 3.0);
    run(&mut s, "shape.run_action", json!({"id": strip, "page": 1, "row": "TightlyEnclose"}));
    let lean = 70.0_f64.to_radians();
    let (width, closed) = (number(&mut s, strip, "Width"), 3.0 * 96.0 / lean.sin() + 192.0 * lean.cos());
    assert!((width - closed).abs() < 1.0e-6, "{width} in and not {closed}");
}

/// The words give the sizes of the master and of its stalls in feet and whole inches.
#[test]
fn the_words_under_a_us_parking_master_give_its_sizes_in_feet_and_inches() {
    const STALL: &str = "8'-0\" x 16'-0\"";
    let strip = |size: &str, count: u32| format!("Strip {size}, {count} stalls of {STALL} at 70 deg");
    let mut wrong = Vec::new();
    for (stencil, master, ..) in SIZES.iter().filter(|(_, master, ..)| !master.starts_with("road")) {
        let want = match (*stencil, *master) {
            (_, "parking-stall-1" | "parking-stall-2") => format!("Stall {STALL} at 70 deg"),
            (_, "radial-strip-1" | "radial-strip-2") => format!("Stalls {STALL} on a radius of 100'-0\""),
            ("parking-roads", "parking-strip-1") => strip("31'-0\" x 17'-9\"", 3),
            (_, "parking-strip-1") => strip("35'-9\" x 17'-9\"", 3),
            _ => strip("38'-2\" x 32'-10\"", 3),
        };
        let (s, id) = dropped("us", stencil, master);
        let words = text_of(&s, id, "User", "Text");
        if words != want {
            wrong.push(format!("{stencil}.{master}: {words:?}, not {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A strip that is stretched to 40 ft 5.6 in says 40'-6", and one a hair under a whole foot carries over to it.
#[test]
fn a_length_in_the_words_goes_to_the_nearest_inch() {
    let (mut s, strip) = dropped("us", "parking-roads", "parking-strip-1");
    for (width, words) in [("485.6 in", "Strip 40'-6\" x "), ("479.7 in", "Strip 40'-0\" x "), ("479.4 in", "Strip 39'-11\" x ")] {
        run(&mut s, "sheet.set_cell", json!({"id": strip, "page": 1, "cell": "Width", "formula": width}));
        let said = text_of(&s, strip, "User", "Text");
        assert!(said.starts_with(words), "{width}: {said}");
    }
}

/// The islands, the curbs, the rounded driveway and the curved road have a US size that does not follow their radius, and a person on a US page reads it in feet all the same.
#[test]
fn the_radius_of_an_island_or_a_curb_is_in_whole_feet_on_a_us_page_and_in_millimetres_on_a_metric_one() {
    let (mut wrong, mut read) = (Vec::new(), 0);
    let mut check = |stencil: &str, master: &str, row: &str, millimetres: f64, feet: f64| {
        for (units, unit, inches) in [("us", "FT", feet * 12.0), ("metric", "MM", millimetres / 25.4)] {
            let (mut s, id) = dropped(units, stencil, master);
            let (held, shown) = (in_row(&s, id, "Property", row, "Value"), field(&mut s, id, row)["unit"].clone());
            if (held - inches).abs() > 1.0e-6 || shown != unit {
                wrong.push(format!("{units} {stencil}.{master}.{row}: {held} in shown in {shown}, not {inches} in in {unit}"));
            }
        }
        read += 1;
    };
    for (master, stencils, millimetres, feet) in RADII {
        // The curbs, the curved road and the intersection say 15 ft for 5,000 mm.
        let nearest = if millimetres < 5000.0 { (millimetres / 304.8_f64).round() } else { 15.0 };
        assert_eq!(nearest, feet, "{master}: the feet for {millimetres} mm");
        for stencil in stencils {
            check(stencil, master, "Radius", millimetres, feet);
        }
    }
    check("parking-roads", "curved-road", "RoadWidth", 6100.0, 20.0);
    assert_eq!(read, 22, "the radii of twenty-one masters and the width of one road");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
