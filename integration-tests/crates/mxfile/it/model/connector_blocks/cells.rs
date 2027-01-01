//! What the cells of a wide arrow hold: its paint, its measures, its label, its handle, and formulas whose results are the evaluator's.

use super::drawn::{P, assert_near, connector, drawn, edge, outline, px};
use crate::model::mapping_vectors::shapes_model::{S, close, read_cells, top, vtx, warning};
use crate::model::text_vectors::oracle;

const LEVEL: [P; 2] = [(100.0, 100.0), (500.0, 100.0)];
const BENT: [P; 4] = [(100.0, 100.0), (300.0, 100.0), (300.0, 300.0), (500.0, 380.0)];

#[test]
fn the_route_stays_the_first_section_and_only_the_outline_is_drawn() {
    let (shape, read) = connector("shape=flexArrow;endArrow=classic;width=40;endWidth=30;", &BENT);
    let s = S(&shape);
    let sections = s.geo();
    assert_eq!(
        sections.iter().map(|g| (g.flag("NoFill"), g.flag("NoLine"), g.flag("NoShow"))).collect::<Vec<_>>(),
        [(true, true, false), (false, false, false)]
    );
    let route: Vec<P> = sections[0].rows().iter().map(|row| px(&shape, (row.cells["X"], row.cells["Y"]))).collect();
    assert_eq!(route.len(), 4);
    for (got, want) in route.iter().zip(BENT) {
        assert_near(*got, want, "the route");
    }
    let user = s.user();
    assert_eq!(user.get("DiaCraftRoute").map(String::as_str), Some("1"), "it is routed as any connector");
    assert_eq!(user.get("drawio_shape").map(String::as_str), Some("flexArrow"));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "it is drawn as draw.io draws it");
    assert_eq!(warning(&read, "drawio_style_keys_ignored").0, 0, "{:?}", warning(&read, "drawio_style_keys_ignored"));
}

#[test]
fn an_arrow_is_filled_with_its_colour_and_a_hollow_one_is_not() {
    let (shape, _) = connector("shape=flexArrow;fillColor=#ff0000;strokeColor=#0000ff;fillOpacity=40;opacity=50;dashed=1;strokeWidth=2;", &LEVEL);
    let s = S(&shape);
    assert_eq!((s.n("FillPattern"), s.t("FillForegnd").as_deref()), (1.0, Some("#FF0000")));
    close(s.n("FillForegndTrans"), 0.8, "both opacities of the fill");
    assert_eq!(s.t("LineColor").as_deref(), Some("#0000FF"));
    close(s.n("LineColorTrans"), 0.5, "the opacity of the line");
    assert_eq!((s.n("LinePattern"), s.n("LineWeight")), (9.0, 0.02));
    let (shape, _) = connector("shape=flexArrow;", &LEVEL);
    assert_eq!(S(&shape).n("FillPattern"), 0.0, "no fill where the style gives none");
    let (shape, _) = connector("shape=flexArrow;fillColor=#ff0000;strokeColor=none;", &LEVEL);
    assert_eq!((S(&shape).n("FillPattern"), S(&shape).n("LinePattern")), (1.0, 0.0), "a filled arrow with no line");
    let (shape, _) = connector("arrow;", &LEVEL);
    assert_eq!(S(&shape).t("FillForegnd").as_deref(), Some("#FFFFFF"), "the named style's white");
}

#[test]
fn the_corners_of_the_outline_are_not_rounded_again_and_no_line_jumps_over_it() {
    let (shape, _) = connector("shape=flexArrow;rounded=1;arcSize=30;", &BENT);
    let s = S(&shape);
    assert_eq!(s.o("Rounding").unwrap_or(0.0), 0.0);
    assert_eq!(s.n("ConLineJumpCode"), 1.0);
}

