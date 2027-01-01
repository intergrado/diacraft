//! **A drawing with a master numbered 0 is saved as an `.odg`.** The file leaves the number out, as it leaves out every value at its default, and a shape of the drawing that leaves its outline or the
//! formulas of its frame to that master opens again with them.
//!
//! Every drawing is composed from the format's own specification, saved, read again and compared with the drawing, saved a second time with no change and saved after an edit ([`Trip::same`]).

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeList, ShapeRef, SheetRef};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::odg_from_vsdx::{Trip, cells, page, root_style};
use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in, read_back};

/// The attributes every shape of a master has beside its `ID` and its type.
const STYLES: &str = r#"LineStyle="0" FillStyle="0" TextStyle="0""#;

/// The outline of a box by numbers alone.
const PLAIN_BOX: &str = concat!(
    r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
    r#"<Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row>"#,
    r#"<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#
);

/// A shape of a master, `kind` of it, with the cells `own` and what else it holds.
pub(super) fn made(id: u32, kind: &str, own: &str, rest: &str) -> String {
    format!(r#"<Shape ID="{id}" Type="{kind}" {STYLES}>{own}{rest}</Shape>"#)
}

/// The frame of a box `w` by `h` with its pin at 1, 1 and in its middle, by formulas.
pub(super) fn frame(w: f64, h: f64) -> String {
    cells(&[
        ("PinX", 1.0, ""),
        ("PinY", 1.0, ""),
        ("Width", w, ""),
        ("Height", h, ""),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", h / 2.0, "Height*0.5"),
    ])
}

/// The section `Geometry` through the points, each a share of the frame by its formula.
pub(super) fn outline(points: &[(f64, f64)]) -> String {
    let rows: String = points
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            let point = cells(&[("X", x, &format!("Width*{x}")), ("Y", y, &format!("Height*{y}"))]);
            format!(r#"<Row T="{kind}" IX="{}">{point}</Row>"#, i + 1)
        })
        .collect();
    format!(r#"<Section N="Geometry" IX="0">{rows}</Section>"#)
}

/// The outline of a box.
pub(super) fn square() -> String {
    outline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)])
}

/// The outline of a triangle.
fn triangle() -> String {
    outline(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)])
}

/// An instance of the master `master` with its place at `x` and what else `own` holds.
pub(super) fn instance(id: u32, kind: &str, master: u32, x: f64, own: &str) -> String {
    format!(r#"<Shape ID="{id}" Type="{kind}" Master="{master}">{}{own}</Shape>"#, cells(&[("PinX", x, ""), ("PinY", 8.0, "")]))
}

/// The drawing of the shapes `shapes` of one page over the masters, each with its number and its shapes.
pub(super) fn drawing(masters: &[(u32, String)], shapes: &str) -> Vec<u8> {
    let builder = masters.iter().fold(VsdxBuilder::new().styles(&root_style("")), |builder, (id, shapes)| {
        builder.master(MasterSpec::new(*id, &format!("Made {id}")).shapes(shapes))
    });
    builder.page(page("", shapes)).build()
}

/// The drawing is saved, and read again it is the drawing: the masters are all there, each shape is linked as it was and holds the outline it held.
#[track_caller]
fn saved_and_the_same(bytes: &[u8]) -> Trip {
    let trip = Trip::of(bytes);
    let after = trip.after();
    assert_eq!(numbers(&after), numbers(&trip.before), "the masters of the file");
    assert_eq!(links(&after), links(&trip.before), "the shapes of masters that the shapes stand for");
    trip.same();
    trip
}

/// The numbers of the masters of a drawing.
fn numbers(doc: &Document) -> Vec<u32> {
    doc.masters.iter().map(|master| master.id).collect()
}

/// Each shape of the drawing, members after their group: its `ID`, the master it names and the shape of it that it stands for.
fn links(doc: &Document) -> Vec<(u32, Option<u32>, Option<u32>)> {
    fn of(shapes: &ShapeList, found: &mut Vec<(u32, Option<u32>, Option<u32>)>) {
        for shape in shapes.iter() {
            found.push((shape.id, shape.master, shape.master_shape));
            of(&shape.children, found);
        }
    }
    let mut found = Vec::new();
    doc.pages.iter().for_each(|page| of(&page.shapes, &mut found));
    found
}

/// The formula of the cell that the shape at `path` of the first page resolves to, when it has one.
fn formula_of(doc: &Document, path: &[u32], cell: &CellAddr) -> Option<String> {
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: path.to_vec() });
    let found = Resolver::new(doc).resolve(&at, cell)?;
    found.formula.cell.and_then(|held| held.formula.text()).map(str::to_owned)
}

/// The number of the cell of the shape at `path` of the first page.
fn number_of(doc: &Document, path: &[u32], name: &str) -> f64 {
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(doc.pages.get(0).unwrap().id), path: path.to_vec() });
    let found = Resolver::new(doc).resolve(&at, &CellAddr::direct(name)).unwrap_or_else(|| panic!("{name}"));
    found.value.cell.and_then(|held| held.value.as_ref()?.number()).unwrap_or_else(|| panic!("{name} is a number"))
}

