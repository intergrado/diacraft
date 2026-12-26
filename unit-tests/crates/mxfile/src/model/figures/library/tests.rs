use super::*;

/// The row a shape named `mxgraph.arrows2.<name>` with the style values `set` is drawn by.
pub(super) fn arrow(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
    let value = |key: &str| set.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    choose(&format!("mxgraph.arrows2.{name}"), None, value).map(|row| row.target)
}

/// A block arrow's master is chosen by the values of its style, an absent value being draw.io's own (`notch` 0, `dy` 0.6, `direction` east).
#[test]
fn dlib_r22_a_block_arrow_is_chosen_by_the_values_of_its_style() {
    // The plain arrow, by its direction.
    assert_eq!(arrow("arrow", &[]), Some("arrows.right"));
    assert_eq!(arrow("arrow", &[("direction", "east")]), Some("arrows.right"));
    assert_eq!(arrow("arrow", &[("direction", "west")]), Some("arrows.left"));
    assert_eq!(arrow("arrow", &[("direction", "north")]), Some("arrows.up"));
    assert_eq!(arrow("arrow", &[("direction", "south")]), Some("arrows.down"));
    assert_eq!(arrow("arrow", &[("dy", "0.6"), ("notch", "0"), ("direction", "north")]), Some("arrows.up"));
    assert_eq!(arrow("arrow", &[("dy", "12"), ("notch", "0.0")]), Some("arrows.right"));
    // A notch: the notched arrow, east only.
    assert_eq!(arrow("arrow", &[("notch", "15")]), Some("arrows.notched"));
    assert_eq!(arrow("arrow", &[("notch", "15"), ("direction", "south")]), None, "a notched arrow pointing down has no master");
    // No shaft: the chevron with a notch, and a stand-in (draw.io's Signal-In Arrow) without.
    assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "30")]), Some("chevron"));
    assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "30"), ("direction", "west")]), None);
    assert_eq!(arrow("arrow", &[("dy", "0"), ("notch", "0")]), None);
    assert_eq!(arrow("arrow", &[("dy", "0")]), None);
    // A value that is no number, or below zero, meets no row.
    assert_eq!(arrow("arrow", &[("notch", "deep")]), None);
    assert_eq!(arrow("arrow", &[("dy", "-1")]), None);
    assert_eq!(arrow("arrow", &[("notch", "-5")]), None);
}

#[test]
fn only_a_block_arrows_direction_and_numbers_are_kept_and_written() {
    let style = |key: &str| match key {
        "direction" => Some("south"),
        "dy" => Some("0.6"),
        "notch" => Some("deep"),
        _ => None,
    };
    assert_eq!(arrow_values("mxgraph.arrows2.arrow", style).as_deref(), Some("direction=south;dy=0.6"));
    assert_eq!(arrow_values("mxgraph.basic.rect", style), None, "no block arrow");
    assert_eq!(arrow_values("mxgraph.arrows2.arrow", |_| None), None, "nothing to keep");
    let written = |kept: &'static str| arrow_values_of(kept).collect::<Vec<_>>();
    assert_eq!(written("direction=south;dy=0.6;notch=15"), [("direction", "south"), ("dy", "0.6"), ("notch", "15")]);
    // A text a file made: no other key comes out of it, and no value a style could read as more than one.
    assert_eq!(written("fillColor=red;shape=image;image=a.png;direction=west;html=1"), [("direction", "west")]);
    assert_eq!(written("direction=up;dy=1 ;notch=nan;dyx=3;notch"), []);
    assert_eq!(written(""), []);
}

