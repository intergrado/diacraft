//! The further dimensions of the baselines and the multi-ordinates (S-R10, SV4): the second to the fourth show, each with its lines and its number, only while the
//! handle of each stands past the end of the first.

use diacraft_doc::{Member, RowKey, ShapeRef, TextPart};

use super::*;
use crate::draw::{Reader, shown_parts_with};

/// The four baselines, and how long each is at its drop, in millimetres.
const BASELINES: [(&str, f64); 4] = [
    ("dimensioning-engineering.horizontal-baseline", 25.0),
    ("dimensioning-engineering.vertical-baseline", 25.0),
    ("dimensioning-architectural.horizontal-baseline", 25.4),
    ("dimensioning-architectural.vertical-baseline", 25.0),
];

/// The two multi-ordinates.
const ORDINATES: [(&str, f64); 2] =
    [("dimensioning-engineering.ordinate-multi-horizontal", 25.0), ("dimensioning-engineering.ordinate-multi-vertical", 25.0)];

const HORIZONTAL: &str = "dimensioning-engineering.horizontal-baseline";
const MULTI: &str = "dimensioning-engineering.ordinate-multi-horizontal";

/// The handles of the ends of the second to the fourth dimension.
const ENDS: [&str; 3] = ["Row_1", "Row_2", "Row_3"];

/// The handle of the height of the first line of a baseline, and of the numbers of a multi-ordinate.
const HEIGHT: &str = "Row_4";

/// The handle of the height of the second line of a baseline.
const SECOND_HEIGHT: &str = "Row_5";

/// How far above its line the lower edge of a number stands, in millimetres: 2 pt.
const CLEAR: f64 = 2.0 / 72.0 * MM;

/// A number that shows: its words, where the middle of its block stands in the frame of the dimension and how wide and high the block is, in millimetres, and how it is turned on the page, in
/// degrees.
#[derive(Clone, Debug)]
pub(super) struct Number {
    pub(super) says: String,
    pub(super) at: P,
    pub(super) wide: f64,
    high: f64,
    pub(super) turn: f64,
    size_pt: f64,
}

fn all() -> impl Iterator<Item = (&'static str, f64)> {
    BASELINES.into_iter().chain(ORDINATES)
}

fn put(master: &str) -> (Session, u32) {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, master, AT);
    (s, id)
}

pub(super) fn place(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(1), id).unwrap()
}

