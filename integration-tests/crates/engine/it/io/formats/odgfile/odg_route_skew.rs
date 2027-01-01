//! `draw:line-skew` of a right-angled connector: LibreOffice works out the route of one that is glued at both ends itself, so a save says how far each leg DiaCraft draws stands from
//! LibreOffice's place for it. The numbers are those of the vectors, on the page in centimetres, y down.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_file::{assert_reopens_as_saved, assert_saves_again_as_no_edit, save};
use super::odg_untouched_routes::{attr_of, connector_named, elements, number_of, page_corners, same_route};
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, read_back, rect_on};
use crate::support::stencil_box::stencil_box;
use crate::{blank_session, run};

/// The height of the page of a hand-made drawing, A4, in centimetres.
const A4: f64 = 29.7;

/// The height of the page of a new drawing in [`native`], in centimetres.
const NEW: f64 = 27.94;

/// The rows of the side middles of a shape of a hand-made `.odg`.
const TOP: u32 = 0;
const LEFT: u32 = 1;
const BOTTOM: u32 = 2;
const RIGHT: u32 = 3;

const A: Frame = (3.0, 4.0, 4.0, 2.0);
const B: Frame = (12.0, 9.0, 4.0, 2.0);

type Frame = (f64, f64, f64, f64);

/// Two shapes with no line, `a` and `b`, in a hand-made `.odg`, and the connector `K` from the row `from` of the first to the row `to` of the second.
fn joined(dir: &Dir, (a, from): (Frame, u32), (b, to): (Frame, u32)) -> Session {
    let mut s = open_drawing(dir, &Drawing::new().page(&[rect_on("gr2", "A", a, ""), rect_on("gr2", "B", b, "")].concat()));
    join(&mut s, ("A", from), ("B", to));
    s
}

fn join(s: &mut Session, (a, from): (&str, u32), (b, to): (&str, u32)) {
    let (a, b) = (id_of(s.document().unwrap(), 0, a), id_of(s.document().unwrap(), 0, b));
    let made = run(s, "connector.add", json!({ "from": { "id": a, "point": from }, "to": { "id": b, "point": to } }));
    let id = made["id"].as_u64().unwrap();
    run(s, "connector.style", json!({ "style": "right_angle", "ids": [id] }));
    run(s, "shape.rename", json!({ "id": id, "name": "K" }));
}

/// Moves the leg `leg` of `K` to the line `to`, in centimetres from the left or, for a level leg, from the top of a page `height` high.
fn put_leg(s: &mut Session, leg: u32, to: f64, height: Option<f64>) {
    let id = id_of(s.document().unwrap(), 0, "K");
    let to = height.map_or(to, |height| height - to) / 2.54;
    run(s, "connector.edit_path", json!({ "id": id, "leg": leg, "to": to, "snap": false }));
}

/// The corners of the route of `K` in centimetres, y down, on a page `height` high, to a thousandth.
fn corners(s: &Session, height: f64) -> Vec<(f64, f64)> {
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    page_corners(s.document().unwrap(), "K").iter().map(|(x, y)| (round(x * 2.54), round(height - y * 2.54))).collect()
}

/// `draw:line-skew` of `K` in the file `name`.
fn skew(dir: &Dir, name: &str) -> Option<String> {
    attr_of(&connector_named(&content_of(&dir.read(name)), "K"), "draw:line-skew")
}

/// That the file `name` reads back with the route the session draws, and that saving it again is no edit.
#[track_caller]
fn assert_trip(dir: &Dir, s: &mut Session, name: &str) {
    let (back, report) = read_back(&dir.read(name));
    assert_eq!(report.warnings, Vec::<String>::new());
    let (made, read) = (page_corners(s.document().unwrap(), "K"), page_corners(&back, "K"));
    assert!(same_route(&made, &read), "{made:?} reads back as {read:?}");
    assert_reopens_as_saved(dir, s, name, 0);
    assert_saves_again_as_no_edit(dir, s, name);
}

/// The free legs of the route `corners`, between its first leg and its last: the x of an upright one, the y of a level one.
fn free_legs(corners: &[(f64, f64)]) -> Vec<f64> {
    let legs: Vec<f64> = corners.windows(2).map(|at| if (at[0].0 - at[1].0).abs() < 0.001 { at[0].0 } else { at[0].1 }).collect();
    legs[1..legs.len() - 1].to_vec()
}

