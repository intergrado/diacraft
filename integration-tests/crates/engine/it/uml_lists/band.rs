//! The band below a UML class that joins a Member: a length of the screen, 22 points deep at the zoom of the gesture, and 100 % where a command names
//! none. Lengths are paper millimetres; a page at 1:1 has them as its cells' own.

use diacraft_engine::draw::container::list_place;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::container::classifier_lists::{
    CENSUS_BOTTOM, CENSUS_MID, at, census_class, census_session, dropped_mm, items, middle_mm, names_no_list,
};
use crate::draw::shapes::edit::doc;
use crate::run;

/// Screen points to a paper inch: at 100 % zoom and at the zooms of the readings.
pub(crate) const AT_100: f64 = 96.0;
const AT_51: f64 = 96.0 * 0.51;
pub(crate) const AT_62: f64 = 96.0 * 0.62;
const AT_203: f64 = 96.0 * 2.03;

/// The paper millimetres that `points` screen points are at `zoom`.
fn points_mm(points: f64, zoom: f64) -> f64 {
    points / zoom * 25.4
}

/// What, the zoom the command names, how far below the Class's bottom edge the Member's middle goes, and whether it joins.
fn cases() -> Vec<(&'static str, Option<f64>, f64, bool)> {
    vec![
        ("203 %, 6 mm", Some(AT_203), 6.0, false),
        ("62 %, 9.152 mm", Some(AT_62), 9.152, true),
        ("62 %, 28 points", Some(AT_62), points_mm(28.0, AT_62), false),
        ("51 %, 23.2 points", Some(AT_51), points_mm(23.2, AT_51), false),
        ("62 %, 21 points", Some(AT_62), points_mm(21.0, AT_62), true),
        ("51 %, 21 points", Some(AT_51), points_mm(21.0, AT_51), true),
        ("no zoom, 5 mm", None, 5.0, true),
        ("no zoom, 7 mm", None, 7.0, false),
        ("100 %, 21 points", Some(AT_100), points_mm(21.0, AT_100), true),
        ("100 %, 23 points", Some(AT_100), points_mm(23.0, AT_100), false),
    ]
}

fn mm(v: f64) -> f64 {
    v / 25.4
}

fn id_of(answer: &Json) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// `params` with the plain `zoom` of the gesture, where one is named.
fn zoomed(mut params: Json, zoom: Option<f64>) -> Json {
    if let Some(zoom) = zoom {
        params["zoom"] = json!(zoom);
    }
    params
}

fn drop_member(s: &mut Session, (x, y): (f64, f64), zoom: Option<f64>) -> u32 {
    id_of(&run(s, "shape.drop", zoomed(json!({"master": "uml-class.member", "page": 1, "x": mm(x), "y": mm(y)}), zoom)))
}

/// Drops the master with its middle at `(x, y)` paper millimetres, by a gesture at 62 % zoom, the zoom of the readings of the band.
pub(crate) fn drop_at_62(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    id_of(&run(s, "shape.drop", zoomed(json!({"master": master, "page": 1, "x": mm(x), "y": mm(y)}), Some(AT_62))))
}

/// A Member away from every Class, in the drawing as the command leaves it.
fn free_member(s: &mut Session) -> u32 {
    dropped_mm(s, "uml-class.member", (220.0, 80.0))
}

/// The distances that take the middle of `id` to `(x, y)`, in paper inches.
fn towards(s: &Session, id: u32, (x, y): (f64, f64)) -> (f64, f64) {
    let now = middle_mm(s, id);
    (mm(x - now.0), mm(y - now.1))
}

/// Moves the shape so that its middle is at `to` (paper millimetres), by a gesture that names `zoom`, or none.
pub(crate) fn move_to(s: &mut Session, id: u32, to: (f64, f64), zoom: Option<f64>) {
    let by = towards(s, id, to);
    run(s, "shape.move", zoomed(json!({"ids": [id], "dx": by.0, "dy": by.1}), zoom));
}

#[test]
fn a_member_dropped_in_the_band_joins_by_the_zoom_of_the_gesture() {
    for (what, zoom, below, joins) in cases() {
        let mut s = census_session();
        let class = census_class(&mut s);
        let was = items(&mut s, class).len();
        let new = drop_member(&mut s, (CENSUS_MID, CENSUS_BOTTOM - below), zoom);
        assert_eq!(items(&mut s, class).contains(&new), joins, "{what}: {below} mm below");
        assert_eq!(items(&mut s, class).len(), was + usize::from(joins), "{what}");
        assert_eq!(names_no_list(&s, new), !joins, "{what}");
    }
}

#[test]
fn a_member_moved_into_the_band_joins_by_the_zoom_of_the_gesture() {
    for (what, zoom, below, joins) in cases() {
        let mut s = census_session();
        let class = census_class(&mut s);
        let free = free_member(&mut s);
        move_to(&mut s, free, (CENSUS_MID, CENSUS_BOTTOM - below), zoom);
        assert_eq!(items(&mut s, class).contains(&free), joins, "{what}: {below} mm below");
    }
}

