//! Shadows, gradients and hatches made in DiaCraft, written natively: a style says what it can for a program that draws it, and DiaCraft's data
//! carries the exact cells.
//!
//! A shadow's attributes are the cells' own (`stylemap`, [`display_of`]), the blur and the size are carried, and an inner shadow is written hidden
//! ([`inner_shadow`]). A hatch ([`HatchKey`]) and a gradient ([`GradientKey`], in
//! [`odf_angle_tenths`]) are definitions of DiaCraft's own in `office:styles`, each made from its name ([`Fx::of_name`]): a save that names one adds
//! it when the file lacks it and takes it out when no style names it after the save, by the machinery line ends use (`markers.rs`). A stipple stays
//! as it was, carried with the marks' colour as its fill.
mod fill;
mod gradient_key;
mod hatch_key;
mod laid;
mod stands;
mod tile_def;

use diacraft_doc::{Cell, FormulaSlot, Owner, SectionKey, ShapeRef, Sheet, Value};
use diacraft_sort::SharedSort as _;

use super::stylemap::{CellVal, Op, Val};
use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::write::styling::shown_looks::ShownGradient;
use crate::write::{elements, splice};
pub(crate) use fill::Fill;
pub(crate) use gradient_key::{GradientKey, lo_scale_of};
pub(crate) use hatch_key::HatchKey;
use laid::Laid;
pub(crate) use stands::Stands;
pub(crate) use tile_def::TileDef;

/// The most stops a gradient has.
pub(crate) const MOST_STOPS: usize = 10;

/// The namespace of LibreOffice's extension, in which its gradient stops and its shadow's blur are written.
pub(crate) const LOEXT_URI: &str = crate::read::values::names::LOEXT_URI;

/// The separator a name uses: a space, as ODF writes it.
const SEP: &str = "_20_";

/// One stop of a gradient: its colour (`0xRRGGBB`) and its place in thousandths of the way along (0 to 1000).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Stop {
    pub rgb: u32,
    pub pos: i16,
}

/// What a name in `office:styles` of DiaCraft's own makes: a gradient, a hatch or a tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Fx {
    Gradient(GradientKey),
    Hatch(HatchKey),
    Tile(TileDef),
}

impl Fx {
    /// The definition a name in `office:styles` is, when it is one of DiaCraft's own.
    pub(crate) fn of_name(name: &str) -> Option<Fx> {
        GradientKey::of_name(name)
            .map(Fx::Gradient)
            .or_else(|| HatchKey::of_name(name).map(Fx::Hatch))
            .or_else(|| TileDef::of_name(name).map(Fx::Tile))
    }

    pub(crate) fn name(&self) -> String {
        match self {
            Fx::Gradient(g) => g.name(),
            Fx::Hatch(h) => h.name(),
            Fx::Tile(t) => t.name(),
        }
    }

    /// The element, as `office:styles` holds it. A tile's needs the XLink prefix, which its writer gives ([`TileDef::element`]): here it is none.
    pub(crate) fn element(&self, draw: &str, svg: &str, declare: &str) -> String {
        match self {
            Fx::Gradient(g) => g.element(draw, svg, declare),
            Fx::Hatch(h) => h.element(draw, declare),
            Fx::Tile(_) => String::new(),
        }
    }
}

fn hex6(rgb: u32) -> String {
    format!("{:06x}", rgb & 0x00ff_ffff)
}

