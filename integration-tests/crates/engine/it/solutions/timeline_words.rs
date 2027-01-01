//! The words of Timeline Shapes stand clear of the lines: no edge, tick or stem of a timeline, a milestone or an interval crosses the words of its dates, for each form of the
//! menus and each place of a handle, on a page and in a file that was saved and opened again. A date stands on one line where the way to the next mark has room for it, and two dates never
//! lie over each other. The words are read where the renderer draws them (`drawn`).

mod configured_again;
mod date_forms;
mod dragged;
mod drawn;
mod mark_heights;
mod menus;
mod timeline_follow;

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use serde_json::json;

use super::schedule_shapes::{cell, named, tops};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};
use drawn::{Drawn, Words};

macro_rules! timelines {
    ($($name:ident => ($master:expr, $form:expr)),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_timeline($master, $form);
            }
        )*
    };
}

macro_rules! milestones {
    ($($name:ident => $master:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_milestone($master);
            }
        )*
    };
}

macro_rules! intervals {
    ($($name:ident => $master:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check_interval($master);
            }
        )*
    };
}

timelines!(
    no_line_crosses_the_dates_of_a_block_timeline => ("timeline.block-timeline", "Block"),
    no_line_crosses_the_dates_of_a_block_timeline_made_a_line => ("timeline.block-timeline", "Line"),
    no_line_crosses_the_dates_of_a_block_timeline_made_a_cylinder => ("timeline.block-timeline", "Cylindrical"),
    no_line_crosses_the_dates_of_a_block_timeline_made_a_ruler => ("timeline.block-timeline", "Ruler"),
    no_line_crosses_the_dates_of_a_block_timeline_made_a_divided_bar => ("timeline.block-timeline", "Divided"),
    no_line_crosses_the_dates_of_a_line_timeline => ("timeline.line-timeline", "Line"),
    no_line_crosses_the_dates_of_a_cylindrical_timeline => ("timeline.cylindrical-timeline", "Cylindrical"),
    no_line_crosses_the_dates_of_a_rule_timeline => ("timeline.rule-timeline", "Ruler"),
    no_line_crosses_the_dates_of_a_divided_timeline => ("timeline.divided-timeline", "Divided"),
    no_line_crosses_the_dates_of_an_expanded_timeline => ("timeline.expanded-timeline", "Block"),
    no_line_crosses_the_dates_of_an_expanded_timeline_made_a_line => ("timeline.expanded-timeline", "Line"),
    no_line_crosses_the_dates_of_an_expanded_timeline_made_a_cylinder => ("timeline.expanded-timeline", "Cylindrical"),
);

milestones!(
    no_stem_crosses_the_words_of_a_line_milestone => "timeline.line-milestone",
    no_stem_crosses_the_words_of_a_diamond_milestone => "timeline.diamond-milestone",
    no_stem_crosses_the_words_of_a_pin_milestone => "timeline.pin-milestone",
    no_stem_crosses_the_words_of_a_2_triangle_milestone => "timeline.2-triangle-milestone",
    no_stem_crosses_the_words_of_an_x_milestone => "timeline.x-milestone",
    no_stem_crosses_the_words_of_a_triangle_milestone => "timeline.triangle-milestone",
    no_stem_crosses_the_words_of_a_square_milestone => "timeline.square-milestone",
    no_stem_crosses_the_words_of_a_circle_milestone => "timeline.circle-milestone",
    no_stem_crosses_the_words_of_a_cylindrical_milestone => "timeline.cylindrical-milestone",
    no_stem_crosses_the_words_of_a_synchronized_milestone => "timeline.synchronized-milestone",
);

intervals!(
    no_edge_crosses_the_words_of_a_square_bracket_interval => "timeline.square-bracket-interval",
    no_edge_crosses_the_words_of_a_curly_bracket_interval => "timeline.curly-bracket-interval",
    no_edge_crosses_the_words_of_a_block_interval => "timeline.block-interval",
    no_edge_crosses_the_words_of_a_cylindrical_interval => "timeline.cylindrical-interval",
    no_edge_crosses_the_words_of_a_bracket_interval_1 => "timeline.bracket-interval-1",
    no_edge_crosses_the_words_of_a_bracket_interval_2 => "timeline.bracket-interval-2",
    no_edge_crosses_the_words_of_a_synchronized_interval => "timeline.synchronized-interval",
);

