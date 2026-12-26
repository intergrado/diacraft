//! What Change Shape does with a fill when a line becomes a figure drawn along a line: a line has no inside, so its No Fill is no choice of a person's and the
//! figure has its own fill, while a fill or a No Fill that a person gave stays.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::formatting::look_of;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

/// The thick arrow of the Extras' connectors, drawn along a line, whose body a drop fills.
const ARROW: &str = "connectors.1-d-single";

/// What `FillPattern` resolves to for shape `id` of page 1.
fn pattern(s: &Session, id: u32) -> Option<f64> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct("FillPattern"))?;
    found.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.number()))
}

/// The fill that shape `id` of page 1 shows.
fn fill_of(s: &Session, id: u32) -> String {
    format!("{:?}", look_of(doc(s), 1, &[id]).unwrap().remove(0).fill)
}

/// Changes shape `id` to `master`, which must change it, and returns its new `ID`.
fn change(s: &mut Session, id: u32, master: &str) -> u32 {
    let r = run(s, "shape.change", json!({"ids": [id], "master": master}));
    let now =
        r["renumbered"].as_array().and_then(|all| all.iter().find(|p| p["was"].as_u64() == Some(u64::from(id)))).and_then(|p| p["now"].as_u64());
    assert_eq!(check_session(s), Ok(()));
    now.and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("shape {id} was not changed: {r}"))
}

/// A connector between two boxes, as the Connector tool makes it.
fn connector(s: &mut Session) -> u32 {
    let a = drop_shape(s, "rectangle", 2.0, 4.0);
    let b = drop_shape(s, "rectangle", 7.0, 4.0);
    id_of(&run(s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})))
}

fn line_between(s: &mut Session, master: &str, from: (f64, f64)) -> u32 {
    let made: Json = run(s, "shape.drop", json!({"master": master, "page": 1, "x": from.0, "y": from.1}));
    id_of(&made)
}

/// The fill that an arrow dropped from the stencil shows.
fn arrow_fill_from_the_stencil() -> String {
    let mut s = blank_session();
    let id = line_between(&mut s, ARROW, (4.0, 3.0));
    assert_eq!(pattern(&s, id), Some(1.0), "the arrow from the stencil is filled");
    fill_of(&s, id)
}

#[test]
fn a_connector_changed_to_a_thick_arrow_has_the_arrows_fill() {
    let want = arrow_fill_from_the_stencil();
    let mut s = blank_session();
    let line = connector(&mut s);
    assert_eq!(pattern(&s, line), Some(0.0), "a connector holds No Fill");
    let arrow = change(&mut s, line, ARROW);
    assert_eq!(pattern(&s, arrow), Some(1.0));
    assert_eq!(fill_of(&s, arrow), want);
}

#[test]
fn a_road_that_draws_a_line_changed_to_a_thick_arrow_has_the_arrows_fill() {
    let want = arrow_fill_from_the_stencil();
    let mut s = blank_session();
    let road = line_between(&mut s, "road-shapes.road-square", (4.0, 3.0));
    assert_eq!(pattern(&s, road), Some(0.0), "a road of one line drops with No Fill");
    let arrow = change(&mut s, road, ARROW);
    assert_eq!(pattern(&s, arrow), Some(1.0));
    assert_eq!(fill_of(&s, arrow), want);
}

#[test]
fn a_road_with_no_fill_changed_to_another_road_keeps_no_fill() {
    let mut s = blank_session();
    let road = line_between(&mut s, "transportation-shapes.smart-road-1", (4.0, 3.0));
    assert_eq!(pattern(&s, road), Some(1.0), "the band of a smart road is filled");
    run(&mut s, "shape.format", json!({"ids": [road], "fill": "none"}));
    assert_eq!(pattern(&s, road), Some(0.0));
    let other = change(&mut s, road, "transportation-shapes.smart-road-2");
    assert_eq!(pattern(&s, other), Some(0.0), "the person's No Fill stays");
    // And to the arrow, which draws an outline as the road did.
    let arrow = change(&mut s, other, ARROW);
    assert_eq!(pattern(&s, arrow), Some(0.0), "the person's No Fill stays");
}

#[test]
fn a_fill_colour_a_person_gave_a_connector_stays_when_it_becomes_a_thick_arrow() {
    let mut s = blank_session();
    let line = connector(&mut s);
    run(&mut s, "shape.format", json!({"ids": [line], "fill": "#E03030"}));
    let want = fill_of(&s, line);
    let arrow = change(&mut s, line, ARROW);
    assert_eq!(pattern(&s, arrow), Some(1.0));
    assert_eq!(fill_of(&s, arrow), want, "the colour is the person's and not the arrow's");
}
