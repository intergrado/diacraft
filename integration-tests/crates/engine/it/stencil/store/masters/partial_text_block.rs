//! **A master whose shape states some of the seven cells of its text block is found again** after a save as `.vsdx` and an open: a save writes the other cells
//! beside them, and that makes no second copy. A master of the same name that states another `TxtWidth` is another master.
//!
//! No master here has a GUID. Every stencil is built in code.

use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::stencil::store::masters::dropped_again::{drop_odd, generations, group, opened};
use crate::stencil::store::stencil_open::{CT_STENCIL, box_cells};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// A stencil of the one master `Odd` with the shapes `shapes`.
fn stencil(shapes: &str) -> Vec<u8> {
    VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, "Odd").shapes(shapes)).build()
}

/// The shape `id`, a box that states the cells `block` of its text block.
fn stating(id: u32, block: &str) -> String {
    shape(id, &format!("{block}{}", box_cells(1.0, 1.0)))
}

/// What the block of a shape may state: each of the seven cells alone, two of them, and a cell with a formula.
fn blocks() -> Vec<(&'static str, &'static str)> {
    vec![
        ("TxtWidth", r#"<Cell N="TxtWidth" V="0.5"/>"#),
        ("TxtHeight", r#"<Cell N="TxtHeight" V="0.25"/>"#),
        ("TxtPinX", r#"<Cell N="TxtPinX" V="0.3"/>"#),
        ("TxtPinY", r#"<Cell N="TxtPinY" V="0.2"/>"#),
        ("TxtLocPinX", r#"<Cell N="TxtLocPinX" V="0.1"/>"#),
        ("TxtLocPinY", r#"<Cell N="TxtLocPinY" V="0.1"/>"#),
        ("TxtAngle", r#"<Cell N="TxtAngle" V="0.5"/>"#),
        ("TxtWidth and TxtAngle", r#"<Cell N="TxtWidth" V="0.5"/><Cell N="TxtAngle" V="0.5"/>"#),
        ("TxtPinX and TxtPinY", r#"<Cell N="TxtPinX" V="0.3"/><Cell N="TxtPinY" V="0.2"/>"#),
        ("TxtWidth with a formula", r#"<Cell N="TxtWidth" V="2" F="Width*2"/>"#),
        ("TxtPinY with a formula", r#"<Cell N="TxtPinY" V="0.25" F="Height*0.25"/>"#),
    ]
}

/// The masters that are dropped again, each with its words.
fn cases() -> Vec<(String, Vec<u8>)> {
    let mut cases: Vec<(String, Vec<u8>)> = blocks().into_iter().map(|(what, block)| (what.to_owned(), stencil(&stating(5, block)))).collect();
    let width = r#"<Cell N="TxtWidth" V="0.5"/>"#;
    let plain = shape(6, &box_cells(0.5, 0.5));
    cases.push(("a member of a group".to_owned(), stencil(&group(5, &format!("{plain}{}", stating(7, width))))));
    cases.push(("a shape numbered 1".to_owned(), stencil(&stating(1, width))));
    cases.push(("a cell after the geometry".to_owned(), stencil(&shape(5, &format!("{}{width}", box_cells(1.0, 1.0))))));
    cases.push(("a group numbered from 1 with a member".to_owned(), stencil(&group(1, &format!("{}{}", stating(2, width), stating(3, width))))));
    cases
}

/// Each master is dropped three times, with a save as `.vsdx` and an open between: the drawing holds one master and one part for it.
#[test]
fn a_master_that_states_a_part_of_its_text_block_is_found_again_in_a_saved_vsdx() {
    let mut wrong = Vec::new();
    for (what, stencil) in cases() {
        let (masters, parts) = generations(&stencil, "out.vsdx");
        if masters != [1, 1, 1] || parts != Some((0, 1)) {
            wrong.push(format!("{what}: {masters:?} masters after each drop, {parts:?} media and master parts"));
        }
    }
    assert!(wrong.is_empty(), "{} are copied again:\n{}", wrong.len(), wrong.join("\n"));
}

/// A width that another master of the name states is no cell that a save adds: the two are two masters, and each is found again.
#[test]
fn a_master_of_the_same_name_that_states_another_text_width_is_another_master() {
    let narrow = stencil(&stating(5, r#"<Cell N="TxtWidth" V="0.5"/>"#));
    let wide = stencil(&stating(5, r#"<Cell N="TxtWidth" V="0.75"/>"#));
    for order in [[&narrow, &wide], [&wide, &narrow]] {
        let dir = Dir::new();
        let mut s = blank_session();
        drop_odd(&mut s, &dir, order[0]);
        run(&mut s, "file.save_as", json!({"path": dir.path("two.vsdx")}));
        let mut s = opened(&dir.path("two.vsdx"));
        drop_odd(&mut s, &dir, order[1]);
        assert_eq!(doc(&s).masters.len(), 2, "another width");
        for stencil in order {
            drop_odd(&mut s, &dir, stencil);
        }
        assert_eq!(doc(&s).masters.len(), 2, "each is found again");
    }
}
