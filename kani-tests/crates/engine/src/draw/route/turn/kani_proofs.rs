//! Kani harnesses of the table of the end that a middle leg stands near ([`Turning::near`], [`Turning::near_free`]), for every routing style, both runs, and a frame that stands
//! upright on the page or lies on its side.
//!
//! The rule names the edges of the room in which an upright line turns near its end. The harnesses of the edges take the room in 256ths, the sides and the space between shapes in sixteenths, so
//! that every edge is a whole number of 256ths and the tolerance of a millionth lies between two of them.

use super::{Axis, Flow, RouteStyle, Stand, Turning, ZlegEnd, across};

const BEGIN: Option<ZlegEnd> = Some(ZlegEnd::Begin);
const END: Option<ZlegEnd> = Some(ZlegEnd::End);

fn any_axis() -> Axis {
    if kani::any() { Axis::X } else { Axis::Y }
}

fn any_flow() -> Flow {
    match kani::any::<u8>() % 4 {
        0 => Flow::TopToBottom,
        1 => Flow::LeftToRight,
        2 => Flow::BottomToTop,
        _ => Flow::RightToLeft,
    }
}

fn any_style() -> RouteStyle {
    match kani::any::<u8>() % 10 {
        0 => RouteStyle::RightAngle,
        1 => RouteStyle::Straight,
        2 => RouteStyle::OrgChart(any_flow()),
        3 => RouteStyle::Flowchart(any_flow()),
        4 => RouteStyle::Tree(any_flow()),
        5 => RouteStyle::Network,
        6 => RouteStyle::CentreToCentre,
        7 => RouteStyle::Simple(any_flow()),
        8 => RouteStyle::SimpleLevelFirst,
        _ => RouteStyle::SimpleUprightFirst,
    }
}

/// How the lines of `style` turn in either frame, on a page of any space between shapes and any scale.
fn any_turning(style: RouteStyle) -> Turning {
    let (avenue, per_inch): (f64, f64) = (kani::any(), kani::any());
    kani::assume(avenue >= 0.0 && avenue <= 1.0e9 && per_inch > 0.0 && per_inch <= 1.0e9);
    Turning { style, is_curved: kani::any(), upright: any_axis(), avenue, per_inch }
}

/// Two boxes anywhere: the room between them is any number, or none.
fn any_stand() -> Stand {
    let (room, side): (f64, f64) = (kani::any(), kani::any());
    kani::assume(side >= 0.0 && side <= 1.0e9);
    Stand { room, side }
}

/// The room in 256ths, the shortest side in sixteenths, and where the boxes stand by them.
fn any_stand_on_the_grid() -> (i32, i32, Stand) {
    let (room, side): (i16, u8) = (kani::any(), kani::any());
    (i32::from(room), i32::from(side), Stand { room: f64::from(room) / 256.0, side: f64::from(side) / 16.0 })
}

/// A page of a space between shapes in sixteenths and a whole number of drawing units to an inch on paper, and the two numbers.
fn any_page_on_the_grid(style: RouteStyle) -> (i32, i32, Turning) {
    let (avenue, per_inch): (u8, u8) = (kani::any(), kani::any());
    let turning = Turning { style, is_curved: kani::any(), upright: any_axis(), avenue: f64::from(avenue) / 16.0, per_inch: f64::from(per_inch) };
    (i32::from(avenue), i32::from(per_inch), turning)
}

/// A level run stands near its begin wherever the boxes stand and whatever the page is, in every style that turns near an end. The organization chart's stands near its end along the chart.
#[kani::proof]
fn a_level_line_turns_near_its_begin() {
    let style = any_style();
    let turning = any_turning(style);
    let near = turning.near(across(turning.upright), any_stand(), kani::any());
    match style {
        RouteStyle::OrgChart(flow) => {
            let is_along = matches!(flow, Flow::LeftToRight | Flow::RightToLeft);
            assert!(near == if is_along { END } else { BEGIN });
        }
        RouteStyle::Tree(_) | RouteStyle::Simple(_) | RouteStyle::Straight | RouteStyle::CentreToCentre => {
            assert!(near.is_none());
        }
        _ => {
            assert!(near == BEGIN);
        }
    }
    kani::cover!(near == BEGIN, "a line that turns near its begin");
    kani::cover!(near == END, "an organization chart's, which turns near its end");
}

/// The simple styles with a direction, the trees, the straight and the centre-to-centre style have no near end, for any run, page and stand.
#[kani::proof]
fn a_style_that_turns_half_way_has_no_near_end() {
    let flow = any_flow();
    let style = match kani::any::<u8>() % 4 {
        0 => RouteStyle::Simple(flow),
        1 => RouteStyle::Tree(flow),
        2 => RouteStyle::Straight,
        _ => RouteStyle::CentreToCentre,
    };
    assert!(any_turning(style).near(any_axis(), any_stand(), kani::any()).is_none());
}

/// An upright run between two points or two shapes with no flowchart style: near its end where the room lies above the lower edge and below the upper one, and near its begin at the edges and beyond.
/// So as the room grows it is the begin, the end and the begin.
#[kani::proof]
fn an_upright_line_turns_near_its_end_between_the_two_edges() {
    let style = match kani::any::<u8>() % 4 {
        0 => RouteStyle::RightAngle,
        1 => RouteStyle::Network,
        2 => RouteStyle::SimpleLevelFirst,
        _ => RouteStyle::SimpleUprightFirst,
    };
    let (room, side, stand) = any_stand_on_the_grid();
    let (avenue, per_inch, turning) = any_page_on_the_grid(style);
    let near = turning.near(turning.upright, stand, false);
    let is_between = room > -3 * side && room < 16 * avenue + 64 * per_inch - 3 * side;
    assert!(near == if is_between { END } else { BEGIN });
    kani::cover!(near == END, "between the edges");
    kani::cover!(room == -3 * side, "at the lower edge");
    kani::cover!((near == BEGIN) & (room > 0), "past the upper edge");
}

