//! The text block of a mirrored shape is mirrored whole: the block lies in the shape's frame where it would lie with no flip at all, the mirror of the shape
//! and of its group carries that box to the other side, and the letters are turned back inside the box (`draw::text_block_place` and the renderer's text).
//! The expected corners are worked out here by those words, not by the code under test.

use diacraft_engine::Session;
use diacraft_engine::draw::{text_block_place, text_view};
use diacraft_render::{Rendered, View};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::support::odg_build::{Dir, open_bytes_in};
use crate::{check_session, run};

/// The shape and its block, in inches. The block's own size and its pin on the shape are off the shape's middle.
const WIDE: f64 = 4.0;
const HIGH: f64 = 2.0;
const PIN: P = (5.0, 5.0);
const BLOCK_WIDE: f64 = 1.6;
const BLOCK_HIGH: f64 = 0.8;
const BLOCK_PIN: P = (3.0, 0.5);
/// The group's frame: its size and its pin on the page, and where the shape's pin is in it.
const GROUP: P = (8.0, 6.0);
const GROUP_PIN: P = (6.0, 5.0);
const IN_GROUP: P = (3.0, 2.0);

// ---- an icon with its label below ------------------------------------------------------------------------------------------------

const PX_PER_INCH: f64 = 100.0;

#[derive(Clone, Copy, Debug)]
struct Case {
    id: u32,
    /// The shape's own `FlipX` and `FlipY`.
    flip: (bool, bool),
    /// The group's `FlipX` and `FlipY`, `None` for a shape in no group.
    group: Option<(bool, bool)>,
    /// The shape's `Angle` and `TxtAngle`, in degrees.
    angle: f64,
    turn: f64,
    /// `TxtLocPinX` and `TxtLocPinY` as shares of the block.
    local: P,
}

type P = (f64, f64);

fn mirrored(flip: (bool, bool), group: Option<(bool, bool)>) -> (bool, bool) {
    let group = group.unwrap_or((false, false));
    (flip.0 != group.0, flip.1 != group.1)
}

/// Whether the old reading of the pins and the rule give other places: a mirrored axis on which the block's own pin is not at its middle.
fn off_the_middle(case: &Case) -> bool {
    let (x, y) = mirrored(case.flip, case.group);
    (x && case.local.0 != 0.5) || (y && case.local.1 != 0.5)
}

