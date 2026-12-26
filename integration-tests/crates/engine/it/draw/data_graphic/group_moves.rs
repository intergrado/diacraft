//! The data graphic of a shape in a group goes with the shape when it is cut, copied or moved to another page, wherever in the groups it stands.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const GAUGE: &str = "estuary-gauge";

type P = (f64, f64);

/// A rectangle with a number `Progress` of 40.
fn host(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
    id
}

/// Gives shape `id` the gauge that follows its `Progress` → the graphic.
fn gauge(s: &mut Session, id: u32) -> u32 {
    let said = run(s, "data_graphic.apply", json!({"design": GAUGE, "ids": [id], "field": "Progress"}));
    u32::try_from(said["graphics"][0]["graphic"].as_u64().unwrap()).unwrap()
}

/// The graphics of page `page`: `(graphic, host)`.
fn graphics(s: &mut Session, page: u32) -> Vec<(u32, u32)> {
    let said = run(s, "data_graphic.list", json!({ "page": page }));
    said["graphics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| (u32::try_from(g["graphic"].as_u64().unwrap()).unwrap(), u32::try_from(g["shape"].as_u64().unwrap()).unwrap()))
        .collect()
}

/// The corners of the graphic on the page, from the middle of its shape: where it stands beside the shape, how large it is and at what angle.
fn beside(s: &Session, page: u32, graphic: u32, host: u32) -> [P; 4] {
    let host = shape_corners(doc(s), page, host).unwrap();
    let middle = (host.iter().map(|p| p.0).sum::<f64>() / 4.0, host.iter().map(|p| p.1).sum::<f64>() / 4.0);
    shape_corners(doc(s), page, graphic).unwrap().map(|p| (p.0 - middle.0, p.1 - middle.1))
}

/// The share of its range that the graphic draws.
fn share(s: &Session, page: u32, graphic: u32) -> f64 {
    let at = SheetRef::Shape(doc(s).find_shape(Owner::Page(page), graphic).unwrap_or_else(|| panic!("no graphic {graphic}")));
    let addr = CellAddr::in_row("User", None, RowKey::name("DataFraction"), "Value");
    Resolver::new(doc(s))
        .resolve(&at, &addr)
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.text().parse().ok())))
        .unwrap_or_else(|| panic!("graphic {graphic} has no share"))
}

/// The one graphic of page `page` stands beside its shape as `want` says and follows its data → its shape.
#[track_caller]
fn assert_graphic(s: &mut Session, page: u32, want: [P; 4]) -> u32 {
    let held = graphics(s, page);
    let [(graphic, host)] = held[..] else { panic!("one data graphic on page {page}, not {held:?}") };
    let got = beside(s, page, graphic, host);
    assert!(got.iter().zip(&want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-6 && (g.1 - w.1).abs() < 1.0e-6), "{got:?} is not {want:?}");
    run(s, "shapedata.set", json!({"id": host, "row": "Progress", "value": "80", "page": page}));
    assert!((share(s, page, graphic) - 0.8).abs() < 1.0e-6, "the graphic follows the data of its shape");
    run(s, "edit.undo", json!({}));
    host
}

fn group(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({ "ids": ids })))
}

/// A group of a shape and its data graphic → the session, the group, the shape and where the graphic stands beside it.
fn grouped() -> (Session, u32, u32, [P; 4]) {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 5.0);
    let g = gauge(&mut s, a);
    let made = group(&mut s, &[a, g]);
    let want = beside(&s, 1, g, a);
    (s, made, a, want)
}

fn new_page(s: &mut Session) -> u32 {
    id_of(&run(s, "page.add", json!({"name": "Other"})))
}

fn ids_of(said: &Json) -> Vec<u32> {
    said["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn a_member_cut_and_pasted_on_its_page_keeps_its_graphic() {
    let (mut s, _, a, want) = grouped();
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    assert!(graphics(&mut s, 1).is_empty(), "the graphic went with the cut");
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})));
    let host = assert_graphic(&mut s, 1, want);
    assert!(pasted.contains(&host));
    check_session(&s).unwrap();
}