/// The rows of a timeline's menu that choose the form of its marks, their place and the place of their dates.
const MARKS: [(&str, &str); 4] =
    [("InterimLine", "1"), ("InterimExtendedLine", "2"), ("InterimTickMarkInside", "3"), ("InterimTickMarkOutside", "4")];
const PLACES: [&str; 3] = ["InterimMarkerLocationTop", "InterimMarkerLocationMiddle", "InterimMarkerLocationBottom"];
const DATES: [&str; 3] = ["InterimDateLocationAbove", "InterimDateLocationInside", "InterimDateLocationBelow"];

/// The forms that the lists of a milestone and of an interval offer.
const MARKERS: [&str; 9] = ["Diamond", "Square", "Circle", "Triangle", "X", "2 Triangle", "Line", "Cylindrical Line", "Pin"];
const STRETCHES: [&str; 5] = ["Block", "Cylindrical", "Curly Bracket", "Straight Bracket", "Ruler"];

/// The two dates in a long form, as a person types them on a mark.
const LONG: &str = "Wednesday, 24 December 2026";

const DESCRIPTION: &str = "Start of the work";

fn choose(s: &mut Session, id: u32, row: &str) {
    run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}));
}

/// Gives the marks of the timeline `id` a form: by the row of its menu, or by the cell the row writes for a timeline whose menu hides the row.
fn choose_marks(s: &mut Session, id: u32, (row, code): (&str, &str)) {
    let hidden = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": format!("Actions.{row}.Invisible")}))["value"].clone();
    if hidden.as_f64().unwrap_or_default() != 0.0 || hidden == true {
        user(s, id, "InterimType", code);
    } else {
        choose(s, id, row);
    }
}

fn list(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "page": 1, "row": row, "value": value}));
}

fn user(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": format!("User.{row}"), "formula": value}));
}

/// Whether the shape `id` is one that a timeline places at a date of its scale.
fn is_mark(doc: &Document, id: u32) -> bool {
    let master = doc.find_shape(Owner::Page(1), id).and_then(|at| doc.shape(&at)?.master).and_then(|master| doc.master(master));
    master.and_then(|m| m.name.as_deref()).is_some_and(|name| name.starts_with("Interim"))
}

/// The marks of the timeline `line`, from its start to its finish.
fn marks_of(s: &mut Session, line: u32) -> Vec<u32> {
    let marks: Vec<u32> = tops(s).into_iter().filter(|id| is_mark(doc(s), *id)).collect();
    let mut places = Vec::new();
    for id in marks {
        if named(s, 1, id, "Timeline") == line {
            places.push((id, cell(s, id, "PinX"), cell(s, id, "PinY")));
        }
    }
    places.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
    places.into_iter().map(|(id, ..)| id).collect()
}

/// The member of the group `id` that shows its words: the last.
fn words_member(s: &Session, id: u32) -> u32 {
    let doc = doc(s);
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().children.iter().next_back().unwrap().id
}

/// The master dropped on a page that holds what it needs to follow, far from it. → the drawing and the shape.
fn dropped(master: &str) -> (Session, u32) {
    dropped_at(1.0, master)
}

/// [`dropped`] on a page where one inch of paper is `drawing` inches.
fn dropped_at(drawing: f64, master: &str) -> (Session, u32) {
    let mut s = blank_session();
    if drawing != 1.0 {
        run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": drawing}));
    }
    if master.contains("expanded") || master.contains("synchronized") {
        drop_shape(&mut s, "timeline.block-timeline", 5.5, 20.0);
        drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 20.0);
        drop_shape(&mut s, "timeline.block-interval", 5.5, 20.0);
    }
    let id = drop_shape(&mut s, master, 5.5, 5.0);
    (s, id)
}

/// What is wrong with the dates of the timeline `line`, each in a sentence.
fn faults(s: &mut Session, line: u32) -> Vec<String> {
    let marks = marks_of(s, line);
    let drawn = Drawn::of(doc(s), 1);
    let all: Vec<u32> = marks.iter().copied().chain([line]).collect();
    let mut wrong = drawn.crossings(&all, &all);
    wrong.extend(drawn.overlaps(&marks));
    for (what, id) in [("start", marks.first()), ("finish", marks.last())] {
        if id.is_none_or(|id| drawn.lines_of(*id).is_empty()) {
            wrong.push(format!("the {what} shows no date"));
        }
    }
    wrong
}

