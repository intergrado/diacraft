//! Extension Lines... of a dimension (S-R9, SV3): the choice hides the extension line at the begin, at the end or both, and nothing else, in what a picture of the page
//! shows and in what every file carries. The legs of an angle are its extension lines: the first runs along the line of its ends.

use std::fs::File;
use std::io::BufReader;

use diacraft_doc::Master;
use serde_json::json;

use super::*;
use crate::stencil::flowchart_tests::Dir;
use crate::stencil::{find_master, known_master};

/// The eight straight dimensions (places 1 to 8).
const STRAIGHT: [&str; 8] =
    ["horizontal", "vertical", "horizontal-outside", "vertical-outside", "aligned-even", "aligned-uneven", "aligned-out-even", "aligned-out-uneven"];

/// The four of an angle (places 20 to 23).
const ANGLES: [&str; 4] = ["angle-center", "angle-even", "angle-uneven", "angle-outside"];

/// The dots to an inch of the pictures the tests look at.
const DPI: f64 = 150.0;

fn twelve() -> impl Iterator<Item = (&'static str, bool)> {
    STRAIGHT.iter().map(|short| (*short, false)).chain(ANGLES.iter().map(|short| (*short, true)))
}

/// Each choice of Extension Lines, and whether the line at the begin and the line at the end show: of an angle the leg along the line of its ends and the other.
fn choices(angle: bool) -> [(&'static str, [bool; 2]); 4] {
    let (begin_only, end_only) = if angle { ("1st extension only", "2nd extension only") } else { ("Begin only", "End only") };
    [("Both", [true, true]), (begin_only, [true, false]), (end_only, [false, true]), ("Neither", [false, false])]
}

fn choose(s: &mut Session, id: u32, value: &str) {
    run(s, "shapedata.set", json!({"page": 1, "id": id, "row": "ExtensionLines", "value": value}));
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The two extension lines of a dimension that shows both: at the begin, then at the end; of an angle the leg along the line of its ends, then the other. Each runs from what it measures.
fn extension_lines(s: &Session, id: u32, angle: bool) -> [Mark; 2] {
    let drawn = marks(s, id);
    let lines: Vec<&Mark> = drawn.iter().filter(|m| m.kind == Kind::Line).collect();
    let only = |is: &dyn Fn(&[P]) -> bool| -> Mark {
        let found: Vec<&&Mark> = lines.iter().filter(|m| is(&m.points)).collect();
        assert_eq!(found.len(), 1, "{lines:?}");
        (*found[0]).clone()
    };
    if angle {
        let level = |p: &[P]| (p[1].1 - p[0].1).abs() < 0.01;
        [only(&level), only(&|p| !level(p))]
    } else {
        let width = cell(s, id, "Width") * MM;
        let upright = |p: &[P], x: f64| (p[0].0 - x).abs() < 0.01 && (p[1].0 - x).abs() < 0.01;
        [only(&|p| upright(p, 0.0)), only(&|p| upright(p, width))]
    }
}

/// The place on the page, in inches, of the place (`x`, `y`) millimetres of the own frame of the shape `id`.
fn on_page(s: &Session, id: u32, (x, y): P) -> P {
    let get = |name: &str| held(s, id, &CellAddr::direct(name)).unwrap_or(0.0);
    let mirrored = |name: &str| if get(name) == 0.0 { 1.0 } else { -1.0 };
    let (dx, dy) = ((x / MM - get("LocPinX")) * mirrored("FlipX"), (y / MM - get("LocPinY")) * mirrored("FlipY"));
    let (sin, cos) = get("Angle").sin_cos();
    (get("PinX") + dx * cos - dy * sin, get("PinY") + dx * sin + dy * cos)
}

/// A place on each of the two extension lines, on the page, where nothing else of the picture stands: a third of the way along the line of a straight dimension, and seven tenths along the
/// leg of an angle, whose value stands at the middle of the line of its ends and so covers the inner part of the first leg.
fn places(s: &Session, id: u32, angle: bool) -> [P; 2] {
    let share = if angle { 0.7 } else { 0.3 };
    extension_lines(s, id, angle).map(|line| {
        let (from, to) = (line.points[0], line.points[1]);
        on_page(s, id, (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share))
    })
}

/// Whether a picture of page 1 has ink at each of `places` (inches from the page's lower left corner), within two dots.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place on the page is a dot of its picture")]
fn painted(s: &mut Session, places: &[P]) -> Vec<bool> {
    let dir = Dir::new();
    let path = dir.path("page.png");
    run(s, "file.export", json!({"path": path, "dpi": DPI, "page": 1}));
    let mut reader = png::Decoder::new(BufReader::new(File::open(&path).unwrap())).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let (width, height, samples) = (info.width as usize, info.height as usize, info.color_type.samples());
    let ink = |x: usize, y: usize| pixels[(y * width + x) * samples] < 235;
    places
        .iter()
        .map(|(x, y)| {
            let (at_x, at_y) = ((x * DPI).round() as usize, height - (y * DPI).round() as usize);
            (at_y - 2..=at_y + 2).any(|y| (at_x - 2..=at_x + 2).any(|x| ink(x, y)))
        })
        .collect()
}

#[test]
fn each_choice_leaves_its_own_extension_lines_and_everything_else_as_dropped() {
    let mut wrong = Vec::new();
    for (short, angle) in twelve() {
        let (mut s, id) = dropped(short);
        let (both, value) = (marks(&s, id), shown(&s, id));
        let lines = extension_lines(&s, id, angle);
        for (choice, shows) in choices(angle).into_iter().chain([("Both", [true, true])]) {
            choose(&mut s, id, choice);
            let hidden = |m: &Mark| lines.iter().zip(shows).any(|(line, shows)| !shows && same(std::slice::from_ref(m), std::slice::from_ref(line)));
            let want: Vec<Mark> = both.iter().filter(|m| !hidden(m)).cloned().collect();
            let got = marks(&s, id);
            if !same(&got, &want) || shown(&s, id) != value {
                wrong.push(format!("{short} at {choice}: {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_picture_has_ink_where_the_choice_shows_an_extension_line_and_none_where_it_hides_one() {
    let mut wrong = Vec::new();
    for (short, angle) in twelve() {
        let (mut s, id) = dropped(short);
        let places = places(&s, id, angle);
        for (choice, shows) in choices(angle) {
            choose(&mut s, id, choice);
            let got = painted(&mut s, &places);
            if got != shows {
                wrong.push(format!("{short} at {choice}: ink at the begin and end {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_menu_item_opens_the_row_and_the_choice_is_one_step_of_shape_data() {
    for (short, _) in twelve() {
        let (mut s, id) = dropped(short);
        let opened = run(&mut s, "shape.run_action", json!({"page": 1, "id": id, "row": "ExtensionLines"}));
        assert_eq!(opened["rows"], json!(["ExtensionLines"]), "{short}: {opened}");
        let (both, before) = (marks(&s, id), steps(&s));
        choose(&mut s, id, "Neither");
        assert_eq!(steps(&s), before + 1, "{short}");
        assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Shape Data"), "{short}");
        assert!(!same(&marks(&s, id), &both), "{short}: nothing changed");
        run(&mut s, "edit.undo", json!({}));
        assert!(same(&marks(&s, id), &both), "{short}: undo brings both back");
        run(&mut s, "edit.redo", json!({}));
        assert!(!same(&marks(&s, id), &both), "{short}: redo hides them again");
    }
}

/// S-R9: begin and end are the shape's own, also where it runs from right to left or slants; an upright one, which measures no way from right to left, runs downward.
#[test]
fn begin_only_shows_the_line_at_the_begin_of_a_dimension_however_it_runs() {
    let slant = (std::f64::consts::PI / 6.0).sin_cos();
    let slanted = ("30 degrees", (3.0, 4.0), (3.0 + 2.0 * slant.1, 4.0 + 2.0 * slant.0));
    let mut wrong = Vec::new();
    for (short, angle) in twelve() {
        let back = if short.starts_with("vertical") { ("downward", (5.0, 5.0), (5.0, 3.0)) } else { ("right to left", (5.0, 5.0), (3.0, 5.0)) };
        for (name, begin, end) in [back, slanted] {
            let (mut s, id) = dropped(short);
            for (which, (x, y)) in [("begin", begin), ("end", end)] {
                run(&mut s, "shape.set_end", json!({"page": 1, "id": id, "end": which, "x": x, "y": y}));
            }
            let lines = extension_lines(&s, id, angle);
            let far_of = |line: &Mark| on_page(&s, id, line.points[1]);
            let near_of = |line: &Mark| on_page(&s, id, line.points[0]);
            // How far along the run from the begin to the end a place lies, and how far aside of it.
            let run_to = (end.0 - begin.0, end.1 - begin.1);
            let long = run_to.0.hypot(run_to.1);
            let along = |p: P| ((p.0 - begin.0) * run_to.0 + (p.1 - begin.1) * run_to.1) / long;
            let aside = |p: P| ((p.0 - begin.0) * run_to.1 - (p.1 - begin.1) * run_to.0) / long;
            let toward_the_end = |p: P| aside(p).abs() < 0.01 && along(p) > 0.0;
            // A straight dimension's line crosses the run at an end, and may start short of it, for the run goes through the middle of a figure of some height; the second of an uneven
            // one crosses where the second measured point stands. An angle's two legs leave the vertex, and the first runs along the run.
            let first_is_the_begin = if angle {
                toward_the_end(far_of(&lines[0])) && !toward_the_end(far_of(&lines[1]))
            } else {
                let second = along(near_of(&lines[1]));
                along(near_of(&lines[0])).abs() < 0.01 && if short.ends_with("uneven") { second > 0.01 } else { (second - long).abs() < 0.01 }
            };
            assert!(first_is_the_begin, "{short}, {name}: {lines:?}");
            let shown_at = places(&s, id, angle);
            for (choice, shows) in choices(angle) {
                choose(&mut s, id, choice);
                let got = painted(&mut s, &shown_at);
                if got != shows {
                    wrong.push(format!("{short}, {name}, at {choice}: ink at the begin and end {got:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_saved_drawing_paints_the_chosen_lines_when_it_is_opened_again() {
    let mut s = drawing("metric");
    let (mut ids, mut shown_at, mut want) = (Vec::new(), Vec::new(), Vec::new());
    for ((short, angle), place) in twelve().zip(0u32..) {
        let at = (1.5 + 2.5 * f64::from(place % 3), 2.0 + 2.5 * f64::from(place / 3));
        let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), at);
        shown_at.extend(places(&s, id, angle));
        // Begin only, End only and Neither in turn.
        let (choice, shows) = choices(angle)[1 + place as usize % 3];
        choose(&mut s, id, choice);
        want.extend(shows);
        ids.push(id);
    }
    assert_eq!(painted(&mut s, &shown_at), want, "as chosen");
    let dir = Dir::new();
    for extension in ["vsdx", "diacraft", "odg"] {
        let path = dir.path(&format!("dimensions.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        assert_eq!(painted(&mut again, &shown_at), want, "{extension}");
        // The `.odg` holds what is drawn; the other two hold the figure that reads the row.
        if extension != "odg" {
            for id in &ids {
                choose(&mut again, *id, "Neither");
            }
            assert_eq!(painted(&mut again, &shown_at), vec![false; want.len()], "{extension}: chosen again after the save");
        }
    }
}

/// The straight masters that still wrote the identity of 0.3.0 write new ones, and a drawing's copy of an old one is still known. The other eight have new identities of 0.3.1.
#[test]
fn the_four_masters_with_a_released_identity_write_new_ones_and_know_their_old_ones() {
    for (short, released) in [("horizontal", 1), ("vertical", 31), ("aligned-even", 29), ("aligned-uneven", 28)] {
        let master = find_master(&format!("dimensioning-engineering.{short}")).unwrap();
        assert_ne!(master.written_identity().1, released, "{short}");
        let mut held = Master { id: 1, ..Master::default() };
        held.raw.push("BaseID", &format!("{{D1AC02D5-0000-4000-8000-{released:012X}}}"));
        assert_eq!(known_master(&held).map(|(_, spec)| spec.id), Some(master.id), "{short}");
    }
}
