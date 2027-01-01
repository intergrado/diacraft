//! The dimensions that measure themselves: Dimensioning - Engineering's 26 masters and Dimensioning - Architectural's own eleven.
//!
//! [`draw`] gives each its figure ([`dim_figures`]) and the `User` rows whose field is its text, worked out from the shape's own cells in
//! drawing units, so a move of an end or a resize works the text out again in the same edit and the label follows the drawing scale. The Units,
//! Precision and Units Display rows and the default of the page ([`page_default`]) say how the text is written
//! (S-R7).

use diacraft_doc::{Cell, Value};

use super::build::{Figure, formula};
use super::dim_figures;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{E, Facts, Path, UserValue, Z, f, h, mm, own_inches, w};
use crate::stencil::hooks::dims::form::Form;
use crate::stencil::hooks::dims::page_default;
use crate::stencil::{MasterSpec, Units};

pub(super) use crate::stencil::hooks::dims::{FEET_DECIMAL_INCHES, UNITS};

/// A dimension's one field: the length it measures.
pub(super) const LENGTH: [FieldText; 1] = [FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false }];
/// A radius: the mark R and a space before the length.
pub(super) const RADIUS: [FieldText; 1] = [FieldText { formula: "\"R \"&User.LengthText", shown: "", char_row: 0, line_after: false }];

/// A diameter: its sign row, then the length.
pub(super) const DIAMETER: [FieldText; 2] = [
    FieldText { formula: "Prop.DiamSym", shown: "", char_row: 0, line_after: false },
    FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false },
];

/// An angle: its degrees.
pub(super) const ANGLE: [FieldText; 1] = [FieldText { formula: "User.AngleText", shown: "", char_row: 0, line_after: false }];

/// A Room measure: its label row on the first line, its width by its height on the second.
pub(super) const ROOM: [FieldText; 2] = [
    FieldText { formula: "Prop.Shp_text", shown: "Room :", char_row: 0, line_after: true },
    FieldText { formula: "User.WidthText&\" X \"&User.HeightText", shown: "", char_row: 0, line_after: false },
];

/// The index of the page's drawing unit in the list of [`UNITS`] (a foot page's is [`FEET_DECIMAL_INCHES`]), -1 for a unit the list lacks: the formula reads the mark the page's
/// `DrawingScale` prints in its own unit (`1 mm.`, `1 ft.`).
const DRAWING_UNIT: &str = "IFERROR(LOOKUP(MID(FORMAT(ThePage!DrawingScale,\"0 u\"),FIND(\" \",FORMAT(ThePage!DrawingScale,\"0 u\"))+1,16),\
\"_;_;_;in.;_;mi.;mm.;cm.;m.;km.;ft.\"),-1)";

/// Dimensioning - Architectural's Room measure, whose unit is not the page default's at once.
const ARCHITECTURAL_ROOM: &str = "dimensioning-architectural.room-measure";

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Measure {
    /// The distance between its ends along the page's x axis.
    Horizontal,
    /// Along the page's y axis.
    Vertical,
    /// Along its line.
    Along,
    /// From its begin, the center, to its handle, and twice that for a diameter.
    Curve { twice: bool },
    /// The angle between its line and its handle's leg.
    Angle,
    /// A box's width and height (Room measure).
    Room,
    /// Nothing (Centerline, Special characters).
    None,
}

fn measure_of(id: &str) -> Measure {
    let short = id.split('.').nth(1).unwrap_or("");
    match short {
        "room-measure" => Measure::Room,
        "centerline" | "special-characters" => Measure::None,
        _ if short.starts_with("angle") => Measure::Angle,
        "radius" | "radius-outside" | "arc-radius" => Measure::Curve { twice: false },
        "diameter" | "diameter-outside" => Measure::Curve { twice: true },
        _ if short.starts_with("horizontal") || short.starts_with("ordinate-horizontal") || short == "ordinate-multi-horizontal" => {
            Measure::Horizontal
        }
        _ if short.starts_with("vertical") || short.starts_with("ordinate-vertical") || short == "ordinate-multi-vertical" => Measure::Vertical,
        _ => Measure::Along,
    }
}