#[test]
fn the_place_a_drag_shows_below_a_class_is_named_by_the_same_depth() {
    // A command that names no zoom counts at 100 %, and so does a question that names 100 %.
    for (what, zoom, below, joins) in cases() {
        let mut s = census_session();
        let class = census_class(&mut s);
        let middle = (mm(CENSUS_MID), mm(CENSUS_BOTTOM - below));
        let place = list_place(doc(&s), 1, middle, &["Member"], &[], zoom.unwrap_or(AT_100)).unwrap();
        assert_eq!(place.map(|p| p.list), joins.then_some(class), "{what}: {below} mm below");
    }
}

#[test]
fn a_free_member_duplicated_into_the_band_joins_by_the_zoom_of_the_gesture() {
    for (what, zoom, below, joins) in cases() {
        let mut s = census_session();
        let class = census_class(&mut s);
        let free = free_member(&mut s);
        let by = towards(&s, free, (CENSUS_MID, CENSUS_BOTTOM - below));
        let made = run(&mut s, "shape.duplicate", zoomed(json!({"ids": [free], "dx": by.0, "dy": by.1}), zoom));
        let copy = u32::try_from(made["ids"][0].as_u64().unwrap()).unwrap();
        assert_eq!(items(&mut s, class).contains(&copy), joins, "{what}: {below} mm below");
    }
}

#[test]
fn the_band_is_a_length_of_the_screen_on_a_page_of_1_to_10_too() {
    // Beyond the range of eight the Class keeps its size on paper. Drops are given in paper inches, and the box is read in drawing units.
    for (zoom, below, joins) in [(Some(AT_203), 6.0, false), (Some(AT_62), 9.152, true), (None, 5.0, true), (None, 7.0, false)] {
        let mut s = census_session();
        run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 10.0, "drawing_unit": "mm"}));
        let class = census_class(&mut s);
        let bottom = at(&s, class).1 / 10.0 * 25.4;
        let new = drop_member(&mut s, (CENSUS_MID, bottom - below), zoom);
        assert_eq!(items(&mut s, class).contains(&new), joins, "{zoom:?}: {below} mm on paper below");
    }
}

#[test]
fn an_item_moved_into_its_own_lists_band_stays_by_the_same_depth() {
    for (zoom, stays) in [(Some(AT_62), true), (Some(AT_203), false), (None, false)] {
        let mut s = census_session();
        let class = census_class(&mut s);
        let first = items(&mut s, class)[0];
        move_to(&mut s, first, (CENSUS_MID, CENSUS_BOTTOM - 6.0), zoom);
        assert_eq!(items(&mut s, class).contains(&first), stays, "{zoom:?}");
    }
}

#[test]
fn the_zoom_of_snap_counts_where_the_command_names_no_zoom_of_its_own() {
    let cases = [
        ("snap.zoom at 203 %", json!({"zoom": AT_203}), None, 6.0, false),
        ("snap.zoom at 62 %", json!({"zoom": AT_62}), None, 9.152, true),
        ("zoom wins over snap.zoom", json!({"zoom": AT_203}), Some(AT_62), 9.152, true),
    ];
    for (what, snap, zoom, below, joins) in cases {
        let mut s = census_session();
        run(&mut s, "snap.set", json!({"snap": false}));
        let class = census_class(&mut s);
        let mut params = json!({"master": "uml-class.member", "page": 1, "x": mm(CENSUS_MID), "y": mm(CENSUS_BOTTOM - below)});
        params["snap"] = snap;
        let new = id_of(&run(&mut s, "shape.drop", zoomed(params, zoom)));
        assert_eq!(items(&mut s, class).contains(&new), joins, "{what}");
    }
}

#[test]
fn a_zoom_that_is_no_number_above_0_is_refused_in_words() {
    let mut s = census_session();
    let free = free_member(&mut s);
    for zoom in [json!(0), json!(-1), json!("big"), json!([1])] {
        for (command, mut params) in [
            ("shape.drop", json!({"master": "uml-class.member", "page": 1, "x": 2.0, "y": 2.0})),
            ("shape.move", json!({"ids": [free], "dx": 1.0, "dy": 0.0})),
            ("shape.duplicate", json!({"ids": [free]})),
        ] {
            params["zoom"] = zoom.clone();
            let refused = s.execute(command, &params);
            let words = match &refused {
                Err(EngineError::BadParams { msg, .. }) => msg.clone(),
                other => panic!("{command} with a zoom of {zoom}: {other:?}"),
            };
            assert!(words.contains("`zoom` must be a number above 0"), "{command} with a zoom of {zoom}: {words}");
        }
    }
}