/// An upright run on a flowchart that flows level: near its end wherever the room lies above the lower edge. On one that flows upright it is near its begin at every room.
#[kani::proof]
fn an_upright_line_on_a_level_flowchart_turns_near_its_end_past_the_lower_edge() {
    let flow = any_flow();
    let is_level = matches!(flow, Flow::LeftToRight | Flow::RightToLeft);
    let (room, side, stand) = any_stand_on_the_grid();
    let (_, _, turning) = any_page_on_the_grid(RouteStyle::Flowchart(flow));
    let near = turning.near(turning.upright, stand, kani::any());
    assert!(near == if is_level && room > -3 * side { END } else { BEGIN });
    kani::cover!(near == END, "past the lower edge of a level flow");
    kani::cover!((near == BEGIN) & is_level, "at the lower edge or below it");
    kani::cover!(!is_level & (room > 0), "an upright flow");
}

/// Between boxes of 0.75 in on a blank page, any three rooms, one no smaller than the other: a line that turns near its end at the first and the last turns there at the middle one too, and near its
/// begin far enough out both ways.
#[kani::proof]
fn as_the_room_grows_the_end_is_one_stretch() {
    let is_flowchart: bool = kani::any();
    let style = if is_flowchart { RouteStyle::Flowchart(Flow::LeftToRight) } else { RouteStyle::RightAngle };
    let turning = Turning { style, is_curved: false, upright: Axis::Y, avenue: 0.375, per_inch: 1.0 };
    let (first, middle, last): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(first <= middle && middle <= last);
    let near = |room| turning.near(Axis::Y, Stand { room, side: 0.75 }, false);
    if near(first) == END && near(last) == END {
        assert!(near(middle) == END);
    }
    if near(first) == END && is_flowchart {
        assert!(near(last) == END);
    }
    assert!(first >= -0.140_625 || near(first) == BEGIN);
    assert!(is_flowchart || last <= 0.484_375 || near(last) == BEGIN);
    kani::cover!((near(first) == BEGIN) & (near(middle) == END) & (near(last) == BEGIN), "the begin, the end and the begin");
    kani::cover!(is_flowchart & (last == f64::INFINITY) & (near(last) == END), "a flowchart's, however far off");
}

/// A room that is no number gives the begin in every style whose end goes by the room. The other two rows have one end at every room: an organization chart's along the chart, and the line that the
/// two simple styles draw upright between two whole shapes.
#[kani::proof]
fn a_room_that_is_no_number_gives_the_begin() {
    let style = any_style();
    let turning = any_turning(style);
    let (run, is_on_sides) = (any_axis(), kani::any());
    let stand = Stand { room: f64::NAN, ..any_stand() };
    let near = turning.near(run, stand, is_on_sides);
    let is_fixed = match style {
        RouteStyle::OrgChart(_) => turning.flow() == Some(run),
        RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst => is_on_sides && run == turning.upright,
        _ => false,
    };
    assert!(is_fixed == (near == END));
    kani::cover!(near == BEGIN, "the begin");
    kani::cover!(is_fixed, "an end that no room moves");
}

/// A line of four points with a free end, of any style that is given a flow: along the flow the organization chart's stands near its end, the simple style's half way and every other near its
/// begin. Across it, near its end where it runs upright, from no point to a free place, and the room lies above the lower edge.
#[kani::proof]
fn a_line_with_a_free_end_goes_by_its_flow() {
    let style = any_style();
    let (room, side, stand) = any_stand_on_the_grid();
    let (_, _, turning) = any_page_on_the_grid(style);
    let (run, flow, is_from_point) = (any_axis(), any_axis(), kani::any());
    let near = turning.near_free(run, flow, stand, is_from_point);
    let across_it = if run == turning.upright && !is_from_point && room > -3 * side { END } else { BEGIN };
    let along_it = match style {
        RouteStyle::OrgChart(_) => END,
        RouteStyle::Simple(_) => None,
        _ => BEGIN,
    };
    assert!(near == if run == flow { along_it } else { across_it });
    kani::cover!((near == END) & (run != flow), "across the flow, near the end");
    kani::cover!((near == BEGIN) & (run != flow) & !is_from_point & (room > 0), "across the flow, a level line");
}

/// The same for a room that is no number: the begin, but along the flow of an organization chart, and none along a simple style's.
#[kani::proof]
fn a_line_with_a_free_end_and_no_room_to_tell_turns_near_its_begin() {
    let style = any_style();
    let turning = any_turning(style);
    let (run, flow) = (any_axis(), any_axis());
    let near = turning.near_free(run, flow, Stand { room: f64::NAN, ..any_stand() }, kani::any());
    let is_along = run == flow;
    assert!((near == END) == (is_along && matches!(style, RouteStyle::OrgChart(_))));
    assert!(near.is_none() == (is_along && matches!(style, RouteStyle::Simple(_))));
    kani::cover!(near == BEGIN, "the begin");
}