#[test]
fn a_member_cut_and_pasted_on_another_page_keeps_its_graphic() {
    let (mut s, _, a, want) = grouped();
    let other = new_page(&mut s);
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    run(&mut s, "edit.paste", json!({"page": other}));
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}

#[test]
fn a_member_cut_and_pasted_in_another_drawing_keeps_its_graphic() {
    let (mut s, _, a, want) = grouped();
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    let fragment = fragment_of(&s);
    let mut dest = blank_session();
    paste_from(&mut dest, &fragment);
    assert_graphic(&mut dest, 1, want);
    check_session(&dest).unwrap();
}

#[test]
fn a_member_dropped_on_a_tab_takes_its_graphic_and_one_undo_brings_both_back() {
    let (mut s, _, a, want) = grouped();
    let other = new_page(&mut s);
    let before = snapshot(&s);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a]}));
    assert!(graphics(&mut s, 1).is_empty(), "the graphic left with its shape");
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step brings back the member and its graphic");
}

#[test]
fn a_copy_of_a_member_takes_a_graphic_of_its_own_and_leaves_the_first() {
    let (mut s, _, a, want) = grouped();
    let [(graphic, _)] = graphics(&mut s, 1)[..] else { panic!("one graphic") };
    let other = new_page(&mut s);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a], "copy": true}));
    assert_eq!(graphics(&mut s, 1), [(graphic, a)], "the source keeps its graphic");
    assert_graphic(&mut s, other, want);
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    run(&mut s, "edit.paste", json!({"page": 1}));
    let held = graphics(&mut s, 1);
    assert_eq!(held.len(), 2, "the copy has a graphic of its own: {held:?}");
    assert!(held.contains(&(graphic, a)));
    check_session(&s).unwrap();
}

#[test]
fn a_member_of_a_turned_group_takes_its_graphic_at_its_size_and_angle() {
    let (mut s, made, a, _) = grouped();
    run(&mut s, "shape.rotate", json!({"ids": [made], "by": 30}));
    let [(graphic, _)] = graphics(&mut s, 1)[..] else { panic!("one graphic") };
    let want = beside(&s, 1, graphic, a);
    let other = new_page(&mut s);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a]}));
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}

#[test]
fn a_member_of_a_mirrored_group_takes_its_graphic() {
    let (mut s, made, a, _) = grouped();
    run(&mut s, "shape.flip", json!({"ids": [made], "axis": "horizontal"}));
    let [(graphic, _)] = graphics(&mut s, 1)[..] else { panic!("one graphic") };
    let want = beside(&s, 1, graphic, a);
    let other = new_page(&mut s);
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    run(&mut s, "edit.paste", json!({"page": other}));
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}

#[test]
fn a_member_of_a_group_in_a_group_takes_its_graphic() {
    let (mut s, made, a, _) = grouped();
    let b = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    group(&mut s, &[made, b]);
    let [(graphic, _)] = graphics(&mut s, 1)[..] else { panic!("one graphic") };
    let want = beside(&s, 1, graphic, a);
    let other = new_page(&mut s);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a]}));
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}

#[test]
fn a_graphic_in_another_group_than_its_shape_goes_with_the_shape() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 5.0);
    let g = gauge(&mut s, a);
    let b = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    group(&mut s, &[g, b]);
    let want = beside(&s, 1, g, a);
    let other = new_page(&mut s);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a]}));
    assert!(graphics(&mut s, 1).is_empty(), "the graphic left with its shape");
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}

#[test]
fn a_group_copied_whole_takes_its_graphic_once() {
    let (mut s, made, _, want) = grouped();
    let other = new_page(&mut s);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [made], "copy": true}));
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}

#[test]
fn a_member_whose_graphic_stands_on_the_page_takes_it() {
    let mut s = blank_session();
    let a = host(&mut s, 2.0, 5.0);
    let g = gauge(&mut s, a);
    let b = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    group(&mut s, &[a, b]);
    let want = beside(&s, 1, g, a);
    let other = new_page(&mut s);
    run(&mut s, "edit.cut", json!({"ids": [a]}));
    assert!(graphics(&mut s, 1).is_empty());
    run(&mut s, "edit.paste", json!({"page": other}));
    assert_graphic(&mut s, other, want);
    check_session(&s).unwrap();
}