/// The text of the length `l` (a number of inches with no unit, a formula) in the unit `User.Unit`, at the picture of the Precision row, with the unit's mark where Units Display shows it.
pub(super) fn length_text(l: &str, picture: &str) -> String {
    let n = format!("ABS({l})");
    let feet_decimal = format!("INT({n}/12)&IF(User.ShowUnit,\"ft \",\" \")&FORMAT({n}-INT({n}/12)*12,{picture})&IF(User.ShowUnit,\"in\",\"\")");
    let factor = "IF(User.Unit=2,1/12,IF(User.Unit=3,1,IF(User.Unit=4,1/12,IF(User.Unit=5,1/63360,IF(User.Unit=6,25.4,IF(User.Unit=7,2.54,\
IF(User.Unit=8,0.0254,IF(User.Unit=9,0.0000254,1))))))))";
    let mark = "INDEX(User.Unit,\"_;_;';in.;ft;mi.;mm.;cm.;m.;km.\")";
    let plain = format!("FORMAT({n}*{factor},{picture})&IF(User.ShowUnit,{mark},\"\")");
    format!("IF(User.Unit=1,{},IF(User.Unit={FEET_DECIMAL_INCHES},{feet_decimal},{plain}))", feet_and_inches(&n))
}

/// The same for the place `l` of a point that an ordinate measures, less than 0 to the left of the begin or below it: with its sign before it. What rounding leaves of no way at all has none.
pub(super) fn signed_length_text(l: &str, picture: &str) -> String {
    format!("IF({l}<-0.000001,\"-\",\"\")&{}", length_text(l, picture))
}

/// The length `n` in feet and inches: to the nearest sixteenth of an inch, with the fraction in its lowest terms, and without the feet under a foot.
fn feet_and_inches(n: &str) -> String {
    const FRACTIONS: &str = "1/16;1/8;3/16;1/4;5/16;3/8;7/16;1/2;9/16;5/8;11/16;3/4;13/16;7/8;15/16";
    let sixteenths = format!("ROUND({n}*16,0)");
    let (over, inches) = (format!("MODULUS({sixteenths},16)"), format!("INT(MODULUS({sixteenths},192)/16)"));
    let fraction = format!("INDEX({over}-1,\"{FRACTIONS}\")");
    let feet = format!("IF({sixteenths}<192,\"\",INT({sixteenths}/192)&\"'-\")");
    // A length under an inch is its fraction alone.
    format!("{feet}&IF({over}=0,{inches},IF({sixteenths}<16,\"\",{inches}&\" \")&{fraction})&\"\"\"\"")
}

/// The unit that a dimension takes from its page: the page default's, or without one the page's drawing unit, and inches where the list has none for it.
///
/// Dimensioning - Architectural's Room measure waits until its own Set As Page Default or Revert To Page Default, and shows the page's drawing unit until then, and millimetres on a page in feet
/// (`2400.00mm.` at 1:48).
fn page_unit(id: &str, default: &str) -> String {
    const DRAWN: &str = "IF(User.DrawingUnit<0,3,User.DrawingUnit)";
    let page = format!("IF({default}>0,{default},{DRAWN})");
    if id != ARCHITECTURAL_ROOM {
        return page;
    }
    format!("IF(User.{},{page},IF(User.DrawingUnit={FEET_DECIMAL_INCHES},6,{DRAWN}))", page_default::TAKES_PAGE)
}

