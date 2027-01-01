//! The Behavior dialog's Placement tab: the three groups wait for a behavior, a connector's tab is greyed, and
//! OK writes what changed.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use serde_json::json;

use super::double_click::{dialog, doc, drawing, live, next_undo, ok, open_on, steps};
use crate::support::{Window, press};

/// The value of the cell `name` of shape `id` of page 1 as it resolves, 0 when nothing holds it.
pub(super) fn cell(w: &Window, id: u32, name: &str) -> f64 {
    let sheet = SheetRef::Shape(doc(w).find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc(w)).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// Under Let the application decide the three groups are greyed; choosing Lay out and route around frees them at once.
#[test]
fn placement_groups_wait_for_the_behavior_and_ok_writes_what_changed() {
    let (mut w, _, _, _, d) = drawing();
    let before = steps(&w);
    open_on(&mut w, &[d], "placement");
    assert_eq!(dialog(&w)["choices"]["placement"], json!("auto"));
    let greyed = [
        "behavior.box.do_not_move",
        "behavior.box.allow_on_top",
        "behavior.choice.plow.never",
        "behavior.box.no_move_on_drop",
        "behavior.box.route_through_x",
        "behavior.box.route_through_y",
    ];
    for name in greyed {
        assert!(!live(&w, name), "{name} is greyed");
    }
    press(&mut w, "behavior.choice.placement.route_around");
    for name in greyed {
        assert!(live(&w, name), "{name} is free");
    }
    press(&mut w, "behavior.box.do_not_move");
    press(&mut w, "behavior.box.no_move_on_drop");
    press(&mut w, "behavior.choice.plow.never");
    press(&mut w, "behavior.box.route_through_x");
    ok(&mut w);
    assert_eq!(
        ["ObjType", "ShapeFixedCode", "ShapePlowCode", "ShapePermeableX", "ShapePermeablePlace"].map(|name| cell(&w, d, name)),
        [1.0, 3.0, 1.0, 1.0, 0.0]
    );
    assert_eq!((steps(&w), next_undo(&w).as_deref()), (before + 1, Some("Behavior Properties")));
}

/// A connector's Placement tab shows Let the application decide with the list and the groups greyed.
#[test]
fn the_placement_tab_of_a_connector_is_greyed() {
    let (mut w, _, _, c, _) = drawing();
    open_on(&mut w, &[c], "placement");
    assert!(!live(&w, "behavior.choice.placement.auto"));
    assert!(!live(&w, "behavior.box.do_not_move"));
    press(&mut w, "behavior.cancel");
}
