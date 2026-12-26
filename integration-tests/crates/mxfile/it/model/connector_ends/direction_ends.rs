//! The fixed points of a shape that `direction` turns or a flip mirrors (vectors; S-R30, S-R31): the
//! ends of connectors and the shape's own points lie where draw.io has them. Every place is the file's own, in px with y down.

use std::sync::Arc;

use diacraft_doc::{Shape, Value};
use diacraft_mxfile::Read;
use diacraft_testkit::mxfile::encode;

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, vtx, warning};

/// The first `ToPart` of point glue: 100 plus the row.
const POINT: u32 = 100;

/// The three ends of V121 at a shape's point, each with its perimeter off.
const TIP: &str = "exitX=1;exitY=0.5;exitPerimeter=0;";
const SIDE: &str = "exitX=0.25;exitY=0.1;exitPerimeter=0;";
const OFFSET: &str = "exitX=1;exitY=0.5;exitDx=10;exitDy=4;exitPerimeter=0;";

const PICTURE: &str = "image=data:image/png,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==;";

const V121: [Turned; 10] = [
    ("direction=south;", (150.0, 160.0), (190.0, 115.0), Some((146.0, 170.0))),
    ("direction=west;", (100.0, 130.0), (175.0, 154.0), Some((90.0, 126.0))),
    ("direction=north;", (150.0, 100.0), (110.0, 145.0), Some((154.0, 90.0))),
    ("direction=south;rotation=30;", (135.0, 155.98), (192.14, 137.01), None),
    ("direction=west;rotation=30;", (106.7, 105.0), (159.65, 163.28), None),
    ("direction=north;rotation=30;", (165.0, 104.02), (107.86, 122.99), None),
    ("direction=south;flipH=1;", (150.0, 160.0), (110.0, 115.0), None),
    ("direction=south;flipV=1;", (150.0, 100.0), (190.0, 145.0), None),
    ("direction=west;flipH=1;", (200.0, 130.0), (125.0, 154.0), None),
    ("direction=north;flipV=1;", (150.0, 160.0), (110.0, 115.0), None),
];

/// The keys of a turned shape and where the ends [`TIP`], [`SIDE`] and [`OFFSET`] begin.
type Turned = (&'static str, (f64, f64), (f64, f64), Option<(f64, f64)>);

/// An inline stencil that fills its box, with the `connections` given.
fn stencil(connections: &str) -> String {
    let drawing = "<foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fillstroke/></foreground>";
    let connections = if connections.is_empty() { String::new() } else { format!("<connections>{connections}</connections>") };
    format!("shape=stencil({});", encode(&format!("<shape w=\"10\" h=\"10\">{connections}{drawing}</shape>")))
}

/// The shape of V121, 100 by 60 px at (100, 100), with `style`, a child in it when it is to be a group, and a straight connector from it to the free point (400, 400) with `exit`.
fn joined(style: &str, child: bool, exit: &str) -> Read {
    let mut cells = vtx("a", "1", style, 100.0, 100.0, 100.0, 60.0);
    if child {
        cells.push_str(&vtx("k", "a", "", 40.0, 20.0, 10.0, 10.0));
    }
    cells.push_str(&edge("e", exit, "a", "", "<mxPoint x=\"400\" y=\"400\" as=\"targetPoint\"/>"));
    read_cells(&cells)
}

/// The shape of a page of [`joined`].
fn shape_of(read: &Read) -> Arc<Shape> {
    top(read).into_iter().find(|s| !s.sheet.cells.contains_key("BeginX")).expect("the shape")
}

/// The shape's own `Connection` rows, `X` and `Y` as shares of its box in the model's frame, y up.
fn rows(shape: &Shape) -> Vec<(f64, f64)> {
    let (w, h) = (S(shape).n("Width"), S(shape).n("Height"));
    let number = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN);
    let found = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").flat_map(|s| s.rows.iter());
    found.map(|row| (number(row, "X") / w, number(row, "Y") / h)).collect()
}