/// The colour of a `#rrggbb` text, in either case; `None` for any other text.
pub(crate) fn rgb_of(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// The lines of a hatch: `draw:style`, the direction of its lines in degrees counterclockwise from the right (`draw:rotation`), and the distance between lines in inches
/// (`render`'s `pattern.rs` draws the same number's lines this far apart, across the lines: in a cell of 6 points).
pub(crate) fn hatch_form(pattern: u8) -> Option<(&'static str, u16, &'static str)> {
    Some(match pattern {
        2 => ("single", 45, "0.058926in"),
        3 => ("double", 0, "0.083333in"),
        4 => ("double", 45, "0.058926in"),
        5 => ("single", 135, "0.058926in"),
        6 => ("single", 0, "0.083333in"),
        7 => ("single", 90, "0.083333in"),
        13 => ("single", 0, "0.041667in"),
        14 => ("single", 90, "0.041667in"),
        15 => ("single", 135, "0.029463in"),
        16 => ("single", 45, "0.029463in"),
        19 => ("single", 0, "0.041667in"),
        20 => ("single", 90, "0.041667in"),
        21 => ("single", 135, "0.029463in"),
        22 => ("single", 45, "0.029463in"),
        23 => ("double", 0, "0.041667in"),
        _ => return None,
    })
}

/// The share of the marks' colour in the flat mixture `render`'s `pattern.rs` paints for a stipple (8 to 12, 17, 18 and 24): "a speckle too fine to see as dots at any zoom the window shows is the
/// same colour from a distance". `None` for any other number.
pub(crate) fn stipple_share(pattern: u8) -> Option<f64> {
    Some(match pattern {
        8 => 0.85,
        9 | 17 | 24 => 0.5,
        10 => 0.35,
        11 => 0.2,
        12 => 0.1,
        18 => 0.6,
        _ => return None,
    })
}

/// The colour of a stipple of `marks` over `ground` and `share` of marks: each channel blended straight and rounded, as `Rgba::lerp` does.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a blended channel is rounded and clamped to 0 to 255")]
pub(crate) fn mixture(ground: u32, marks: u32, share: f64) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = (f64::from((ground >> shift) & 255), f64::from((marks >> shift) & 255));
        ((a + (b - a) * share).round().clamp(0.0, 255.0)) as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The number a cell holds as a constant (no formula of its own, no error, nothing else of its own), finite. **An inherited cell (`F="Inh"`) is the value it shows**: DiaCraft's data says beside the
/// display form that the shape holds no formula.
fn constant(sheet: &Sheet, name: &str) -> Option<f64> {
    plain(sheet.cell(name)?).and_then(Value::number).filter(|n| n.is_finite())
}

fn plain(cell: &Cell) -> Option<&Value> {
    let no_formula = matches!(cell.formula, diacraft_doc::FormulaSlot::Absent | diacraft_doc::FormulaSlot::Inherit);
    (no_formula && cell.extra.is_none() && cell.error.is_none()).then_some(())?;
    cell.value.as_ref()
}

/// The value a cell shows: its constant, or **the value it was worked out to** when it has a formula of its own (`RGB(192,0,0)` is what `shape.gradient` writes, and the place of an organization
/// chart card's edge is a formula of the card's height; the formula rides in DiaCraft's data beside the display form, and is never lost).
fn shown_value(cell: Option<&Cell>) -> Option<&Value> {
    let cell = cell?;
    let shown = !matches!(cell.formula, diacraft_doc::FormulaSlot::NoFormula);
    (shown && cell.extra.is_none() && cell.error.is_none()).then_some(())?;
    cell.value.as_ref()
}

/// The colour a cell holds as `#rrggbb` ([`shown_value`]).
fn constant_colour(cell: Option<&Cell>) -> Option<u32> {
    rgb_of(shown_value(cell)?.text())
}

/// **Where a linear gradient of `FillGradientAngle` `a` is written for a shape's frame `w` by `h`**, so that a program whose bands are square to the angle and run from corner to corner
/// (`draw:style="linear"`) draws DiaCraft's unit box: the angle `a' = atan2(w sin a, h cos a)`, which is `a` itself for a frame of no positive size, and the number `S = |cos a| + |sin a|`
/// of times the places move toward the middle (a place `p` is written at `0.5 + (p - 0.5) / S`). At 0, 90, 180 and 270 degrees `a'` is `a` and `S` is 1.
pub(crate) fn box_layout(a: f64, w: f64, h: f64) -> (f64, f64) {
    let (sin, cos) = a.sin_cos();
    let sized = |v: f64| v.is_finite() && v > 0.0;
    let turned = if sized(w) && sized(h) { (w * sin).atan2(h * cos) } else { a };
    (turned, cos.abs() + sin.abs())
}

/// The stops of the shape's own `FillGradient` rows: `GradientStopColor` and `GradientStopPosition` of each as the drawing shows them ([`shown_value`]), a colour of `#rrggbb` and a place from 0 to 1,
/// in row order. `None` when the shape has no such rows, more than [`MOST_STOPS`] or fewer than two, or a row with a cell that shows no value of that form.
fn stops_of(sheet: &Sheet) -> Option<Vec<(u32, f64)>> {
    let section = sheet.section(&SectionKey::new("FillGradient", None))?;
    if section.del {
        return None;
    }
    let mut list: Vec<(u32, f64)> = Vec::new();
    for row in section.rows.iter() {
        if row.del {
            continue;
        }
        if list.len() >= MOST_STOPS {
            return None;
        }
        let rgb = constant_colour(row.cells.get("GradientStopColor"))?;
        let at = shown_value(row.cells.get("GradientStopPosition"))?.number().filter(|n| n.is_finite() && (0.0..=1.0).contains(n))?;
        list.push((rgb, at));
    }
    (list.len() >= 2).then_some(list)
}

/// The display form of a gradient of the layout `dir`, the angle `angle` in radians and the stops `list`, each a colour and a place from 0 to 1, put in the order of their places (a stable sort).
/// **A linear one is laid out for the frame of a shape that stands as it says** when `placed` gives both, each place moved toward the middle, and the definition is
/// turned as that shape is; `None` for a layout ODF has no form for and for a number of stops the name does not hold.
#[expect(clippy::cast_possible_truncation, reason = "a stop's place is rounded and clamped to -1000 to 2000, inside i16")]
fn gradient_fill(dir: u8, angle: f64, placed: Option<((f64, f64), Stands)>, list: &[(u32, f64)]) -> Option<Fill> {
    let laid = match placed {
        Some((frame, stands)) if dir == 0 => Some(stands.lay(angle, frame)),
        _ => None,
    };
    let angle = laid.map_or(angle, |laid| laid.bands);
    let thousandths = |at: f64, laid: Option<Laid>| laid.map_or(at, |laid| laid.place(at)) * 1000.0;
    // (A gradient that needs a place further out than a name holds keeps its stops where they are.)
    let laid = laid.map(|laid| {
        let fits = list.iter().all(|(_, at)| (-1000.0..=2000.0).contains(&thousandths(*at, Some(laid)).round()));
        if fits { laid } else { laid.unmoved() }
    });
    // (More stops than a gradient has are no gradient, whatever their places.)
    if list.len() > MOST_STOPS {
        return None;
    }
    let mut placed_stops: Vec<Stop> =
        list.iter().map(|(rgb, at)| Stop { rgb: *rgb, pos: thousandths(*at, laid).round().clamp(-1000.0, 2000.0) as i16 }).collect();
    placed_stops.shared_sort_by_key(|s| s.pos);
    gradient_key::two_at_a_place(&mut placed_stops, |s| s.pos);
    let mut stops = [Stop::default(); MOST_STOPS];
    stops.get_mut(..placed_stops.len())?.copy_from_slice(&placed_stops);
    let key = GradientKey { dir, angle: if dir == 0 { odf_angle_tenths(angle) } else { 0 }, n: u8::try_from(placed_stops.len()).ok()?, stops };
    let fill = key.valid().then_some(Fill::Gradient(key))?;
    Some(placed.map_or(fill, |(_, stands)| stands.fill(fill)))
}

/// The display form of the gradient a shape is shown with (`shown`: [`crate::ShownGradient`]), laid out for the frame of `sheet` and turned as the shape `stands`. A gradient of
/// one stop is that colour from end to end.
pub(crate) fn fill_shown(sheet: &Sheet, shown: &ShownGradient, stands: Stands) -> Option<Fill> {
    let mut stops = shown.stops.clone();
    if let [only] = stops[..] {
        stops = vec![(only.0, 0.0), (only.0, 1.0)];
    }
    gradient_fill(shown.dir, shown.angle, Some((frame_of(sheet), stands)), &stops)
}

/// The width and the height of the shape's frame, no number for one the sheet does not say.
fn frame_of(sheet: &Sheet) -> (f64, f64) {
    let size = |name: &str| elements::own::cell_number(sheet, name).unwrap_or(f64::NAN);
    (size("Width"), size("Height"))
}

/// The angle a `FillGradientAngle` of `radians` is as `draw:angle` says it, in tenths of a degree (0 to 3599): 90 degrees less the angle, since DiaCraft's turns clockwise from the right and
/// ODF's counterclockwise from a start at the top (measured).
#[expect(clippy::cast_possible_truncation, reason = "a finite angle in tenths saturates at i64's range, and rem_euclid keeps it 0 to 3599")]
pub(crate) fn odf_angle_tenths(radians: f64) -> u16 {
    let degrees = 90.0 - radians.to_degrees();
    let tenths = (degrees.rem_euclid(360.0) * 10.0).round();
    // A finite number from 0 to 3600; 3600 is 0.
    if tenths.is_finite() { (tenths as i64).rem_euclid(3600) as u16 } else { 0 }
}

/// The fill a shape's own cells say, as a display form: **a gradient** when `FillGradientEnabled` is a constant other than 0 beside a `FillPattern` that is a constant other than 0, with a
/// layout ODF has a form for and its own stops; **a hatch** when `FillPattern` is a constant of a hatch's and the marks and the ground are constant colours. `None` for any other fill: it is
/// written as it always was. **A linear gradient is laid out for the shape's frame** (its `Width` and `Height`), so its name depends on the box's proportions.
pub(crate) fn fill_of(sheet: &Sheet) -> Option<Fill> {
    fill_of_standing(sheet, Stands::UPRIGHT)
}

/// [`fill_of`] for a shape that stands as `stands` says: the definition that the file is to hold for it.
pub(crate) fn fill_of_standing(sheet: &Sheet, stands: Stands) -> Option<Fill> {
    fill_as(sheet, Some(stands))
}

/// [`fill_of`] with a linear gradient's angle and places as the cells give them, whatever the box: two sheets that differ only in size give the same answer, so a change of it is a change of the
/// gradient's cells.
pub(crate) fn fill_of_cells(sheet: &Sheet) -> Option<Fill> {
    fill_as(sheet, None)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "FillGradientDir is checked whole from 0 to 13 and FillPattern whole up to 255, saturating below 0"
)]
fn fill_as(sheet: &Sheet, stands: Option<Stands>) -> Option<Fill> {
    // The pattern the shape has of its own; a shape that has none paints the one its style gives, which `shape.gradient` has made one that paints.
    let pattern = match sheet.cell("FillPattern") {
        None => None,
        Some(_) => Some(constant(sheet, "FillPattern")?),
    };
    if pattern.is_some_and(|p| p == 0.0 || p.fract() != 0.0 || p > 255.0) {
        return None;
    }
    if constant(sheet, "FillGradientEnabled").is_some_and(|e| e != 0.0) {
        let dir = constant(sheet, "FillGradientDir").unwrap_or(0.0);
        if !(0.0..=13.0).contains(&dir) || dir.fract() != 0.0 {
            return None;
        }
        let dir = dir as u8;
        // A cell that is there and is not a constant is the model's own, which the markup cannot say.
        let angle = match sheet.cell("FillGradientAngle") {
            None => std::f64::consts::FRAC_PI_2,
            Some(_) => constant(sheet, "FillGradientAngle")?,
        };
        return gradient_fill(dir, angle, stands.map(|stands| (frame_of(sheet), stands)), &stops_of(sheet)?);
    }
    let pattern = pattern? as u8;
    let marks = constant_colour(sheet.cell("FillForegnd"))?;
    let ground = constant_colour(sheet.cell("FillBkgnd"))?;
    if hatch_form(pattern).is_some() {
        return Some(Fill::Hatch(HatchKey { pattern, rgb: marks }, ground));
    }
    // A stipple is one flat colour, which has the opacity of its marks and ground only while both are opaque.
    let opaque = |name: &str| sheet.cell(name).is_none() || constant(sheet, name) == Some(0.0);
    (opaque("FillForegndTrans") && opaque("FillBkgndTrans")).then_some(())?;
    Some(Fill::Stipple(mixture(ground, marks, stipple_share(pattern)?)))
}

