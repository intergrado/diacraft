//! The UML packages: the tab stands on the box and not in it, with the name in it, and the body is the whole box, so that the points of the upper side stand on a line
//! (M18).

use diacraft_engine::Session;
use serde_json::json;

use super::reading::{Dropped, drawn};
use crate::run;
use crate::support::native_common::Dir;

const PACKAGES: [&str; 3] = ["uml-class.package", "uml-component.package", "uml-deployment.package"];

/// The height of the tab, in inches.
const TAB: f64 = 7.5 / 25.4;

/// Drops `master` on the drawing, its middle at `(x, y)` inches, and gives its id.
fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", json!({ "master": master, "page": 1, "x": x, "y": y }));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The ids that the container `id` holds, in order.
fn members(s: &mut Session, id: u32) -> Vec<u32> {
    let info = run(s, "container.info", json!({ "ids": [id] }));
    let held = info["containers"][0]["members"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut held: Vec<u32> = held.iter().filter_map(|v| v.as_u64().and_then(|v| u32::try_from(v).ok())).collect();
    held.sort_unstable();
    held
}

/// What is wrong with the figure and the words of the package `d`.
fn figure(d: &Dropped, what: &str) -> Vec<String> {
    let (wide, high) = (d.number(None, "Width"), d.number(None, "Height"));
    let top = 1.0 + TAB / high;
    let pieces = d.pieces();
    let mut wrong = Vec::new();
    if !drawn(&pieces, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]) {
        wrong.push(format!("{what}: no body as large as the box"));
    }
    if !drawn(&pieces, &[(0.0, 1.0), (0.38, 1.0), (0.38, top), (0.0, top)]) {
        wrong.push(format!("{what}: no tab of 0.38 of the width and 7.5 mm on top of the box"));
    }
    let [left, low, right, up] = pieces
        .iter()
        .map(super::reading::Piece::bounds)
        .fold([0.5_f64, 0.5, 0.5, 0.5], |all, one| [all[0].min(one[0]), all[1].min(one[1]), all[2].max(one[2]), all[3].max(one[3])]);
    if (left.abs() + low.abs() + (right - 1.0).abs() + (up - top).abs()) > 0.01 {
        wrong.push(format!("{what}: the figure reaches from ({left:.3}, {low:.3}) to ({right:.3}, {up:.3})"));
    }
    for (cell, want) in [("TxtPinX", 0.19 * wide), ("TxtPinY", high + TAB / 2.0), ("TxtWidth", 0.38 * wide), ("TxtHeight", TAB)] {
        let got = d.number(None, cell);
        if (got - want).abs() > 2e-3 {
            wrong.push(format!("{what}: {cell} {got:.4}, not {want:.4}"));
        }
    }
    wrong
}

#[test]
fn a_package_is_its_box_with_a_tab_on_top_of_it_that_holds_the_name() {
    let mut wrong = Vec::new();
    for master in PACKAGES {
        for units in ["metric", "us"] {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({ "units": units }));
            let id = drop_at(&mut s, master, 4.0, 5.0);
            wrong.extend(figure(&Dropped { s, id }, &format!("{master} {units}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_package_holds_its_classes_through_a_move_out_a_resize_and_every_save() {
    for master in PACKAGES {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "metric" }));
        let package = drop_at(&mut s, master, 5.0, 5.0);
        run(&mut s, "shape.resize", json!({ "id": package, "x": 2.0, "y": 3.0, "width": 6.0, "height": 4.0 }));
        let first = drop_at(&mut s, "uml-class.class", 3.5, 5.0);
        let second = drop_at(&mut s, "uml-class.class", 6.5, 5.0);
        let held = members(&mut s, package);
        assert!(held.contains(&first) && held.contains(&second), "{master}: the classes dropped in it, {held:?}");
        // A member moved out of the box leaves it, and the other stays.
        run(&mut s, "shape.move", json!({ "page": 1, "ids": [second], "dx": 6.0, "dy": 0.0 }));
        let held = members(&mut s, package);
        assert!(held.contains(&first) && !held.contains(&second), "{master}: after the move out, {held:?}");
        run(&mut s, "shape.resize", json!({ "id": package, "x": 2.0, "y": 3.0, "width": 5.0, "height": 3.5 }));
        assert_eq!(members(&mut s, package), held, "{master}: after a resize");
        let resized = Dropped { s, id: package };
        let wrong = figure(&resized, &format!("{master} resized"));
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let mut s = resized.s;
        for name in ["a.vsdx", "a.odg", "a.diacraft"] {
            let dir = Dir::new();
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path(name) }));
            let id = again.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
            let count = members(&mut again, id).len();
            assert_eq!(count, held.len(), "{master} {name}: members after the file is opened again");
            let wrong = figure(&Dropped { s: again, id }, &format!("{master} {name}"));
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
    }
}

#[test]
fn a_line_glued_to_the_top_point_of_a_package_ends_on_its_box_and_not_on_its_tab() {
    for master in PACKAGES {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "metric" }));
        let package = drop_at(&mut s, master, 4.0, 4.0);
        let added = run(&mut s, "connector.add", json!({ "page": 1, "from": { "x": 4.0, "y": 8.0 }, "to": { "id": package, "point": 1 } }));
        let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
        let d = Dropped { s, id: package };
        let top = d.number(None, "PinY") + d.number(None, "Height") / 2.0;
        let doc = d.s.document().unwrap();
        let worked = diacraft_engine::draw::worked::Worked::new(doc);
        let res = diacraft_doc::Resolver::new(doc);
        let at = doc.find_shape(diacraft_doc::Owner::Page(doc.pages.get(0).unwrap().id), line).unwrap();
        let end = worked.number_at(&res, &diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct("EndY")).unwrap();
        assert!((end - top).abs() < 1e-4, "{master}: the line ends at {end:.3}, the box at {top:.3}");
    }
}

#[test]
fn a_package_below_another_one_is_not_taken_into_it() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    let upper = drop_at(&mut s, "uml-class.package", 4.0, 6.0);
    // The boxes touch, and the tab of the lower one reaches into the upper one.
    let lower = drop_at(&mut s, "uml-class.package", 4.0, 6.0 - 50.0 / 25.4);
    assert_eq!(members(&mut s, upper), Vec::<u32>::new());
    assert_eq!(members(&mut s, lower), Vec::<u32>::new());
}