/// Where a row of the shape is on the page: mirrored by its flip cells, turned by its `Angle` and moved to its pin.
fn on_page(shape: &Shape, (x, y): (f64, f64)) -> (f64, f64) {
    let s = S(shape);
    let (mut x, mut y) = ((x - 0.5) * s.n("Width"), (y - 0.5) * s.n("Height"));
    if s.o("FlipX") == Some(1.0) {
        x = -x;
    }
    if s.o("FlipY") == Some(1.0) {
        y = -y;
    }
    let (sin, cos) = s.o("Angle").unwrap_or(0.0).sin_cos();
    ((s.n("PinX") + x * cos - y * sin) * 100.0, (11.0 - s.n("PinY") - x * sin - y * cos) * 100.0)
}

fn within(got: (f64, f64), want: (f64, f64)) -> bool {
    (got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5
}

/// What is wrong with the only connector's begin, which is to be at `want`, glued to a row of the shape that lies there.
fn fault(read: &Read, want: (f64, f64)) -> Option<String> {
    let connector = only_connector(read);
    let (at, part) = (begin(&connector), glue_of(read, connector.id)[0].4);
    if !within(at, want) {
        return Some(format!("begins at {at:?} and not at {want:?}"));
    }
    let shape = shape_of(read);
    let row = part.checked_sub(POINT).and_then(|row| rows(&shape).get(row as usize).copied());
    let there = row.map(|row| on_page(&shape, row));
    let on_it = there.is_some_and(|there| within(there, want));
    (!on_it).then(|| format!("is glued by part {part} to a point at {there:?}, and not at {want:?}"))
}

/// Fails with every line of `wrong`.
fn none_wrong(wrong: &[String]) {
    assert!(wrong.is_empty(), "{} ends are not where draw.io has them:\n{}", wrong.len(), wrong.join("\n"));
}

/// The shapes of V121, each drawn in its unturned frame: an outline, a stand-in, an outline of draw.io's own and an inline stencil.
fn drawn() -> [String; 4] {
    ["shape=triangle;".to_owned(), "shape=tape;".to_owned(), "shape=singleArrow;".to_owned(), stencil("")]
}

#[test]
fn v121_a_fixed_end_goes_with_the_direction_of_its_shape() {
    let mut wrong = Vec::new();
    for style in drawn() {
        for (keys, tip, side, offset) in V121 {
            for (exit, want) in [(TIP, Some(tip)), (SIDE, Some(side)), (OFFSET, offset)] {
                for child in [false, true] {
                    let Some(want) = want else { continue };
                    let name = style.get(..16).unwrap_or(&style);
                    wrong.extend(
                        fault(&joined(&format!("{style}{keys}"), child, exit), want)
                            .map(|said| format!("{name} {keys} {exit} child {child}: {said}")),
                    );
                }
            }
        }
    }
    none_wrong(&wrong);
}

#[test]
fn v121_an_end_moved_to_the_outline_leaves_a_turned_triangle_at_its_tip() {
    let mut wrong = Vec::new();
    for (keys, want) in [("direction=south;", (150.0, 160.0)), ("direction=west;", (100.0, 130.0)), ("direction=north;", (150.0, 100.0))] {
        wrong.extend(fault(&joined(&format!("shape=triangle;{keys}"), false, "exitX=1;exitY=0.5;"), want).map(|said| format!("{keys}: {said}")));
        // The same place from a share inside: the way out from the centre is turned too.
        wrong.extend(
            fault(&joined(&format!("shape=triangle;{keys}"), false, "exitX=0.75;exitY=0.5;"), want).map(|said| format!("{keys} from inside: {said}")),
        );
    }
    none_wrong(&wrong);
}

/// A block arrow is drawn by its `direction` as another master, whose frame is not turned: its points turn.
#[test]
fn v121_a_fixed_end_on_a_turned_block_arrow_is_at_its_tip() {
    let read = joined("shape=mxgraph.arrows2.arrow;dy=0.6;dx=40;notch=0;direction=south;", false, TIP);
    none_wrong(&fault(&read, (150.0, 160.0)).into_iter().collect::<Vec<_>>());
    assert_eq!(S(&shape_of(&read)).user().get("library_master").map(String::as_str), Some("arrows.down"));
}

/// The frame of an annotation is turned by its `direction`, so its points are those of an unturned shape in it.
#[test]
fn dlib_v28_a_fixed_end_on_a_turned_annotation_is_on_its_bracket() {
    let mut wrong = Vec::new();
    for (keys, want) in [("direction=south;", (150.0, 100.0)), ("direction=west;", (200.0, 130.0)), ("direction=north;", (150.0, 160.0))] {
        for exit in ["exitX=0;exitY=0.5;exitPerimeter=0;", "exitX=0;exitY=0.5;"] {
            let read = joined(&format!("shape=mxgraph.flowchart.annotation_1;{keys}"), false, exit);
            wrong.extend(fault(&read, want).map(|said| format!("{keys} {exit}: {said}")));
            assert_eq!(rows(&shape_of(&read)).first(), Some(&(0.5, 1.0)), "{keys}: the four standard rows");
        }
    }
    none_wrong(&wrong);
}

/// draw.io mirrors a point whose perimeter is off and leaves one whose perimeter is on where its shares name it on the page, on a turned annotation too.
#[test]
fn v122_a_flip_mirrors_a_point_only_when_its_perimeter_is_off_or_the_shape_says_so() {
    let cases = [
        ("flipH=1;", "exitX=1;exitY=0.25;", (200.0, 115.0)),
        ("flipH=1;", "exitX=1;exitY=0.25;exitPerimeter=0;", (100.0, 115.0)),
        ("flipH=1;legacyAnchorPoints=0;", "exitX=1;exitY=0.25;", (100.0, 115.0)),
        ("flipH=1;legacyAnchorPoints=1;", "exitX=1;exitY=0.25;", (200.0, 115.0)),
        ("flipV=1;", "exitX=1;exitY=0.25;", (200.0, 115.0)),
        ("flipV=1;", "exitX=1;exitY=0.25;exitPerimeter=0;", (200.0, 145.0)),
        ("direction=south;flipH=1;", "exitX=0;exitY=0.25;", (175.0, 100.0)),
        ("direction=south;flipH=1;", "exitX=0;exitY=0.25;exitPerimeter=0;", (125.0, 100.0)),
        ("direction=south;flipH=1;legacyAnchorPoints=0;", "exitX=0;exitY=0.25;", (125.0, 100.0)),
        ("direction=south;", "exitX=0;exitY=0.25;", (175.0, 100.0)),
        ("direction=south;anchorPointDirection=0;", "exitX=0;exitY=0.25;", (100.0, 115.0)),
        ("", "exitX=0;exitY=0.25;", (100.0, 115.0)),
    ];
    let mut wrong = Vec::new();
    for (keys, exit, want) in cases {
        for child in [false, true] {
            wrong.extend(fault(&joined(&format!("rounded=0;{keys}"), child, exit), want).map(|said| format!("{keys} {exit} child {child}: {said}")));
        }
    }
    // The frame of a turned annotation holds the flips, changed about for a quarter turn.
    for (keys, exit, want) in [
        ("direction=south;flipH=1;", "exitX=0;exitY=0.25;", (175.0, 100.0)),
        ("direction=south;flipH=1;", "exitX=0;exitY=0.25;exitPerimeter=0;", (125.0, 100.0)),
        ("direction=west;flipV=1;", "exitX=0;exitY=0.25;", (200.0, 145.0)),
        ("flipH=1;", "exitX=0;exitY=0.25;", (100.0, 115.0)),
    ] {
        let read = joined(&format!("shape=mxgraph.flowchart.annotation_1;{keys}"), false, exit);
        wrong.extend(fault(&read, want).map(|said| format!("annotation {keys} {exit}: {said}")));
    }
    none_wrong(&wrong);
}

/// A cell with a picture is a group of itself and the picture, with no flip cell: its points are mirrored by the reader, as those of any group.
#[test]
fn v122_the_points_of_a_flipped_shape_with_a_picture_are_on_its_outline() {
    let mut wrong = Vec::new();
    for (exit, want) in [("exitX=1;exitY=0.25;", (200.0, 115.0)), ("exitX=1;exitY=0.25;exitPerimeter=0;", (100.0, 115.0))] {
        wrong.extend(fault(&joined(&format!("rounded=0;flipH=1;{PICTURE}"), false, exit), want).map(|said| format!("{exit}: {said}")));
    }
    none_wrong(&wrong);
}

#[track_caller]
fn same_rows(got: &[(f64, f64)], want: &[(f64, f64)], what: &str) {
    let same = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1e-6 && (g.1 - w.1).abs() < 1e-6);
    assert!(same, "{what}: {got:?} and not {want:?}");
}

