//! What an EMF+ gradient brush draws by its boundary, its colours and its optional data, and what a picture says it left out.

use std::sync::Arc;

use diacraft_metafile::{BoundaryPaint, Detail, Paint, parse};

use crate::build::*;
use crate::inspect::*;

const EDGE: [u8; 4] = [0, 0, 255, 255];
const MIDDLE: [u8; 4] = [255, 0, 0, 255];
const RECTANGLE: [[f32; 2]; 4] = [[20.0, 10.0], [60.0, 10.0], [60.0, 30.0], [20.0, 30.0]];
/// The surrounding colours of V48: red, green, blue and white.
const CORNERS: [u32; 4] = [0xFFFF_0000, 0xFF00_FF00, 0xFF00_00FF, 0xFFFF_FFFF];

/// The data of a path gradient, red in the middle, with `surround` on the points of `boundary`, with `flags` and the data they name.
fn gradient_of(surround: &[u32], boundary: &[[f32; 2]], flags: u32, optional: &[u8]) -> Vec<u8> {
    let count = |n: usize| u32::try_from(n).unwrap();
    let mut d = u32s(&[0xDBC0_1002, 3, flags, 0, argb(255, 0, 0, 255)]);
    d.extend(f32s(&[40.0, 20.0]));
    d.extend(u32s(&[count(surround.len())]));
    d.extend(u32s(surround));
    d.extend(u32s(&[count(boundary.len())]));
    d.extend(boundary.iter().flat_map(|q| f32s(q)));
    d.extend_from_slice(optional);
    d
}

/// The data of a path gradient of (20, 10) to (60, 30), red in the middle and blue at the edge, with `flags` and the data they name.
fn path_gradient(flags: u32, optional: &[u8]) -> Vec<u8> {
    gradient_of(&[argb(0, 0, 255, 255)], &RECTANGLE, flags, optional)
}

/// The data of a linear gradient across the same rectangle, red to blue.
fn linear_gradient(flags: u32, optional: &[u8]) -> Vec<u8> {
    let mut d = u32s(&[0xDBC0_1002, 4, flags, 0]);
    d.extend(f32s(&[20.0, 10.0, 40.0, 20.0]));
    d.extend(u32s(&[argb(255, 0, 0, 255), argb(0, 0, 255, 255), 0, 0]));
    d.extend_from_slice(optional);
    d
}

/// A count, the positions, then the factors of a blend.
fn blend(positions: &[f32], factors: &[f32]) -> Vec<u8> {
    [u32s(&[u32::try_from(positions.len()).unwrap()]), f32s(positions), f32s(factors)].concat()
}

fn focus_scales(across: f32, down: f32) -> Vec<u8> {
    [u32s(&[2]), f32s(&[across, down])].concat()
}

/// Object 1: the brush of `data`.
fn brush(data: &[u8]) -> Vec<u8> {
    p(0x4008, 0x0101, data)
}

fn fill() -> Vec<u8> {
    plus_fill_with(1, [20.0, 10.0, 40.0, 20.0])
}

/// A line stroked with a pen whose brush is `data`: the path is object 2, the pen object 3.
fn stroke_with(data: &[u8]) -> Vec<u8> {
    let mut line = u32s(&[0xDBC0_1002, 2, 0]);
    line.extend(f32s(&[20.0, 10.0, 60.0, 30.0]));
    line.extend([0, 1]);
    let mut pen = u32s(&[0xDBC0_1002, 0, 0, 0]);
    pen.extend(f32s(&[1.0]));
    pen.extend_from_slice(data);
    [p(0x4008, 0x0302, &line), p(0x4008, 0x0203, &pen), p(0x4015, 0x0002, &u32s(&[3]))].concat()
}

fn stops_of(records: &[Vec<u8>]) -> Vec<(f64, [u8; 4])> {
    let pic = parse(&emf(&[hp(), c(records)])).unwrap();
    let r = radials(&pic);
    assert_eq!(r.len(), 1, "{:?}", pic.report);
    r[0].stops.to_vec()
}

