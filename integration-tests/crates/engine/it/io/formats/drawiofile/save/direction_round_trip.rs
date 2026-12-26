//! The fixed points of a shape that a save writes with a `direction` or a flip (vectors): a file opened and saved has the
//! shares it had, draw.io takes each to the place DiaCraft shows, and the file opens with every end where it was.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, splitmix64};
use diacraft_engine::draw::connection_points;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, number, opened, own_points, saved, shapes, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::{check_session, run};

/// Two ends of V121 at a shape's point, each with its perimeter off.
const TIP: &str = "exitX=1;exitY=0.5;exitPerimeter=0;";
const SIDE: &str = "exitX=0.25;exitY=0.1;exitPerimeter=0;";

/// draw.io's Down arrow.
const DOWN_ARROW: &str = "shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;direction=south;";

const V122: [Flipped; 8] = [
    ("flipH=1;", "exitX=1;exitY=0.25;", false, (200.0, 115.0), ("0", "0.25"), Some("flipH")),
    ("flipH=1;", "exitX=1;exitY=0.25;exitPerimeter=0;", false, (100.0, 115.0), ("1", "0.25"), Some("flipH")),
    ("flipH=1;legacyAnchorPoints=0;", "exitX=1;exitY=0.25;", false, (100.0, 115.0), ("1", "0.25"), Some("flipH")),
    ("flipV=1;", "exitX=1;exitY=0.25;", false, (200.0, 115.0), ("1", "0.75"), Some("flipV")),
    ("flipV=1;", "exitX=1;exitY=0.25;exitPerimeter=0;", false, (200.0, 145.0), ("1", "0.25"), Some("flipV")),
    ("direction=south;flipH=1;", "exitX=0;exitY=0.25;", false, (175.0, 100.0), ("0.25", "0"), Some("flipH")),
    ("flipH=1;", "exitX=1;exitY=0.25;", true, (200.0, 115.0), ("1", "0.25"), None),
    ("flipH=1;", "exitX=1;exitY=0.25;exitPerimeter=0;", true, (100.0, 115.0), ("0", "0.25"), None),
];

