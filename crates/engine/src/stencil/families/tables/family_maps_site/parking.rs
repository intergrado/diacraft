//! **Parking and Roads in feet**: the stalls, the strips and the road junctions lay themselves out from their
//! Shape Data, which the tables hold in millimetres. A US master holds a stall of 8 by 16 ft, a list of widths in feet and roads of 20 ft in their place, and says its sizes in
//! feet and inches. Its size follows by the formulas it has on a metric page.
//!
//! The islands, the curbs, the rounded driveway and the curved road have a size of their own on a US page, which no field moves. Their radius is in whole feet there: 15 ft for the curbs, the
//! curved road and the intersection, and the foot nearest to the metric length for the islands and the driveway.

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use crate::stencil::Units;
use crate::stencil::build::put_shape_cell;

/// The stencils whose masters these are.
pub(super) const STENCILS: [&str; 2] = ["parking-roads", "parking-roads-classic"];
/// The width a stall has at first, one of the list's.
const WIDTH: &str = "8 ft";
/// The list of the widths of a stall.
const WIDTHS: &str = "8 ft;9 ft;10 ft";
/// The width of a stall as a length: the one chosen in the list, and the first for a word the list does not hold.
const WIDTH_CHOSEN: &str = "IF(LOOKUP(Prop.SWidth,\"8 ft;9 ft;10 ft\")=1,9 ft,IF(LOOKUP(Prop.SWidth,\"8 ft;9 ft;10 ft\")=2,10 ft,8 ft))";
/// The length of a stall.
const LENGTH: (&str, &str) = ("SLen", "16 ft");
/// The radius of the curve that a radial strip stands on.
const CURVE: (&str, &str) = ("Radius", "100 ft");
/// The radius of the corners of a junction.
const CORNER: (&str, &str) = ("Radius", "15 ft");
/// The radius of the corners of an island: 1500 mm on a metric page.
const ISLAND: (&str, &str) = ("Radius", "5 ft");
/// The radius of the rounded driveway: 600 mm on a metric page.
const DRIVEWAY: (&str, &str) = ("Radius", "2 ft");
/// The radius of a curb, an intersection and a curved road: 5000 mm on a metric page.
const CURB: (&str, &str) = ("Radius", "15 ft");
/// The width of a road at a junction and of a curved one.
const ROAD: (&str, &str) = ("RoadWidth", "20 ft");

/// Gives a master of parking with a US size its lengths in feet, and one that is laid out from them the words that say them; every other master, and each on a metric page, stays as it is.
pub(super) fn in_feet(id: &str, units: Units, shape: &mut Shape) {
    let Some((stencil, name)) = id.split_once('.') else { return };
    if units != Units::Us || !STENCILS.contains(&stencil) {
        return;
    }
    let angle = "\" at \"&FORMAT(DEG(User.A),\"0\")&\" deg\"";
    let stall = format!("{}&\" x \"&{}", feet_and_inches("User.W"), feet_and_inches("User.L"));
    let (lengths, words): (&[(&str, &str)], String) = match name {
        "parking-stall-1" | "parking-stall-2" => (&[LENGTH], format!("\"Stall \"&{stall}&{angle}")),
        "parking-strip-1" | "parking-strip-2" => {
            let size = format!("{}&\" x \"&{}", feet_and_inches("Width"), feet_and_inches("Height"));
            (&[LENGTH], format!("\"Strip \"&{size}&\", \"&User.StallCount&\" stalls of \"&{stall}&{angle}"))
        }
        "radial-strip-1" | "radial-strip-2" => {
            (&[LENGTH, CURVE], format!("\"Stalls \"&{stall}&\" on a radius of \"&{}", feet_and_inches("Prop.Radius")))
        }
        "road-junction-1" | "road-junction-2" => (&[CORNER, ROAD], String::new()),
        "center-island-1" | "center-island-2" | "end-island-1" | "end-island-2" | "wrap-around-island" => (&[ISLAND], String::new()),
        "driveway-rounded" => (&[DRIVEWAY], String::new()),
        "corner-curb-1" | "corner-curb-2" | "corner-curb-3" | "curb-with-ramp" | "intersection" => (&[CURB], String::new()),
        "curved-road" => (&[CURB, ROAD], String::new()),
        _ => return,
    };
    for (row, length) in lengths {
        put_shape_cell(shape, &in_row("Property", row, "Value"), Cell::with_formula(length, None).with_unit("FT"));
    }
    if words.is_empty() {
        return;
    }
    put_shape_cell(shape, &in_row("Property", "SWidth", "Format"), Cell::constant(Value::from_text(WIDTHS)));
    put_shape_cell(shape, &in_row("Property", "SWidth", "Value"), Cell::constant(Value::from_text(WIDTH)).with_unit("STR"));
    put_shape_cell(shape, &in_row("User", "W", "Value"), Cell::with_formula(WIDTH_CHOSEN, None));
    put_shape_cell(shape, &in_row("User", "Text", "Value"), Cell::with_formula(&words, None));
}

fn in_row(section: &str, row: &str, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::name(row), cell)
}

/// The length `length`, a formula, as words to the nearest inch: `17'-9"`.
fn feet_and_inches(length: &str) -> String {
    let inches = format!("ROUND({length}/1 in,0)");
    format!("INT({inches}/12)&\"'-\"&MODULUS({inches},12)&\"\"\"\"")
}
