//! On an instance whose design has a side of no length, a group of level lines: with a member left out, the next edit still fits the frame to what
//! is left.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::json;

use crate::draw::shapes::edit::{doc, num};
use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in};

/// The group on the page and its two members left.
const GROUP: u32 = 10;
const FIRST: u32 = 11;
const SECOND: u32 = 12;

/// A level line half an inch long, its middle at `x` in the design.
fn level_line(id: u32, x: f64) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Shape"><Cell N="PinX" V="{x}"/><Cell N="PinY" V="0"/><Cell N="Width" V="0.5"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0.25" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="0.5" F="Width*1"/><Cell N="Y" V="0"/></Row></Section></Shape>"#
    )
}

/// A group of three level lines side by side, 2 in wide and of no height, and on the page an instance of it at (3, 3) that leaves out the third.
fn drawing() -> Vec<u8> {
    let design = format!(
        r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1"/><Cell N="PinY" V="0"/><Cell N="Width" V="2"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Shapes>{}{}{}</Shapes></Shape>"#,
        level_line(6, 0.25),
        level_line(7, 1.0),
        level_line(8, 1.75)
    );
    let instance = format!(
        r#"<Shape ID="{GROUP}" Type="Group" Master="2"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Shapes><Shape ID="{FIRST}" MasterShape="6"/><Shape ID="{SECOND}" MasterShape="7"/><Shape ID="4294967295" MasterShape="8" Del="1"/></Shapes></Shape>"#
    );
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#).shapes(&instance);
    VsdxBuilder::new().master(MasterSpec::new(2, "Lines").shapes(&design)).page(page).build()
}

/// The frame of the group and the pin of each member on the page, which the group's frame carries from its own.
fn frame(s: &Session) -> [f64; 6] {
    let d = doc(s);
    ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"].map(|name| num(d, GROUP, name))
}

#[test]
fn a_group_of_level_lines_that_leaves_one_out_is_fitted_to_the_two_when_one_of_them_moves() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "lines.vsdx", &drawing());
    assert_eq!(frame(&s), [2.0, 0.0, 3.0, 3.0, 1.0, 0.0], "the file's frame is its design's, the box of all three");
    // The first line a quarter of an inch to the left: the two run from -0.25 to 1.25 in the group, which lay from 2 to 4 on the page.
    run(&mut s, "shape.move", json!({"ids": [FIRST], "dx": -0.25, "dy": 0.0}));
    let [width, height, pin_x, pin_y, loc_x, loc_y] = frame(&s);
    for (what, got, want) in [
        ("Width", width, 1.5),
        ("Height", height, 0.0),
        ("PinX", pin_x, 2.5),
        ("PinY", pin_y, 3.0),
        ("LocPinX", loc_x, 0.75),
        ("LocPinY", loc_y, 0.0),
    ] {
        assert!((got - want).abs() < 1.0e-9, "{what}: got {got}, want {want}");
    }
    // Where each line's middle is on the page: the one moved a quarter to the left of where it was, the other where it was.
    let on_page = |id: u32| pin_x - loc_x + num(doc(&s), id, "PinX");
    assert!((on_page(FIRST) - 2.0).abs() < 1.0e-9, "{}", on_page(FIRST));
    assert!((on_page(SECOND) - 3.0).abs() < 1.0e-9, "{}", on_page(SECOND));
}