/// The keys of a flipped shape, those of an end, whether the shape holds a child, where the end begins, and what a save writes: the end's shares and the shape's flip.
type Flipped = (&'static str, &'static str, bool, (f64, f64), (&'static str, &'static str), Option<&'static str>);

/// A straight connector `id` from the shape `source` to a free point, with `style`.
fn from_shape(id: &str, style: &str, source: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"{source}\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"400\" y=\"400\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

/// A box in the shape `parent`, which makes it a group.
fn child(parent: &str) -> String {
    format!(
        "<mxCell id=\"k\" value=\"\" style=\"fillColor=#ffffff;\" vertex=\"1\" parent=\"{parent}\"><mxGeometry width=\"60\" height=\"40\" as=\"geometry\"/></mxCell>"
    )
}

/// The drawing of the cells `cells`, as an open leaves it.
fn drawing(cells: &str) -> Document {
    reopen(&String::from_utf8(file_of(cells)).expect("a text"))
}

/// The drawing of the shape, 100 by 60 px at (100, 100), with `style` and a connector from it with `exit`.
fn joined(style: &str, holds: bool, exit: &str) -> Document {
    let mut cells = lab("a", style, "", 100.0, 100.0, 100.0, 60.0);
    if holds {
        cells.push_str(&child("a"));
    }
    drawing(&format!("{cells}{}", from_shape("e", exit, "a")))
}

fn connector(doc: &Document) -> Arc<Shape> {
    shapes(doc).into_iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("the connector")
}

/// The cell of the first shape of the page.
fn first(doc: &Document) -> String {
    format!("s{}", shapes(doc)[0].id)
}

/// Where the connector begins, in px of the page, y down.
fn begins(doc: &Document) -> (f64, f64) {
    let line = connector(doc);
    (number(&line, "BeginX") * 100.0, (11.0 - number(&line, "BeginY")) * 100.0)
}

/// The shares of the connector's begin in the file `xml`, saved from `doc`, which are written with the perimeter off.
#[track_caller]
fn exit_of(xml: &str, doc: &Document) -> (String, String) {
    let id = format!("s{}", connector(doc).id);
    assert_eq!(key_of(xml, &id, "exitPerimeter").as_deref(), Some("0"), "{}", style_of(xml, &id));
    (key_of(xml, &id, "exitX").expect("exitX"), key_of(xml, &id, "exitY").expect("exitY"))
}

#[track_caller]
fn near(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5, "{what}: begins at {got:?} and not at {want:?}");
}

/// Saves and opens `doc` three times over, handing each file and the drawing it was saved from to `check`; the connector begins at `at` each time.
#[track_caller]
fn three_times(mut doc: Document, at: (f64, f64), what: &str, mut check: impl FnMut(u32, &str, &Document)) {
    near(begins(&doc), at, what);
    for round in 1..=3 {
        let xml = saved(&doc);
        check(round, &xml, &doc);
        doc = reopen(&xml);
        near(begins(&doc), at, &format!("{what} opened again, round {round}"));
    }
}

/// A shape that goes back with its `direction` has the file's own shares again; a turned triangle, which is saved as a stencil with none, has those of the place.
#[test]
fn v121_a_fixed_end_on_a_turned_shape_keeps_its_shares_and_its_place() {
    let turned = [
        ("south", (150.0, 160.0), (190.0, 115.0), ("0.5", "1")),
        ("west", (100.0, 130.0), (175.0, 154.0), ("0", "0.5")),
        ("north", (150.0, 100.0), (110.0, 145.0), ("0.5", "0")),
    ];
    for (direction, tip, side, of_place) in turned {
        for name in ["tape", "singleArrow", "mxgraph.flowchart.start_1"] {
            for (exit, at, shares) in [(TIP, tip, ("1", "0.5")), (SIDE, side, ("0.25", "0.1"))] {
                for holds in [false, true] {
                    let style = format!("shape={name};direction={direction};");
                    let what = format!("{style} {exit} with a child: {holds}");
                    three_times(joined(&style, holds, exit), at, &what, |round, xml, doc| {
                        assert_eq!(key_of(xml, &first(doc), "direction").as_deref(), Some(direction), "{what} round {round}");
                        assert_eq!(exit_of(xml, doc), (shares.0.to_owned(), shares.1.to_owned()), "{what} round {round}");
                    });
                }
            }
        }
        let style = format!("shape=triangle;direction={direction};");
        three_times(joined(&style, false, "exitX=1;exitY=0.5;"), tip, &style, |round, xml, doc| {
            assert_eq!(key_of(xml, &first(doc), "direction"), None, "{style} round {round}: a stencil");
            assert_eq!(exit_of(xml, doc), (of_place.0.to_owned(), of_place.1.to_owned()), "{style} round {round}");
        });
    }
}

/// A connector drawn in DiaCraft from the tip of an arrow that points down is saved with the share that draw.io turns to that place.
#[test]
fn v121_a_connector_drawn_from_the_tip_of_a_turned_arrow_is_saved_at_the_tip() {
    let (mut s, _dir, _) = opened("arrow.drawio", &file_of(&lab("a", DOWN_ARROW, "", 100.0, 100.0, 100.0, 60.0)));
    let (page, id, foot) = {
        let doc = s.document().unwrap();
        let arrow = shapes(doc).remove(0);
        (doc.first_foreground_page().unwrap().id, arrow.id, (number(&arrow, "PinX"), number(&arrow, "PinY") - number(&arrow, "Height") * 0.5))
    };
    let points = connection_points(s.document().unwrap(), page, id);
    let tip = points.iter().find(|p| (p.x - foot.0).hypot(p.y - foot.1) < 1e-6).unwrap_or_else(|| panic!("no point at {foot:?}: {points:?}")).index;
    run(&mut s, "connector.add", json!({"from": {"id": id, "point": tip}, "to": {"x": 4.0, "y": 7.0}}));
    let doc = s.document().unwrap();
    let xml = saved(doc);
    let cell = format!("s{id}");
    assert_eq!(key_of(&xml, &cell, "direction").as_deref(), Some("south"), "{}", style_of(&xml, &cell));
    assert_eq!(exit_of(&xml, doc), ("1".to_owned(), "0.5".to_owned()));
    near(begins(&reopen(&xml)), (150.0, 160.0), "opened again");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn v122_a_fixed_end_on_a_flipped_shape_keeps_its_place() {
    for (keys, exit, holds, at, shares, flip) in V122 {
        let what = format!("{keys} {exit} with a child: {holds}");
        three_times(joined(&format!("rounded=0;{keys}"), holds, exit), at, &what, |round, xml, doc| {
            let cell = first(doc);
            assert_eq!(exit_of(xml, doc), (shares.0.to_owned(), shares.1.to_owned()), "{what} round {round}: {}", style_of(xml, &cell));
            for key in ["flipH", "flipV"] {
                assert_eq!(key_of(xml, &cell, key).as_deref(), (flip == Some(key)).then_some("1"), "{what} round {round}: {}", style_of(xml, &cell));
            }
            assert_eq!(key_of(xml, &cell, "direction"), None, "{what} round {round}: a box has none");
        });
    }
}

/// The points of a flipped shape say with a third number that draw.io mirrors them; those of a turned one come back as they were.
#[test]
fn v123_the_points_of_a_shape_come_back() {
    let cases = [
        ("rounded=0;flipH=1;points=[[1,0.25],[1,0.75,0]];", "[[0,0.25,0],[1,0.75,0]]", None),
        ("shape=tape;direction=south;points=[[1,0.5],[0.25,0.1]];", "[[1,0.5],[0.25,0.1]]", Some("south")),
        ("shape=tape;direction=south;flipV=1;points=[[1,0.5,0],[0.25,0.1,0]];", "[[1,0.5,0],[0.25,0.1,0]]", Some("south")),
        ("shape=folder;direction=north;points=[[1,0.5],[0.25,0.1]];", "[[1,0.5],[0.25,0.1]]", Some("north")),
        ("shape=mxgraph.bpmn.data;direction=west;points=[[1,0.5],[0.25,0.1]];", "[[1,0.5],[0.25,0.1]]", Some("west")),
        ("shape=mxgraph.arrows2.bendArrow;direction=west;points=[[1,0.5],[0.25,0.1]];", "[[1,0.5],[0.25,0.1]]", Some("west")),
        ("shape=mxgraph.arrows2.arrow;dy=0.6;notch=0;direction=south;points=[[1,0.5],[0.25,0.1]];", "[[1,0.5],[0.25,0.1]]", Some("south")),
        // An annotation's frame is turned: its shares are the frame's. The flip leaves the first, whose perimeter is on, where its share names it.
        ("shape=mxgraph.flowchart.annotation_1;direction=south;flipH=1;points=[[0,0.25],[0,0.5,0]];", "[[0,0.75,0],[0,0.5,0]]", Some("south")),
        ("shape=mxgraph.flowchart.annotation_1;direction=west;points=[[0,0.25]];", "[[0,0.25]]", Some("west")),
    ];
    for (style, want, direction) in cases {
        let mut doc = drawing(&lab("a", style, "", 100.0, 100.0, 100.0, 60.0));
        let places = |doc: &Document| -> Vec<(f64, f64)> {
            connection_points(doc, doc.first_foreground_page().unwrap().id, shapes(doc)[0].id).iter().map(|p| (p.x, p.y)).collect()
        };
        let at = places(&doc);
        for round in 1..=3 {
            let xml = saved(&doc);
            let cell = first(&doc);
            assert_eq!(key_of(&xml, &cell, "points").as_deref(), Some(want), "{style} round {round}: {}", style_of(&xml, &cell));
            assert_eq!(key_of(&xml, &cell, "direction").as_deref(), direction, "{style} round {round}: {}", style_of(&xml, &cell));
            doc = reopen(&xml);
            let again = places(&doc);
            let same = again.len() == at.len() && again.iter().zip(&at).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-6);
            assert!(same, "{style} round {round}: the points are at {again:?} and not at {at:?}");
        }
    }
}

/// The four standard rows of a turned shape are written so that draw.io turns each to its own side.
#[test]
fn v123_the_standard_points_of_a_turned_shape_come_back_in_their_order() {
    let mut doc = drawing(&lab("a", "shape=tape;direction=west;", "", 100.0, 100.0, 100.0, 60.0));
    for round in 1..=3 {
        let xml = saved(&doc);
        assert_eq!(key_of(&xml, &first(&doc), "points").as_deref(), Some("[[0.5,1],[1,0.5],[0.5,0],[0,0.5]]"), "round {round}");
        doc = reopen(&xml);
        let shape = shapes(&doc).remove(0);
        let top = own_points(&shape)[0];
        assert!((top.1 - 0.5).abs() < 1e-9 && (top.2 - 0.6).abs() < 1e-9, "round {round}: the first is the middle of the top: {top:?}");
    }
}

#[test]
fn v124_a_shape_that_keeps_its_points_from_turning_says_so_again() {
    let style = "shape=tape;direction=south;anchorPointDirection=0;points=[[0,0.25]];";
    three_times(joined(style, false, TIP), (200.0, 130.0), style, |round, xml, doc| {
        let cell = first(doc);
        assert_eq!(user(&shapes(doc)[0], "drawio_anchor_direction").as_deref(), Some("0"), "round {round}");
        for (key, value) in [("direction", "south"), ("anchorPointDirection", "0"), ("points", "[[0,0.25],[1,0.5]]")] {
            assert_eq!(key_of(xml, &cell, key).as_deref(), Some(value), "round {round}: {}", style_of(xml, &cell));
        }
        assert_eq!(exit_of(xml, doc), ("1".to_owned(), "0.5".to_owned()), "round {round}");
    });
    // With no `direction` in the file there is nothing to say.
    let doc = joined("shape=tape;anchorPointDirection=0;", false, TIP);
    let xml = saved(&doc);
    assert_eq!(user(&shapes(&doc)[0], "drawio_anchor_direction"), None);
    assert!(!xml.contains("anchorPointDirection"), "{xml}");
}

/// An outline changed in DiaCraft ends the name and the `direction`: the shares are then those of the place.
#[test]
fn a_turned_shape_with_an_outline_of_its_own_is_written_with_the_shares_of_the_place() {
    let cells = [lab("a", "shape=tape;direction=south;points=[[1,0.5]];", "", 100.0, 100.0, 100.0, 60.0), from_shape("e", TIP, "a")].concat();
    let (mut s, _dir, _) = opened("tape.drawio", &file_of(&cells));
    let (page, id) = {
        let doc = s.document().unwrap();
        (doc.first_foreground_page().unwrap().id, shapes(doc)[0].id)
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Geometry1.X2", "formula": "Width*0.8"}));
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), format!("s{id}"));
    assert_eq!(key_of(&xml, &cell, "direction"), None, "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "points").as_deref(), Some("[[0.5,1]]"), "{}", style_of(&xml, &cell));
    assert_eq!(exit_of(&xml, doc), ("0.5".to_owned(), "1".to_owned()));
    near(begins(&reopen(&xml)), (150.0, 160.0), "opened again");
}

/// The `direction` of a group with a front cell is on that cell, which draws the outline. The points are on the group's own cell, which draw.io does not turn.
#[test]
fn the_points_of_a_group_with_a_front_cell_are_those_of_a_cell_with_no_direction() {
    let front = "<mxCell id=\"a_front\" value=\"Pack\" style=\"shape=folder;direction=south;html=1;\" vertex=\"1\" connectable=\"0\" parent=\"a\"><mxGeometry width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>";
    let cells =
        [lab("a", "group;points=[[1,0.5]];", "", 100.0, 100.0, 100.0, 60.0), child("a"), front.to_owned(), from_shape("e", SIDE, "a")].concat();
    three_times(drawing(&cells), (125.0, 106.0), "a front cell", |round, xml, doc| {
        let own = first(doc);
        assert_eq!(key_of(xml, &format!("{own}_front"), "direction").as_deref(), Some("south"), "round {round}");
        assert_eq!(key_of(xml, &own, "points").as_deref(), Some("[[1,0.5],[0.25,0.1]]"), "round {round}: {}", style_of(xml, &own));
        assert_eq!(exit_of(xml, doc), ("0.25".to_owned(), "0.1".to_owned()), "round {round}");
    });
    // Drawn behind its members it is one cell, which has the `direction` and the points.
    let (mut s, _dir, _) = opened("pack.drawio", &file_of(&cells));
    let (page, id) = {
        let doc = s.document().unwrap();
        (doc.first_foreground_page().unwrap().id, shapes(doc)[0].id)
    };
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "DisplayMode", "formula": "1"}));
    three_times(s.document().unwrap().clone(), (125.0, 106.0), "one cell", |round, xml, doc| {
        let own = first(doc);
        assert_eq!(key_of(xml, &own, "direction").as_deref(), Some("south"), "round {round}: {}", style_of(xml, &own));
        assert_eq!(key_of(xml, &own, "points").as_deref(), Some("[[0.5,0],[0.1,0.75]]"), "round {round}: {}", style_of(xml, &own));
        assert_eq!(exit_of(xml, doc), ("0.1".to_owned(), "0.75".to_owned()), "round {round}");
    });
}