/// The numbers that show on the dimension `id`, on the shape itself and on its members, the least first.
pub(super) fn numbers(s: &Session, id: u32) -> Vec<Number> {
    let reader = Reader::new(s.document().unwrap());
    let top = place(s, id);
    let (mut found, mut left) = (Vec::new(), vec![top.clone()]);
    while let Some(at) = left.pop() {
        for member in reader.resolver().effective_members(&at).unwrap_or_default() {
            let (Member::Local(child) | Member::Omitted(child)) = member;
            left.push(child);
        }
        let sheet = SheetRef::Shape(at.clone());
        let n = |name: &str| reader.number(&sheet, name);
        let says: String = shown_parts_with(reader.worked(), &at)
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect();
        if says.trim().is_empty() || n("HideText") != 0.0 {
            continue;
        }
        // A shape with no text block of its own holds its words over its whole box.
        let of = |name: &str, other: f64| if reader.is_set(&sheet, &CellAddr::direct(name)) { n(name) } else { other };
        let (wide, high) = (of("TxtWidth", n("Width")), of("TxtHeight", n("Height")));
        let (dx, dy) = (wide / 2.0 - of("TxtLocPinX", wide / 2.0), high / 2.0 - of("TxtLocPinY", high / 2.0));
        let (sin, cos) = n("TxtAngle").sin_cos();
        let middle = (of("TxtPinX", n("Width") / 2.0) + dx * cos - dy * sin, of("TxtPinY", n("Height") / 2.0) + dx * sin + dy * cos);
        let (x, y) = if at == top { middle } else { reader.pose(&sheet).up(middle) };
        // A mirrored dimension turns what is on it the other way, and never mirrors its words.
        let pose = reader.pose(&SheetRef::Shape(top.clone()));
        let way = if pose.flip_x == pose.flip_y { 1.0 } else { -1.0 };
        let on_it = if at == top { n("TxtAngle") } else { n("Angle") + n("TxtAngle") };
        let turn = (pose.angle + way * on_it).to_degrees().rem_euclid(360.0);
        let size_pt = reader.addr_number(&sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")) * 72.0;
        found.push(Number { says, at: (x * MM, y * MM), wide: wide * MM, high: high * MM, turn: if turn > 359.99 { 0.0 } else { turn }, size_pt });
    }
    found.sort_by(|a, b| value(a).total_cmp(&value(b)));
    found
}

/// How long what the number measures is, without the sign of an ordinate.
fn value(number: &Number) -> f64 {
    let digits: String = number.says.trim_start_matches('-').chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    digits.parse().unwrap_or_else(|_| panic!("{number:?} is no number"))
}

fn says(s: &Session, id: u32) -> Vec<String> {
    numbers(s, id).into_iter().map(|number| number.says).collect()
}

/// The number that says `length`.
pub(super) fn number(s: &Session, id: u32, length: f64) -> Number {
    numbers(s, id).into_iter().find(|number| (value(number) - length).abs() < 0.006).unwrap_or_else(|| panic!("no {length} in {:?}", numbers(s, id)))
}

/// The handles a person sees, each with its place in the frame of the dimension, in millimetres.
pub(super) fn seen(s: &mut Session, id: u32) -> Vec<(String, P)> {
    let listed = run(s, "shape.controls", json!({"id": id, "page": 1}));
    let mm = |handle: &serde_json::Value, name: &str| handle[name].as_f64().unwrap() * MM;
    let shown = listed["handles"].as_array().unwrap().iter().filter(|handle| handle["visible"] == true);
    shown.map(|handle| (handle["row"].as_str().unwrap().to_owned(), (mm(handle, "local_x"), mm(handle, "local_y")))).collect()
}

/// Whether the handle `row` is seen at `at`.
fn is_seen(s: &mut Session, id: u32, row: &str, at: P) -> bool {
    seen(s, id).iter().any(|(name, place)| name == row && near(*place, at))
}

/// The place (`x`, `y`) of the frame of the dimension, in millimetres, on the page, in inches.
pub(super) fn on_page(s: &Session, id: u32, (x, y): P) -> P {
    Reader::new(s.document().unwrap()).to_page(&place(s, id), (x / MM, y / MM))
}

/// Drags the handle `row` to the place `to` of the frame of the dimension.
fn pull(s: &mut Session, id: u32, row: &str, to: P) {
    let (x, y) = on_page(s, id, to);
    run(s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": x, "y": y}));
}

/// Drags the end of the dimension along its own line, to `long` millimetres from the begin; less than 0 is on the other side of it.
pub(super) fn stretch(s: &mut Session, id: u32, long: f64) {
    let (begin, end) = ((cell(s, id, "BeginX"), cell(s, id, "BeginY")), (cell(s, id, "EndX"), cell(s, id, "EndY")));
    let share = long / (far(begin, end) * MM);
    let to = (begin.0 + (end.0 - begin.0) * share, begin.1 + (end.1 - begin.1) * share);
    run(s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": to.0, "y": to.1}));
}

/// The upright lines of a figure: how far from the begin each stands, and its lower and its upper end.
pub(super) fn uprights(drawn: &[Mark]) -> Vec<(f64, f64, f64)> {
    let lines = of(drawn, Kind::Line).into_iter().filter(|p| (p[0].0 - p[1].0).abs() < 0.01);
    let mut found: Vec<(f64, f64, f64)> = lines.map(|p| (p[0].0, p[0].1.min(p[1].1), p[0].1.max(p[1].1))).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

/// Whether the dimension lines of a baseline are `want`, from below: how long each is and how high it stands.
fn stands(drawn: &[Mark], want: &[P]) -> bool {
    let got = stack(drawn);
    got.len() == want.len() && got.iter().zip(want).all(|(line, want)| near(*line, *want))
}

/// Where the leaders of a multi-ordinate begin, at its numbers, the nearest first. It draws no level line, as a baseline does.
fn tips(drawn: &[Mark]) -> Vec<P> {
    if !stack(drawn).is_empty() {
        return Vec::new();
    }
    let mut found: Vec<P> = of(drawn, Kind::Line).iter().map(|p| p[0]).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

/// How far each dimension that shows reaches, the shortest first.
fn reaches(drawn: &[Mark]) -> Vec<f64> {
    let mut found: Vec<f64> = stack(drawn).iter().map(|line| line.0).chain(tips(drawn).iter().map(|tip| tip.0)).collect();
    found.sort_by(f64::total_cmp);
    found
}

fn are(got: &[f64], want: &[f64]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(got, want)| (got - want).abs() < 0.01)
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

#[test]
fn a_drop_shows_the_first_dimension_alone_with_its_number_and_two_places_with_a_handle() {
    for (master, long) in all() {
        let (mut s, id) = put(master);
        let drawn = marks(&s, id);
        assert!(are(&reaches(&drawn), &[long]), "{master}: {:?}", reaches(&drawn));
        assert_eq!(says(&s, id), [format!("{long:.2}")], "{master}");
        let high = if tips(&drawn).is_empty() { 7.0 } else { 5.0 };
        let handles = seen(&mut s, id);
        let rows: Vec<&str> = handles.iter().map(|(row, _)| row.as_str()).collect();
        assert_eq!(rows, ["Row_1", "Row_2", "Row_3", HEIGHT], "{master}");
        for row in ENDS {
            assert!(is_seen(&mut s, id, row, (long / 2.0, 0.0)), "{master}: half way along the line: {handles:?}");
        }
        assert!(is_seen(&mut s, id, HEIGHT, (long, high)), "{master}: at the end, {high} up: {handles:?}");
        if high == 7.0 {
            assert!(stands(&drawn, &[(long, 7.0)]), "{master}: {:?}", stack(&drawn));
            assert_eq!(uprights(&drawn).len(), 2, "{master}: an extension line at the begin and one at the end");
        } else {
            assert!(near(tips(&drawn)[0], (long, 5.0)), "{master}: {drawn:?}");
        }
    }
}

/// The begin stands at the foot of its extension line, at (0, 0) of the frame, so that a dimension starts at what it is glued to.
#[test]
fn a_baseline_has_its_two_ends_at_the_feet_of_its_extension_lines() {
    for (master, long) in BASELINES {
        let (s, id) = put(master);
        for (at, end) in [((0.0, 0.0), ("BeginX", "BeginY")), ((long, 0.0), ("EndX", "EndY"))] {
            let foot = on_page(&s, id, at);
            let held = (cell(&s, id, end.0), cell(&s, id, end.1));
            assert!(far(foot, held) * MM < 0.01, "{master}: {} is at {held:?}, the foot at {foot:?}", end.0);
        }
    }
}

/// The numbers that do not show stand after a drop where they will show: above the middle of half the length, or start at a leader at half of it. Each is as large as its digits, and its pin
/// does not follow its height or, past a leader, its width: a file made of the drawing as it stands has them in their places.
#[test]
fn a_drop_holds_the_hidden_numbers_in_their_places() {
    for (master, long) in all() {
        let (s, id) = put(master);
        let reader = Reader::new(s.document().unwrap());
        let top = place(&s, id);
        let members = reader.resolver().effective_members(&top).unwrap();
        assert_eq!(members.len(), 3, "{master}");
        for (member, level) in members.into_iter().zip([13.35, 19.7, 26.05]) {
            let (Member::Local(at) | Member::Omitted(at)) = member;
            let sheet = SheetRef::Shape(at);
            let n = |name: &str| reader.number(&sheet, name) * MM;
            let (wide, high) = (n("Width"), n("Height"));
            assert!(wide > 4.0 && high > 2.0, "{master}: the box of a number: {wide} by {high}");
            let middle = reader.pose(&sheet).up((wide / MM / 2.0, high / MM / 2.0));
            let want = if master.ends_with("-baseline") { (long / 4.0, level + CLEAR + high / 2.0) } else { (long / 2.0 + wide / 2.0, 5.0) };
            assert!(near((middle.0 * MM, middle.1 * MM), want), "{master}: {middle:?} inches, expected {want:?} mm");
        }
    }
}

#[test]
fn a_handle_past_the_end_brings_the_line_of_its_level_with_an_extension_line_and_a_number() {
    for (master, long) in BASELINES {
        for (row, level) in ENDS.into_iter().zip([13.35, 19.7, 26.05]) {
            let (mut s, id) = put(master);
            let (first, steps) = (marks(&s, id), undo_steps(&s));
            pull(&mut s, id, row, (32.29, 0.0));
            assert_eq!(undo_steps(&s), steps + 1, "{master} {row}: one step");
            assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Modify Control"), "{master} {row}");
            let drawn = marks(&s, id);
            assert!(stands(&drawn, &[(long, 7.0), (32.29, level)]), "{master} {row}: {:?}", stack(&drawn));
            let feet = [(0.0, 0.0, level), (long, 0.0, 7.0), (32.29, 0.0, level)];
            let up = uprights(&drawn);
            let same =
                up.len() == 3 && up.iter().zip(feet).all(|(got, want)| near((got.0, got.1), (want.0, want.1)) && (got.2 - want.2).abs() < 0.01);
            assert!(same, "{master} {row}: the extension lines reach their lines: {up:?}");
            for tip in [(0.0, level), (32.29, level)] {
                assert!(arrowheads(&drawn).iter().any(|(at, _)| near(*at, tip)), "{master} {row}: an arrowhead at {tip:?}");
            }
            assert_eq!(says(&s, id), [format!("{long:.2}"), "32.29".to_owned()], "{master} {row}");
            run(&mut s, "edit.undo", json!({}));
            assert!(same_as_dropped(&s, id, &first, long), "{master} {row}: undo hides it again");
        }
    }
}

fn same_as_dropped(s: &Session, id: u32, first: &[Mark], long: f64) -> bool {
    same(&marks(s, id), first) && says(s, id) == [format!("{long:.2}")]
}

/// SV4: the length of a line says nothing of its level, and a level that is empty stays empty.
#[test]
fn each_line_keeps_the_level_of_its_handle_whatever_its_length_and_whatever_shows() {
    let (mut s, id) = put(HORIZONTAL);
    for (row, x) in ENDS.into_iter().zip([39.63, 59.63, 49.63]) {
        pull(&mut s, id, row, (x, 0.0));
    }
    let drawn = marks(&s, id);
    assert!(stands(&drawn, &[(25.0, 7.0), (39.63, 13.35), (59.63, 19.7), (49.63, 26.05)]), "{:?}", stack(&drawn));
    assert_eq!(says(&s, id), ["25.00", "39.63", "49.63", "59.63"]);
    let up: Vec<f64> = [25.0, 39.63, 59.63, 49.63].map(|length| number(&s, id, length).at.1).to_vec();
    assert!(up.windows(2).all(|pair| pair[0] < pair[1] - 1.0), "the numbers from below in the order of the levels: {up:?}");
    pull(&mut s, id, "Row_2", (12.5, 0.0));
    let drawn = marks(&s, id);
    assert!(stands(&drawn, &[(25.0, 7.0), (39.63, 13.35), (49.63, 26.05)]), "the third level is empty: {:?}", stack(&drawn));
    assert_eq!(says(&s, id), ["25.00", "39.63", "49.63"]);
    assert!(uprights(&drawn).iter().any(|line| line.0.abs() < 0.01 && (line.2 - 26.05).abs() < 0.01), "the line at the begin reaches the highest");
}

#[test]
fn a_handle_between_the_ends_or_left_of_the_begin_measures_and_shows_nothing() {
    for (master, long) in all() {
        let (mut s, id) = put(master);
        let first = marks(&s, id);
        for x in [14.63, -10.37, 0.0, long] {
            pull(&mut s, id, "Row_1", (x, 0.0));
            assert!(same_as_dropped(&s, id, &first, long), "{master} at {x}: {:?} {:?}", reaches(&marks(&s, id)), says(&s, id));
            let measured = held(&s, id, &CellAddr::in_row("User", None, RowKey::name("Length2"), "Value")).unwrap() * MM;
            assert!((measured - x).abs() < 0.01, "{master}: measures {measured} at {x}");
            assert!(!seen(&mut s, id).iter().any(|(row, _)| row == SECOND_HEIGHT), "{master} at {x}: no second line to lift");
        }
    }
}

#[test]
fn a_set_made_longer_hides_what_no_longer_reaches_past_its_end_and_made_shorter_shows_it_again() {
    for (master, long) in all() {
        let (mut s, id) = put(master);
        pull(&mut s, id, "Row_1", (32.29, 0.0));
        assert!(are(&reaches(&marks(&s, id)), &[long, 32.29]), "{master}: {:?}", reaches(&marks(&s, id)));
        stretch(&mut s, id, 200.0);
        assert!(are(&reaches(&marks(&s, id)), &[200.0]), "{master}: {:?}", reaches(&marks(&s, id)));
        assert_eq!(says(&s, id), ["200.00"], "{master}");
        for (row, x) in ENDS.into_iter().zip([32.29, 100.0, 100.0]) {
            assert!(is_seen(&mut s, id, row, (x, 0.0)), "{master}: {row} at {x}: {:?}", seen(&mut s, id));
        }
        let high = if tips(&marks(&s, id)).is_empty() { 7.0 } else { 5.0 };
        assert!(is_seen(&mut s, id, HEIGHT, (200.0, high)), "{master}: the handle of the height stays at the end: {:?}", seen(&mut s, id));
        stretch(&mut s, id, long);
        assert!(are(&reaches(&marks(&s, id)), &[long, 32.29]), "{master}: {:?}", reaches(&marks(&s, id)));
        assert_eq!(says(&s, id), [format!("{long:.2}"), "32.29".to_owned()], "{master}");
    }
}

/// SV4: the handle of the second line sets the distance of all levels, and the one of the first line takes the whole set along, also after the distance was set.
#[test]
fn the_two_handles_of_the_heights_set_the_distance_of_the_levels_and_lift_them() {
    for (master, long) in BASELINES {
        let (mut s, id) = put(master);
        for (row, x) in ENDS.into_iter().zip([39.63, 59.63, 49.63]) {
            pull(&mut s, id, row, (x, 0.0));
        }
        let levels = |at: [f64; 4]| [(long, at[0]), (39.63, at[1]), (59.63, at[2]), (49.63, at[3])];
        assert!(is_seen(&mut s, id, SECOND_HEIGHT, (0.0, 13.35)), "{master}: at the begin of the second line: {:?}", seen(&mut s, id));
        pull(&mut s, id, HEIGHT, (long, 17.368));
        assert!(stands(&marks(&s, id), &levels([17.368, 23.718, 30.068, 36.418])), "{master}: lifted: {:?}", stack(&marks(&s, id)));
        assert!(is_seen(&mut s, id, SECOND_HEIGHT, (0.0, 23.718)), "{master}: {:?}", seen(&mut s, id));
        run(&mut s, "edit.undo", json!({}));
        let steps = undo_steps(&s);
        pull(&mut s, id, SECOND_HEIGHT, (0.0, 22.368));
        assert_eq!(undo_steps(&s), steps + 1, "{master}: one step");
        assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Modify Control"), "{master}");
        assert!(stands(&marks(&s, id), &levels([7.0, 22.368, 37.736, 53.104])), "{master}: opened: {:?}", stack(&marks(&s, id)));
        assert!(is_seen(&mut s, id, SECOND_HEIGHT, (0.0, 22.368)), "{master}: the handle stays on its line: {:?}", seen(&mut s, id));
        pull(&mut s, id, HEIGHT, (long, 10.0));
        assert!(stands(&marks(&s, id), &levels([10.0, 25.368, 40.736, 56.104])), "{master}: then lifted: {:?}", stack(&marks(&s, id)));
        assert!(is_seen(&mut s, id, SECOND_HEIGHT, (0.0, 25.368)), "{master}: {:?}", seen(&mut s, id));
        // With a line on the third level alone there is no second one to take hold of.
        pull(&mut s, id, "Row_1", (12.5, 0.0));
        assert!(!seen(&mut s, id).iter().any(|(row, _)| row == SECOND_HEIGHT), "{master}: {:?}", seen(&mut s, id));
    }
}

/// Every number stands above the middle of its own line, as far from it as the first, and goes with it. It has a white ground, which leaves the line whole.
#[test]
fn the_numbers_of_a_baseline_stand_above_the_middle_of_their_lines() {
    for (master, long) in BASELINES {
        let (mut s, id) = put(master);
        for (row, x) in ENDS.into_iter().zip([39.63, 59.63, 49.63]) {
            pull(&mut s, id, row, (x, 0.0));
        }
        for lift in [0.0, 5.0] {
            for (length, level) in [(long, 7.0), (39.63, 13.35), (59.63, 19.7), (49.63, 26.05)] {
                let found = number(&s, id, length);
                let middle = level + lift + CLEAR + found.high / 2.0;
                assert!(near(found.at, (length / 2.0, middle)), "{master}: {length} at the height {}: {found:?}", level + lift);
            }
            pull(&mut s, id, HEIGHT, (long, 12.0));
        }
    }
}

/// A number of a multi-ordinate starts at its leader, and its middle is where the leader begins (S-R13).
#[test]
fn the_numbers_of_a_multi_ordinate_start_at_their_marks_at_one_height() {
    let (mut s, id) = put(MULTI);
    pull(&mut s, id, "Row_1", (32.42, 0.0));
    let drawn = marks(&s, id);
    assert_eq!(tips(&drawn).len(), 2, "{drawn:?}");
    for (tip, x) in tips(&drawn).into_iter().zip([25.0, 32.42]) {
        assert!(near(tip, (x, 5.0)), "{drawn:?}");
        let found = number(&s, id, x);
        assert!(near((found.at.0 - found.wide / 2.0, found.at.1), (x, 5.0)), "{found:?}");
        assert!(found.turn < 0.01, "level: {found:?}");
    }
    assert!(numbers(&s, id).iter().all(|number| (number.size_pt - 8.0).abs() < 0.01), "of 8 pt: {:?}", numbers(&s, id));
    pull(&mut s, id, HEIGHT, (25.0, 15.0));
    assert!(tips(&marks(&s, id)).iter().all(|tip| (tip.1 - 15.0).abs() < 0.01), "{:?}", marks(&s, id));
    assert!(numbers(&s, id).iter().all(|number| (number.at.1 - 15.0).abs() < 0.01), "{:?}", numbers(&s, id));
    // The upright one goes the same way along its own direction, and its numbers read from below.
    let (mut s, id) = put("dimensioning-engineering.ordinate-multi-vertical");
    pull(&mut s, id, "Row_1", (32.42, 0.0));
    for x in [25.0, 32.42] {
        let found = number(&s, id, x);
        assert!(near((found.at.0 - found.wide / 2.0, found.at.1), (x, 5.0)), "{found:?}");
        assert!((found.turn - 90.0).abs() < 0.01, "turned with the line: {found:?}");
    }
}

/// SV4: a baseline whose end passes its begin is mirrored and does not turn, so its lines stay on the side they were on, and its numbers read as before.
#[test]
fn an_end_dragged_past_the_begin_mirrors_a_baseline_and_its_lines_stay_on_their_side() {
    for (master, long) in BASELINES {
        let (mut s, id) = put(master);
        let turned = numbers(&s, id)[0].turn;
        pull(&mut s, id, "Row_1", (39.63, 0.0));
        let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
        // How far a place 10 mm along the line and 7 mm off it is from the begin: along the way the dimension was dropped, and to the side of its lines.
        let upright = (cell(&s, id, "EndX") - begin.0).abs() < 1.0e-6;
        let off = |s: &Session| {
            let (x, y) = on_page(s, id, (10.0, 7.0));
            let (x, y) = ((x - begin.0) * MM, (y - begin.1) * MM);
            if upright { (y, -x) } else { (x, y) }
        };
        assert!(near(off(&s), (10.0, 7.0)), "{master}: {:?}", off(&s));
        stretch(&mut s, id, -25.26);
        assert!(near(off(&s), (-10.0, 7.0)), "{master}: on the side of the end, and the lines where they were: {:?}", off(&s));
        assert_eq!(says(&s, id), ["25.26", "39.63"], "{master}");
        assert!(Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(place(&s, id))).flip_x, "{master}: mirrored");
        assert!(stands(&marks(&s, id), &[(25.26, 7.0), (39.63, 13.35)]), "{master}: at the same heights: {:?}", stack(&marks(&s, id)));
        assert!(is_seen(&mut s, id, HEIGHT, (25.26, 7.0)), "{master}: handle 4 at the end: {:?}", seen(&mut s, id));
        assert!(is_seen(&mut s, id, SECOND_HEIGHT, (0.0, 13.35)), "{master}: handle 5 at the begin: {:?}", seen(&mut s, id));
        for found in numbers(&s, id) {
            assert!((found.turn - turned).abs() < 0.01, "{master}: turned by {turned} before: {found:?}");
        }
        stretch(&mut s, id, -long);
        assert!(near(off(&s), (10.0, 7.0)), "{master}: and back: {:?}", off(&s));
    }
}

/// S-R15: a multi-ordinate, which holds no lock against turning, is mirrored as a baseline when its end comes to the other side of its begin: by a drag, by a turn and by a flip, which gives it its
/// ends the other way round. Its numbers read on the page as before, level or from below, and have a sign there, as that of a single ordinate (ask 495, A4).
#[test]
fn a_multi_ordinate_is_mirrored_with_its_ends_and_its_numbers_read_as_before() {
    for (master, _) in ORDINATES {
        let (mut s, id) = put(master);
        pull(&mut s, id, "Row_1", (32.42, 0.0));
        let first = marks(&s, id);
        let pose = |s: &Session| Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(place(s, id)));
        let was = pose(&s).angle;
        let axis = if was.abs() < 0.01 { "horizontal" } else { "vertical" };
        let flip = json!({"ids": [id], "axis": axis});
        let reads = |s: &Session| numbers(s, id).iter().all(|number| (number.turn - was.to_degrees()).abs() < 0.01);
        let is_mirrored = |s: &Session| (pose(s).angle - was).abs() < 1.0e-9 && pose(s).flip_x && !pose(s).flip_y;
        assert!(reads(&s) && !pose(&s).flip_x, "{master}: {:?}", numbers(&s, id));
        for (what, command, how) in [("a turn", "shape.rotate", json!({"ids": [id], "by": 180.0})), ("a flip", "shape.flip", flip)] {
            run(&mut s, command, how);
            assert!(is_mirrored(&s), "{master}, {what}: {:?}", pose(&s));
            assert!(same(&marks(&s, id), &first), "{master}, {what}: the same leaders in its own frame");
            assert_eq!(says(&s, id), ["-25.00", "-32.42"], "{master}, {what}: each with its sign");
            assert!(reads(&s), "{master}, {what}: {:?}", numbers(&s, id));
            run(&mut s, "edit.undo", json!({}));
        }
        stretch(&mut s, id, -25.26);
        assert!(is_mirrored(&s), "{master}: {:?}", pose(&s));
        assert_eq!(says(&s, id), ["-25.26", "-32.42"], "{master}");
        assert!(reads(&s), "{master}: {:?}", numbers(&s, id));
    }
}

#[test]
fn the_units_and_the_precision_of_a_set_are_those_of_each_of_its_numbers() {
    for (master, long) in all() {
        let (mut s, id) = put(master);
        for (row, x) in ENDS.into_iter().zip([32.29, 61.0, 47.0]) {
            pull(&mut s, id, row, (x, 0.0));
        }
        let rows =
            json!([{"row": "Precision", "value": "0.0"}, {"row": "Units", "value": "Centimeters"}, {"row": "UnitsDisplay", "value": "Show Units"}]);
        run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "values": rows}));
        assert_eq!(says(&s, id), [format!("{:.1}cm.", long / 10.0), "3.2cm.".to_owned(), "4.7cm.".to_owned(), "6.1cm.".to_owned()], "{master}");
    }
    let mut s = drawing("us");
    let id = drop_at(&mut s, HORIZONTAL, AT);
    pull(&mut s, id, "Row_1", (50.8, 0.0));
    assert_eq!(says(&s, id), ["1.00", "2.00"], "in inches on a page in inches");
}

