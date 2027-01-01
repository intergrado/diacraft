//! A shape that a person deletes from a master whose shapes are numbered from 1, in a drawing that is saved and opened again: what named the shape goes on naming none, though the save gives the
//! master's shapes other numbers.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::box_cells;
use crate::support::native_common::Dir;
use crate::{check_session, run};

/// The shape that the person deletes from the master.
const GONE: u32 = 5;

/// The instance on the page, and its member that is twice as high as [`GONE`].
const INSTANCE: u32 = 10;
const FOLLOWER: u32 = 15;

/// A drawing whose master is a group numbered 1 with the members 2 to 6. The last is twice as high as the one before it. An instance of it stands on the page.
fn drawing() -> Vec<u8> {
    let follower = box_cells(1.0, 1.0).replace("<Cell N=\"Height\" V=\"1\"/>", &format!("<Cell N=\"Height\" V=\"1\" F=\"Sheet.{GONE}!Height*2\"/>"));
    assert!(follower.contains("Sheet.5!Height*2"), "{follower}");
    let members: String = (2..=GONE).map(|id| shape(id, &box_cells(1.0, 0.5))).chain([shape(GONE + 1, &follower)]).collect();
    let master = shape_with(1, " Type=\"Group\"", &format!("{}<Shapes>{members}</Shapes>", box_cells(6.0, 1.0)));
    let parts: String = (2..=GONE + 1).map(|part| shape_with(INSTANCE - 1 + part, &format!(" MasterShape=\"{part}\""), "")).collect();
    let instance = shape_with(
        INSTANCE,
        " Type=\"Group\" Master=\"1\"",
        &format!("<Cell N=\"PinX\" V=\"4\"/><Cell N=\"PinY\" V=\"4\"/><Shapes>{parts}</Shapes>"),
    );
    VsdxBuilder::new().master(MasterSpec::new(1, "Five").shapes(&master)).page(PageSpec::new(0, "Page-1").shapes(&instance)).build()
}

fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "cell": name}))
}

/// The member that followed the deleted shape says that it follows none before the save, in the saved file, and when the instance is made higher there. It does not follow the group, which has got the
/// number of the deleted shape.
#[test]
fn a_member_that_followed_a_deleted_shape_follows_no_other_after_the_save() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("made.vsdx", &drawing())}));
    assert_eq!(cell(&mut s, FOLLOWER, "Height")["value"], json!(1.0), "it follows the shape");
    run(&mut s, "master.edit", json!({"master": "Five"}));
    run(&mut s, "shape.delete", json!({"ids": [GONE]}));
    let closed = run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(closed["members_removed"], json!(1), "{closed}");
    assert_eq!(cell(&mut s, FOLLOWER, "Height")["error"], json!("#REF!"), "before the save");
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));

    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("saved.vsdx")}));
    let formula = cell(&mut s, FOLLOWER, "Height")["formula"].clone();
    run(&mut s, "sheet.set_cell", json!({"id": INSTANCE, "cell": "Height", "formula": "2 in"}));
    let after = cell(&mut s, FOLLOWER, "Height");
    assert_eq!(after["error"], json!("#REF!"), "after the save it was {formula}, and with a higher instance {after}");
    check_session(&s).unwrap();
}
