//! **Every item of every menu of Timeline Shapes does what its words say**: a choice gives the shape another picture, or other data where it draws nothing, in one undo step called Shape Action, and
//! is the one that is checked among those it excludes; the opposite gives the first picture back. An item that opens a dialog writes nothing, and one that cannot be chosen says why.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, look_of};
use diacraft_engine::stencil::stencils;
use serde_json::{Value, json};

use super::dragged::date_of;
use super::drawn::Drawn;
use super::{choose, dropped, handle, user};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{run, snapshot};

macro_rules! menus {
    ($($name:ident => $master:literal),* $(,)?) => {
        /// The masters of Timeline Shapes, in the stencil's order.
        const MASTERS: &[&str] = &[$($master),*];

        $(
            #[test]
            fn $name() {
                check_menu($master);
            }
        )*
    };
}

menus!(
    every_item_of_a_block_timeline_works => "timeline.block-timeline",
    every_item_of_a_line_timeline_works => "timeline.line-timeline",
    every_item_of_a_cylindrical_timeline_works => "timeline.cylindrical-timeline",
    every_item_of_an_expanded_timeline_works => "timeline.expanded-timeline",
    every_item_of_a_rule_timeline_works => "timeline.rule-timeline",
    every_item_of_a_divided_timeline_works => "timeline.divided-timeline",
    every_item_of_a_line_milestone_works => "timeline.line-milestone",
    every_item_of_a_diamond_milestone_works => "timeline.diamond-milestone",
    every_item_of_a_pin_milestone_works => "timeline.pin-milestone",
    every_item_of_a_2_triangle_milestone_works => "timeline.2-triangle-milestone",
    every_item_of_an_x_milestone_works => "timeline.x-milestone",
    every_item_of_a_triangle_milestone_works => "timeline.triangle-milestone",
    every_item_of_a_square_milestone_works => "timeline.square-milestone",
    every_item_of_a_circle_milestone_works => "timeline.circle-milestone",
    every_item_of_a_synchronized_milestone_works => "timeline.synchronized-milestone",
    every_item_of_a_cylindrical_milestone_works => "timeline.cylindrical-milestone",
    every_item_of_a_square_bracket_interval_works => "timeline.square-bracket-interval",
    every_item_of_a_curly_bracket_interval_works => "timeline.curly-bracket-interval",
    every_item_of_a_block_interval_works => "timeline.block-interval",
    every_item_of_a_synchronized_interval_works => "timeline.synchronized-interval",
    every_item_of_a_bracket_interval_1_works => "timeline.bracket-interval-1",
    every_item_of_a_bracket_interval_2_works => "timeline.bracket-interval-2",
    every_item_of_a_cylindrical_interval_works => "timeline.cylindrical-interval",
    every_item_of_a_today_marker_works => "timeline.today-marker",
    every_item_of_an_elapsed_time_works => "timeline.elapsed-time",
    every_item_of_an_interim_mark_works => "timeline.interim",
    every_item_of_a_connector_of_timeline_shapes_works => "timeline.dynamic-connector",
);

/// The items that exclude each other, by the kind of shape that has them.
const OF_A_TIMELINE: [&[&str]; 5] = [
    &["Block", "Line", "Cylindrical"],
    &["InterimLine", "InterimExtendedLine", "InterimTickMarkInside", "InterimTickMarkOutside"],
    &["InterimMarkerLocationTop", "InterimMarkerLocationMiddle", "InterimMarkerLocationBottom"],
    &["InterimDateLocationAbove", "InterimDateLocationInside", "InterimDateLocationBelow"],
    &["None", "Start", "End", "Both"],
];
const OF_A_MILESTONE: [&[&str]; 3] = [
    &["Diamond", "Square", "Circle", "Triangle", "X", "N2Triangle", "Line", "Pin"],
    &["AutomaticMilestonePosition", "MiddleMilestonePosition"],
    &["DescriptionPlacementAboveDate", "DescriptionPlacementBelowDate"],
];
const OF_AN_INTERVAL: [&[&str]; 2] =
    [&["Block", "CylindricalBlock", "CurlyBracket", "SquareBracket"], &["DescriptionPlacementAboveDate", "DescriptionPlacementBelowDate"]];
const CAPTION: [&str; 2] = ["AutomaticCaptionPosition", "ManualCaptionPosition"];