/// The display form of the fill of the shape `shape` of the page `at` is on, whose cells are `sheet`, when the save was given the picture that the shape wears: a tile
/// in the shape's own colors. None for any other fill, and for a shape whose own `FillPattern` says anything but `USE` of a master. `opaque` says that a style above states a
/// transparency, which the style of the shape says over.
pub(crate) fn tile_fill(sheet: &Sheet, at: &ShapeRef, shape: u32, above: bool) -> Option<Fill> {
    let Owner::Page(page) = at.owner else { return None };
    let says_a_use = |cell: &Cell| matches!(&cell.formula, FormulaSlot::Local(f) if splice::styles::tiles::used_name(&f.source).is_some());
    sheet.cell("FillPattern").is_none_or(says_a_use).then_some(())?;
    let tile = splice::styles::tiles::worn_by(page, shape)?;
    Some(Fill::Tile { def: TileDef { hash: tile.hash }, repeat: tile.repeat, width: tile.width, height: tile.height, opacity: tile.opacity, above })
}

/// **Whether the shape's shadow is an inner one**: the value of its own `ShapeShdwType` is 3, whatever formula gives it. ODF has no inner shadow, so a visible `draw:shadow`
/// would draw an outer one at the same offsets: the shadow is written hidden and its cells ride in DiaCraft's data.
pub(crate) fn inner_shadow(sheet: &Sheet) -> bool {
    sheet.cell("ShapeShdwType").and_then(|c| c.value.as_ref()?.number()) == Some(3.0)
}

