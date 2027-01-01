//! Every dimension with a line after a drop on a page of each unit system, as the cells of the reference's masters say (S-R12, S-R13, SV7): its size, its run, its
//! handles, and where its number stands, how it is turned and what it says.

use diacraft_testkit_base::tsv::{Row, rows};

use super::further_lines::numbers;
use super::*;

const TABLE: &str = include_str!("drops.tsv");

/// How far a place may be off, in inches: the table has four decimals.
const NEAR: f64 = 0.0006;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < NEAR
}

fn number_of(row: &Row, column: &str) -> f64 {
    row.get(column).parse().unwrap_or_else(|_| panic!("{column} of {}", row.get("master")))
}

/// The master of a row: the one that the stencil lists under the name.
fn listed(row: &Row) -> &'static str {
    let stencil = crate::stencil::builtin_stencil(&format!("dimensioning-{}", row.get("stencil"))).unwrap();
    let short = row.get("master");
    stencil.listed().map(|master| master.id).find(|id| id.split_once('.').is_some_and(|(_, own)| own == short)).unwrap()
}

/// The handles, hidden ones too, in the order of their rows, in inches in the frame of the dimension.
fn handles(s: &mut Session, id: u32) -> Vec<P> {
    let answer = run(s, "shape.controls", json!({"id": id, "page": 1}));
    let place = |handle: &serde_json::Value, name: &str| handle[name].as_f64().unwrap();
    answer["handles"].as_array().unwrap().iter().map(|handle| (place(handle, "local_x"), place(handle, "local_y"))).collect()
}

/// What is wrong with the drop of `row`.
fn faults(row: &Row) -> Vec<String> {
    let mut s = drawing(row.get("page"));
    // Out of its stencil, which says the page default that the first dimension brings.
    let place = json!({"master": listed(row), "stencil": format!("dimensioning-{}", row.get("stencil")), "page": 1, "x": AT.0, "y": AT.1});
    let id = u32::try_from(run(&mut s, "shape.drop", place)["id"].as_u64().unwrap()).unwrap();
    let mut wrong = Vec::new();
    let mut hold = |what: &str, found: f64, want: f64| {
        if !close(found, want) {
            wrong.push(format!("{what} {found:.4}, not {want}"));
        }
    };
    let value = |name: &str| cell(&s, id, name);
    hold("width", value("Width"), number_of(row, "width"));
    hold("height", value("Height"), number_of(row, "height"));
    hold("turn", value("Angle").to_degrees(), number_of(row, "turn"));
    hold("across", value("EndX") - value("BeginX"), number_of(row, "across"));
    hold("up", value("EndY") - value("BeginY"), number_of(row, "up"));
    let shown = numbers(&s, id);
    assert_eq!(shown.len(), 1, "{}: one number after a drop: {shown:?}", listed(row));
    let (x, y, wide) = (shown[0].at.0 / MM, shown[0].at.1 / MM, shown[0].wide / MM);
    // Which way the block of the number runs in the frame of the dimension: along its line, or, level on the page, turned about its middle.
    let edge = row.get("edge");
    let at = match edge {
        "left" => x - wide / 2.0,
        "right" => x + wide / 2.0,
        "width" => x + wide,
        _ => x,
    };
    hold(&format!("the number's {edge}"), at, number_of(row, "x"));
    hold("the number's height", y, number_of(row, "y"));
    hold("the number's turn", shown[0].turn, number_of(row, "number_turn"));
    if shown[0].says != row.get("says") {
        wrong.push(format!("it says {:?}, not {:?}", shown[0].says, row.get("says")));
    }
    let want: Vec<P> =
        row.get("handles").split(';').map(|place| place.split_once(',').unwrap()).map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).collect();
    let found = handles(&mut s, id);
    assert_eq!(found.len(), want.len(), "{}: {found:?}", listed(row));
    for (place, (found, mut want)) in found.into_iter().zip(want).enumerate() {
        // The handle in the middle of a number goes by the width of the letters.
        if matches!(edge, "right" | "width") && close(want.1, y) && want.0 < 0.0 {
            want = (x, y);
        }
        if !close(found.0, want.0) || !close(found.1, want.1) {
            wrong.push(format!("handle {} {found:.4?}, not {want:?}", place + 1));
        }
    }
    wrong
}

