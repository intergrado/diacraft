//! A classifier's header holds what its lines need: a name of several lines grows the header, the items begin under it and the top edge stays
//! ((e), and).

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_fonts::FontDb;
use diacraft_render::with_text_measurer;
use serde_json::{Value as Json, json};

use crate::draw::container::container::boxed;
use crate::draw::shapes::edit::{doc, num};
use crate::run;

const NINE: &str = "Orders\nPayments\nInvoices\nShipments\nReturns\nCredits\nRefunds\nDisputes\nLedger";

/// The list margin of the metric masters and of the US Class, in inches.
const METRIC_MARGIN: f64 = 1.0 / 25.4;
const US_MARGIN: f64 = 1.0 / 32.0;

/// The classifiers of a metric page and the US Class, plain, with the keyword line turned over (`Row_2`) and with the parameter box shown (`Row_1`).
const KINDS: [Kind; 8] = [
    kind("uml-class.class", "metric", None),
    kind("uml-class.class", "metric", Some("Row_2")),
    kind("uml-class.class", "metric", Some("Row_1")),
    kind("uml-class.interface", "metric", None),
    kind("uml-class.enumeration", "metric", None),
    kind("uml-class.class", "us", None),
    kind("uml-class.class", "us", Some("Row_2")),
    kind("uml-class.class", "us", Some("Row_1")),
];

#[derive(Debug, Clone, Copy)]
struct Kind {
    master: &'static str,
    units: &'static str,
    /// The menu row run before the name is typed, if any.
    row: Option<&'static str>,
}

/// What of a classifier the header's height turns: its height, its top edge, its header and where its first item begins under it.
#[derive(Debug, Clone, Copy)]
struct Picture {
    height: f64,
    top: f64,
    header: f64,
}

const fn kind(master: &'static str, units: &'static str, row: Option<&'static str>) -> Kind {
    Kind { master, units, row }
}

/// The number of the `User` row `row` of shape `id`.
fn user(s: &Session, id: u32, row: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
        .and_then(|f| f.value.cell)
        .and_then(|c| c.value.as_ref())
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("{id}: User.{row} holds no number"))
}

/// Whether the words of shape `id` run over their block, as the renderer lays them out in the bundled faces.
fn spills(s: &Session, id: u32) -> bool {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    with_text_measurer(d, &FontDb::bundled(), |m| m.fit(&at, &[], 1.0)).is_some_and(|fit| fit.overflow)
}

/// A new page of `units` with the classifier of `kind` on it, its menu row run → its `ID`.
fn dropped(kind: Kind) -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": kind.units}));
    let k = if kind.units == "metric" { 25.4 } else { 1.0 };
    let answer = run(&mut s, "shape.drop", json!({"master": kind.master, "page": 1, "x": 4.0 * k, "y": 6.0 * k}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    if let Some(row) = kind.row {
        run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
    }
    (s, id)
}

/// The first item of the list `id`.
fn first_item(s: &mut Session, id: u32) -> u32 {
    let info: Json = run(s, "list.info", json!({"id": id}));
    u32::try_from(info["items"][0].as_u64().unwrap()).unwrap()
}

fn picture(s: &mut Session, id: u32, units: &str) -> Picture {
    let d = doc(s);
    let (height, top, header) = (num(d, id, "Height"), boxed(d, id).3, user(s, id, "HdrHgt"));
    let item = first_item(s, id);
    let margin = if units == "us" { US_MARGIN } else { METRIC_MARGIN };
    let under = boxed(doc(s), item).3;
    // The items follow the header: the first begins a margin under it.
    let begins = top - header - margin;
    assert!((under - begins).abs() < 2.0e-4, "{units}: the first item's top is at {under}, the header ends at {begins}");
    Picture { height, top, header }
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn type_name(s: &mut Session, id: u32, name: &str) {
    run(s, "shape.set_text", json!({"id": id, "text": name}));
}

#[test]
fn a_name_of_nine_lines_is_held_by_the_header_and_moves_the_items_down_in_one_step_and_one_line_gives_the_old_height_back() {
    for kind in KINDS {
        let (mut s, id) = dropped(kind);
        let before = picture(&mut s, id, kind.units);
        let was = steps(&s);
        type_name(&mut s, id, NINE);
        assert_eq!(steps(&s), was + 1, "{kind:?}: one undo step");
        let tall = picture(&mut s, id, kind.units);
        assert!(!spills(&s, id), "{kind:?}: the name runs over the header: {before:?} then {tall:?}");
        assert!(tall.header > before.header, "{kind:?}: the header grew: {before:?} then {tall:?}");
        assert!((tall.top - before.top).abs() < 1.0e-6, "{kind:?}: the top edge stays: {before:?} then {tall:?}");
        assert!(
            (tall.height - before.height - (tall.header - before.header)).abs() < 1.0e-5,
            "{kind:?}: the box grew by the same: {before:?} {tall:?}"
        );
        run(&mut s, "edit.undo", json!({}));
        let undone = picture(&mut s, id, kind.units);
        assert!((undone.height - before.height).abs() < 1.0e-6, "{kind:?}: one Undo gives the old height back: {before:?} {undone:?}");
        type_name(&mut s, id, NINE);
        type_name(&mut s, id, "ClassName");
        let back = picture(&mut s, id, kind.units);
        assert!((back.height - before.height).abs() < 1.0e-6 && (back.header - before.header).abs() < 1.0e-6, "{kind:?}: {before:?} {back:?}");
    }
}
