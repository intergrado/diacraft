//! One drawn master of each kind, saved and read back as `.vsdx` and `.odg`: a group with solid marks, a group with a member of its own, a curve, a figure of a menu choice and a
//! drawing placed by the drawing's own function.

use diacraft_engine::Session;
use serde_json::json;

use super::reading::drop_master;
use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, four, save};
use crate::run;
use crate::stencil::families::stencils2_support::{assert_reads_back_as_made, reopened};
use crate::support::odg_build::{Dir, open_drawing};

/// A master of each kind of figure.
const KINDS: [&str; 8] = [
    "warehouse-shipping.gate",
    "warehouse-shipping.shipping-container",
    "timeline.curly-bracket-interval",
    "wireframe-web-navigation.spinner",
    "me-fluid-power-equipment.pump-motor-1",
    "me-gdt.datum-new",
    "me-fluid-power-valve-assembly.junction-dot",
    "pipes-1.expansion-loop",
];

#[test]
fn a_drawn_master_of_each_kind_reads_back_from_vsdx_as_made() {
    for master in KINDS {
        let dir = Dir::new();
        let mut made = drop_master(master).s;
        let path = dir.path("x.vsdx");
        run(&mut made, "file.save_as", json!({ "path": path }));
        let mut read = Session::isolated();
        run(&mut read, "file.open", json!({ "path": path }));
        assert_reads_back_as_made(made.document().unwrap(), read.document().unwrap(), 0, &format!("{master} as vsdx"));
    }
}

#[test]
fn a_drawn_master_of_each_kind_reads_back_from_odg_as_made() {
    // A shipping container is larger than the page of the drawing that this check opens, so its picture there would be blank.
    for master in KINDS.into_iter().filter(|master| *master != "warehouse-shipping.shipping-container") {
        let dir = Dir::new();
        let mut made = open_drawing(&dir, &four());
        run(&mut made, "shape.drop", json!({ "master": master, "page": 0, "x": 4.0, "y": 2.0 }));
        save(&mut made);
        let read = reopened(&dir);
        assert_reads_back_as_made(made.document().unwrap(), read.document().unwrap(), 4, &format!("{master} as odg"));
        assert_saves_again_as_no_edit(&dir, &mut made, "a.odg");
    }
}