/// The items that are on or off.
const TOGGLES: [&str; 4] = ["ShowDate", "ShowDescription", "ShowPercentComplete", "WrapText"];

/// The items that open a dialog, and its word.
const DIALOGS: [(&str, &str); 5] = [
    ("ConfigureTimeline", "timeline"),
    ("ChangeDateTimeFormats", "timeline"),
    ("ConfigureMilestone", "timeline"),
    ("ConfigureInterval", "timeline"),
    ("SetPercentComplete", "ask_shape_data"),
];

/// The milestones that the stencil gives no choice of a place across the bar.
const HELD_ON_THE_MIDDLE: [&str; 3] = ["timeline.line-milestone", "timeline.2-triangle-milestone", "timeline.cylindrical-milestone"];

/// A description longer than an interval of 40 mm, and of the bracket that a drop makes.
const LONG: &str = "The first of the houses is ready for the people who are going to live in it from the summer on";

/// One item of a menu as `shape.actions` tells it.
#[derive(Clone, Debug)]
struct Listed {
    is_checked: bool,
    /// Why it cannot be chosen.
    why: Option<String>,
}

/// The master on a page with what its menu works on: a shape of its kind to follow near it, dates, a description and a part done.
fn prepared(master: &str) -> (Session, u32) {
    let (mut s, id) = dropped(master);
    let mut configure = |id: u32, start: &str, finish: Option<&str>, description: &str| {
        let mut params = json!({"id": id, "page": 1, "start": start, "description": description});
        if let Some(finish) = finish {
            params["finish"] = json!(finish);
        }
        run(&mut s, "timeline.configure", params);
    };
    if master.ends_with("-milestone") {
        configure(id, "2026-12-24", None, "Start of the work");
        let other = drop_shape(&mut s, "timeline.square-milestone", 8.5, 5.0);
        run(&mut s, "timeline.configure", json!({"id": other, "page": 1, "start": "2027-03-01"}));
    } else if master.contains("-interval") {
        configure(id, "2026-12-01", Some("2026-12-24"), LONG);
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "40 mm"}));
        run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "PercentComplete", "value": "40"}));
        let other = drop_shape(&mut s, "timeline.block-interval", 5.5, 7.5);
        run(&mut s, "timeline.configure", json!({"id": other, "page": 1, "start": "2027-03-01", "finish": "2027-04-12"}));
    }
    (s, id)
}

/// The items of the menu of the shape `id` that open no submenu, by the names of their rows.
fn listed(s: &mut Session, id: u32) -> BTreeMap<String, Listed> {
    let answer = run(s, "shape.actions", json!({"id": id, "page": 1}));
    let mut found = BTreeMap::new();
    let mut left: Vec<Value> = answer["items"].as_array().unwrap().clone();
    while let Some(item) = left.pop() {
        let children = item["children"].as_array().unwrap();
        if children.is_empty() {
            let why = item["why"].as_str().map(str::to_owned);
            found.insert(item["row"].as_str().unwrap().to_owned(), Listed { is_checked: item["checked"] == true, why });
        }
        left.extend(children.iter().cloned());
    }
    found
}

fn picture(s: &Session) -> Vec<String> {
    Drawn::of(doc(s), 1).picture()
}

/// Which of `rows` the menu shows checked.
fn checked(s: &mut Session, id: u32, rows: &[&str]) -> Vec<String> {
    let listed = listed(s, id);
    rows.iter().filter(|row| listed.get(**row).is_some_and(|item| item.is_checked)).map(|row| (*row).to_owned()).collect()
}

/// Chooses `row`, which must change the drawing in one step of its own. → what was wrong with that.
fn chosen(s: &mut Session, id: u32, row: &str) -> Option<String> {
    let steps = snapshot(s).undo_steps;
    let answer = run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
    let shot = snapshot(s);
    let is_one = answer["changed"] == true && shot.undo_steps == steps + 1 && shot.next_undo.as_deref() == Some("Shape Action");
    (!is_one).then(|| format!("{row}: {} steps, the last {:?}: {answer}", shot.undo_steps - steps, shot.next_undo))
}