/// Every choice of the menus for the marks of `master` in the form `form`, with the dates as they are made and in a long form.
fn check_timeline(master: &str, form: &str) {
    let (mut s, line) = dropped(master);
    list(&mut s, line, "TimelineType", form);
    let mut wrong = Vec::new();
    for words in ["as made", LONG] {
        if words == LONG {
            for mark in marks_of(&mut s, line) {
                let member = words_member(&s, mark);
                run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": LONG}));
            }
        }
        for mark in MARKS {
            choose_marks(&mut s, line, mark);
            for place in PLACES {
                choose(&mut s, line, place);
                for date in DATES {
                    choose(&mut s, line, date);
                    wrong.extend(faults(&mut s, line).into_iter().take(2).map(|why| format!("{words}, {}, {place}, {date}: {why}", mark.0)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{master} as {form}: {} faults\n{}", wrong.len(), wrong.join("\n"));
}

/// Where the shape's visible handle is on the page, its row and whether it moves sideways.
fn handle(s: &mut Session, id: u32) -> (String, (f64, f64), bool) {
    let shown = handles(s, id).into_iter().find(|h| h["visible"] == true).unwrap();
    (shown["row"].as_str().unwrap().to_owned(), place(&shown), shown["drag_x"] == true)
}

fn handles(s: &mut Session, id: u32) -> Vec<serde_json::Value> {
    run(s, "shape.controls", json!({"id": id, "page": 1}))["handles"].as_array().unwrap().clone()
}

fn place(handle: &serde_json::Value) -> (f64, f64) {
    (handle["x"].as_f64().unwrap(), handle["y"].as_f64().unwrap())
}

/// Where the stem of the shape ends while its words are where a drop puts them: at the handle of its bend, or at the only place it has a handle.
fn bend(s: &mut Session, id: u32) -> (f64, f64) {
    let all = handles(s, id);
    place(all.iter().find(|h| h["visible"] != true).unwrap_or(&all[0]))
}

/// The words of the shape stand at its handle, on the side away from its marker, its stem ends at `stem`, and nothing of the shape crosses the words.
fn assert_words_at_the_handle(s: &mut Session, id: u32, stem: (f64, f64), case: &str, wrong: &mut Vec<String>) {
    let (_, at, _) = handle(s, id);
    let drawn = Drawn::of(doc(s), 1);
    wrong.extend(drawn.crossings(&[id], &[id]).into_iter().map(|why| format!("{case}: {why}")));
    let lines = drawn.lines_of(id);
    let Some(all) = lines.iter().map(|line| line.at).reduce(|a, b| a.union(b)) else { return };
    // The marker of a milestone stands on the middle of its box or on the upper edge of the bar, as its menu says.
    let held = s.execute("sheet.cell", &json!({"id": id, "page": 1, "cell": "User.MarkerAt"}));
    let marker = held.ok().and_then(|held| held["value"].as_f64()).unwrap_or(0.5);
    let above = at.1 >= cell(s, id, "PinY") + cell(s, id, "Height") * (marker - 0.5);
    let gap = if above { all.y0 - at.1 } else { at.1 - all.y1 };
    if !(0.0..0.12).contains(&gap) {
        wrong.push(format!("{case}: the words {:?} are {gap:.3} in from the handle {at:.3?}", texts(&lines)));
    }
    if (all.center().x - at.0).abs() > 0.05 {
        wrong.push(format!("{case}: the words stand at {:.3}, the handle at {:.3}", all.center().x, at.0));
    }
    if !drawn.has_an_end_at(id, stem) {
        wrong.push(format!("{case}: no stem ends at {stem:.3?}"));
    }
}

fn texts(lines: &[Words]) -> Vec<String> {
    lines.iter().map(|line| line.text.trim().to_owned()).collect()
}

/// Each marker, each choice of what the words show and each place its handle is dragged to.
fn check_milestone(master: &str) {
    let mut wrong = Vec::new();
    let (mut s, id) = dropped(master);
    run(&mut s, "timeline.configure", json!({"id": id, "page": 1, "start": "2026-12-24", "description": DESCRIPTION}));
    for marker in MARKERS {
        list(&mut s, id, "MilestoneType", marker);
        let stem = bend(&mut s, id);
        assert_words_at_the_handle(&mut s, id, stem, marker, &mut wrong);
    }
    for (date, description) in [(true, true), (true, false), (false, true), (false, false)] {
        for (row, below) in [("DescriptionPlacementAboveDate", false), ("DescriptionPlacementBelowDate", true)] {
            for (toggle, name, on) in [("ShowDate", "ShowDate", date), ("ShowDescription", "ShowDescription", description)] {
                if (named_flag(&mut s, id, name) != 0) != on {
                    choose(&mut s, id, toggle);
                }
            }
            choose(&mut s, id, row);
            let case = format!("date {date}, description {description}, below {below}");
            let stem = bend(&mut s, id);
            assert_words_at_the_handle(&mut s, id, stem, &case, &mut wrong);
            let mut wanted: Vec<&str> =
                [(date, "24 Dec 2026"), (description, DESCRIPTION)].iter().filter(|(on, _)| *on).map(|(_, text)| *text).collect();
            if !below {
                wanted.reverse();
            }
            let shown = texts(&Drawn::of(doc(&s), 1).lines_of(id));
            if shown != wanted {
                wrong.push(format!("{case}: it shows {shown:?}"));
            }
        }
    }
    for toggle in ["ShowDate", "ShowDescription"] {
        choose(&mut s, id, toggle);
    }
    let (row, home, sideways) = handle(&mut s, id);
    for (dx, dy) in [(1.4, 0.8), (-1.6, 0.3), (0.0, 0.4), (1.5, -0.6), (-1.5, -0.75), (1.2, -1.9), (-1.0, -1.6), (0.0, -1.8)] {
        if !sideways && dy > -1.0 && dy < 0.0 {
            // Straight over the marker there is no room beside it.
            continue;
        }
        let to = (home.0 + if sideways { dx } else { 0.0 }, home.1 + dy);
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": to.0, "y": to.1}));
        let (_, at, _) = handle(&mut s, id);
        assert!((at.0 - to.0).hypot(at.1 - to.1) < 1.0e-6, "the handle went to {at:?}, not to {to:?}");
        assert_words_at_the_handle(&mut s, id, at, &format!("its handle moved by {dx}, {dy}"), &mut wrong);
    }
    assert!(wrong.is_empty(), "{master}: {} faults\n{}", wrong.len(), wrong.join("\n"));
}

/// The number the shape's `User` row `row` holds.
fn named_flag(s: &mut Session, id: u32, row: &str) -> i64 {
    let answer = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": format!("User.{row}")}));
    answer["value"].as_f64().map_or_else(|| i64::from(answer["value"] == true), |v| v as i64)
}

/// Each form of an interval, as long as it is dropped and as short as a few days are, with and without a part done, and with each choice of what its words show.
fn check_interval(master: &str) {
    let mut wrong = Vec::new();
    let (mut s, id) = dropped(master);
    run(&mut s, "timeline.configure", json!({"id": id, "page": 1, "start": "2026-12-01", "finish": "2026-12-24", "description": DESCRIPTION}));
    for form in STRETCHES {
        list(&mut s, id, "IntervalType", form);
        for width in ["", "1.2 in", "0.5 in", "0.1 in"] {
            if !width.is_empty() {
                run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": width}));
            }
            for done in ["0", "40", "100"] {
                list(&mut s, id, "PercentComplete", done);
                for description in ["0", "1"] {
                    user(&mut s, id, "ShowDescription", description);
                    let drawn = Drawn::of(doc(&s), 1);
                    let case = format!("{form}, {width} long, {done}% done, description {description}");
                    wrong.extend(drawn.crossings(&[id], &[id]).into_iter().take(2).map(|why| format!("{case}: {why}")));
                    if drawn.lines_of(id).is_empty() {
                        wrong.push(format!("{case}: no words"));
                    }
                }
            }
        }
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "40 mm"}));
    }
    assert!(wrong.is_empty(), "{master}: {} faults\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn no_line_crosses_the_word_of_a_today_marker() {
    let mut wrong = Vec::new();
    let (mut s, id) = dropped("timeline.today-marker");
    let (row, home, _) = handle(&mut s, id);
    for (dx, dy) in [(0.0, 0.0), (1.0, 0.4), (-1.0, 0.1), (0.0, 0.6), (0.9, -1.6), (0.0, -1.9)] {
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": home.0 + dx, "y": home.1 + dy}));
        let (_, at, _) = handle(&mut s, id);
        assert_words_at_the_handle(&mut s, id, at, &format!("its handle moved by {dx}, {dy}"), &mut wrong);
    }
    assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong.join("\n"));
}

/// The marks of `line`, each with its place along the page and the lines of words it shows.
fn lines_each(s: &mut Session, line: u32) -> Vec<(f64, Vec<Words>)> {
    let drawn = Drawn::of(doc(s), 1);
    marks_of(s, line).into_iter().map(|id| (cell(s, id, "PinX"), drawn.lines_of(id))).collect()
}

#[test]
fn a_date_stands_on_one_line_where_the_way_to_the_next_mark_has_room() {
    for master in ["timeline.block-timeline", "timeline.line-timeline", "timeline.cylindrical-timeline"] {
        let (mut s, line) = dropped(master);
        for (_, lines) in lines_each(&mut s, line) {
            assert_eq!(lines.len(), 1, "{master}: {:?}", texts(&lines));
        }
        // Twelve months on nine inches: February is 0.69 in long, and its two dates still have room beside each other.
        run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2027-01-01", "finish": "2027-12-31"}));
        let dates = lines_each(&mut s, line);
        assert_eq!(dates.len(), 13, "{master}: twelve months and the finish");
        for (at, lines) in &dates {
            // The start of December and the finish stand a month apart too.
            assert_eq!(lines.len(), 1, "{master} at {at}: {:?}", texts(lines));
        }
        assert_eq!(faults(&mut s, line), Vec::<String>::new(), "{master}");
    }
}

#[test]
fn a_date_breaks_only_when_the_way_to_the_next_mark_is_too_short_for_it() {
    let (mut s, line) = dropped("timeline.block-timeline");
    // Three marks: 4.5 in apart, which holds the long date on one line.
    run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2026-01-01", "finish": "2027-12-31", "scale": "years"}));
    let marks = marks_of(&mut s, line);
    assert_eq!(marks.len(), 3);
    for mark in &marks {
        let member = words_member(&s, *mark);
        run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": LONG}));
    }
    let drawn = Drawn::of(doc(&s), 1);
    assert!(marks.iter().all(|id| texts(&drawn.lines_of(*id)) == [LONG]), "a long date has 4.5 in: {:?}", texts(&drawn.lines_of(marks[1])));
    // On a line of two inches it has one inch, and breaks between its words.
    let begin = cell(&mut s, line, "BeginX");
    run(&mut s, "sheet.set_cell", json!({"id": line, "page": 1, "cell": "EndX", "formula": format!("{} in", begin + 2.0)}));
    let drawn = Drawn::of(doc(&s), 1);
    for id in marks_of(&mut s, line) {
        let lines = drawn.lines_of(id);
        assert!(lines.len() > 1, "{:?}", texts(&lines));
        assert!(lines.iter().all(|l| l.at.width() <= 1.0 + 1.0e-6), "{lines:?}");
    }
    assert_eq!(faults(&mut s, line), Vec::<String>::new());
}

#[test]
fn no_line_crosses_the_words_on_a_page_of_another_scale() {
    let mut wrong = Vec::new();
    for drawing in [0.25, 2.0, 4.0, 8.0] {
        for master in ["timeline.block-timeline", "timeline.line-timeline", "timeline.cylindrical-timeline"] {
            let (mut s, line) = dropped_at(drawing, master);
            wrong.extend(faults(&mut s, line).into_iter().map(|why| format!("{master}, {drawing}: {why}")));
        }
        for master in [
            "timeline.diamond-milestone",
            "timeline.pin-milestone",
            "timeline.block-interval",
            "timeline.cylindrical-interval",
            "timeline.bracket-interval-1",
        ] {
            let (s, id) = dropped_at(drawing, master);
            let drawn = Drawn::of(doc(&s), 1);
            wrong.extend(drawn.crossings(&[id], &[id]).into_iter().map(|why| format!("{master}, {drawing}: {why}")));
            if drawn.lines_of(id).len() < 2 {
                wrong.push(format!("{master}, {drawing}: it shows {:?}", texts(&drawn.lines_of(id))));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn dates_that_would_lie_over_each_other_are_left_out_and_come_back_with_the_room() {
    let (mut s, line) = dropped("timeline.block-timeline");
    run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2027-01-04", "finish": "2027-06-28", "scale": "weeks"}));
    let shown = |s: &mut Session| lines_each(s, line).iter().filter(|(_, lines)| !lines.is_empty()).count();
    let marks = marks_of(&mut s, line).len();
    assert_eq!(marks, 26);
    let few = shown(&mut s);
    // Nine inches hold a date every 0.72 in: every second week.
    assert!((10..=14).contains(&few), "{few} of {marks} dates");
    for (at, lines) in lines_each(&mut s, line) {
        assert!(lines.len() <= 1, "at {at}: {:?}", texts(&lines));
    }
    assert_eq!(faults(&mut s, line), Vec::<String>::new());
    let steps = snapshot(&s).undo_steps;
    let begin = cell(&mut s, line, "BeginX");
    run(&mut s, "sheet.set_cell", json!({"id": line, "page": 1, "cell": "EndX", "formula": format!("{} in", begin + 20.0)}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one step");
    assert_eq!(shown(&mut s), marks, "twenty inches hold them all");
    assert_eq!(faults(&mut s, line), Vec::<String>::new());
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s), few, "after the undo");
}

#[test]
fn a_choice_for_the_marks_is_one_step_and_an_undo_takes_it_back() {
    let (mut s, line) = dropped("timeline.block-timeline");
    let places = |s: &Session| Drawn::of(doc(s), 1).words.iter().map(|w| (w.text.clone(), w.at)).collect::<Vec<_>>();
    let (was, steps) = (places(&s), snapshot(&s).undo_steps);
    choose(&mut s, line, "InterimDateLocationAbove");
    let above = places(&s);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one step");
    let bar = cell(&mut s, line, "BeginY");
    assert!(was.iter().all(|(_, at)| at.y1 < bar), "the dates stood below: {was:?}");
    assert!(above.len() == was.len() && above.iter().all(|(_, at)| at.y0 > bar), "the dates stand above: {above:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(places(&s), was, "after the undo");
}

#[test]
fn the_dates_of_a_turned_timeline_turn_with_it_and_stay_clear() {
    let (mut s, line) = dropped("timeline.block-timeline");
    let (x, y) = (cell(&mut s, line, "PinX"), cell(&mut s, line, "PinY"));
    for (what, a, b) in [("upright", (x, y - 4.0), (x, y + 4.0)), ("from right to left", (x + 4.0, y), (x - 4.0, y))] {
        for (end, to) in [("begin", a), ("end", b)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": to.0, "y": to.1}, "page": 1}));
        }
        assert_eq!(faults(&mut s, line), Vec::<String>::new(), "{what}: turned");
        run(&mut s, "timeline.configure", json!({"id": line, "page": 1}));
        assert_eq!(faults(&mut s, line), Vec::<String>::new(), "{what}: configured again");
    }
}

/// The lines of words of the page, in one order, each with its place.
fn all_words(d: &Document) -> Vec<(String, [f64; 4])> {
    let drawn = Drawn::of(d, 1);
    let tops: std::collections::BTreeSet<u32> = drawn.words.iter().map(|w| w.top).collect();
    let mut lines: Vec<(String, [f64; 4])> =
        tops.into_iter().flat_map(|top| drawn.lines_of(top)).map(|l| (l.text.trim().to_owned(), [l.at.x0, l.at.y0, l.at.x1, l.at.y1])).collect();
    lines.sort_by(|a, b| a.0.cmp(&b.0).then(a.1[1].total_cmp(&b.1[1])).then(a.1[0].total_cmp(&b.1[0])));
    lines
}

/// A page with timelines of three forms and places of the dates, milestones as they are dropped and with their words dragged, and intervals long and short.
fn page_of_every_kind() -> Session {
    let mut s = blank_session();
    for (y, form, date) in
        [(1.0, "Block", "InterimDateLocationBelow"), (3.0, "Line", "InterimDateLocationAbove"), (5.0, "Cylindrical", "InterimDateLocationInside")]
    {
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, y);
        list(&mut s, line, "TimelineType", form);
        choose(&mut s, line, date);
    }
    for (x, master, by) in [
        (1.5, "timeline.diamond-milestone", (0.0, 0.0)),
        (4.0, "timeline.pin-milestone", (0.0, 0.3)),
        (6.0, "timeline.square-milestone", (1.2, -1.7)),
    ] {
        let id = drop_shape(&mut s, master, x, 7.0);
        run(&mut s, "timeline.configure", json!({"id": id, "page": 1, "start": "2026-12-24", "description": DESCRIPTION}));
        let (row, at, _) = handle(&mut s, id);
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": at.0 + by.0, "y": at.1 + by.1}));
    }
    for (x, width) in [(8.5, "40 mm"), (10.2, "0.3 in")] {
        let id = drop_shape(&mut s, "timeline.block-interval", x, 7.0);
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": width}));
    }
    s
}

#[test]
fn the_words_stand_in_the_same_places_in_a_file_opened_again() {
    let dir = Dir::new();
    let mut s = page_of_every_kind();
    let was = all_words(doc(&s));
    assert!(was.len() > 30, "{was:?}");
    let mut wrong = Vec::new();
    for format in ["diacraft", "vsdx", "odg", "drawio"] {
        let path = dir.path(&format!("timeline.{format}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path": path}));
        let now = all_words(doc(&opened));
        if now.len() != was.len() {
            wrong.push(format!("{format}: {} lines of words, not {}", now.len(), was.len()));
        }
        for ((text, old), (read, new)) in was.iter().zip(&now) {
            let off = old.iter().zip(new).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            if text != read || off > 0.03 {
                wrong.push(format!("{format}: {text:?} at {old:.3?} is {read:?} at {new:.3?}"));
            }
        }
        let d = doc(&opened);
        let ids: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let drawn = Drawn::of(d, 1);
        wrong.extend(ids.iter().flat_map(|id| drawn.crossings(&[*id], &[*id])).map(|why| format!("{format}: {why}")));
    }
    assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong.join("\n"));
}

/// The boxes of the date and of the description of the group `id`, its last two members, in the group's own frame and in millimetres: the middle, the width and the height of each.
fn blocks_of(s: &mut Session, id: u32) -> [[f64; 4]; 2] {
    let members: Vec<u32> = {
        let d = doc(s);
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().children.iter().map(|member| member.id).collect()
    };
    let [.., date, description] = members[..] else { panic!("{members:?}") };
    [date, description].map(|member| ["PinX", "PinY", "Width", "Height"].map(|name| cell(s, member, name) * 25.4))
}

#[track_caller]
fn assert_near(found: [f64; 4], wanted: [f64; 4], what: &str) {
    assert!(found.iter().zip(&wanted).all(|(a, b)| (a - b).abs() < 0.05), "{what}: {found:.3?}, not {wanted:.3?}");
}

#[test]
fn the_date_of_a_milestone_stands_over_its_description_in_a_block_of_its_own() {
    for (master, x, y) in [
        ("line", -4.5, 21.0),
        ("diamond", -4.5, 21.0),
        ("square", -4.5, 21.0),
        ("circle", -4.5, 21.0),
        ("triangle", -4.5, 21.0),
        ("x", -4.5, 21.0),
        ("2-triangle", -4.5, 21.0),
        ("cylindrical", -4.5, 21.0),
        ("synchronized", -4.5, 21.0),
        ("pin", 1.5, 15.75),
    ] {
        // The places on a metric page; the US milestone is 1/8 by 3/8 in where the metric one is 3 by 9 mm, and its handle stands in proportion. The cylindrical one, which the stencil does
        // not show, has the metric size on both pages.
        let grown = if master == "cylindrical" { 1.0 } else { 25.4 / 24.0 };
        let (x, y) = (x * grown, y * grown);
        let (mut s, id) = dropped(&format!("timeline.{master}-milestone"));
        let as_dropped = texts(&Drawn::of(doc(&s), 1).lines_of(id));
        assert!(as_dropped.len() == 2 && as_dropped[1] == "Milestone Description", "{master} as it is dropped: {as_dropped:?}");
        run(&mut s, "timeline.configure", json!({"id": id, "page": 1, "start": "2026-12-24", "description": "Milestone Description"}));
        let [date, description] = blocks_of(&mut s, id);
        assert_near(date, [x, y + 7.4631, 25.0, 4.9754], master);
        // As wide as the letters and a space of 8 points, whatever the face, and never under 25 mm.
        let letters = Drawn::of(doc(&s), 1).lines_of(id)[1].at.width() * 25.4;
        let wide = (letters + 0.25 * 8.0 * 25.4 / 72.0).max(25.0);
        assert!((description[2] - wide).abs() < 0.3, "{master}: {} for letters of {letters}", description[2]);
        assert_near(description, [x, y + 2.4877, description[2], 4.9754], master);
        assert_eq!(texts(&Drawn::of(doc(&s), 1).lines_of(id)), ["24 Dec 2026", "Milestone Description"], "{master}: a line each");
    }
}

#[test]
fn the_dates_of_a_block_interval_stand_over_its_description_as_wide_as_the_interval() {
    let (mut s, id) = dropped("timeline.block-interval");
    run(&mut s, "timeline.configure", json!({"id": id, "page": 1, "start": "2026-12-01", "finish": "2026-12-24", "description": DESCRIPTION}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Width", "formula": "73.9121 mm"}));
    let [dates, description] = blocks_of(&mut s, id);
    // A line over the middle of the bar and one under it: the US bar is 3/8 in high, so its middle is at 4.7625 mm.
    assert_near(dates, [36.956, 4.7625 + 2.4877, 73.9121, 4.9754], "the dates");
    assert_near(description, [36.956, 4.7625 - 2.4877, 73.9121, 4.9754], "the description");
}

#[test]
fn a_long_description_grows_away_from_the_stem_and_moves_the_date_with_it() {
    let (mut s, id) = dropped("timeline.diamond-milestone");
    let long = "The first of the houses is ready for the people who are going to live in it. ".repeat(4);
    run(&mut s, "timeline.configure", json!({"id": id, "page": 1, "start": "2026-12-24", "description": long}));
    let lines = Drawn::of(doc(&s), 1).lines_of(id);
    assert!(lines.len() > 2 && lines[0].text.trim() == "24 Dec 2026", "{:?}", texts(&lines));
    assert!(lines.windows(2).all(|pair| pair[0].at.y0 >= pair[1].at.y1), "no line lies over the next: {lines:?}");
    let mut wrong = Vec::new();
    let stem = bend(&mut s, id);
    assert_words_at_the_handle(&mut s, id, stem, "a long description", &mut wrong);
    assert_eq!(wrong, Vec::<String>::new());
}

/// How far the tops of the letters of the first, of a middle and of the last date of `line` are under the middle of the bar, in millimetres.
fn depths(s: &mut Session, line: u32) -> [f64; 3] {
    let middle = cell(s, line, "BeginY");
    let dates = lines_each(s, line);
    [0, 3, dates.len() - 1].map(|i| (middle - dates[i].1[0].at.y1) * 25.4)
}

#[test]
fn the_dates_stand_where_the_tick_ends_and_the_start_and_the_finish_three_millimetres_further() {
    for (form, interim) in [("Block", 4.5 + 5.0), ("Line", 6.5), ("Cylindrical", 4.5 + 2.0)] {
        let master = format!("timeline.{}-timeline", form.to_lowercase());
        let (mut s, line) = dropped(&master);
        run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2026-12-01", "finish": "2027-06-01"}));
        let [start, middle, finish] = depths(&mut s, line);
        assert!((middle - interim).abs() < 0.3, "{form}: {middle:.2} mm under the middle of the bar, not {interim}");
        assert!((start - middle - 3.0).abs() < 0.15 && (finish - middle - 3.0).abs() < 0.15, "{form}: {start:.2}, {middle:.2}, {finish:.2}");
        choose(&mut s, line, "InterimDateLocationAbove");
        let dates = lines_each(&mut s, line);
        let low = |i: usize| dates[i].1[0].at.y0;
        assert!((low(0) - low(3) - 3.0 / 25.4).abs() < 0.006 && (low(0) - low(dates.len() - 1)).abs() < 0.001, "{form}: the mirror over the bar");
    }
}

#[test]
fn the_member_of_a_date_stays_on_the_middle_of_the_bar_and_its_text_block_goes_where_the_menu_says() {
    let (mut s, line) = dropped("timeline.block-timeline");
    run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2026-12-01", "finish": "2027-06-01"}));
    let marks = marks_of(&mut s, line);
    let date = words_member(&s, marks[3]);
    for (place, pin) in [("InterimDateLocationBelow", -6.3676), ("InterimDateLocationAbove", 12.3676), ("InterimDateLocationInside", 4.5)] {
        choose(&mut s, line, place);
        let [y, high, text] = ["PinY", "Height", "TxtPinY"].map(|name| cell(&mut s, date, name) * 25.4);
        assert!((y - 4.5).abs() < 0.01 && (high - 9.0).abs() < 0.01, "{place}: the member at {y}, {high} high");
        assert!((text - pin).abs() < 0.01, "{place}: the text block at {text}, not {pin}");
    }
    let wide = |s: &mut Session, mark: u32| cell(s, words_member(s, mark), "Width") * 25.4;
    choose(&mut s, line, "InterimDateLocationBelow");
    assert!((wide(&mut s, marks[0]) - 25.0).abs() < 0.01 && (wide(&mut s, marks[6]) - 25.0).abs() < 0.01, "the start and the finish");
    // The letters, a space of 8 points and the margins of 4 points.
    let letters = Drawn::of(doc(&s), 1).lines_of(marks[3])[0].at.width() * 25.4;
    let block = wide(&mut s, marks[3]);
    assert!((block - letters - (0.278 * 8.0 + 8.0) * 25.4 / 72.0).abs() < 0.2, "a date is as wide as its words: {block}, the letters {letters}");
}