#[test]
fn the_preset_colours_of_a_path_gradient_run_from_the_middle_to_the_edge() {
    // Positions run from the edge (0) to the middle (1): blue at the edge, green a quarter of the way in, red in the middle.
    let mut preset = [u32s(&[3]), f32s(&[0.0, 0.25, 1.0])].concat();
    preset.extend(u32s(&[argb(0, 0, 255, 255), argb(0, 255, 0, 255), argb(255, 0, 0, 255)]));
    let stops = stops_of(&[brush(&path_gradient(0x4, &preset)), fill()]);
    assert_eq!(stops, [(0.0, MIDDLE), (0.75, [0, 255, 0, 255]), (1.0, EDGE)]);
}

#[test]
fn the_blend_factors_of_a_path_gradient_are_the_share_of_the_middle_colour() {
    // No middle colour at the edge; all of it from a quarter of the way in.
    let stops = stops_of(&[brush(&path_gradient(0x8, &blend(&[0.0, 0.25, 1.0], &[0.0, 1.0, 1.0]))), fill()]);
    assert_eq!(stops, [(0.0, MIDDLE), (0.75, MIDDLE), (1.0, EDGE)]);
}

/// The one gradient by a boundary of a picture that fills the rectangle with the brush of `data`.
fn boundary_of(data: &[u8]) -> Arc<BoundaryPaint> {
    boundary(&parse(&emf(&[hp(), c(&[brush(data), fill()])])).unwrap())
}

fn assert_colours(paint: &BoundaryPaint, wanted: &[([f64; 2], [u8; 4])], what: &str) {
    for (at, color) in wanted {
        let got = paint.colour_at(*at);
        assert!(got.iter().zip(color).all(|(a, b)| a.abs_diff(*b) <= 1), "{what}: {got:?} at {at:?}, not {color:?}");
    }
}

/// Each corner has the colour of its number, and between two the colour runs evenly along the edge.
#[test]
fn each_point_of_a_boundary_has_the_colour_of_its_number_and_an_edge_the_mixture_of_its_two() {
    let paint = boundary_of(&gradient_of(&CORNERS, &RECTANGLE, 0, &[]));
    let wanted = [
        ([20.0, 10.0], RED),
        ([60.0, 10.0], GREEN),
        ([60.0, 30.0], BLUE),
        ([20.0, 30.0], [255; 4]),
        ([40.0, 10.0], [128, 128, 0, 255]),
        ([60.0, 20.0], [0, 128, 128, 255]),
        ([50.0, 10.0], [64, 191, 0, 255]),
        ([40.0, 20.0], MIDDLE),
        // Half way from the centre to the green corner, half of each.
        ([50.0, 15.0], [128, 128, 0, 255]),
    ];
    assert_colours(&paint, &wanted, "four colours");
    // Past the boundary its colour holds.
    assert_colours(&paint, &[([80.0, 0.0], GREEN), ([0.0, 0.0], RED)], "outside");
}

/// The second half: the last colour given holds for the points after it. One colour is the colour of the whole boundary.
#[test]
fn the_last_colour_of_a_boundary_holds_for_the_points_after_it() {
    let two = boundary_of(&gradient_of(&CORNERS[..2], &RECTANGLE, 0, &[]));
    assert_colours(&two, &[([20.0, 10.0], RED), ([60.0, 10.0], GREEN), ([60.0, 30.0], GREEN), ([20.0, 30.0], GREEN), ([40.0, 30.0], GREEN)], "two");
    let one = boundary_of(&path_gradient(0, &[]));
    let corners = RECTANGLE.map(|p| (p.map(f64::from), EDGE));
    assert_colours(&one, &corners, "one");
    // The corner is as far out as the middle of a side: the rings of one colour are rectangles, and no ellipse.
    assert_colours(&one, &[([50.0, 20.0], [128, 0, 128, 255]), ([50.0, 15.0], [128, 0, 128, 255]), ([58.0, 11.0], [26, 0, 230, 255])], "one");
}

#[test]
fn the_colours_of_a_boundary_go_with_the_transforms() {
    // The world transform doubles and moves by (-30, -10): the rectangle is drawn from (10, 10) to (90, 50).
    let world = p(0x402A, 0, &f32s(&[2.0, 0.0, 0.0, 2.0, -30.0, -10.0]));
    let pic = parse(&emf(&[hp(), c(&[world, brush(&gradient_of(&CORNERS, &RECTANGLE, 0, &[])), fill()])])).unwrap();
    let wanted = [([10.0, 10.0], RED), ([90.0, 10.0], GREEN), ([90.0, 50.0], BLUE), ([50.0, 30.0], MIDDLE), ([50.0, 10.0], [128, 128, 0, 255])];
    assert_colours(&boundary(&pic), &wanted, "doubled");
}

