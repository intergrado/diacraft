use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use super::*;
use crate::draw::container::swimlane::{self, PartInfo, StructureInfo};
use crate::draw::page_mut;

fn pool(dir: Dir, lanes: Vec<(&str, f64)>) -> Pool<'_> {
    Pool { dir, left: 1.0, top: 7.0, width: 6.0, height: 4.0, strip: BAND_INCHES, name: "Shop", lanes, inch: 1.0 }
}

fn described(pool: &Pool<'_>) -> (Document, StructureInfo) {
    let mut doc = Document::new_blank();
    let (made, created) = shapes(pool, 4).unwrap();
    assert_eq!((created.frame, created.lane_list, created.lanes.len()), (4, 5, pool.lanes.len()));
    let page = page_mut(&mut doc, 1).unwrap();
    made.into_iter().for_each(|shape| page.push_shape(Arc::new(shape)));
    diacraft_calc::commit(&mut doc, &diacraft_calc::Budget::default(), diacraft_calc::EvalOptions::default());
    let told = swimlane::describe(&doc, 1).unwrap().remove(0);
    (doc, told)
}

fn near(a: &[f64; 4], b: [f64; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-9)
}

#[test]
fn a_pool_has_the_lanes_it_is_made_with_either_way() {
    let down = vec![("One", 1.0), ("Two", 3.0)];
    let (doc, told) = described(&pool(Dir::Down, down));
    doc.validate().unwrap();
    assert!(told.pool && told.dir == Dir::Down && near(&told.rect.unwrap(), [1.0, 3.0, 7.0, 7.0]), "{told:?}");
    let left = 1.0 + BAND_INCHES;
    let wanted = [("One", [left, 6.0, 7.0, 7.0]), ("Two", [left, 3.0, 7.0, 6.0])];
    let same = |lanes: &[PartInfo], wanted: &[(&str, [f64; 4])]| {
        lanes.len() == wanted.len() && lanes.iter().zip(wanted).all(|(lane, (text, rect))| lane.text == *text && near(&lane.rect.unwrap(), *rect))
    };
    assert!(same(&told.lanes, &wanted), "{:?}", told.lanes);
    let (doc, told) = described(&pool(Dir::Across, vec![("One", 2.0), ("Two", 4.0)]));
    doc.validate().unwrap();
    let top = 7.0 - BAND_INCHES;
    let wanted = [("One", [1.0, 3.0, 3.0, top]), ("Two", [3.0, 3.0, 7.0, top])];
    assert!(told.pool && told.dir == Dir::Across && same(&told.lanes, &wanted), "{told:?}");
}

/// A pool made with its lanes side by side is the one a pool made the other way is when it is turned.
#[test]
fn a_pool_made_upright_is_a_level_one_turned() {
    let (_, made) = described(&Pool { width: 4.0, height: 6.0, ..pool(Dir::Across, vec![("One", 1.0), ("Two", 3.0)]) });
    let (mut doc, level) = described(&pool(Dir::Down, vec![("One", 1.0), ("Two", 3.0)]));
    swimlane::set_orientation(&mut doc, 1, level.lane_list, Dir::Across).unwrap();
    let turned = swimlane::describe(&doc, 1).unwrap().remove(0);
    let boxes = |told: &StructureInfo| told.lanes.iter().map(|lane| lane.rect.unwrap()).chain(told.rect).collect::<Vec<_>>();
    assert!(boxes(&made).iter().zip(boxes(&turned)).all(|(a, b)| near(a, b)), "{made:?}\n{turned:?}");
    assert_eq!((made.dir, made.pool), (turned.dir, turned.pool));
    assert!((made.length - turned.length).abs() < 1.0e-9, "{} {}", made.length, turned.length);
    let sides = |told: &StructureInfo| told.lanes.iter().map(|lane| lane.heading).collect::<Vec<_>>();
    assert_eq!(sides(&made), sides(&turned));
}

/// The number the cell `addr` of the shape `id` holds.
fn held(doc: &Document, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(1), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// Each lane's label strip is half an inch whatever the pool's own is, and the frame and the lanes hold the strip they draw, so that a layout keeps it.
#[test]
fn a_lanes_strip_is_half_an_inch_and_the_frame_and_the_lanes_hold_the_strip_they_draw() {
    let (doc, told) = described(&Pool { strip: 0.4, ..pool(Dir::Down, vec![("One", 1.0), ("Two", 3.0)]) });
    let row = CellAddr::in_row("User", None, RowKey::name("DiaCraftContainerBand"), "Value");
    let strips = |id: u32| (held(&doc, id, &row), held(&doc, id, &CellAddr::direct("TxtHeight")));
    let near = |found: Option<f64>, want: f64| found.is_some_and(|n| (n - want).abs() < 1.0e-6);
    let frame = strips(told.frame.unwrap());
    assert!(near(frame.0, 0.4) && near(frame.1, 0.4), "the frame: {frame:?}");
    for lane in &told.lanes {
        let found = strips(lane.id);
        assert!(near(found.0, 0.5) && near(found.1, 0.5), "lane {}: {found:?}", lane.id);
    }
}

#[test]
fn a_pool_past_the_last_id_is_not_made() {
    assert!(shapes(&pool(Dir::Down, vec![("", 4.0)]), u32::MAX - 2).is_some());
    assert!(shapes(&pool(Dir::Down, vec![("", 4.0)]), u32::MAX - 1).is_none());
}