/// Whether the shape's own `ShdwPattern` shows a shadow: any value that is not 0, a theme's marker among them.
pub(crate) fn shadow_on(sheet: &Sheet) -> bool {
    sheet.cell("ShdwPattern").and_then(|c| c.value.as_ref()).is_some_and(|v| v.number() != Some(0.0))
}

/// The value `ShdwPattern` is written with for a shadow that is hidden in the file whatever the cell says (an inner shadow).
pub(crate) fn hidden_shadow() -> CellVal {
    CellVal { text: "0".to_owned(), number: Some(0.0), unit: None, automatic: false }
}

/// **The blur of a visible shadow, as the file says it**: `loext:shadow-blur`, the one attribute LibreOffice reads for it (measured: 26.8.2.2 reads no `draw:shadow-blur`), under the
/// extension's namespace, which the element that holds it declares. DiaCraft's blur is a Gaussian of a standard deviation one and a half times smaller than the cell, and a blur of
/// *b* in LibreOffice is one of about *b* over two (measured, between 0.45 and 0.58 for a blur of 0.05 to 1 cm), so the file says four thirds of the cell. `None` for a shadow that is not
/// written as visible, and for a blur that is no length from 0 to 1,000 points. **Only a new style says it**: the attribute is no name of the ODF namespaces, and an edit of a style that
/// holds a shadow leaves the blur the file has.
pub(crate) fn shadow_blur_op(sheet: &Sheet, ops: &[Op]) -> Option<Op> {
    let visible = ops.iter().rev().find(|o| o.ns == Ns::Draw && o.local == "shadow").is_some_and(|o| o.val == Val::Text("visible".to_owned()));
    let blur = constant(sheet, "ShapeShdwBlur").filter(|b| *b > 0.0 && *b <= 1000.0 / 72.0)?;
    visible.then_some(Op { prop: super::stylemap::GRAPHIC, ns: Ns::Other, local: "shadow-blur", val: Val::Length(blur * 4.0 / 3.0) })
}