/// Each rectangle of a fill is an item of its own, so what two of them cover is filled, and every cap on items holds for them.
#[test]
fn the_rectangles_of_a_fill_by_a_boundary_are_items_of_their_own() {
    let two = p(0x400A, 0, &[u32s(&[1, 2]), f32s(&[20.0, 10.0, 30.0, 20.0, 40.0, 10.0, 20.0, 20.0])].concat());
    let pic = parse(&emf(&[hp(), c(&[brush(&path_gradient(0, &[])), two.clone()])])).unwrap();
    let paints = boundaries(&pic);
    assert_eq!((paints.len(), pic.items.len()), (2, 2), "{:?}", pic.items);
    assert!(Arc::ptr_eq(&paints[0].boundary, &paints[1].boundary));
    let boxes: Vec<[f64; 4]> = inks(&pic).iter().map(|i| i.bbox).collect();
    assert_eq!(boxes, [[20.0, 10.0, 50.0, 30.0], [40.0, 10.0, 60.0, 30.0]]);
    // Another gradient fills them together, as a colour does.
    let pic = parse(&emf(&[hp(), c(&[brush(&linear_gradient(0, &[])), two])])).unwrap();
    assert_eq!(pic.items.len(), 1, "{:?}", pic.items);
}

/// The focus scales make a copy of the boundary about the centre that is all of the centre's colour, and the way out begins at its edge.
#[test]
fn focus_scales_fill_a_smaller_copy_of_the_boundary_with_the_colour_of_the_middle() {
    let half = boundary_of(&path_gradient(0x40, &focus_scales(0.5, 0.5)));
    let wanted = [
        ([40.0, 20.0], MIDDLE),
        ([49.9, 20.0], MIDDLE),
        ([49.9, 24.9], MIDDLE),
        ([55.0, 20.0], [128, 0, 128, 255]),
        ([40.0, 27.5], [128, 0, 128, 255]),
        ([60.0, 20.0], EDGE),
        ([60.0, 30.0], EDGE),
    ];
    assert_colours(&half, &wanted, "half");
    // Half across and nothing down: the copy is a line, from (30, 20) to (50, 20), as the ridge of a roof is.
    let ridge = boundary_of(&path_gradient(0x40, &focus_scales(0.5, 0.0)));
    let wanted = [
        ([30.0, 20.0], MIDDLE),
        ([40.0, 20.0], MIDDLE),
        ([50.0, 20.0], MIDDLE),
        ([31.0, 15.0], [128, 0, 128, 255]),
        ([49.0, 25.0], [128, 0, 128, 255]),
        ([55.0, 20.0], [128, 0, 128, 255]),
        ([40.0, 10.0], EDGE),
        ([60.0, 12.0], EDGE),
    ];
    assert_colours(&ridge, &wanted, "a ridge");
}

/// The places run from the boundary (0) to the middle (1), in a gradient by its boundary too. The preset colours hold whatever the colours of the
/// points are; the blend factors mix them with the middle's.
#[test]
fn preset_colours_and_blend_factors_run_from_a_boundary_to_its_middle() {
    let mut preset = [u32s(&[3]), f32s(&[0.0, 0.25, 1.0])].concat();
    preset.extend(u32s(&[argb(0, 0, 255, 255), argb(0, 255, 0, 255), argb(255, 0, 0, 255)]));
    let paint = boundary_of(&gradient_of(&CORNERS, &RECTANGLE, 0x4, &preset));
    let wanted = [([20.0, 10.0], BLUE), ([60.0, 10.0], BLUE), ([55.0, 20.0], GREEN), ([40.0, 12.5], GREEN), ([40.0, 20.0], RED)];
    assert_colours(&paint, &wanted, "preset colours");
    let factors = blend(&[0.0, 0.25, 1.0], &[0.0, 1.0, 1.0]);
    let paint = boundary_of(&gradient_of(&CORNERS, &RECTANGLE, 0x8, &factors));
    let wanted = [([60.0, 10.0], GREEN), ([60.0, 30.0], BLUE), ([55.0, 27.5], RED), ([57.5, 28.75], [128, 0, 128, 255]), ([40.0, 20.0], RED)];
    assert_colours(&paint, &wanted, "blend factors");
}