/// Chooses each of `rows` in turn and then each again. Each gives a picture of its own, the same each time, and is the only one checked; the one that a drop checks gives the picture of the drop. A lone
/// item, as the one form of the marks that a line timeline offers, is checked.
fn check_choices(s: &mut Session, id: u32, rows: &[&str], wrong: &mut Vec<String>) {
    let (at_first, first) = (picture(s), checked(s, id, rows));
    if first.len() > 1 {
        wrong.push(format!("{first:?} are checked at once"));
    }
    if let [only] = rows
        && first == [*only]
    {
        return;
    }
    let mut order: Vec<&str> = rows.to_vec();
    if let Some(at) = order.iter().position(|row| first.iter().any(|on| on == row)) {
        order.rotate_left(at + 1);
    }
    let mut pictures: Vec<(&str, Vec<String>)> = Vec::new();
    for round in 0..2 {
        for (at, row) in order.iter().enumerate() {
            wrong.extend(chosen(s, id, row));
            let on = checked(s, id, rows);
            if on != [*row] {
                wrong.push(format!("{row} is chosen, and {on:?} are checked"));
            }
            let now = picture(s);
            if round == 1 {
                if pictures[at].1 != now {
                    wrong.push(format!("{row} chosen again gives another picture"));
                }
                continue;
            }
            if let Some((other, _)) = pictures.iter().find(|(_, drawn)| *drawn == now) {
                wrong.push(format!("{row} and {other} look the same"));
            }
            if first == [*row] && now != at_first {
                wrong.push(format!("{row}, which a drop checks, gives another picture than the drop"));
            }
            pictures.push((row, now));
        }
    }
}

/// Turns `row` over and back: the picture and the tick are others, and then as before.
fn check_toggle(s: &mut Session, id: u32, row: &str, wrong: &mut Vec<String>) {
    let (before, was_on) = (picture(s), !checked(s, id, &[row]).is_empty());
    wrong.extend(chosen(s, id, row));
    if picture(s) == before {
        wrong.push(format!("{row} changes nothing drawn"));
    }
    if checked(s, id, &[row]).is_empty() != was_on {
        wrong.push(format!("{row}: its tick stays"));
    }
    wrong.extend(chosen(s, id, row));
    if picture(s) != before || checked(s, id, &[row]).is_empty() == was_on {
        wrong.push(format!("{row} turned back is not as before"));
    }
}