fn rotate((x, y): P, degrees: f64) -> P {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

fn add(a: P, b: P) -> P {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

/// The point, or the direction, mirrored across the axes that `flip` says, about (0, 0).
fn flipped((x, y): P, flip: (bool, bool)) -> P {
    (if flip.0 { -x } else { x }, if flip.1 { -y } else { y })
}

/// The four corners of the block on the page by the rule, in the order of the block's own frame.
fn corners(case: &Case) -> [P; 4] {
    let local = (case.local.0 * BLOCK_WIDE, case.local.1 * BLOCK_HIGH);
    // With no flip: the block's middle in the shape's frame.
    let middle = add(BLOCK_PIN, rotate(sub((BLOCK_WIDE / 2.0, BLOCK_HIGH / 2.0), local), case.turn));
    let loc = (WIDE / 2.0, HIGH / 2.0);
    let pin = if case.group.is_some() { IN_GROUP } else { PIN };
    // A direction, and a point, from the shape's frame to the page: the shape's mirror, its turn and pin, then the group's mirror about its own pin.
    let group = case.group.unwrap_or((false, false));
    let direction = |d: P| flipped(rotate(flipped(d, case.flip), case.angle), group);
    let point = |p: P| {
        let on_parent = add(pin, rotate(flipped(sub(p, loc), case.flip), case.angle));
        if case.group.is_none() {
            return on_parent;
        }
        add(GROUP_PIN, flipped(sub(on_parent, (GROUP.0 / 2.0, GROUP.1 / 2.0)), group))
    };
    let centre = point(middle);
    // The letters are turned back inside the box: each mirrored axis of the block is read the other way.
    let (x, y) = mirrored(case.flip, case.group);
    let along = direction(rotate((if x { -1.0 } else { 1.0 }, 0.0), case.turn));
    let up = direction(rotate((0.0, if y { -1.0 } else { 1.0 }), case.turn));
    let at = |u: f64, v: f64| add(centre, add((along.0 * u, along.1 * u), (up.0 * v, up.1 * v)));
    let (w, h) = (BLOCK_WIDE / 2.0, BLOCK_HIGH / 2.0);
    [at(-w, -h), at(w, -h), at(w, h), at(-w, h)]
}

fn cell(name: &str, value: f64) -> String {
    format!(r#"<Cell N="{name}" V="{value}"/>"#)
}

fn flag(set: bool) -> f64 {
    f64::from(u8::from(set))
}

/// The frame cells of a shape `w` by `h` with its pin at `pin`, its local pin at its middle, turned `degrees` and flipped by `flip`.
fn frame(pin: P, (w, h): P, degrees: f64, flip: (bool, bool)) -> String {
    [
        ("PinX", pin.0),
        ("PinY", pin.1),
        ("Width", w),
        ("Height", h),
        ("LocPinX", w / 2.0),
        ("LocPinY", h / 2.0),
        ("Angle", degrees.to_radians()),
        ("FlipX", flag(flip.0)),
        ("FlipY", flag(flip.1)),
    ]
    .iter()
    .map(|(name, value)| cell(name, *value))
    .collect()
}

fn block_cells(case: &Case) -> String {
    [
        ("TxtPinX", BLOCK_PIN.0),
        ("TxtPinY", BLOCK_PIN.1),
        ("TxtWidth", BLOCK_WIDE),
        ("TxtHeight", BLOCK_HIGH),
        ("TxtLocPinX", case.local.0 * BLOCK_WIDE),
        ("TxtLocPinY", case.local.1 * BLOCK_HIGH),
        ("TxtAngle", case.turn.to_radians()),
    ]
    .iter()
    .map(|(name, value)| cell(name, *value))
    .collect()
}

fn shape_xml(case: &Case) -> String {
    let pin = if case.group.is_some() { IN_GROUP } else { PIN };
    let inner = format!("{}{}<Text>T</Text>", frame(pin, (WIDE, HIGH), case.angle, case.flip), block_cells(case));
    let shape = shape_with(case.id, r#" Type="Shape""#, &inner);
    match case.group {
        None => shape,
        Some(flip) => {
            let inner = format!("{}<Shapes>{shape}</Shapes>", frame(GROUP_PIN, GROUP, 0.0, flip));
            shape_with(case.id + 10_000, r#" Type="Group""#, &inner)
        }
    }
}

fn cases() -> Vec<Case> {
    let flips = [(false, false), (true, false), (false, true), (true, true)];
    let groups = [None, Some((false, false)), Some((true, false)), Some((false, true)), Some((true, true))];
    let mut cases = Vec::new();
    for flip in flips {
        for group in groups {
            for angle in [0.0, 40.0] {
                for turn in [0.0, 30.0] {
                    for x in [0.0, 0.5, 1.0] {
                        for y in [0.0, 0.5, 1.0] {
                            let id = u32::try_from(cases.len() + 1).unwrap();
                            cases.push(Case { id, flip, group, angle, turn, local: (x, y) });
                        }
                    }
                }
            }
        }
    }
    cases
}

fn open(shapes: &str) -> (Session, Dir) {
    let dir = Dir::new();
    let page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="11"/>"#).shapes(shapes);
    let s = open_bytes_in(&dir, "in.vsdx", &VsdxBuilder::new().page(page).build());
    (s, dir)
}

fn near(a: [P; 4], b: [P; 4]) -> bool {
    a.iter().zip(&b).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6)
}

/// The corners of the block of the renderer's text, carried to the page, in the order of the block's own frame.
fn rendered_corners(renderer: &mut diacraft_render::Renderer, s: &Session, id: u32) -> [P; 4] {
    let text = renderer.shape_text(doc(s), 1, id).unwrap();
    let (w, h) = text.size;
    [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(|p| {
        let q = text.to_paper * kurbo::Point::new(p.0, p.1);
        (q.x, q.y)
    })
}

#[test]
fn the_block_of_a_flipped_shape_is_the_box_of_no_flip_mirrored_with_the_shape_and_its_group() {
    let cases = cases();
    let shapes: String = cases.iter().map(shape_xml).collect();
    let (s, _dir) = open(&shapes);
    let mut renderer = crate::support::untimed::renderer();
    let mut wrong = Vec::new();
    for case in &cases {
        let want = corners(case);
        let engine = text_block_place(doc(&s), 1, case.id).unwrap().corners;
        let drawn = rendered_corners(&mut renderer, &s, case.id);
        for (reader, got) in [("engine", engine), ("renderer", drawn)] {
            if !near(got, want) {
                wrong.push((reader, *case, got, want));
            }
        }
    }
    let outside = wrong.iter().filter(|(_, case, ..)| !off_the_middle(case)).count();
    let failing: std::collections::BTreeSet<(&str, u32)> = wrong.iter().map(|(reader, case, ..)| (*reader, case.id)).collect();
    let expected = cases.iter().filter(|case| off_the_middle(case)).count();
    assert!(
        wrong.is_empty(),
        "{} rows wrong ({} with a mirrored axis and an off-centre pin on it, {} others) of {} cases; {expected} cases have such a pin; first: {:?}",
        failing.len(),
        failing.len() - outside,
        outside,
        cases.len(),
        wrong.iter().take(3).collect::<Vec<_>>()
    );
}

/// A box an inch square at (4, 5) with the words `WWWW` in a block 1 inch by 0.4 inches that hangs from the middle of its lower side.
fn icon() -> String {
    let cells = frame((4.0, 5.0), (1.0, 1.0), 0.0, (false, false));
    let block: String = [("TxtPinX", 0.5), ("TxtPinY", 0.0), ("TxtWidth", 1.0), ("TxtHeight", 0.4), ("TxtLocPinX", 0.5), ("TxtLocPinY", 0.4)]
        .iter()
        .map(|(name, value)| cell(name, *value))
        .collect();
    shape_with(1, r#" Type="Shape""#, &format!("{cells}{block}<Text>WWWW</Text>"))
}

fn render(s: &Session) -> Rendered {
    let doc = doc(s);
    let view = View::fit_page(doc, 1, PX_PER_INCH).unwrap();
    crate::support::untimed::renderer().render(doc, 1, &view)
}

/// The dark pixels between the two heights (inches from the page's lower edge) in the columns of the icon.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the rows and columns asked for are inside the page")]
fn ink(r: &Rendered, bottom: f64, top: f64) -> usize {
    let page = 11.0;
    let (first, last) = (((page - top) * PX_PER_INCH) as usize, ((page - bottom) * PX_PER_INCH) as usize);
    let mut count = 0;
    for row in first..last {
        for col in 350..450 {
            let at = (row * r.width as usize + col) * 4;
            let p = &r.rgba_premul[at..at + 4];
            count += usize::from(p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 300);
        }
    }
    count
}

#[test]
fn a_flip_top_to_bottom_carries_the_label_below_an_icon_above_it_and_a_second_flip_gives_the_first_picture() {
    let (mut s, _dir) = open(&icon());
    let first = render(&s);
    // The icon's box is from 4.5 to 5.5 inches high; its block hangs below it.
    assert!(ink(&first, 4.1, 4.45) > 30, "the words are below the icon");
    assert_eq!(ink(&first, 5.55, 5.9), 0, "nothing is above it");
    assert_eq!(run(&mut s, "shape.flip", json!({"ids": [1], "axis": "vertical"}))["flipped"], 1);
    let flipped = render(&s);
    assert!(ink(&flipped, 5.55, 5.9) > 30, "the words are above the icon");
    assert_eq!(ink(&flipped, 4.1, 4.45), 0, "none is below it");
    assert_eq!(text_view(doc(&s), 1, 1).unwrap().chars, "WWWW");
    run(&mut s, "shape.flip", json!({"ids": [1], "axis": "vertical"}));
    let again = render(&s);
    assert_eq!((again.width, again.height), (first.width, first.height));
    assert!(again.rgba_premul == first.rgba_premul, "two flips give the first picture, byte for byte");
    assert_eq!(check_session(&s), Ok(()));
}