/// An ellipse in the rectangle as four curves, a path of 13 points.
fn round_path() -> Vec<u8> {
    let k = 0.552_284_8_f32;
    let on = |x: f32, y: f32| [40.0 + 20.0 * x, 20.0 + 10.0 * y];
    let points = [
        on(1.0, 0.0),
        on(1.0, k),
        on(k, 1.0),
        on(0.0, 1.0),
        on(-k, 1.0),
        on(-1.0, k),
        on(-1.0, 0.0),
        on(-1.0, -k),
        on(-k, -1.0),
        on(0.0, -1.0),
        on(k, -1.0),
        on(1.0, -k),
        on(1.0, 0.0),
    ];
    let mut d = u32s(&[0xDBC0_1002, 13, 0]);
    d.extend(points.iter().flat_map(|q| f32s(q)));
    d.extend([0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 0x83, 0, 0, 0]);
    d
}

/// The data of a path gradient whose boundary is [`round_path`].
fn round_gradient(surround: &[u32], flags: u32, optional: &[u8]) -> Vec<u8> {
    let path = round_path();
    let mut d = u32s(&[0xDBC0_1002, 3, flags | 0x1, 0, argb(255, 0, 0, 255)]);
    d.extend(f32s(&[40.0, 20.0]));
    d.extend(u32s(&[u32::try_from(surround.len()).unwrap()]));
    d.extend(u32s(surround));
    d.extend(u32s(&[u32::try_from(path.len()).unwrap()]));
    d.extend(path);
    d.extend_from_slice(optional);
    d
}

#[test]
fn an_ellipse_of_one_colour_is_a_radial_gradient() {
    let pic = parse(&emf(&[hp(), c(&[brush(&round_gradient(&[argb(0, 0, 255, 255)], 0, &[])), fill()])])).unwrap();
    let paints: Vec<&Paint> = pic
        .items
        .iter()
        .filter_map(|i| if let diacraft_metafile::Drawn::Path(p) = &i.drawn { p.fill.as_ref() } else { None })
        .map(|f| &f.paint)
        .collect();
    let [Paint::Radial(r)] = paints.as_slice() else { panic!("{paints:?}") };
    assert_eq!((r.center, r.basis), ([40.0, 20.0], [20.0, 0.0, 0.0, 10.0]));
    assert_eq!(r.stops.to_vec(), [(0.0, MIDDLE), (1.0, EDGE)]);
    // With a colour for each end of its curves, or with focus scales, an ellipse is not that.
    let ends = [CORNERS[0], 0, 0, CORNERS[1], 0, 0, CORNERS[2], 0, 0, CORNERS[3], 0, 0, CORNERS[0]];
    let paint = boundary_of(&round_gradient(&ends, 0, &[]));
    let wanted = [([60.0, 20.0], RED), ([40.0, 30.0], GREEN), ([20.0, 20.0], BLUE), ([40.0, 10.0], [255; 4]), ([40.0, 20.0], MIDDLE)];
    assert_colours(&paint, &wanted, "a colour at each end");
    let middle_of_a_curve = paint.colour_at([40.0 + 20.0 * 0.5_f64.sqrt(), 20.0 + 10.0 * 0.5_f64.sqrt()]);
    assert!(middle_of_a_curve[0].abs_diff(128) <= 4 && middle_of_a_curve[1].abs_diff(128) <= 4, "half red, half green: {middle_of_a_curve:?}");
    let paint = boundary_of(&round_gradient(&[argb(0, 0, 255, 255)], 0x40, &focus_scales(0.5, 0.5)));
    assert_colours(&paint, &[([49.8, 20.0], MIDDLE), ([55.0, 20.0], [128, 0, 128, 255]), ([60.0, 20.0], EDGE)], "focus scales");
}