#[test]
fn a_condition_is_any_or_clauses_and_a_row_with_another_text_is_left_out() {
    assert_eq!(clauses("any"), Some(vec![]));
    assert_eq!(
        clauses("dy>0;notch=0;direction=east|west"),
        Some(vec![("dy", Test::AboveZero), ("notch", Test::Zero), ("direction", Test::OneOf("east|west"))])
    );
    assert_eq!(clauses("symbol=*Gw;bpmnShapeType absent"), Some(vec![("symbol", Test::EndsWith("Gw")), ("bpmnShapeType", Test::Absent)]));
    for bad in [
        "",
        "extra",
        "=1",
        ">0",
        "dy>",
        "dy>1",
        "dy=",
        "any;dy>0",
        "dy>0;",
        "a=b>0",
        "a=*",
        "a=*x|y",
        "a=x*",
        "a=x|*y",
        " absent",
        "a b absent",
        "a=b absent",
        "absent",
    ] {
        assert_eq!(clauses(bad), None, "{bad:?}");
    }
    assert!(Test::EndsWith("Gw").meets("parallelGw") && !Test::EndsWith("Gw").meets("parallel"));
    assert!(Test::Absent.meets("") && !Test::Absent.meets("call"));
    let table = parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tdy>0\nk\ttwo\tmaster\tnonsense\nk\tthree\tmaster\t\nk\tfour\tmaster\tdy=0\n");
    assert_eq!(
        table.rows.iter().map(|r| (r.target, r.when)).collect::<Vec<_>>(),
        [("one", Some("dy>0")), ("three", None)],
        "a bad condition and a row after one with none are left out"
    );
}

/// The row a shape named `mxgraph.<name>` with the style values `set` is drawn by.
pub(super) fn drawn(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
    let value = |key: &str| set.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    choose(&format!("mxgraph.{name}"), None, value).map(|row| row.target)
}

/// An event's `outline` chooses its master, under either of its two names.
#[test]
fn dlib_r23_an_events_outline_chooses_its_master() {
    for name in ["bpmn.event", "bpmn.shape"] {
        for outline in ["standard", "eventInt", "eventNonint"] {
            assert_eq!(drawn(name, &[("outline", outline)]), Some("bpmn.start-event"), "{name} {outline}");
        }
        for outline in ["catching", "boundInt", "boundNonint", "throwing"] {
            assert_eq!(drawn(name, &[("outline", outline)]), Some("bpmn.intermediate-event"), "{name} {outline}");
        }
        assert_eq!(drawn(name, &[("outline", "end"), ("symbol", "terminate2")]), Some("bpmn.end-event"), "{name}");
        for outline in ["Standard", "catch", "eventInt|catching", "endx", ""] {
            assert_eq!(drawn(name, &[("outline", outline)]), None, "{name} {outline:?}");
        }
        assert_eq!(drawn(name, &[]), None, "{name} with no outline");
        assert_eq!(drawn(name, &[("outline", "end"), ("direction", "south")]), None, "{name} turned");
    }
}

/// A gateway is `gateway2` with any values, or the older `shape` with `outline=none` and a `symbol` ending in `Gw`.
#[test]
fn dlib_r23_a_gateway_is_gateway2_or_the_older_form_whose_symbol_ends_in_gw() {
    for values in [&[][..], &[("outline", "none"), ("symbol", "none"), ("gwType", "exclusive")], &[("outline", "end"), ("gwType", "parallel")]] {
        assert_eq!(drawn("bpmn.gateway2", values), Some("bpmn.gateway"), "{values:?}");
    }
    for symbol in ["parallelGw", "exclusiveGw", "complexGw", "Gw"] {
        assert_eq!(drawn("bpmn.shape", &[("outline", "none"), ("symbol", symbol)]), Some("bpmn.gateway"), "{symbol}");
    }
    for symbol in ["message", "gw", "Gwx", "parallelGw2"] {
        assert_eq!(drawn("bpmn.shape", &[("outline", "none"), ("symbol", symbol)]), None, "{symbol}");
    }
    assert_eq!(drawn("bpmn.shape", &[("outline", "none")]), None, "no symbol");
    assert_eq!(drawn("bpmn.shape", &[("symbol", "parallelGw")]), None, "no outline");
    assert_eq!(drawn("bpmn.gateway2", &[("direction", "north")]), None, "turned");
}