#[test]
fn any_name_of_a_mark_gives_the_same_head_and_none_gives_none() {
    let heads = |style: &str| {
        let (shape, read) = connector(&format!("shape=flexArrow;rounded=0;{style}"), &LEVEL);
        assert_eq!(warning(&read, "drawio_arrow_approximated").0, 0, "{style}");
        drawn(&shape)
    };
    let usual = heads("endArrow=classic;");
    for name in ["block", "open", "diamond", "ERmany", "dash", "banana"] {
        assert_eq!(heads(&format!("endArrow={name};endFill=0;")), usual, "{name}");
    }
    assert_ne!(heads("endArrow=none;"), usual);
}

#[test]
fn the_label_of_an_arrow_is_where_that_of_a_connector_is() {
    let label = |style: &str| {
        let cells = edge(style, &LEVEL).replace("value=\"\"", "value=\"In\"");
        let read = read_cells(&cells);
        let shape = top(&read)[0].clone();
        let s = S(&shape);
        (px(&shape, (s.n("TxtPinX"), s.n("TxtPinY"))), s.f("TxtAngle"), s.t("TextBkgnd"))
    };
    let (at, turn, ground) = label("shape=flexArrow;width=60;");
    assert_near(at, (300.0, 100.0), "the middle of the body");
    assert_eq!((turn, ground), (label("").1, Some("#FFFFFF".to_owned())));
}

#[test]
fn every_value_of_an_outline_is_the_evaluators() {
    for style in [
        "shape=flexArrow;startArrow=block;endArrow=classic;width=24;startWidth=12;endWidth=30;startSize=4;endSize=9;strokeWidth=3;fillColor=#ffeeaa;",
        "shape=flexArrow;endArrow=none;rounded=0;",
        "shape=flexArrow;curved=1;width=16;",
        "shape=link;width=9;strokeWidth=2;",
        "shape=arrow;",
        "shape=flexArrow;edgeStyle=orthogonalEdgeStyle;visible=0;",
    ] {
        for points in [&LEVEL[..], &BENT[..], &[(100.0, 100.0), (100.0, 100.0)][..]] {
            let (shape, read) = connector(style, points);
            assert!(outline(&shape).len() >= 4, "{style} {points:?}: there is an outline to work out");
            let (differed, unsupported) = oracle(&read.doc);
            assert!(differed.is_empty(), "{style} {points:?}: {differed:#?}");
            assert!(unsupported.is_empty(), "{style}: {unsupported:?}");
        }
    }
}

#[test]
fn an_outline_follows_the_route_in_a_turned_group_and_on_a_page_with_a_scale() {
    let inside = edge("shape=flexArrow;width=20;endArrow=classic;", &[(10.0, 10.0), (110.0, 60.0)]).replace("parent=\"1\"", "parent=\"g\"");
    let read = read_cells(&format!("{}{inside}", vtx("g", "1", "group;rotation=30;", 100.0, 100.0, 200.0, 100.0)));
    let (differed, _) = oracle(&read.doc);
    assert!(differed.is_empty(), "{differed:#?}");
    let member = S(&top(&read)[0]).members()[0].clone();
    assert_eq!(outline(&member).len(), 11);
}

#[test]
fn the_handle_of_the_width_is_on_the_left_side_of_the_first_leg() {
    let (shape, _) = connector("shape=flexArrow;width=40;", &LEVEL);
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Control").expect("a handle");
    let [row] = section.rows.as_slice() else { panic!("one handle") };
    let number = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).expect("a number");
    assert_near(px(&shape, (number("X"), number("Y"))), (200.0, 80.0), "a quarter along, on the side");
    assert_eq!(row.name.as_deref(), Some("DiaCraftBlockWidth"));
}

#[test]
fn a_hidden_arrow_hides_its_outline() {
    let cells = edge("shape=flexArrow;", &LEVEL).replace("edge=\"1\"", "edge=\"1\" visible=\"0\"");
    let shape = top(&read_cells(&cells))[0].clone();
    let sections = S(&shape).geo();
    assert_eq!(sections.iter().map(|section| section.flag("NoShow")).collect::<Vec<_>>(), [true, true], "both sections");
}