fn sweep(page: &str, stencil: &str, count: usize) {
    let drops: Vec<Row> = rows(TABLE).into_iter().filter(|row| row.get("page") == page && row.get("stencil") == stencil).collect();
    assert_eq!(drops.len(), count, "{stencil} on a {page} page");
    let wrong: Vec<String> = drops
        .iter()
        .map(|row| (listed(row), faults(row)))
        .filter(|(_, wrong)| !wrong.is_empty())
        .map(|(id, wrong)| format!("{id}: {}", wrong.join("; ")))
        .collect();
    assert!(wrong.is_empty(), "{stencil} on a {page} page:\n{}", wrong.join("\n"));
}

#[test]
fn engineering_drops_on_a_us_page_as_its_us_stencil_does() {
    sweep("us", "engineering", 23);
}

#[test]
fn architectural_drops_on_a_us_page_as_its_us_stencil_does() {
    sweep("us", "architectural", 23);
}

#[test]
fn engineering_drops_on_a_metric_page_as_its_metric_stencil_does() {
    sweep("metric", "engineering", 23);
}

/// On a metric page the masters of the two stencils drop alike, but for Horizontal baseline, which is an inch long in Architectural (ours, no metric file of it was there).
#[test]
fn architectural_drops_on_a_metric_page_as_engineering_does() {
    let mut own = 0;
    for row in rows(TABLE).iter().filter(|row| row.get("page") == "us" && row.get("stencil") == "architectural") {
        let id = listed(row);
        let Some(short) = id.strip_prefix("dimensioning-architectural.") else { continue };
        own += 1;
        let [mine, theirs] = [id.to_owned(), format!("dimensioning-engineering.{short}")].map(|master| {
            let mut s = drawing("metric");
            let id = drop_at(&mut s, &master, AT);
            (cell(&s, id, "Width"), cell(&s, id, "Height"), marks(&s, id), numbers(&s, id)[0].clone(), handles(&mut s, id))
        });
        if short == "horizontal-baseline" {
            assert!((mine.0 - 1.0).abs() < 1.0e-6 && close(mine.1, theirs.1), "{} by {}", mine.0, mine.1);
            continue;
        }
        assert!(close(mine.0, theirs.0) && close(mine.1, theirs.1), "{short}: {} by {}", mine.0, mine.1);
        assert!(same(&mine.2, &theirs.2), "{short}: the figure");
        assert!(
            near(mine.3.at, theirs.3.at) && (mine.3.turn - theirs.3.turn).abs() < 0.01 && mine.3.says == theirs.3.says,
            "{short}: {:?} and {:?}",
            mine.3,
            theirs.3
        );
        assert!(mine.4.iter().zip(&theirs.4).all(|(a, b)| near(*a, *b)), "{short}: the handles");
    }
    assert_eq!(own, 10, "Architectural's own masters with a line");
}

/// The dimension line of Architectural ends in one slanted stroke through its end on a US page, and in an arrowhead of three points on a metric one, as Engineering's does on both (S-R13).
#[test]
fn an_architectural_line_ends_in_slanted_strokes_on_a_us_page() {
    for (page, stencil, short, strokes) in [
        ("us", "architectural", "horizontal", true),
        ("us", "architectural", "vertical-outside", true),
        ("us", "architectural", "aligned-uneven", true),
        ("us", "architectural", "horizontal-baseline", true),
        ("us", "engineering", "horizontal", false),
        ("us", "engineering", "aligned-out-uneven", false),
        ("metric", "architectural", "horizontal", false),
    ] {
        let mut s = drawing(page);
        let id = drop_at(&mut s, &format!("dimensioning-{stencil}.{short}"), AT);
        let level = cell(&s, id, "Height") * MM;
        let ends = [0.0, cell(&s, id, "Width") * MM];
        let drawn = marks(&s, id);
        let slanted =
            |x: f64| of(&drawn, Kind::Line).iter().any(|line| near(line[0], (x - 1.0, level - 1.0)) && near(line[1], (x + 1.0, level + 1.0)));
        let arrowhead = |x: f64| of(&drawn, Kind::Arrowhead).iter().any(|line| near(line[1], (x, level)));
        for x in ends {
            assert_eq!((slanted(x), arrowhead(x)), (strokes, !strokes), "{stencil}'s {short} on a {page} page, at {x}: {drawn:?}");
        }
    }
}