/// A task is a Task with no `bpmnShapeType`, a Sub-Process with `subprocess` or with `transaction` and `isLoopSub=1`, and nothing else with another; the data objects;
/// the names with no row.
#[test]
fn dlib_r23_a_tasks_shape_type_chooses_its_master_and_the_data_objects_have_rows() {
    for name in ["bpmn.task", "bpmn.task2"] {
        assert_eq!(drawn(name, &[]), Some("bpmn.task"), "{name}");
        assert_eq!(drawn(name, &[("taskMarker", "user"), ("outline", "end")]), Some("bpmn.task"), "{name}");
        assert_eq!(drawn(name, &[("bpmnShapeType", "subprocess")]), Some("bpmn.sub-process"), "{name}");
        assert_eq!(drawn(name, &[("bpmnShapeType", "transaction"), ("isLoopSub", "1")]), Some("bpmn.sub-process"), "{name}");
        assert_eq!(drawn(name, &[("bpmnShapeType", "transaction"), ("isLoopSub", "0")]), None, "{name}");
        for other in ["transaction", "Subprocess", "sub"] {
            assert_eq!(drawn(name, &[("bpmnShapeType", other)]), None, "{name} {other}");
        }
        assert_eq!(drawn(name, &[("direction", "west")]), None, "{name} turned");
    }
    for name in ["bpmn.data", "bpmn.data2"] {
        assert_eq!(drawn(name, &[]), Some("bpmn.data-object"), "{name}");
        assert_eq!(drawn(name, &[("direction", "south")]), None, "{name} turned");
    }
    for none in ["bpmn.conversation2", "bpmn.swimlane", "bpmn.timer_start", "bpmn.gateway", "bpmn.Event"] {
        assert_eq!(find(&format!("mxgraph.{none}"), None), None, "{none} is a stand-in");
    }
}

/// The rows of the key `mxgraph.<name>` for the master `target`.
pub(super) fn row(name: &str, target: &str) -> &'static Row {
    rows_of(&format!("mxgraph.{name}"), None).find(|r| r.target == target).unwrap_or_else(|| panic!("no row of {name} for {target}"))
}

#[test]
fn the_library_of_a_name_is_its_second_part() {
    assert_eq!(library_of("mxgraph.cisco19.router"), Some("mxgraph.cisco19"));
    assert_eq!(library_of("mxgraph.aws4.resourceIcon"), Some("mxgraph.aws4"));
    assert_eq!(library_of("mxgraph.flowchart.on-page_reference"), Some("mxgraph.flowchart"));
    for none in ["mxgraph.aws4", "mxgraph.", "mxgraph..x", "mxgraph.a.", "ellipse", "", "Mxgraph.a.b", "stencil(abc)"] {
        assert_eq!(library_of(none), None, "{none:?}");
    }
}

/// A shape draw.io draws itself, with no library in its name, has a row of its own when DiaCraft has a master for it, chosen as a library shape's is.
#[test]
fn a_built_in_shape_of_draw_io_has_a_row_of_its_own() {
    let turned = |way: &'static str| move |key: &str| (key == "direction").then_some(way);
    assert_eq!(choose("umlActor", None, |_| None).map(|r| (r.target, r.kind)), Some(("uml-usecase.actor", Kind::Master)));
    assert_eq!(choose("umlActor", None, turned("south")), None, "a turned actor stays a box");
    assert_eq!(find("UmlActor", None), None, "case as written");
    assert_eq!(library_of("umlActor"), None, "no library");
}

/// An outline draw.io draws itself has a `figure` row of its own name, which every `direction` meets: it turns the outline in its box.
#[test]
fn an_outline_draw_io_draws_itself_has_a_figure_row_of_its_own_name() {
    let turned = |way: &'static str| move |key: &str| (key == "direction").then_some(way);
    for name in ["cloud", "singleArrow", "doubleArrow", "curlyBracket", "module", "folder", "cube", "umlFrame", "callout", "umlLifeline"] {
        assert_eq!(choose(name, None, |_| None).map(|r| (r.target, r.kind)), Some((name, Kind::Figure)), "{name}");
        assert_eq!(choose(name, None, turned("south")).map(|r| (r.target, r.kind)), Some((name, Kind::Figure)), "{name}: turned inside its box");
    }
}

