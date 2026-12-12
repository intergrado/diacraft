use diacraft_doc::{SectionKey, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use crate::{native_common::Dir, run, snapshot};

#[test]
fn dot_open_makes_editable_shapes_glue_and_cubic_geometry() {
    let dir = Dir::new();
    let file = dir.path("placed.gv");
    std::fs::write(
        &file,
        br#"digraph {
          graph [bb="0,0,180,120"]
          node [shape=ellipse,style=filled,fillcolor=blue]
          a [label="One",pos="36,36",width=1,height=0.5]
          b [label=<<B>Two</B>>,pos="144,108",width=1,height=0.5]
          a -> b [label="connects",dir=both,arrowtail=diamond,pos="s,60,46 e,124,99 64,50 80,70 104,90 120,95"]
        }"#,
    )
    .unwrap();
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "dot");
    assert_eq!(opened["file"]["new_from_import"], true);
    assert!(s.path().is_none());
    assert!(!s.is_dirty());
    let doc = s.document().unwrap();
    assert_eq!(doc.title.as_ref(), "placed");
    let page = doc.page(1).unwrap();
    let label = |index| match page.shapes.get(index).unwrap().text.as_ref().unwrap().parts.first() {
        Some(TextPart::Chars(text)) => text.to_string(),
        other => panic!("missing label: {other:?}"),
    };
    assert_eq!([label(0), label(1), label(2)], ["One", "Two", "connects"]);
    assert_eq!(page.shapes.len(), 3);
    assert_eq!(page.connects.iter().map(|r| (r.from_sheet, r.to_sheet)).collect::<Vec<_>>(), [(3, 1), (3, 2)]);
    let connector = page.shapes.get(2).unwrap();
    assert_eq!(connector.sheet.cell("BeginArrow").unwrap().value.as_ref().unwrap().text(), "13");
    assert_eq!(connector.sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "4");
    let geometry = connector.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert!(geometry.rows.iter().any(|row| row.row_type.as_deref() == Some("NURBSTo")));
}

#[test]
fn an_authored_dot_path_stays_visibly_glued_when_its_target_moves() {
    let dir = Dir::new();
    for marker in ["e,124,99 ", ""] {
        let file = dir.path("fixed.gv");
        let input = format!(
            r#"digraph {{
                a [pos="36,36",width=1,height=0.5]
                b [pos="144,108",width=1,height=0.5]
                a -> b [pos="s,60,46 {marker}64,50 80,70 104,90 120,95"]
            }}"#,
        );
        std::fs::write(&file, input).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path":file}));
        let prior = *crate::edit::route(s.document().unwrap(), 3).last().unwrap();

        run(&mut s, "shape.move", json!({"page": 1, "ids": [2], "dx": 0.75, "dy": 0.25}));
        let doc = s.document().unwrap();
        let last = *crate::edit::route(doc, 3).last().unwrap();
        let glued = (crate::edit::num(doc, 3, "EndX"), crate::edit::num(doc, 3, "EndY"));
        assert!((glued.0 - prior.0 - 0.75).abs() < 1e-6 && (glued.1 - prior.1 - 0.25).abs() < 1e-6, "glue moved with the target");
        assert!((last.0 - glued.0).abs() < 1e-6 && (last.1 - glued.1).abs() < 1e-6, "drawn end {last:?} is not glued at {glued:?}");
        assert!(crate::edit::geometry(doc, 3).iter().any(|row| row.0 == "NURBSTo"), "the authored curve remains");
    }
}

#[test]
fn invalid_dot_leaves_the_current_drawing_unchanged() {
    let dir = Dir::new();
    let file = dir.path("bad.dot");
    std::fs::write(&file, b"digraph { a -- b }").unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    let refusal = s.execute("file.open", &json!({"path":file})).unwrap_err();
    assert!(refusal.to_string().contains("edge operator"));
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
}

#[test]
fn dot_open_lays_out_an_unplaced_undirected_graph_without_arrowheads() {
    let dir = Dir::new();
    let file = dir.path("unplaced.dot");
    std::fs::write(&file, b"graph { rankdir=LR; subgraph cluster_x { a; }; a -- b [arrowhead=normal]; }").unwrap();
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(result["file"]["warning_count"], 1, "{result}");
    let page = s.document().unwrap().page(1).unwrap();
    let pin = |index| page.shapes.get(index).unwrap().sheet.cell("PinX").unwrap().value.as_ref().unwrap().text().parse::<f64>().unwrap();
    assert!(pin(0) < pin(1));
    let connector = page.shapes.get(2).unwrap();
    assert_eq!(connector.sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "0");
    assert_eq!(page.connects.len(), 2);
}