/// The numbers of the members follow the page default as the first number does.
#[test]
fn every_number_of_a_set_follows_the_page_default() {
    for (master, long) in all() {
        let (mut s, id) = put(master);
        pull(&mut s, id, "Row_1", (40.0, 0.0));
        let setter = drop_at(&mut s, "dimensioning-engineering.horizontal", (AT.0, AT.1 + 2.0));
        let rows =
            json!([{"row": "Precision", "value": "0.0"}, {"row": "Units", "value": "Centimeters"}, {"row": "UnitsDisplay", "value": "Show Units"}]);
        run(&mut s, "shapedata.set", json!({"id": setter, "page": 1, "values": rows}));
        run(&mut s, "shape.run_action", json!({"id": setter, "page": 1, "row": "SetAsPageDefault"}));
        assert_eq!(says(&s, id), [format!("{:.1}cm.", long / 10.0), "4.0cm.".to_owned()], "{master}");
    }
}

/// On a page at 1:100 the lines and the numbers stand on paper where they do at 1:1, and the numbers say the lengths of the drawing.
#[test]
fn a_set_at_a_drawing_scale_is_the_same_on_paper_and_measures_the_drawing() {
    for (master, long) in all() {
        let (mut one, id) = put(master);
        run(&mut one, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1", "formula": "32.29 mm"}));
        let want = marks(&one, id);
        let mut s = drawing("metric");
        run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
        let id = drop_at(&mut s, master, AT);
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1", "formula": "3229 mm"}));
        let got = marks_at(&s, id, 100.0);
        assert!(same(&got, &want), "{master}: {got:?}, at 1:1 {want:?}");
        assert_eq!(says(&s, id), [format!("{:.2}", long * 100.0), "3229.00".to_owned()], "{master}");
    }
}

/// The ends in one place: a further line that was pulled out still shows, one that was not does not, and every place is a number.
#[test]
fn a_set_of_no_length_shows_what_was_pulled_out() {
    for (master, _) in all() {
        let (mut s, id) = put(master);
        let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
        run(&mut s, "shape.set_end", json!({"id": id, "end": "end", "x": begin.0, "y": begin.1}));
        marks(&s, id);
        assert_eq!(says(&s, id), ["0.00"], "{master}");
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1", "formula": "32.29 mm"}));
        marks(&s, id);
        assert_eq!(says(&s, id), ["0.00", "32.29"], "{master}");
    }
}