/// An outline draw.io draws itself keeps its parameters by its whole name, and only numbers for them.
#[test]
fn an_outline_draw_io_draws_itself_keeps_its_numbers_by_its_whole_name() {
    let style = |key: &str| match key {
        "arrowWidth" => Some("0.4"),
        "arrowSize" => Some("1e999"),
        "size" => Some("-0.25"),
        "direction" => Some("south"),
        _ => None,
    };
    assert_eq!(box_values("singleArrow", style).as_deref(), Some("arrowWidth=0.4"), "a number that is not finite is not kept");
    assert_eq!(box_values("doubleArrow", style).as_deref(), Some("arrowWidth=0.4"));
    assert_eq!(box_values("curlyBracket", style).as_deref(), Some("size=-0.25"), "kept as written: the open holds it to the box");
    assert_eq!(box_values("cloud", style), None, "a cloud has no parameter but its perimeter");
    assert_eq!(box_values("singleArrowhead", style), None, "a whole name, not the beginning of one");
    let kept = |shape: &str, text: &'static str| values_of(shape, text).collect::<Vec<_>>();
    assert_eq!(kept("singleArrow", "arrowWidth=0.4;arrowSize=abc;size=0.3"), [("arrowWidth", "0.4")]);
    assert_eq!(kept("curlyBracket", "size=0.3e1"), [("size", "0.3e1")]);
    for bad in ["size=", "size=0x10", "size=NaN", "size=1 ", "size=Infinity"] {
        assert_eq!(kept("curlyBracket", bad), [], "{bad:?}");
    }
    assert_eq!(kept("module", "jettyWidth=8;jettyHeight=4px"), [("jettyWidth", "8")]);
    assert_eq!(kept("folder", "tabWidth=40;tabPosition=left;rounded=1;tabHeight=x"), [("tabWidth", "40"), ("tabPosition", "left"), ("rounded", "1")]);
    assert_eq!(kept("cube", "size=10;boundedLbl=1;darkOpacity=0.05;darkOpacity2=a"), [("size", "10"), ("boundedLbl", "1"), ("darkOpacity", "0.05")]);
    assert_eq!(kept("umlFrame", "width=70;height=a;pointerEvents=0;size=3"), [("width", "70"), ("pointerEvents", "0")]);
    assert_eq!(
        kept("callout", "size=3;position=0.2;position2=b;perimeter=calloutPerimeter"),
        [("size", "3"), ("position", "0.2"), ("perimeter", "calloutPerimeter")]
    );
    assert_eq!(
        kept("umlLifeline", "size=30;participant=umlActor;lifelineMirror=1;lifelineColor=#FF0000;perimeter=a b"),
        [("size", "30"), ("participant", "umlActor"), ("lifelineMirror", "1"), ("lifelineColor", "#FF0000")]
    );
    assert_eq!(kept("umlLifeline", "lifelineColor=red"), [("lifelineColor", "red")]);
    for bad in [
        "#",
        "#12345",
        "#GGGGGG",
        "##FF000",
        "light-dark(#000000)",
        "light-dark(#000000,#FFFFFF",
        "light-dark(url(x),red)",
        "rgb(1,2,3",
        "rgb(a,b,c)",
    ] {
        assert_eq!(values_of("umlLifeline", &format!("lifelineColor={bad}")).count(), 0, "{bad}");
    }
    // A BPMN shape still keeps its words.
    assert_eq!(kept("mxgraph.bpmn.event", "outline=throwing;symbol=message"), [("outline", "throwing"), ("symbol", "message")]);
}
