use super::super::{MAX_WORK, Pass, Rewrite, Settings, current_rows, local, old_routes, participants, refresh};
use super::*;
use crate::draw::connectors::{End, attach_connector_above, write_route};
use crate::draw::group::group_shapes;
use crate::draw::rows;
use crate::draw::write_cells;
use diacraft_doc::{CellAddr, CellEdit, Owner, splitmix64};

/// Numbers in turn from a seed.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = splitmix64(self.0);
        u32::try_from(self.0 % u64::from(n)).unwrap()
    }

    /// Some half inches, at most `n` of them.
    fn halves(&mut self, n: u32) -> f64 {
        0.5 * f64::from(self.below(n))
    }

    /// A route for connector `own`: straight, slanted, with one bend, or out past its ends and back. Every place is off the half inches by a little that no other connector has, so
    /// that none ends on a leg of another.
    fn route(&mut self, own: u32) -> Vec<P> {
        let off = 0.007 * f64::from(own);
        let a = (self.halves(24) + off, self.halves(24) + off);
        let b = (a.0 + 0.5 + self.halves(12), if self.below(2) == 0 { a.1 + 0.5 + self.halves(12) } else { a.1 - 0.5 - self.halves(12) });
        match self.below(4) {
            0 => vec![a, (b.0, a.1)],
            // As steep as no other: which of two lines is the flatter says which one jumps.
            1 => vec![a, (b.0, b.1 + 0.0131 * f64::from(own))],
            2 => vec![a, (b.0, a.1), b],
            _ => {
                let out = 12.0 + self.halves(40) + off;
                vec![a, (a.0, out), (b.0, out), b]
            }
        }
    }
}

fn set(doc: &mut Document, sheet: SheetRef, name: &str, value: &str) {
    write_cells(doc, vec![(sheet, CellAddr::direct(name), CellEdit::Value(Value::from_text(value)))]).unwrap();
}

fn sheet_of(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap())
}

/// Gives the connector `id`, which is in no group, the route through `points` of the page.
fn lay(doc: &mut Document, id: u32, points: &[P]) {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let pose = Reader::new(doc).pose(&SheetRef::Shape(at.clone()));
    write_route(doc, 1, &at.path, rows::rows(&local(&rows::polyline(points), &pose), false), &None).unwrap();
}

/// A page of 8 to 23 connectors that cross one another, some flipped, some with a jump code of their own, two of them in a group that is turned, on a page of any code, every one with the
/// jumps a rebuild of all makes. → the connectors that are in no group, each with its number on the page.
fn page_of(numbers: &mut Numbers) -> (Document, Vec<(u32, u32)>) {
    let mut doc = Document::new_blank();
    let mut wires = Vec::new();
    for own in 0..8 + numbers.below(16) {
        let route = numbers.route(own);
        let (a, b) = (route[0], route[route.len() - 1]);
        let id = attach_connector_above(&mut doc, 1, &End::Point { x: a.0, y: a.1 }, &End::Point { x: b.0, y: b.1 }, 0).unwrap().id;
        let sheet = sheet_of(&doc, id);
        for name in ["FlipX", "FlipY"] {
            if numbers.below(4) == 0 {
                set(&mut doc, sheet.clone(), name, "1");
            }
        }
        if numbers.below(4) == 0 {
            set(&mut doc, sheet, "ConLineJumpCode", &numbers.below(5).to_string());
        }
        lay(&mut doc, id, &route);
        wires.push((id, own));
    }
    let code = numbers.below(6).to_string();
    set(&mut doc, SheetRef::Page(1), "LineJumpCode", &code);
    if numbers.below(2) == 0 {
        let pair = [wires.remove(0).0, wires.remove(0).0];
        let group = group_shapes(&mut doc, 1, &pair, 0).unwrap().id;
        let sheet = sheet_of(&doc, group);
        set(&mut doc, sheet, "Angle", "0.3");
    }
    let laid = doc.clone();
    refresh(&mut doc, &laid, 1, &[], true).unwrap();
    (doc, wires)
}

/// The routes to write after `changed` were routed when every route of the page is read for it.
fn with_every_route_read(doc: &Document, before: &Document, changed: &[u32]) -> Vec<Rewrite> {
    let reader = Reader::new(doc);
    let settings = Settings::of_page(&reader, 1);
    let (mut rows_left, mut work) = (MAX_JUMP_ROWS, MAX_WORK);
    let parts = participants(doc, &reader, 1, &mut rows_left, &mut |_, _| true).unwrap();
    if settings.code == 0 && parts.iter().all(|part| part.code == 0) {
        return Vec::new();
    }
    let old = old_routes(before, 1, changed, &mut rows_left).unwrap();
    let (_, affected) = reached(&parts, changed, Some(old), &mut work).unwrap();
    Pass { doc, reader: &reader, page: 1, settings }.routes(&parts, &parts, &affected, &mut work).unwrap().unwrap()
}

fn with_the_near_ones_read(doc: &Document, before: &Document, changed: &[u32]) -> Vec<Rewrite> {
    let reader = Reader::new(doc);
    Pass { doc, reader: &reader, page: 1, settings: Settings::of_page(&reader, 1) }.writes(before, changed, false).unwrap()
}

/// Every connector's rows by their types: where its jumps are among its legs.
fn kinds(doc: &Document) -> Vec<(u32, Vec<String>)> {
    let reader = Reader::new(doc);
    let mut rows_left = MAX_JUMP_ROWS;
    let parts = participants(doc, &reader, 1, &mut rows_left, &mut |_, _| true).unwrap();
    let kind = |row: &Arc<Row>| row.row_type.as_deref().unwrap_or_default().to_owned();
    parts.iter().map(|part| (part.id, current_rows(doc, &part.at).unwrap().iter().map(kind).collect())).collect()
}

