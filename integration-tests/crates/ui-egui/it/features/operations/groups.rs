//! A whole group in an operation from the window (`shape-operations.md` R54): the shapes of it that draw nothing go with it, and one notice says how many.

use diacraft_testkit::package::shape;
use serde_json::json;

use crate::edit::text::editing::shape_ids;
use crate::features::operations::operations::{run_from_menu, two_squares, wide};
use crate::files::fixture::{self, placed};
use crate::support::{TempDir, run_command};

#[test]
fn a_shape_of_a_group_that_draws_nothing_goes_with_it_and_the_status_bar_says_how_many_went() {
    let dir = TempDir::new("ops-group-notice");
    let blank = shape(12, &placed(0.5, 0.5, 1.0, 1.0));
    let group = fixture::group(10, &placed(8.0, 3.0, 2.0, 2.0), "", &[fixture::boxed(11, 0.0, 0.0, 2.0, 2.0), blank].concat());
    let mut w = wide(&dir, &[two_squares(), group].concat());
    run_command(&mut w, "edit.select", json!({"ids": [10]}));
    run_from_menu(&mut w, "Union");
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("1 shape without a path went with the group"), "{said}");
    assert_eq!(shape_ids(&w).len(), 3, "the two squares and the shape of the group");
}

/// A group in the selection takes part in every operation with its members but Fit Curve, which refuses it in the engine's words.
#[test]
fn a_selection_with_a_group_greys_fit_curve_alone() {
    let dir = TempDir::new("ops-group");
    let group = fixture::group(10, &placed(7.0, 3.0, 2.0, 2.0), "", &fixture::boxed(11, 0.0, 0.0, 2.0, 2.0));
    let mut w = wide(&dir, &[two_squares(), group].concat());
    run_command(&mut w, "edit.select", json!({"ids": [1, 10]}));
    assert_eq!(w.state().selection(), [1, 10]);
    assert!(w.state().element("ribbon.Developer.OperationsMenu").unwrap().enabled, "Update Alignment Box can run: the button is live");
    assert_eq!(w.state().command_enabled("operations.updateAlignmentBox"), Ok(()));
    for op in ["union", "combine", "fragment", "intersect", "subtract", "offset", "offsetDialog"] {
        assert_eq!(w.state().command_enabled(&format!("operations.{op}")), Ok(()), "{op}");
    }
    for op in ["fitCurve", "fitCurveDialog"] {
        let words = w.state().command_enabled(&format!("operations.{op}")).unwrap_err();
        assert!(words.contains("is a group"), "{op}: {words}");
    }
}