/// That `said` is how far each free leg of the route `corners` stands from its place in `own`, where LibreOffice has it with no skew, to a hundredth of a millimetre and its rounding.
#[track_caller]
fn assert_skew_from(own: &[f64], corners: &[(f64, f64)], said: Option<&str>, name: &str) {
    let legs = free_legs(corners);
    assert_eq!(legs.len(), own.len(), "{name}: {corners:?}");
    let values: Vec<f64> = said.unwrap_or_default().split_whitespace().map(|v| v.strip_suffix("cm").unwrap().parse().unwrap()).collect();
    let near = |i: usize| (values.get(i).unwrap_or(&0.0) - (legs[i] - own[i])).abs() < 0.0025;
    assert!(!values.is_empty() && values.len() <= own.len() && (0..own.len()).all(near), "{name}: {said:?} for {corners:?} from {own:?}");
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path(name) }))
}

/// A new drawing with the two boxes of V197 from the stencil, which have connection points of their own and a line, and a connector from the right side of the first to the left side of the
/// second.
fn native() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({ "width": 8.5, "height": 11 }));
    let ids = [A, B].map(|(x, y, w, h)| stencil_box(&mut s, [[x / 2.54, (NEW - y - h) / 2.54], [(x + w) / 2.54, (NEW - y) / 2.54]]));
    for (id, name) in ids.into_iter().zip(["A", "B"]) {
        run(&mut s, "shape.rename", json!({ "id": id, "name": name }));
    }
    join(&mut s, ("A", 1), ("B", 3));
    s
}

/// What a person does: two boxes from the stencil, a connector, its middle leg moved by hand, Save As. Then the leg is moved back, and then a box is moved, each saved into the file.
#[test]
fn a_middle_leg_moved_by_hand_stands_there_in_libreoffice_too() {
    let dir = Dir::new();
    let mut s = native();
    save_as(&mut s, &dir, "k.odg");
    // A connector of DiaCraft's turns 0.476 cm from its begin, and LibreOffice one half way, at 9.5 cm.
    assert_eq!(corners(&s, NEW), [(7.0, 5.0), (7.476, 5.0), (7.476, 10.0), (12.0, 10.0)]);
    assert_eq!(skew(&dir, "k.odg").as_deref(), Some("-2.024cm"), "how far its leg stands from LibreOffice's");
    put_leg(&mut s, 1, 8.5, None);
    save(&mut s);
    assert_eq!(corners(&s, NEW), [(7.0, 5.0), (8.5, 5.0), (8.5, 10.0), (12.0, 10.0)]);
    assert_eq!(skew(&dir, "k.odg").as_deref(), Some("-1cm"), "saved into the file");
    assert_trip(&dir, &mut s, "k.odg");
    save_as(&mut s, &dir, "new.odg");
    assert_eq!(skew(&dir, "new.odg").as_deref(), Some("-1cm"), "saved as another file");
    put_leg(&mut s, 1, 9.5, None);
    save(&mut s);
    assert_eq!(skew(&dir, "new.odg"), None, "moved back");
    assert_trip(&dir, &mut s, "new.odg");
}

/// The first save of a drawing as an `.odg` writes the whole file from the model.
#[test]
fn a_first_save_has_the_skew_of_a_leg_moved_before_it() {
    let dir = Dir::new();
    let mut s = native();
    put_leg(&mut s, 1, 8.5, None);
    save_as(&mut s, &dir, "k.odg");
    assert_eq!(skew(&dir, "k.odg").as_deref(), Some("-1cm"));
    assert_trip(&dir, &mut s, "k.odg");
}

/// A flat file has the markup of a package in one part. Only Save writes one, into the file the drawing was opened from.
#[test]
fn a_flat_file_says_the_same() {
    let dir = Dir::new();
    let boxes = [rect_on("gr2", "A", A, ""), rect_on("gr2", "B", B, "")].concat();
    let mut s = open_bytes_in(&dir, "k.fodg", &Drawing::new().page(&boxes).flat_bytes());
    join(&mut s, ("A", RIGHT), ("B", LEFT));
    for (to, wanted) in [(8.5, Some("-1cm")), (10.25, Some("0.75cm")), (9.5, None)] {
        put_leg(&mut s, 1, to, None);
        save(&mut s);
        let flat = String::from_utf8(dir.read("k.fodg")).unwrap();
        assert_eq!(attr_of(&connector_named(&flat, "K"), "draw:line-skew").as_deref(), wanted, "the leg at {to}");
        assert_trip(&dir, &mut s, "k.fodg");
    }
}