/// The least of such a drawing: a rectangle as master 0, with no formula, no group and no text, and one instance of it.
#[test]
fn one_instance_of_a_plain_rectangle_that_is_master_zero_is_saved() {
    let size = cells(&[("PinX", 1.0, ""), ("PinY", 1.0, ""), ("Width", 1.0, ""), ("Height", 1.0, ""), ("LocPinX", 0.5, ""), ("LocPinY", 0.5, "")]);
    let master = made(5, "Shape", &size, PLAIN_BOX);
    saved_and_the_same(&drawing(&[(0, master)], &instance(1, "Shape", 0, 2.0, "")));
}

/// One instance leaves its outline to the master, and one has the master's outline with values of its own, being twice as wide.
#[test]
fn instances_of_master_zero_that_leave_their_outline_to_it_or_say_values_of_their_own_are_saved() {
    let master = made(5, "Shape", &frame(1.0, 1.0), &square());
    let own = concat!(
        r#"<Cell N="Width" V="2"/><Cell N="LocPinX" V="1" F="Inh"/>"#,
        r#"<Section N="Geometry" IX="0"><Row T="LineTo" IX="2"><Cell N="X" V="2" F="Inh"/></Row>"#,
        r#"<Row T="LineTo" IX="3"><Cell N="X" V="2" F="Inh"/></Row></Section>"#
    );
    let shapes = [instance(1, "Shape", 0, 2.0, ""), instance(2, "Shape", 0, 5.0, own)].concat();
    let trip = saved_and_the_same(&drawing(&[(0, master)], &shapes));
    let after = trip.after();
    assert_eq!((number_of(&after, &[1], "Width"), number_of(&after, &[1], "LocPinX")), (2.0, 1.0));
}

