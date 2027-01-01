//! **Two masters of one name that differ in what a person sees or can use stay two**, after a save and an open too: another formula, another point for lines, another row of data, another line of the
//! menu of a shape. Each is found again, whichever came first.
//!
//! No master here has a GUID. Every stencil is built in code. Another picture, shape number or compression is in `dropped_again.rs`.

use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::stencil::store::masters::dropped_again::{drop_odd, opened};
use crate::stencil::store::stencil_open::{CT_STENCIL, box_cells};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// What two masters differ in, with the cells of each.
const PAIRS: [(&str, [&str; 2]); 12] = [
    ("the formula of a cell with one value", [r#"<Cell N="LineWeight" V="0.1" F="Width*0.1"/>"#, r#"<Cell N="LineWeight" V="0.1" F="Height*0.1"/>"#]),
    ("a formula and none", [r#"<Cell N="LineWeight" V="0.1" F="Width*0.1"/>"#, r#"<Cell N="LineWeight" V="0.1"/>"#]),
    (
        "the place of a point for lines",
        [
            r#"<Section N="Connection"><Row IX="0"><Cell N="X" V="0.5"/><Cell N="Y" V="0"/></Row></Section>"#,
            r#"<Section N="Connection"><Row IX="0"><Cell N="X" V="0.5"/><Cell N="Y" V="1"/></Row></Section>"#,
        ],
    ),
    ("a point for lines and none", [r#"<Section N="Connection"><Row IX="0"><Cell N="X" V="0.5"/><Cell N="Y" V="0"/></Row></Section>"#, ""]),
    (
        "the value of a row of the shape's own",
        [
            r#"<Section N="User"><Row N="Size"><Cell N="Value" V="1"/></Row></Section>"#,
            r#"<Section N="User"><Row N="Size"><Cell N="Value" V="2"/></Row></Section>"#,
        ],
    ),
    (
        "the name of a row of the shape's own",
        [
            r#"<Section N="User"><Row N="Size"><Cell N="Value" V="1"/></Row></Section>"#,
            r#"<Section N="User"><Row N="Count"><Cell N="Value" V="1"/></Row></Section>"#,
        ],
    ),
    (
        "the label of a row of data",
        [
            r#"<Section N="Property"><Row N="Cost"><Cell N="Label" V="Cost"/></Row></Section>"#,
            r#"<Section N="Property"><Row N="Cost"><Cell N="Label" V="Price"/></Row></Section>"#,
        ],
    ),
    (
        "a line of the menu",
        [
            r#"<Section N="Actions"><Row N="Turn"><Cell N="Menu" V="Turn"/></Row></Section>"#,
            r#"<Section N="Actions"><Row N="Turn"><Cell N="Menu" V="Turn back"/></Row></Section>"#,
        ],
    ),
    (
        "what a line of the menu does",
        [
            r#"<Section N="Actions"><Row N="Turn"><Cell N="Menu" V="Turn"/><Cell N="Action" V="0" F="SETF(GetRef(Angle),1)"/></Row></Section>"#,
            r#"<Section N="Actions"><Row N="Turn"><Cell N="Menu" V="Turn"/><Cell N="Action" V="0" F="SETF(GetRef(Angle),2)"/></Row></Section>"#,
        ],
    ),
    (
        "the look of the letters",
        [
            r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row></Section><Text>a</Text>"#,
            r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="2"/></Row></Section><Text>a</Text>"#,
        ],
    ),
    (
        "which letters have the look",
        [
            r#"<Section N="Character"><Row IX="0"/><Row IX="1"><Cell N="Style" V="1"/></Row></Section><Text>a<cp IX="1"/>bc</Text>"#,
            r#"<Section N="Character"><Row IX="0"/><Row IX="1"><Cell N="Style" V="1"/></Row></Section><Text>ab<cp IX="1"/>c</Text>"#,
        ],
    ),
    (
        "whether a path is filled",
        [
            r#"<Section N="Geometry" IX="2"><Cell N="NoFill" V="0"/><Row T="Ellipse" IX="1"/></Section>"#,
            r#"<Section N="Geometry" IX="2"><Cell N="NoFill" V="1"/><Row T="Ellipse" IX="1"/></Section>"#,
        ],
    ),
];

fn stencil(cells: &str) -> Vec<u8> {
    // The second path is open and says nothing of `NoFill`, and the shape is numbered 1: a save changes both.
    let line = r#"<Section N="Geometry" IX="1"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row></Section>"#;
    let shapes = shape(1, &format!("{}{line}{cells}", box_cells(1.0, 1.0)));
    VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, "Odd").shapes(&shapes)).build()
}

#[test]
fn two_masters_that_differ_in_what_a_person_sees_or_uses_stay_two() {
    let mut wrong = Vec::new();
    for (what, cells) in PAIRS {
        let [one, other] = cells.map(stencil);
        for (order, first) in [([&one, &other], "one"), ([&other, &one], "the other")] {
            let dir = Dir::new();
            let mut s = blank_session();
            drop_odd(&mut s, &dir, order[0]);
            run(&mut s, "file.save_as", json!({"path": dir.path("two.vsdx")}));
            let mut s = opened(&dir.path("two.vsdx"));
            let mut held = Vec::new();
            for stencil in [order[0], order[1], order[0], order[1]] {
                drop_odd(&mut s, &dir, stencil);
                held.push(doc(&s).masters.len());
            }
            if held != [1, 2, 2, 2] {
                wrong.push(format!("{what}, {first} first: {held:?} masters after each drop"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}
