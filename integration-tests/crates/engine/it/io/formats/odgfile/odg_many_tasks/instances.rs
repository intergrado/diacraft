//! **A `.vsdx` of thousands of instances is saved as an `.odg`**: each takes its whole outline from a master, and holds its place alone.

use diacraft_engine::test_support::odg_saves::take_last;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::json;

use super::{assert_same_drawing, attributes, content, save_as, shapes};
use crate::draw::shapes::edit::doc;
use crate::io::formats::odgfile::odg_from_vsdx::{cells, page, root_style};
use crate::support::native_common::{Dir, opened};

/// The shapes of each drawing.
const SHAPES: u32 = 12_000;

/// The members of a group.
const MEMBERS: u32 = 11;

/// The corners of the outline of a master's shape, each two formulas of its size.
const CORNERS: u32 = 40;

fn frame(x: f64, y: f64) -> String {
    let own = [("Width", 0.5, ""), ("Height", 0.5, ""), ("LocPinX", 0.25, "Width*0.5"), ("LocPinY", 0.25, "Height*0.5")];
    place(x, y) + &cells(&own)
}

fn place(x: f64, y: f64) -> String {
    cells(&[("PinX", x, ""), ("PinY", y, "")])
}

/// A shape of a master, its outline a zigzag of [`CORNERS`] corners.
fn outlined(id: u32, x: f64) -> String {
    let rows: String = (0..CORNERS)
        .map(|at| {
            let (x, y) = (f64::from(at) / f64::from(CORNERS), f64::from(at % 2));
            let kind = if at == 0 { "MoveTo" } else { "LineTo" };
            let of = cells(&[("X", x * 0.5, &format!("Width*{x}")), ("Y", y * 0.5, &format!("Height*{y}"))]);
            format!(r#"<Row T="{kind}" IX="{}">{of}</Row>"#, at + 1)
        })
        .collect();
    shape_with(id, r#" Type="Shape""#, &format!(r#"{}<Section N="Geometry" IX="0">{rows}</Section>"#, frame(x, 0.25)))
}

/// The place of the `at`-th shape of a page.
fn at_place(at: u32) -> (f64, f64) {
    (0.5 + f64::from(at % 100) * 0.075, 0.5 + f64::from(at / 100) * 0.075)
}

/// The file of `master`, a shape or a group, and of the `instances` of it on one page.
fn drawing(master: &str, instances: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(master)).page(page("", instances)).build()
}

/// Saves the drawing as an `.odg`, which names each outline as the master's and opens as the drawing.
fn is_saved(bytes: &[u8]) {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.vsdx", bytes));
    let said = save_as(&mut s, &dir, "b.odg");
    let measured = take_last().iter().find(|taken| taken.what == "writes made to measure the outlines").map(|taken| taken.used);
    assert_eq!((measured, &said["warnings"]), (Some(0), &json!([])), "written once, each outline as it is: {said}");
    let content = content(&dir, "b.odg");
    let outlined = shapes(doc(&s)).iter().filter(|shape| shape.children.is_empty()).count();
    assert_eq!((attributes(&content, "as-master").len(), content.matches(" diacraft:s-Geometry-").count()), (outlined, 0));
    let again = opened(&dir.path("b.odg"));
    assert_eq!(shapes(doc(&again)).len(), SHAPES as usize);
    assert_same_drawing(doc(&s), doc(&again), None);
}

#[test]
fn twelve_thousand_instances_of_one_shape_are_saved_as_odg() {
    let instances: String = (0..SHAPES)
        .map(|at| {
            let (x, y) = at_place(at);
            shape_with(at + 1, r#" Type="Shape" Master="1""#, &place(x, y))
        })
        .collect();
    is_saved(&drawing(&outlined(5, 0.25), &instances));
}

#[test]
fn a_thousand_instances_of_a_group_are_saved_as_odg() {
    let members: String = (0..MEMBERS).map(|at| outlined(6 + at, 0.25 + f64::from(at) * 0.05)).collect();
    let master = shape_with(5, r#" Type="Group""#, &format!("{}<Shapes>{members}</Shapes>", frame(0.25, 0.25)));
    let each = MEMBERS + 1;
    let instances: String = (0..SHAPES / each)
        .map(|at| {
            let (first, (x, y)) = (at * each + 1, at_place(at * 7));
            let members: String =
                (0..MEMBERS).map(|member| shape_with(first + 1 + member, &format!(r#" Type="Shape" MasterShape="{}""#, 6 + member), "")).collect();
            shape_with(first, r#" Type="Group" Master="1""#, &format!("{}<Shapes>{members}</Shapes>", place(x, y)))
        })
        .collect();
    is_saved(&drawing(&master, &instances));
}