#[test]
fn v123_the_entries_of_points_turn_and_mirror_as_an_end_does() {
    let own = |style: &str| {
        let read = read_cells(&vtx("a", "1", style, 100.0, 100.0, 100.0, 60.0));
        rows(&shape_of(&read))
    };
    let flipped = joined("rounded=0;flipH=1;points=[[1,0.25],[1,0.75,0]];", false, "exitX=1;exitY=0.25;");
    let shape = shape_of(&flipped);
    same_rows(&rows(&shape), &[(0.0, 0.75), (1.0, 0.25)], "the first is not mirrored and the second is");
    let page: Vec<(f64, f64)> = rows(&shape).into_iter().map(|row| on_page(&shape, row)).collect();
    assert!(within(page[0], (200.0, 115.0)) && within(page[1], (100.0, 145.0)), "{page:?}");
    // The perimeter is on for any number but 0.
    same_rows(&own("rounded=0;flipH=1;points=[[1,0.25,1],[1,0.25,2]];"), &[(0.0, 0.75), (0.0, 0.75)], "a third number that is on");
    // A turned stand-in, and a connector that takes the row it has there.
    let turned = joined("shape=tape;direction=south;points=[[1,0.5],[0.25,0.1]];", false, SIDE);
    let shape = shape_of(&turned);
    same_rows(&rows(&shape), &[(0.5, 0.0), (0.9, 0.75)], "the tip at the foot, and none added");
    assert_eq!(glue_of(&turned, only_connector(&turned).id)[0].4, POINT + 1, "the second row");
    let page: Vec<(f64, f64)> = rows(&shape).into_iter().map(|row| on_page(&shape, row)).collect();
    assert!(within(page[0], (150.0, 160.0)) && within(page[1], (190.0, 115.0)), "{page:?}");
    // An offset turns with its point: 10 px on from the tip is 10 px below the foot, and 4 px down is 4 px to the left.
    same_rows(&own("shape=tape;direction=south;points=[[1,0.5,1,10,4]];"), &[(0.46, -10.0 / 60.0)], "the offset");
    // The four standard rows are the middles of the sides, in their order.
    same_rows(&own("shape=tape;direction=west;"), &[(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)], "the four");
}