/// The box a connector is told by holds its route, and nearly every connector of a page has one. → how many have, of how many.
fn boxes_hold_their_routes(doc: &Document) -> (usize, usize) {
    let reader = Reader::new(doc);
    let nearby = Nearby::of_page(doc, &reader, 1).unwrap();
    let mut rows_left = MAX_JUMP_ROWS;
    let parts = participants(doc, &reader, 1, &mut rows_left, &mut |_, _| true).unwrap();
    let mut told = 0;
    for part in &parts {
        let next = nearby.waiting.iter().find(|next| next.place.id == part.id).unwrap();
        let Some(own) = next.bounds else { continue };
        let route = part.bbox;
        assert!(own.0 <= route.0 && own.1 <= route.1 && own.2 >= route.2 && own.3 >= route.3, "connector {}: {own:?} holds {route:?}", part.id);
        told += 1;
    }
    (told, parts.len())
}

/// On two hundred pages a rebuild that reads the connectors near those that changed writes, row for row, what one that reads every route of the page writes, and leaves each connector with the
/// jumps a rebuild of all gives it.
#[test]
fn the_jumps_made_from_the_near_routes_are_those_made_from_all() {
    let (mut near_rows, mut all_rows, mut told, mut taking_part) = (0, 0, 0, 0);
    for seed in 0..200 {
        let mut numbers = Numbers(seed);
        let (mut doc, wires) = page_of(&mut numbers);
        let before = doc.clone();
        let mut changed = Vec::new();
        for _ in 0..=numbers.below(3) {
            let (id, own) = wires[numbers.below(u32::try_from(wires.len()).unwrap()) as usize];
            let route = numbers.route(own);
            lay(&mut doc, id, &route);
            changed.push(id);
        }
        let boxes = boxes_hold_their_routes(&doc);
        (told, taking_part) = (told + boxes.0, taking_part + boxes.1);
        diacraft_doc::work::reset();
        let near = with_the_near_ones_read(&doc, &before, &changed);
        near_rows += diacraft_doc::work::rows_merged();
        diacraft_doc::work::reset();
        let all = with_every_route_read(&doc, &before, &changed);
        all_rows += diacraft_doc::work::rows_merged();
        assert_eq!(near, all, "page {seed}, connectors {changed:?} changed");
        let mut every = doc.clone();
        refresh(&mut doc, &before, 1, &changed, false).unwrap();
        refresh(&mut every, &before, 1, &[], true).unwrap();
        assert_eq!(kinds(&doc), kinds(&every), "page {seed}, connectors {changed:?} changed");
    }
    assert!(4 * told > 3 * taking_part, "{told} of {taking_part} connectors are told by their box");
    assert!(near_rows < all_rows, "{near_rows} rows read, {all_rows} on the pages");
}

/// With the line jumps of a page off, and no connector with a code of its own, no route is read.
#[test]
fn a_page_with_its_line_jumps_off_has_no_route_read() {
    let mut doc = Document::new_blank();
    let mut line =
        |from: P, to: P| attach_connector_above(&mut doc, 1, &End::Point { x: from.0, y: from.1 }, &End::Point { x: to.0, y: to.1 }, 0).unwrap().id;
    let (level, upright) = (line((1.0, 2.0), (5.0, 2.0)), line((3.0, 1.0), (3.0, 5.0)));
    lay(&mut doc, level, &[(1.0, 2.0), (5.0, 2.0)]);
    lay(&mut doc, upright, &[(3.0, 1.0), (3.0, 5.0)]);
    for (code, own, routes) in [("0", "0", 0), ("0", "2", 1), ("1", "0", 1)] {
        set(&mut doc, SheetRef::Page(1), "LineJumpCode", code);
        let sheet = sheet_of(&doc, level);
        set(&mut doc, sheet, "ConLineJumpCode", own);
        diacraft_doc::work::reset();
        let writes = with_the_near_ones_read(&doc, &doc.clone(), &[level, upright]);
        assert_eq!(writes.len(), routes, "the page's code {code}, the connector's {own}");
        assert_eq!(diacraft_doc::work::rows_merged() == 0, routes == 0, "the page's code {code}, the connector's {own}");
    }
}

/// A route of more rows than are looked at, and numbers past those there are, give no box: the connector is read.
#[test]
fn a_long_route_and_a_number_past_all_others_give_no_box() {
    let mut doc = Document::new_blank();
    let id = attach_connector_above(&mut doc, 1, &End::Point { x: 1.0, y: 1.0 }, &End::Point { x: 5.0, y: 3.0 }, 0).unwrap().id;
    let told = |doc: &Document| Nearby::of_page(doc, &Reader::new(doc), 1).unwrap().waiting[0].bounds.is_some();
    assert!(!told(&doc), "a connector with no route");
    let zigzag = |n: u32| -> Vec<P> { (0..n).map(|k| (1.0 + 0.01 * f64::from(k), 1.0 + f64::from(k % 2))).collect() };
    lay(&mut doc, id, &zigzag(256));
    assert!(told(&doc));
    lay(&mut doc, id, &zigzag(257));
    assert!(!told(&doc), "a row more than are looked at");
    assert_eq!(turned_reach((-3.0, 4.0), 0.0), Some((3.0, 4.0)));
    let quarter = turned_reach((-3.0, 4.0), std::f64::consts::FRAC_PI_2).unwrap();
    assert!((quarter.0 - 4.0).abs() < 1.0e-12 && (quarter.1 - 3.0).abs() < 1.0e-12, "{quarter:?}");
    for off in [(f64::MAX, f64::MAX), (f64::INFINITY, 0.0), (0.0, f64::NAN)] {
        assert_eq!(turned_reach(off, 0.7), None, "{off:?}");
    }
}