/// The connection point of an angle (M7, and the cells of the US masters): at its number after a drop, and of the outside form on the line that halves the angle, as far out as the arc.
#[test]
fn the_connection_point_of_an_angle_goes_with_its_arc() {
    for (page, short, want) in [
        ("us", "angle-center", 0.8642),
        ("us", "angle-even", 0.8642),
        ("us", "angle-uneven", 0.9428),
        ("us", "angle-outside", std::f64::consts::FRAC_1_SQRT_2),
        ("metric", "angle-center", 0.8531),
        ("metric", "angle-even", 0.8531),
        ("metric", "angle-uneven", 0.7925),
        ("metric", "angle-outside", 0.696),
    ] {
        let mut s = drawing(page);
        let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), AT);
        let sheet = SheetRef::Shape(super::further_lines::place(&s, id));
        let reader = crate::draw::Reader::new(s.document().unwrap());
        let point = ["X", "Y"].map(|name| reader.addr_number(&sheet, &CellAddr::in_row("Connection", None, diacraft_doc::RowKey::Ix(0), name)));
        assert!(close(point[0], want) && close(point[1], want), "{short} on a {page} page: {point:?}, not {want}");
    }
}

/// SV7: the number of an angle stays on the line that halves the angle, 0.2222 in beyond the arc, when the third handle takes the arc farther out.
#[test]
fn the_number_of_an_angle_goes_with_its_arc() {
    let (mut s, id) = dropped("angle-center");
    let place = super::further_lines::place(&s, id);
    let at = crate::draw::Reader::new(s.document().unwrap()).to_page(&place, (35.0 / MM, -0.0556));
    run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_3", "x": at.0, "y": at.1}));
    let found = numbers(&s, id)[0].at;
    assert!(far(found, (28.74, 28.74)) < 0.02, "{found:?}");
}

/// The number of a radius whose end lies left of its begin stands left of that end, clear of the line.
#[test]
fn the_number_of_a_radius_stands_past_its_end_on_either_side() {
    let (mut s, id) = dropped("radius");
    let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
    run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": begin.0 - 20.0 / MM, "y": begin.1 + 20.0 / MM}));
    let found = numbers(&s, id).remove(0);
    assert!(near((found.at.0 + found.wide / 2.0, found.at.1), (-25.0, 20.0)), "{found:?}");
}

/// SV7: at 1:48 a dimension is as large on paper as at 1:1, and its number says the length in the drawing.
#[test]
fn a_dimension_keeps_its_us_size_on_paper_at_a_drawing_scale() {
    for (master, wide, high, says) in [
        ("dimensioning-engineering.horizontal", 1.0, 0.25, "48.00"),
        ("dimensioning-architectural.horizontal", 1.0, 0.25, "4'-0\""),
        ("dimensioning-architectural.aligned-uneven", 1.0, 0.25, "4'-0\""),
        ("dimensioning-architectural.horizontal-baseline", 1.0, 0.25, "4'-0\""),
        ("dimensioning-engineering.radius", 0.75, 0.75, "R 12.00"),
    ] {
        let mut s = drawing("us");
        run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "in", "drawing": 48.0, "drawing_unit": "in"}));
        let id = drop_at(&mut s, master, AT);
        let on_paper = |name: &str| cell(&s, id, name) / 48.0;
        assert!(close(on_paper("Width"), wide) && close(on_paper("Height"), high), "{master}: {} by {}", on_paper("Width"), on_paper("Height"));
        assert_eq!(shown(&s, id), says, "{master}");
    }
}