/// A `constraint` of a stencil has its perimeter off unless it turns it on (S-R31).
#[test]
fn v123_the_constraints_of_a_stencil_turn_and_mirror_as_their_perimeter_says() {
    let style =
        stencil("<constraint x=\"1\" y=\"0.25\"/><constraint x=\"1\" y=\"0.25\" perimeter=\"0\"/><constraint x=\"1\" y=\"0.25\" perimeter=\"1\"/>");
    let own = |keys: &str| rows(&shape_of(&read_cells(&vtx("a", "1", &format!("{style}{keys}"), 100.0, 100.0, 100.0, 60.0))));
    same_rows(&own("flipH=1;"), &[(1.0, 0.75), (1.0, 0.75), (0.0, 0.75)], "the frame mirrors the first two");
    same_rows(&own("direction=south;"), &[(0.75, 0.0); 3], "turned");
}

#[test]
fn v124_a_shape_can_keep_its_points_from_turning() {
    let style = "shape=tape;direction=south;anchorPointDirection=0;";
    let read = joined(style, false, TIP);
    none_wrong(&fault(&read, (200.0, 130.0)).into_iter().collect::<Vec<_>>());
    let user = S(&shape_of(&read)).user();
    assert_eq!(user.get("drawio_anchor_direction").map(String::as_str), Some("0"));
    assert_eq!(user.get("drawio_direction").map(String::as_str), Some("south"));
    let drawn = shape_of(&read_cells(&vtx("a", "1", "shape=triangle;direction=south;anchorPointDirection=0;", 100.0, 100.0, 100.0, 60.0)));
    let tip = S(&drawn).geo()[0].draw()[1];
    assert!((tip.0 - 0.5).abs() < 1e-9 && (tip.1 - 1.0).abs() < 1e-9, "the outline is turned: {tip:?}");
    // Only a shape that is turned keeps the row, and an annotation does not read the key.
    for style in [
        "shape=tape;anchorPointDirection=0;",
        "shape=tape;direction=east;anchorPointDirection=0;",
        "shape=tape;direction=south;",
        "shape=tape;direction=south;anchorPointDirection=1;",
        "shape=mxgraph.flowchart.annotation_1;direction=south;anchorPointDirection=0;",
    ] {
        let shape = shape_of(&read_cells(&vtx("a", "1", style, 100.0, 100.0, 100.0, 60.0)));
        assert_eq!(S(&shape).user().get("drawio_anchor_direction"), None, "{style}");
    }
}