/// Places of colours that are out of order or outside 0 to 1, as every painter then takes them.
#[test]
fn the_places_of_the_colours_of_a_gradient_never_fall_and_stay_from_0_to_1() {
    let colors = u32s(&[argb(0, 0, 255, 255), argb(0, 255, 0, 255), argb(255, 0, 0, 255), argb(9, 9, 9, 255)]);
    let places_of = |places: [f32; 4]| {
        let preset = [u32s(&[4]), f32s(&places), colors.clone()].concat();
        let pic = parse(&emf(&[hp(), c(&[brush(&linear_gradient(0x4, &preset)), fill()])])).unwrap();
        let stops = pic.items.iter().find_map(|i| match &i.drawn {
            diacraft_metafile::Drawn::Path(p) => match &p.fill.as_ref()?.paint {
                Paint::Linear(l) => Some(l.stops.to_vec()),
                _ => None,
            },
            _ => None,
        });
        stops.unwrap_or_else(|| panic!("a linear gradient: {:?}", pic.report))
    };
    let in_order = [BLUE, GREEN, RED, [9, 9, 9, 255]];
    for (places, wanted) in [
        ([0.0, 0.7, 0.3, 1.4], [0.0, 0.7, 0.7, 1.0]),
        ([-0.5, f32::NAN, 0.5, f32::NEG_INFINITY], [0.0, 0.0, 0.5, 0.5]),
        ([0.0, 0.25, 0.7, 1.0], [0.0, 0.25, 0.7, 1.0]),
    ] {
        let got = places_of(places);
        let wanted: Vec<(f64, [u8; 4])> = wanted.iter().map(|p: &f32| f64::from(*p)).zip(in_order).collect();
        assert_eq!(got, wanted, "{places:?}");
    }
}

#[test]
fn what_a_gradient_is_drawn_without_is_told_once_for_a_picture() {
    let vertical = linear_gradient(0x10, &blend(&[0.0, 1.0], &[0.0, 1.0]));
    // 300 points round the rectangle: more than a boundary keeps.
    let around: Vec<[f32; 2]> = (0..300_u16).map(|i| on_the_rectangle(f32::from(i) / 300.0)).collect();
    let many = gradient_of(&[argb(0, 0, 255, 255)], &around, 0, &[]);
    let unread = path_gradient(0x40, &focus_scales(1.5, 0.5));
    let cases = [
        ("a boundary of too many points, two fills", vec![brush(&many), fill(), fill()]),
        ("focus scales that are none, a pen", vec![stroke_with(&unread)]),
        ("vertical factors, a fill", vec![brush(&vertical), fill()]),
        ("both, a fill each and a pen", vec![brush(&many), fill(), brush(&vertical), fill(), stroke_with(&unread)]),
    ];
    for (what, records) in cases {
        let pic = parse(&emf(&[hp(), c(&records)])).unwrap();
        assert!(!pic.items.is_empty(), "{what}: {:?}", pic.report);
        assert_eq!(pic.report.count(Detail::RecordSkipped), 1, "{what}: {:?}", pic.report);
    }
    // Focus scales are drawn, so nothing is said of them.
    let pic = parse(&emf(&[hp(), c(&[brush(&path_gradient(0x40, &focus_scales(0.5, 0.5))), fill()])])).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report);
}

/// The point `share` of the way round the rectangle.
fn on_the_rectangle(share: f32) -> [f32; 2] {
    match share * 120.0 {
        d if d < 40.0 => [20.0 + d, 10.0],
        d if d < 60.0 => [60.0, 10.0 + (d - 40.0)],
        d if d < 100.0 => [60.0 - (d - 60.0), 30.0],
        d => [20.0, 30.0 - (d - 100.0)],
    }
}

#[test]
fn a_gradient_that_nothing_is_drawn_with_is_not_told() {
    let vertical = linear_gradient(0x10, &blend(&[0.0, 1.0], &[0.0, 1.0]));
    let solid = p(0x400A, 0x8000, &[u32s(&[argb(0, 0, 0, 255), 1]), f32s(&[0.0, 0.0, 10.0, 10.0])].concat());
    let pic = parse(&emf(&[hp(), c(&[brush(&vertical), solid])])).unwrap();
    assert!(pic.report.is_empty(), "{:?}", pic.report);
}