#[test]
fn a_box_moved_afterwards_gives_new_numbers() {
    let dir = Dir::new();
    let mut s = native();
    put_leg(&mut s, 1, 8.5, None);
    save_as(&mut s, &dir, "k.odg");
    let b = id_of(s.document().unwrap(), 0, "B");
    run(&mut s, "shape.move", json!({ "ids": [b], "dx": 2.0 / 2.54, "dy": 0 }));
    save(&mut s);
    let route = corners(&s, NEW);
    let [(start, _), (leg, _), _, (end, _)] = route[..] else { panic!("{route:?}") };
    assert_eq!((start, end), (7.0, 14.0));
    let by = ((leg - 10.5) * 1000.0).round() / 1000.0;
    assert!(by < -0.5, "the leg is still the hand's: {route:?}");
    assert_eq!(skew(&dir, "k.odg"), Some(format!("{by}cm")), "from the middle between the boxes, now x 10.5");
    assert_trip(&dir, &mut s, "k.odg");
}

/// DiaCraft goes round a shape a quarter of an inch away and LibreOffice half a centimetre, so such a route has a skew with no edit by hand. The legs beside each name are LibreOffice's own, as the
/// vectors have them.
#[test]
fn a_route_round_a_box_keeps_diacrafts_room() {
    for (name, (a, from), (b, to), own) in [
        ("V198", (A, RIGHT), (B, RIGHT), &[16.5][..]),
        ("V199", (A, TOP), ((12.0, 4.0, 4.0, 2.0), TOP), &[3.5]),
        ("V202", (A, RIGHT), (B, BOTTOM), &[9.5, 11.5]),
        ("V203", (A, TOP), (B, LEFT), &[3.5, 9.5]),
        ("V204", (A, TOP), (B, BOTTOM), &[3.5, 9.5, 11.5]),
    ] {
        let dir = Dir::new();
        let mut s = joined(&dir, (a, from), (b, to));
        save(&mut s);
        assert_skew_from(own, &corners(&s, A4), skew(&dir, "a.odg").as_deref(), name);
        assert_trip(&dir, &mut s, "a.odg");
    }
}

/// A person puts an end of a connector that has a skew in the file on another point, save after save: the skew in the file is the one of the new route each time, and goes where there is none to
/// say.
#[test]
fn an_end_put_on_another_point_gives_the_skew_of_the_new_route() {
    let dir = Dir::new();
    let mut s = joined(&dir, (A, RIGHT), (B, RIGHT));
    save(&mut s);
    assert_skew_from(&[16.5], &corners(&s, A4), skew(&dir, "a.odg").as_deref(), "right to right");
    let [k, b] = ["K", "B"].map(|name| id_of(s.document().unwrap(), 0, name));
    for (point, own) in [(BOTTOM, &[9.5, 11.5][..]), (TOP, &[]), (RIGHT, &[16.5])] {
        run(&mut s, "connector.reconnect", json!({ "id": k, "end": "end", "target": { "id": b, "point": point } }));
        save(&mut s);
        let said = skew(&dir, "a.odg");
        if own.is_empty() {
            assert_eq!(said, None, "point {point}: {:?}", corners(&s, A4));
        } else {
            assert_skew_from(own, &corners(&s, A4), said.as_deref(), &format!("point {point}"));
        }
        assert_trip(&dir, &mut s, "a.odg");
    }
}

/// Whose level leg a person moves: more than 0 is down the page.
#[test]
fn a_level_leg_moved_down_has_a_skew_above_0() {
    let dir = Dir::new();
    let mut s = joined(&dir, (A, TOP), ((12.0, 4.0, 4.0, 2.0), TOP));
    put_leg(&mut s, 1, 3.8, Some(A4));
    save(&mut s);
    assert_eq!(corners(&s, A4), [(5.0, 4.0), (5.0, 3.8), (14.0, 3.8), (14.0, 4.0)]);
    assert_eq!(skew(&dir, "a.odg").as_deref(), Some("0.3cm"));
    assert_trip(&dir, &mut s, "a.odg");
}