/// The `User` rows of a dimension.
fn user_rows(spec: &MasterSpec, units: Units, fig: &mut Figure) {
    let measure = measure_of(spec.id);
    if measure == Measure::None {
        return;
    }
    let [precision, unit, display] = page_default::formulas(spec.id, units);
    let mut row = |name: &'static str, text: String| fig.pen.user(name, UserValue::Number(f(text)));
    row("DrawingUnit", DRAWING_UNIT.to_owned());
    row("UnitIndex", format!("LOOKUP(Prop.Units,\"{}\")", UNITS.replace('"', "\"\"")));
    if spec.id == ARCHITECTURAL_ROOM {
        row(page_default::TAKES_PAGE, "0".to_owned());
    }
    row("PageUnit", page_unit(spec.id, &unit));
    row("Unit", "IF(User.UnitIndex>0,User.UnitIndex,User.PageUnit)".to_owned());
    row("ShowUnit", "IF(STRSAME(Prop.UnitsDisplay,\"Show Units\"),1,0)".to_owned());
    // An ordinate says on which side of its begin a point is, and any other how long it is.
    let is_ordinate = spec.id.contains(".ordinate-");
    let along = |axis: &str| format!("{}(End{axis}-Begin{axis})/(1 in)", if is_ordinate { "" } else { "ABS" });
    match measure {
        Measure::Horizontal => row("Length", along("X")),
        Measure::Vertical => row("Length", along("Y")),
        Measure::Curve { twice } => row("Length", format!("{}{}/(1 in)", if twice { "2*" } else { "" }, dim_figures::CURVE)),
        Measure::Along => row("Length", "Width/(1 in)".to_owned()),
        Measure::Angle => {
            row("AngleValue", "ABS(ANG360(ATAN2(Controls.Row_1.Y-Height*0.5,Controls.Row_1))*180/PI())".to_owned());
            row("AngleText", "FORMAT(User.AngleValue,Prop.Precision)&\"°\"".to_owned());
        }
        Measure::Room => {
            row("WidthLength", "Width/(1 in)".to_owned());
            row("HeightLength", "Height/(1 in)".to_owned());
            row("WidthText", length_text("User.WidthLength", "Prop.Precision"));
            row("HeightText", length_text("User.HeightLength", "Prop.Precision"));
        }
        Measure::None => {}
    }
    if !matches!(measure, Measure::Angle | Measure::Room) {
        let text = if is_ordinate { signed_length_text } else { length_text };
        row("LengthText", text("User.Length", "Prop.Precision"));
    }
    // The page default is what the Shape Data rows say until a person chooses. A Room measure always shows its unit.
    fig.props.push(("Precision", string(&if measure == Measure::Angle { page_default::angle_precision() } else { precision })));
    if !matches!(measure, Measure::Angle | Measure::Room) {
        fig.props.push(("UnitsDisplay", string(&display)));
    }
}

/// A text cell with the formula `text`.
fn string(text: &str) -> Cell {
    formula(text).with_unit("STR")
}

/// Draws a dimension (M18 of each master): the figure of its kind ([`dim_figures`]) and its text; and gives it the rows that measure it.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, units: Units, fig: &mut Figure) {
    user_rows(spec, units, fig);
    // The US engineering Room measure shows feet and inches on a page in feet (its Precision & Units card reads feet-inch units and Show Units).
    if spec.id == "dimensioning-engineering.room-measure" && units == Units::Us {
        let feet = format!("IF(User.DrawingUnit={FEET_DECIMAL_INCHES},\"Feet-Inch (1'-0\"\")\",\"Use Drawing Page's Units\")");
        fig.props.push(("Units", string(&feet)));
    }
    // The US diameters have a space after their sign.
    if units == Units::Us && matches!(measure_of(spec.id), Measure::Curve { twice: true }) {
        fig.props.push(("DiamSym", Cell::constant(Value::from_text("Ø ")).with_unit("STR")));
    }
    let short = spec.id.split('.').nth(1).unwrap_or("");
    let form = Form::of(spec.id, units);
    if facts.one_d() {
        fig.places = form.handles(short, facts);
        for (at, (x, y)) in fig.places.iter().enumerate() {
            fig.pen.handle_at(at, own_inches(*x), own_inches(*y));
        }
    }
    match measure_of(spec.id) {
        Measure::Room => {
            fig.pen.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open());
        }
        Measure::None if short == "centerline" => {
            // The handles stand 10 mm down and left and up and right of the centre (M8), or half an inch on a US page (S-R13), as fixed lengths.
            let out = mm(form.pick(10.0, 12.7));
            fig.pen.handle_at(0, f(format!("-{out}")), f(format!("-{out}")));
            fig.pen.handle_at(1, f(out.clone()), f(out));
            // Two crossing centre lines between the handles (M18).
            fig.pen.path(Path::from(f("Controls.Row_1"), h(0.0)).line(f("Controls.Row_2"), h(0.0)).open());
            fig.pen.path(Path::from(w(0.0), f("Controls.Row_1.Y")).line(w(0.0), f("Controls.Row_2.Y")).open());
        }
        Measure::None => {}
        _ => dim_figures::draw(short, form, fig),
    }
    let _ = (Z, E::N(0.0));
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_drawing_aids/dims/tests.rs"]
pub(crate) mod tests;