/// A member two groups deep in the master has one cell by a formula, its `Height`, and the formula names the `Height` of the group it is in.
#[test]
fn a_member_two_groups_deep_keeps_the_formula_of_its_height_from_master_zero() {
    let one_formula = cells(&[("PinX", 0.5, ""), ("PinY", 0.5, ""), ("Width", 0.5, ""), ("Height", 0.5, "Sheet.6!Height*0.5")])
        + &cells(&[("LocPinX", 0.25, ""), ("LocPinY", 0.25, "")]);
    let member = made(7, "Shape", &one_formula, "");
    let inner = made(6, "Group", &frame(1.0, 1.0), &format!("<Shapes>{member}</Shapes>"));
    let master = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{inner}</Shapes>"));
    let members = concat!(
        r#"<Shapes><Shape ID="1" Type="Group" MasterShape="6">"#,
        r#"<Shapes><Shape ID="2" Type="Shape" MasterShape="7"/></Shapes></Shape></Shapes>"#
    );
    let shapes = format!(r#"<Shape ID="9" Type="Group" Master="0">{}{members}</Shape>"#, cells(&[("PinX", 3.0, ""), ("PinY", 8.0, "")]));
    let trip = saved_and_the_same(&drawing(&[(0, master)], &shapes));
    let height = formula_of(&trip.after(), &[0, 0, 0], &CellAddr::direct("Height"));
    assert_eq!(height, formula_of(&trip.before, &[0, 0, 0], &CellAddr::direct("Height")));
    assert_eq!(height.as_deref(), Some("Sheet.6!Height*0.5"), "the master's formula, which names the `Height` of the group it is in");
}

/// The cells of a line from the point `from` to the point `to` that a line has beside its ends, each by its formula.
fn of_the_ends(from: (f64, f64), to: (f64, f64)) -> String {
    let (w, x, y) = (to.0 - from.0, f64::midpoint(from.0, to.0), f64::midpoint(from.1, to.1));
    cells(&[
        ("PinX", x, "(BeginX+EndX)/2"),
        ("PinY", y, "(BeginY+EndY)/2"),
        ("Width", w, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        ("Height", 0.0, ""),
        ("LocPinX", w / 2.0, "Width*0.5"),
        ("LocPinY", 0.0, "Height*0.5"),
        ("Angle", 0.0, "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ])
}

/// The cells of a line from the point `from` to the point `to`.
fn line(from: (f64, f64), to: (f64, f64)) -> String {
    cells(&[("BeginX", from.0, ""), ("BeginY", from.1, ""), ("EndX", to.0, ""), ("EndY", to.1, "")]) + &of_the_ends(from, to)
}

/// The cells of a line of an instance: its own ends, and the rest the master's.
fn ends(from: (f64, f64), to: (f64, f64)) -> String {
    let (w, x, y) = (to.0 - from.0, f64::midpoint(from.0, to.0), f64::midpoint(from.1, to.1));
    cells(&[
        ("BeginX", from.0, ""),
        ("BeginY", from.1, ""),
        ("EndX", to.0, ""),
        ("EndY", to.1, ""),
        ("PinX", x, "Inh"),
        ("PinY", y, "Inh"),
        ("Width", w, "Inh"),
        ("LocPinX", w / 2.0, "Inh"),
        ("Angle", 0.0, "Inh"),
    ])
}

/// A line that is an instance of master 0 with ends of its own.
#[test]
fn a_line_that_is_an_instance_of_master_zero_is_saved() {
    let master = made(5, "Shape", &line((0.0, 0.0), (1.0, 0.0)), &outline(&[(0.0, 0.0), (1.0, 0.0)]));
    let shapes = format!(r#"<Shape ID="1" Type="Shape" Master="0">{}</Shape>"#, ends((1.0, 8.0), (4.0, 8.0)));
    let trip = saved_and_the_same(&drawing(&[(0, master)], &shapes));
    let after = trip.after();
    assert_eq!((number_of(&after, &[0], "Width"), number_of(&after, &[0], "EndX")), (3.0, 4.0));
    let width = formula_of(&after, &[0], &CellAddr::direct("Width"));
    assert_eq!(width.as_deref(), Some("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"));
}

/// A group whose member is a line across it: the member of an instance of master 0 is a line.
#[test]
fn a_member_of_an_instance_of_master_zero_that_is_a_line_is_saved() {
    let ends = cells(&[
        ("BeginX", 0.5, "Sheet.5!Width*0.25"),
        ("BeginY", 1.0, "Sheet.5!Height*0.5"),
        ("EndX", 1.5, "Sheet.5!Width*0.75"),
        ("EndY", 1.0, "Sheet.5!Height*0.5"),
    ]);
    let member = made(6, "Shape", &(ends + &of_the_ends((0.5, 1.0), (1.5, 1.0))), &outline(&[(0.0, 0.0), (1.0, 0.0)]));
    let master = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{member}</Shapes>"));
    let own = cells(&[("Width", 2.0, ""), ("Height", 2.0, ""), ("LocPinX", 1.0, ""), ("LocPinY", 1.0, "")]);
    let shapes = instance(9, "Group", 0, 3.0, &(own + r#"<Shapes><Shape ID="1" Type="Shape" MasterShape="6"/></Shapes>"#));
    saved_and_the_same(&drawing(&[(0, master)], &shapes));
}

/// Masters 0 and 2, each with instances: each instance has the outline of its own master.
#[test]
fn instances_of_masters_zero_and_two_each_have_the_outline_of_their_own_master() {
    let masters = [(0, made(5, "Shape", &frame(1.0, 1.0), &square())), (2, made(5, "Shape", &frame(1.0, 1.0), &triangle()))];
    let wider = r#"<Cell N="Width" V="2"/><Cell N="LocPinX" V="1" F="Inh"/>"#;
    let shapes = [
        instance(1, "Shape", 0, 2.0, ""),
        instance(2, "Shape", 2, 4.0, ""),
        instance(3, "Shape", 0, 6.0, wider),
        instance(4, "Shape", 2, 8.0, wider),
    ]
    .concat();
    let trip = saved_and_the_same(&drawing(&masters, &shapes));
    let after = trip.after();
    let rows = |id: usize| after.pages.get(0).unwrap().shapes.get(id).unwrap().master;
    assert_eq!([rows(0), rows(1), rows(2), rows(3)], [Some(0), Some(2), Some(0), Some(2)]);
}

/// The saved file is opened, a shape made wider and the file saved into itself, and the master is changed and the file saved.
#[test]
fn a_resize_and_a_change_of_master_zero_are_saved_into_the_same_file() {
    let master = made(5, "Shape", &frame(1.0, 1.0), &square());
    let shapes = [instance(1, "Shape", 0, 2.0, ""), instance(2, "Shape", 0, 5.0, "")].concat();
    let trip = saved_and_the_same(&drawing(&[(0, master)], &shapes));
    let resized = trip.holds_after("sheet.set_cell", json!({ "id": 1, "cell": "Width", "formula": "3 in" }));
    assert_eq!(number_of(&resized, &[0], "Width"), 3.0);
    // The master's change is saved, and reaches the instance.
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "c.odg", &trip.bytes());
    run(&mut s, "sheet.set_cell", json!({ "master": 0, "id": 5, "cell": "Geometry1.X2", "formula": "Width*0.75" }));
    assert_eq!(run(&mut s, "file.save", json!({}))["checked"]["classes"], json!([]));
    let changed = read_back(&dir.read("c.odg")).0;
    let cell = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X");
    assert_eq!(formula_of(&changed, &[1], &cell).as_deref(), Some("Width*0.75"), "the master's change reaches the instance");
}

/// A group master has a shape numbered 0: an instance of the group has a member that stands for it.
#[test]
fn a_member_that_stands_for_a_shape_numbered_zero_of_master_zero_is_saved() {
    let member = made(0, "Shape", &frame(1.0, 1.0), &square());
    let master = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{member}</Shapes>"));
    let members = r#"<Shapes><Shape ID="1" Type="Shape" MasterShape="0"/></Shapes>"#;
    let shapes = instance(9, "Group", 0, 3.0, members);
    let trip = saved_and_the_same(&drawing(&[(0, master)], &shapes));
    let after = trip.after();
    let link = after.pages.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap().master_shape;
    assert_eq!(link, Some(0));
}