/// The box `A` of [`rect_on`] listing its glue points as DiaCraft's Rectangle does, the middles of the bottom, the right, the top and the left side as ids 4 to 7, and `more`; `place` stands for
/// its `svg:x` and `svg:y`, and `mirror` is on its geometry.
fn listing(place: &str, mirror: &str, (more, angle): (&str, &str)) -> String {
    let listed = format!(
        r#"<draw:enhanced-geometry {mirror} draw:glue-points="10800 21600 21600 10800 10800 0 0 10800{more}" draw:glue-point-leaving-directions="90 0 270 180{angle}" "#
    );
    let made = rect_on("gr2", "A", A, "").replace(r#"svg:x="3cm" svg:y="4cm""#, place).replace("<draw:enhanced-geometry ", &listed);
    assert!(made.contains(place) && made.contains("21600 21600 10800"), "{made}");
    made
}

/// LibreOffice leaves a listed point by the nearest side of the box as it stands on the page. DiaCraft's route does too for a box turned or flipped as DiaCraft makes it, and not for
/// a point whose angle says another side than the nearest.
#[test]
fn a_box_turned_or_flipped_has_a_skew_from_the_side_it_shows() {
    let upright = r#"svg:x="3cm" svg:y="4cm""#;
    for (name, a, row, own) in [
        ("V211", listing(r#"draw:transform="rotate (1.0471975511966) translate (3.134cm 6.2321cm)""#, "", ("", "")), 5, Some(&[2.267, 9.434][..])),
        ("V212", listing(upright, r#"draw:mirror-horizontal="true""#, ("", "")), 5, Some(&[2.5])),
        ("V213", listing(upright, "", (" 7560 6480", " 0")), 8, None),
        ("V213, its angle up", listing(upright, "", (" 7560 6480", " 270")), 8, Some(&[3.5, 9.5])),
    ] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&[a, rect_on("gr2", "B", B, "")].concat()));
        join(&mut s, ("A", row), ("B", LEFT));
        save(&mut s);
        let said = skew(&dir, "a.odg");
        match own {
            Some(own) => assert_skew_from(own, &corners(&s, A4), said.as_deref(), name),
            None => assert_eq!(said, None, "{name}: {:?}", corners(&s, A4)),
        }
        assert_trip(&dir, &mut s, "a.odg");
    }
}

/// LibreOffice's own route has two legs, and no skew gives it more.
#[test]
fn a_route_no_skew_can_say_has_none() {
    let dir = Dir::new();
    let mut s = joined(&dir, (A, RIGHT), (B, TOP));
    save(&mut s);
    assert_eq!((corners(&s, A4).len(), skew(&dir, "a.odg")), (3, None));
    assert_trip(&dir, &mut s, "a.odg");
}

#[test]
fn a_straight_and_a_curved_connector_have_none() {
    for style in ["straight", "curved"] {
        let dir = Dir::new();
        let mut s = native();
        put_leg(&mut s, 1, 8.5, None);
        save_as(&mut s, &dir, "k.odg");
        assert!(skew(&dir, "k.odg").is_some());
        let k = id_of(s.document().unwrap(), 0, "K");
        run(&mut s, "connector.style", json!({ "style": style, "ids": [k] }));
        save(&mut s);
        assert_eq!(skew(&dir, "k.odg"), None, "{style}: saved into the file");
        save_as(&mut s, &dir, "new.odg");
        assert_eq!(skew(&dir, "new.odg"), None, "{style}: saved as another");
    }
}

/// A person copies the boxes and the connector: the copy is a new connector beside the one of the file.
#[test]
fn a_connector_added_to_a_file_has_its_own() {
    let dir = Dir::new();
    let mut s = native();
    save_as(&mut s, &dir, "k.odg");
    let ids: Vec<u32> = ["A", "B", "K"].iter().map(|name| id_of(s.document().unwrap(), 0, name)).collect();
    run(&mut s, "shape.duplicate", json!({ "ids": ids }));
    let copy = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().clone();
    assert!(number_of(&copy, "BeginX").is_finite(), "the copy of the connector is the last shape");
    let leg = number_of(&copy, "BeginX") + 1.5 / 2.54;
    run(&mut s, "connector.edit_path", json!({ "id": copy.id, "leg": 1, "to": leg, "snap": false }));
    save(&mut s);
    let skews: Vec<_> = elements(&content_of(&dir.read("k.odg")), "draw:connector").iter().map(|tag| attr_of(tag, "draw:line-skew")).collect();
    assert_eq!(skews, ["-2.024cm", "-1cm"].map(|skew| Some(skew.to_owned())));
    assert_saves_again_as_no_edit(&dir, &mut s, "k.odg");
}