/// What the display forms a style's attributes say do beside the cells written natively (see [`Display`]): read off the attributes written, so that a value a held attribute replaced is
/// not counted. `read`: the shape is one an `.odg` reader made ([`recast_colours`]).
pub(crate) fn display_of(sheet: &Sheet, ops: &[Op], read: bool) -> Display {
    let mut display = Display::default();
    // The last value written to an attribute is the one the file has.
    let last = |local: &str| ops.iter().rev().find(|o| o.ns == Ns::Draw && o.local == local && o.prop == super::stylemap::GRAPHIC).map(|o| &o.val);
    let text = |local: &str| match last(local) {
        Some(Val::Text(t)) => Some(t.as_str()),
        _ => None,
    };
    // A visible shadow reads back with `ShapeShdwType` 1 whatever the model holds.
    if text("shadow") == Some("visible") {
        display.adds.push("ShapeShdwType");
    }
    match text("fill") {
        Some("gradient") if text("fill-gradient-name").is_some_and(|n| GradientKey::of_name(n).is_some()) => {
            // The reader makes a stand-in of the gradient: the layout, the stops, and the solid pattern, and the angle of a linear one.
            display.adds.push("FillGradientDir");
            if text("fill-gradient-name").and_then(GradientKey::of_name).is_some_and(|key| key.dir == 0) {
                display.adds.push("FillGradientAngle");
            }
            display.adds_sections.push("FillGradient");
            display.unjudged.push("FillPattern");
        }
        // A tile of DiaCraft's own: the reader makes no pattern of a bitmap fill (`FillPattern` 0), and the cell, 254 by its `USE` formula, rides in DiaCraft's data.
        Some("bitmap") if text("fill-image-name").is_some_and(|n| TileDef::of_name(n).is_some()) => {
            display.unjudged.push("FillPattern");
        }
        Some("hatch") if text("fill-hatch-name").is_some_and(|n| HatchKey::of_name(n).is_some()) => {
            // The reader makes the solid pattern, and the fill colour is the ground (`draw:fill-color`): the marks' colour is the hatch's.
            display.unjudged.push("FillPattern");
            display.native.push(("FillForegnd", text("fill-color").map(|c| Cell::constant(Value::from_text(c)))));
            // Over its ground the one opacity is the ground's too, whether the style or a parent states it: a ground the model has none of is taken out in DiaCraft's data.
            let shared = text("opacity").is_some() || sheet.links.fill.is_some_and(|parent| parent != 0);
            if text("fill-hatch-solid") == Some("true") && shared && !sheet.cells.contains_key("FillBkgndTrans") {
                display.adds.push("FillBkgndTrans");
            }
        }
        Some("hatch") => foreign_hatch_display(sheet, (text("fill-hatch-solid"), text("fill-color")), &mut display),
        // A stipple is the solid fill of its flat colour: the reader gives the solid pattern and that colour as the fill's, which the model's own cells are carried against.
        Some("solid") => {
            if let (Some(Fill::Stipple(mix)), Some(shown)) = (fill_of(sheet), text("fill-color"))
                && shown == format!("#{}", hex6(mix))
            {
                display.unjudged.push("FillPattern");
                display.native.push(("FillForegnd", Some(Cell::constant(Value::from_text(shown)))));
            }
        }
        _ => {}
    }
    if read {
        recast_colours(sheet, ops, &mut display);
    }
    display
}