/// For every `direction`, pair of flips and `rotation` of 0, 30 and 90, an open and a save give the shares of an end and of a point back, and an end's place too.
#[test]
fn v121_every_pose_gives_the_shares_back_to_four_decimals() {
    let mut poses = Vec::new();
    for direction in ["", "direction=south;", "direction=west;", "direction=north;"] {
        for flips in ["", "flipH=1;", "flipV=1;", "flipH=1;flipV=1;"] {
            for rotation in ["", "rotation=30;", "rotation=90;"] {
                poses.push(format!("{direction}{flips}{rotation}"));
            }
        }
    }
    // Shares of four decimals from a fourth of the box outside it to as far past it.
    let share = |seed: usize| f64::from(i32::try_from(splitmix64(seed as u64) % 15_001).expect("a small number") - 2_500) / 10_000.0;
    let mut cells = String::new();
    let mut want = Vec::new();
    for (n, keys) in poses.iter().enumerate() {
        let (x, y) = (f64::from(u32::try_from(n % 8).unwrap()) * 200.0, f64::from(u32::try_from(n / 8).unwrap()) * 200.0);
        let ([ex, ey], [px, py]) = ([share(4 * n), share(4 * n + 1)], [share(4 * n + 2), share(4 * n + 3)]);
        let mark = if keys.contains("flip") { ",0" } else { "" };
        let point = format!("[{px},{py}{mark}]");
        cells.push_str(&lab(&format!("a{n}"), &format!("shape=tape;{keys}points=[{point}];"), "", x, y, 100.0, 60.0));
        cells.push_str(&from_shape(&format!("e{n}"), &format!("exitX={ex};exitY={ey};exitPerimeter=0;"), &format!("a{n}")));
        want.push((ex, ey, format!("[{point},[{ex},{ey}{mark}]]")));
    }
    let mut doc = drawing(&cells);
    let ends = |doc: &Document| -> Vec<(f64, f64)> {
        shapes(doc).iter().filter(|s| s.sheet.cells.contains_key("BeginX")).map(|s| (number(s, "BeginX"), number(s, "BeginY"))).collect()
    };
    let at = ends(&doc);
    for round in 1..=2 {
        let xml = saved(&doc);
        let all = shapes(&doc);
        let (lines, boxes): (Vec<_>, Vec<_>) = all.iter().partition(|s| s.sheet.cells.contains_key("BeginX"));
        assert_eq!((lines.len(), boxes.len()), (48, 48));
        let mut wrong = Vec::new();
        for (((line, held), (ex, ey, points)), keys) in lines.iter().zip(&boxes).zip(&want).zip(&poses) {
            let (line, held) = (format!("s{}", line.id), format!("s{}", held.id));
            let got = (key_of(&xml, &line, "exitX"), key_of(&xml, &line, "exitY"), key_of(&xml, &held, "points"));
            if got != (Some(ex.to_string()), Some(ey.to_string()), Some(points.clone())) {
                wrong.push(format!("{keys}: {got:?} and not ({ex}, {ey}, {points})"));
            }
        }
        assert!(wrong.is_empty(), "round {round}: {} poses changed their shares:\n{}", wrong.len(), wrong.join("\n"));
        doc = reopen(&xml);
        let again = ends(&doc);
        assert!(again.len() == at.len() && again.iter().zip(&at).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 0.005), "round {round}: an end moved");
    }
}