/// The two keys are read, so the open does not name them among those it ignores.
#[test]
fn the_keys_of_the_points_are_not_counted_as_ignored() {
    let read =
        read_cells(&vtx("a", "1", "shape=tape;direction=south;anchorPointDirection=0;legacyAnchorPoints=0;flipH=1;", 100.0, 100.0, 100.0, 60.0));
    let (_, cases) = warning(&read, "drawio_style_keys_ignored");
    assert!(!cases.iter().any(|case| case.contains("nchorPoint")), "{cases:?}");
}

/// The points of a group with a front cell are those of its own cell, which the `direction` of the front cell does not turn.
#[test]
fn the_direction_of_a_front_cell_turns_the_outline_and_not_the_points_of_its_group() {
    let fronted = |own: &str| {
        let front = "<mxCell id=\"a_front\" value=\"Pack\" style=\"shape=folder;direction=south;html=1;\" vertex=\"1\" connectable=\"0\" parent=\"a\"><mxGeometry width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>";
        let cells = [
            vtx("a", "1", &format!("group;{own}points=[[1,0.5]];"), 100.0, 100.0, 100.0, 60.0),
            vtx("k", "a", "fillColor=#ffffff;", 0.0, 0.0, 60.0, 40.0),
            front.to_owned(),
            edge("e", SIDE, "a", "", "<mxPoint x=\"400\" y=\"400\" as=\"targetPoint\"/>"),
        ];
        read_cells(&cells.concat())
    };
    let read = fronted("");
    let shape = shape_of(&read);
    assert_eq!(
        (S(&shape).user().get("drawio_direction").map(String::as_str), S(&shape).o("DisplayMode")),
        (Some("south"), Some(2.0)),
        "a front cell"
    );
    same_rows(&rows(&shape), &[(1.0, 0.5), (0.25, 0.9)], "the points of the group's own cell");
    none_wrong(&fault(&read, (125.0, 106.0)).into_iter().collect::<Vec<_>>());
    // A `direction` of the group's own cell turns them.
    let read = fronted("direction=south;");
    same_rows(&rows(&shape_of(&read)), &[(0.5, 0.0), (0.9, 0.75)], "turned by the cell that has them");
    none_wrong(&fault(&read, (190.0, 115.0)).into_iter().collect::<Vec<_>>());
}