/// The place of the caption: a drag of its handle makes it Manual in the step of the drag, Manual keeps it where it is, and Automatic takes it back to where a drop puts it.
fn check_caption(s: &mut Session, id: u32, wrong: &mut Vec<String>) {
    let [automatic, manual] = CAPTION;
    let home = picture(s);
    if checked(s, id, &CAPTION) != [automatic] {
        wrong.push(format!("a drop checks {:?}", checked(s, id, &CAPTION)));
    }
    wrong.extend(chosen(s, id, manual));
    if checked(s, id, &CAPTION) != [manual] || picture(s) != home {
        wrong.push("Manual moves the caption, or is not checked".to_owned());
    }
    wrong.extend(chosen(s, id, automatic));
    if checked(s, id, &CAPTION) != [automatic] || picture(s) != home {
        wrong.push("Automatic does not give the caption of the drop back".to_owned());
    }
    let ((row, at, _), steps) = (handle(s, id), snapshot(s).undo_steps);
    run(s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": at.0, "y": at.1 + 0.4}));
    let dragged = picture(s);
    if dragged == home || snapshot(s).undo_steps != steps + 1 {
        wrong.push("a drag of the handle moves no caption, or is no single step".to_owned());
    }
    if checked(s, id, &CAPTION) != [manual] {
        wrong.push(format!("a drag of the handle checks {:?}", checked(s, id, &CAPTION)));
    }
    wrong.extend(chosen(s, id, automatic));
    if checked(s, id, &CAPTION) != [automatic] || picture(s) != home {
        wrong.push("Automatic does not take a dragged caption back".to_owned());
    }
    run(s, "edit.undo", json!({}));
    if checked(s, id, &CAPTION) != [manual] || picture(s) != dragged {
        wrong.push("an undo does not give the dragged caption back".to_owned());
    }
    run(s, "edit.undo", json!({}));
    if checked(s, id, &CAPTION) != [automatic] || picture(s) != home {
        wrong.push("an undo of the drag is not as before it".to_owned());
    }
}

/// The shape takes the dates of the other one of its kind.
fn check_synchronize(s: &mut Session, id: u32, row: &str, wrong: &mut Vec<String>) {
    let (was, before) = (date_of(s, id, "Start"), doc(s).clone());
    wrong.extend(chosen(s, id, row));
    let is = date_of(s, id, "Start");
    if is == was || is != "2027-03-01" {
        wrong.push(format!("{row}: the date was {was} and is {is}"));
    }
    run(s, "edit.undo", json!({}));
    if doc(s) != &before {
        wrong.push(format!("{row}: an undo does not take it back"));
    }
}

/// Every item of the menu of `master`.
fn check_menu(master: &str) {
    let (mut s, id) = prepared(master);
    let mut left = listed(&mut s, id);
    let mut wrong = Vec::new();
    let groups: &[&[&str]] = if master.ends_with("-timeline") {
        &OF_A_TIMELINE
    } else if master.ends_with("-milestone") {
        &OF_A_MILESTONE
    } else if master.contains("-interval") {
        &OF_AN_INTERVAL
    } else {
        &[]
    };
    for group in groups {
        let offered: Vec<&str> = group.iter().copied().filter(|row| left.contains_key(*row)).collect();
        let why: Vec<String> = offered.iter().filter_map(|row| left.remove(*row)?.why).collect();
        if group[0] == "AutomaticMilestonePosition" && HELD_ON_THE_MIDDLE.contains(&master) {
            if why != ["the item is disabled"; 2] {
                wrong.push(format!("{offered:?} are to be disabled: {why:?}"));
            }
        } else if why.is_empty() && !offered.is_empty() {
            check_choices(&mut s, id, &offered, &mut wrong);
        } else {
            wrong.push(format!("{offered:?} cannot be chosen: {why:?}"));
        }
    }
    let rows: Vec<String> = left.keys().cloned().collect();
    for row in rows {
        if let Some(why) = left.get(&row).and_then(|item| item.why.clone()) {
            wrong.push(format!("{row} cannot be chosen: {why}"));
        } else if TOGGLES.contains(&row.as_str()) {
            check_toggle(&mut s, id, &row, &mut wrong);
        } else if row == CAPTION[0] {
            check_caption(&mut s, id, &mut wrong);
        } else if let Some((_, word)) = DIALOGS.iter().find(|(name, _)| *name == row) {
            let before = doc(&s).clone();
            let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
            if answer["opens"] != *word || doc(&s) != &before {
                wrong.push(format!("{row} is to open {word} and write nothing: {answer}"));
            }
        } else if row.starts_with("Synchronize") {
            check_synchronize(&mut s, id, &row, &mut wrong);
        } else if row != CAPTION[1] {
            wrong.push(format!("no rule of this test knows the item {row}"));
        }
    }
    assert!(wrong.is_empty(), "{master}: {} faults\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_master_of_the_stencil_has_its_test() {
    let stencil = stencils().iter().find(|stencil| stencil.id == "timeline").unwrap();
    // Those that the stencil hides too.
    let held: Vec<&str> = stencil.masters().iter().map(|master| master.id).collect();
    let missing: Vec<&&str> = held.iter().filter(|id| !MASTERS.contains(id)).collect();
    assert_eq!(missing, Vec::<&&str>::new());
    assert_eq!((held.len(), MASTERS.len()), (27, 27));
}

/// The part done of an interval shows while the menu says so, and as long as the share that is done.
#[test]
fn the_part_done_is_drawn_while_the_menu_shows_it() {
    let (mut s, id) = prepared("timeline.block-interval");
    let done = |s: &mut Session, percent: &str| {
        run(s, "shapedata.set", json!({"id": id, "page": 1, "row": "PercentComplete", "value": percent}));
        picture(s)
    };
    let hidden = done(&mut s, "40");
    assert_eq!(done(&mut s, "80"), hidden, "a drop shows no part done");
    choose(&mut s, id, "ShowPercentComplete");
    let (forty, eighty) = (done(&mut s, "40"), done(&mut s, "80"));
    assert!(forty != hidden && eighty != hidden && forty != eighty, "each part done has its own picture");
    assert_eq!(done(&mut s, "0"), hidden, "nothing is done");
}

/// The bar of a timeline is white under every theme (`stencil::timeline_bar`), and its lines show on it.
#[test]
fn the_lines_of_a_timeline_are_not_as_white_as_its_bar() {
    for master in MASTERS.iter().filter(|master| master.ends_with("-timeline")) {
        let (mut s, id) = dropped(master);
        for theme in [None, Some("tidepool")] {
            if let Some(theme) = theme {
                run(&mut s, "theme.apply", json!({"theme": theme}));
            }
            let look = look_of(doc(&s), 1, &[id]).unwrap().remove(0);
            assert!(look.line.is_some_and(|line| line != Rgb(255, 255, 255)), "{master}, the theme {theme:?}: the line is {:?}", look.line);
        }
    }
}

/// The heads of a timeline stand at its two ends, each at its own, whatever the form of its bar.
#[test]
fn the_heads_of_a_timeline_stand_at_the_ends_that_the_menu_names() {
    for master in
        ["timeline.block-timeline", "timeline.line-timeline", "timeline.cylindrical-timeline", "timeline.rule-timeline", "timeline.divided-timeline"]
    {
        let (mut s, id) = dropped(master);
        let (begin, end) = (super::cell(&mut s, id, "BeginX"), super::cell(&mut s, id, "EndX"));
        let none = Drawn::of(doc(&s), 1).points();
        for (row, at_begin, at_end) in [("Start", true, false), ("End", false, true), ("Both", true, true)] {
            choose(&mut s, id, row);
            let more: Vec<f64> = Drawn::of(doc(&s), 1).points().difference(&none).map(|(x, _)| *x as f64 / 1000.0).collect();
            let met = |x: f64| more.iter().any(|at| (at - x).abs() < 0.3);
            assert_eq!((met(begin), met(end)), (at_begin, at_end), "{master}, {row}: {more:?}");
            assert!(more.iter().all(|at| (at - begin).abs() < 0.3 || (at - end).abs() < 0.3), "{master}, {row}: heads between the ends: {more:?}");
        }
    }
}

/// No head, and no tick, crosses a date, wherever the dates stand.
#[test]
fn no_head_of_a_timeline_crosses_a_date() {
    let mut wrong = Vec::new();
    for master in ["timeline.block-timeline", "timeline.line-timeline", "timeline.cylindrical-timeline", "timeline.expanded-timeline"] {
        let (mut s, id) = dropped(master);
        choose(&mut s, id, "Both");
        for row in OF_A_TIMELINE[3] {
            choose(&mut s, id, row);
            wrong.extend(super::faults(&mut s, id).into_iter().map(|why| format!("{master}, {row}: {why}")));
        }
    }
    assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong.join("\n"));
}

/// Wrapped, a description breaks at the ends of its interval; not wrapped, it stands on one line.
#[test]
fn a_wrapped_description_is_no_wider_than_its_interval() {
    for master in ["timeline.block-interval", "timeline.square-bracket-interval"] {
        let (mut s, id) = prepared(master);
        user(&mut s, id, "ShowDate", "0");
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "60 mm"}));
        let is_on = !checked(&mut s, id, &["WrapText"]).is_empty();
        if !is_on {
            choose(&mut s, id, "WrapText");
        }
        let lines = Drawn::of(doc(&s), 1).lines_of(id);
        assert!(lines.len() > 1 && lines.iter().all(|line| line.at.width() * 25.4 <= 60.0), "{master}: {lines:?}");
        choose(&mut s, id, "WrapText");
        let lines = Drawn::of(doc(&s), 1).lines_of(id);
        assert!(lines.len() == 1 && lines[0].at.width() * 25.4 > 100.0, "{master}: {lines:?}");
    }
}

/// A milestone stands with its marker on the upper edge of the bar, and in the middle of it when the menu says so.
#[test]
fn the_marker_of_a_milestone_stands_on_the_edge_or_in_the_middle_of_the_bar() {
    let (mut s, line) = dropped("timeline.block-timeline");
    let id = drop_shape(&mut s, "timeline.circle-milestone", 5.5, 5.0);
    let (middle, high) = (super::cell(&mut s, id, "PinY"), super::cell(&mut s, line, "Height"));
    // The marker is as wide as the milestone; the stem over it has no width.
    let marker = |s: &Session| Drawn::of(doc(s), 1).middle_of_the_widest_fill(id).unwrap();
    assert!((marker(&s) - middle - high / 2.0).abs() < 1.0e-3, "on the edge: {} over the line", marker(&s) - middle);
    choose(&mut s, id, "MiddleMilestonePosition");
    assert!((marker(&s) - middle).abs() < 1.0e-3, "in the middle: {} over the line", marker(&s) - middle);
}