/// What a reader gives of another program's hatch that the style names again (`solid` and `ground`: its `draw:fill-hatch-solid` and `draw:fill-color`): the pattern that stands in for it, which is the
/// cell's while the hatch is held, the colour of its lines, which is the hatch's and so the cell's, and the ground of a solid one, both colours in capitals. DiaCraft's data is judged by these: a colour it
/// holds in lower case, as a save makes the colour of a copy, is otherwise taken for stale at the next read.
fn foreign_hatch_display(sheet: &Sheet, (solid, ground): (Option<&str>, Option<&str>), display: &mut Display) {
    let capitals = |text: &str| Some(Cell::constant(Value::from_text(&text.to_ascii_uppercase())));
    if let Some(lines) = sheet.cells.get("FillForegnd").and_then(|cell| cell.value.as_ref()) {
        display.native.push(("FillForegnd", capitals(lines.text())));
    }
    if let Some(pattern) = sheet.cells.get("FillPattern").and_then(|cell| cell.value.clone()) {
        display.native.push(("FillPattern", Some(Cell::constant(pattern))));
    }
    if let Some(ground) = ground.filter(|_| solid == Some("true")) {
        display.native.push(("FillBkgnd", capitals(ground)));
    }
}

/// The constant colours of a shape an `.odg` reader made that the model holds in another form than the file gives back (`#RRGGBB` in capitals): the attribute is written
/// (`native_style`), and the cell is carried against the reader's form, which its fingerprint stands for.
fn recast_colours(sheet: &Sheet, ops: &[Op], display: &mut Display) {
    for (name, ns, local) in
        [("FillForegnd", Ns::Draw, "fill-color"), ("LineColor", Ns::Svg, "stroke-color"), ("ShdwForegnd", Ns::Draw, "shadow-color")]
    {
        let written = ops.iter().rev().find(|o| o.ns == ns && o.local == local && o.prop == super::stylemap::GRAPHIC);
        let (Some(Val::Text(written)), Some(cell)) = (written.map(|o| &o.val), sheet.cells.get(name)) else { continue };
        let held_whole = !matches!(cell.formula, FormulaSlot::Absent) || cell.extra.is_some() || !cell.raw.is_empty();
        if !held_whole && !crate::ext::native::style_reproduced_read(name, cell) && display.native.iter().all(|(n, _)| *n != name) {
            display.native.push((name, Some(Cell::constant(Value::from_text(&written.to_ascii_uppercase())))));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/fx/tests.rs"]
mod tests;