/// A loop with one fixed exit point and `orthogonalLoop=1` leaves from the point on the page that the shape's direction and flips give it, and ends at the middle of the bottom side on
/// the page.
#[test]
fn an_orthogonal_loop_leaves_and_ends_where_a_turned_or_flipped_shape_has_them() {
    let mut wrong = Vec::new();
    for (keys, exit, from, to) in [
        ("", "exitX=0.5;exitY=1;", (150.0, 160.0), (150.0, 160.0)),
        ("direction=east;", "exitX=0.5;exitY=1;", (150.0, 160.0), (150.0, 160.0)),
        ("direction=south;", "exitX=0.5;exitY=1;", (100.0, 130.0), (150.0, 160.0)),
        ("direction=west;", "exitX=0.5;exitY=1;", (150.0, 100.0), (150.0, 160.0)),
        ("direction=north;", "exitX=0.5;exitY=1;", (200.0, 130.0), (150.0, 160.0)),
        ("flipV=1;", "exitX=0.5;exitY=1;", (150.0, 160.0), (150.0, 160.0)),
        ("flipV=1;", "exitX=0.5;exitY=1;exitPerimeter=0;", (150.0, 100.0), (150.0, 160.0)),
    ] {
        let style = format!("edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;{exit}");
        let cells = format!("{}{}", vtx("a", "1", &format!("rounded=0;{keys}"), 100.0, 100.0, 100.0, 60.0), edge("e", &style, "a", "a", ""));
        let c = only_connector(&read_cells(&cells));
        let got = (begin(&c), end(&c));
        if !within(got.0, from) || !within(got.1, to) {
            wrong.push(format!("{keys} {exit}: leaves {:?} and ends {:?}, not {from:?} and {to:?}", got.0, got.1));
        }
    }
    assert!(wrong.is_empty(), "{} loops are not where draw.io has them:\n{}", wrong.len(), wrong.join("\n"));
}

/// A stencil's own flips count beside the shape's flips for its outline and its points, on a shape of `shape=stencil(...)` alone.
#[test]
fn a_stencil_shape_reads_its_own_flips_beside_its_flips() {
    let style = stencil("<constraint x=\"1\" y=\"0.25\"/>");
    let page_point = |keys: &str| {
        let shape = shape_of(&read_cells(&vtx("a", "1", &format!("{style}{keys}"), 100.0, 100.0, 100.0, 60.0)));
        (S(&shape).o("FlipX"), S(&shape).o("FlipY"), on_page(&shape, rows(&shape)[0]))
    };
    let (plain_x, plain_y, plain) = page_point("");
    assert_eq!((plain_x, plain_y), (None, None), "no flip");
    assert!(within(plain, (200.0, 115.0)), "{plain:?}");
    let (own_x, _, own) = page_point("stencilFlipH=1;");
    assert_eq!(own_x, Some(1.0), "the outline mirrors");
    assert!(within(own, (100.0, 115.0)), "{own:?}");
    let (both_x, _, both) = page_point("stencilFlipH=1;flipH=1;");
    assert_eq!(both_x, None, "one flip turns the other round");
    assert!(within(both, plain), "{both:?}");
    let (_, own_y, own_v) = page_point("stencilFlipV=1;");
    assert_eq!(own_y, Some(1.0), "the outline mirrors top to bottom");
    assert!(within(own_v, (200.0, 145.0)), "{own_v:?}");
    let (_, both_y, both_v) = page_point("stencilFlipV=1;flipV=1;");
    assert_eq!(both_y, None, "one flip turns the other round");
    assert!(within(both_v, plain), "{both_v:?}");
    let other = shape_of(&read_cells(&vtx("a", "1", "rounded=0;stencilFlipH=1;", 100.0, 100.0, 100.0, 60.0)));
    assert_eq!(S(&other).o("FlipX"), None, "another shape reads no stencil flip");
    let read = read_cells(&vtx("a", "1", &format!("{style}stencilFlipH=1;"), 100.0, 100.0, 100.0, 60.0));
    let (_, cases) = warning(&read, "drawio_style_keys_ignored");
    assert!(!cases.iter().any(|case| case.contains("stencilFlip")), "{cases:?}");
}
