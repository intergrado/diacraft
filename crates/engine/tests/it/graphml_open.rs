//! GraphML opens as an editable drawing through the actual engine file command.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Document, Owner, ShapeType, TextPart};
use diacraft_engine::{Session, draw::shape_frame};
use serde_json::json;

use crate::run;

struct Fixture(PathBuf);

impl Fixture {
    fn new(contents: &str) -> (Self, PathBuf) {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-graphml-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("workshop.graphml");
        std::fs::write(&path, contents).unwrap();
        (Self(dir), path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn label(doc: &Document, sheet: u32) -> String {
    let path = doc.find_shape(Owner::Page(1), sheet).unwrap();
    doc.shape(&path)
        .unwrap()
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(words) | TextPart::Fld { text: words, .. } => Some(words.as_ref()),
            _ => None,
        })
        .collect()
}

#[test]
fn graphml_opens_a_new_drawing_with_layout_glue_and_typed_node_data() {
    let (_fixture, path) = Fixture::new(
        r#"<g:graphml xmlns:g="http://graphml.graphdrawing.org/xmlns">
       <g:key id="label" for="node" attr.name="label" attr.type="string"/>
       <g:key id="i" for="node" attr.name="Check count" attr.type="int"/>
       <g:key id="active" for="all" attr.name="Active" attr.type="boolean"><g:default>true</g:default></g:key>
       <g:graph id="Foundry" edgedefault="directed">
         <g:edge source="start" target="check" directed="false"/>
         <g:node id="start"><g:data key="label">Forge</g:data><g:data key="i">12</g:data></g:node>
         <g:node id="check"/>
       </g:graph>
    </g:graphml>"#,
    );
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    assert!(s.path().is_none(), "opening an import does not give the drawing the source file to overwrite");
    let doc = s.document().unwrap();
    assert_eq!(doc.title.as_ref(), "workshop");
    let page = doc.first_foreground_page().unwrap();
    assert_eq!(page.shapes.len(), 3);
    assert_eq!(label(doc, 1), "Forge");
    assert_eq!(label(doc, 2), "check");
    let a = shape_frame(doc, 1, 1).unwrap();
    let b = shape_frame(doc, 1, 2).unwrap();
    assert_ne!((a.pin_x, a.pin_y), (b.pin_x, b.pin_y));
    let glue: Vec<_> = page.connects.iter().map(|link| (link.from_sheet, link.to_sheet)).collect();
    assert_eq!(glue, [(3, 1), (3, 2)]);
    assert_eq!(page.shapes.get(2).unwrap().sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "0");
    let fields = crate::shapedata::fields(&mut s, 1);
    assert!(fields.iter().any(|f| f["label"] == "Check count" && f["type_code"] == 2));
    assert!(fields.iter().any(|f| f["label"] == "Active" && f["type_code"] == 3));
}

#[test]
fn graphml_keeps_authored_geometry_a_group_and_a_cross_group_edge() {
    let (_fixture, path) = Fixture::new(
        r##"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:z="http://www.yworks.com/xml/graphml">
       <key id="n" for="node" yfiles.type="nodegraphics"/><key id="e" for="edge" yfiles.type="edgegraphics"/>
       <graph edgedefault="directed">
          <node id="group">
             <data key="n"><z:GroupNode><z:Geometry x="-74" y="-49" width="160" height="120"/><z:NodeLabel>Room</z:NodeLabel></z:GroupNode></data>
             <graph edgedefault="undirected"><node id="source">
                <data key="n"><z:ShapeNode><z:Geometry x="-54" y="-16" width="72" height="36"/>
                   <z:Fill color="#AA5511" transparent="false"/><z:NodeLabel fontSize="13" textColor="#224466">Check</z:NodeLabel>
                   <z:Shape type="diamond"/>
                </z:ShapeNode></data>
             </node></graph>
          </node>
          <node id="finish">
             <data key="n"><z:ShapeNode><z:Geometry x="175" y="46" width="60" height="40"/>
                 <z:Shape type="ellipse"/><z:NodeLabel>Finish</z:NodeLabel>
             </z:ShapeNode></data>
          </node>
          <edge source="source" target="finish"><data key="e"><z:PolyLineEdge>
             <z:Path sx="3" sy="2" tx="0" ty="0"><z:Point x="83" y="14"/><z:Point x="120" y="62"/></z:Path>
             <z:LineStyle color="#334455" type="dashed" width="2"/><z:Arrows source="none" target="standard"/><z:EdgeLabel>Dispatch</z:EdgeLabel>
          </z:PolyLineEdge></data></edge>
       </graph>
    </graphml>"##,
    );
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let doc = s.document().unwrap();
    let page = doc.first_foreground_page().unwrap();
    let group = page.shapes.get(0).unwrap();
    assert_eq!(group.kind, ShapeType::Group);
    assert_eq!(group.children.len(), 1);
    assert_eq!(label(doc, 2), "Check");
    assert_eq!(label(doc, 3), "Finish");
    assert_eq!(label(doc, 4), "Dispatch");
    let inside = shape_frame(doc, 1, 2).unwrap();
    assert!((inside.width - 1.0).abs() < 1e-6 && (inside.height - 0.5).abs() < 1e-6);
    let glue: Vec<_> = page.connects.iter().map(|link| (link.from_sheet, link.to_sheet)).collect();
    assert_eq!(glue, [(4, 2), (4, 3)]);
    let path = crate::edit::route(doc, 4);
    assert_eq!(path.len(), 4, "two authored bends and two glued endpoints: {path:?}");
    assert!((path[2].0 - path[1].0 - 37.0 / 72.0).abs() < 1e-6);
    assert!((path[2].1 - path[1].1 + 48.0 / 72.0).abs() < 1e-6);
    // The connector remains glued to the member, not the group's bounding box or a frozen path.
    run(&mut s, "shape.move", json!({"page": 1, "ids": [1], "dx": 0.7, "dy": 0.0}));
    let moved = crate::edit::route(s.document().unwrap(), 4);
    assert!((moved.first().unwrap().0 - path.first().unwrap().0 - 0.7).abs() < 1e-6, "{moved:?}");
    assert!((moved.last().unwrap().0 - path.last().unwrap().0).abs() < 1e-6);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [3], "dx": 0.4, "dy": 0.0}));
    let moved_end = crate::edit::route(s.document().unwrap(), 4);
    assert!((moved_end.last().unwrap().0 - moved.last().unwrap().0 - 0.4).abs() < 1e-6, "{moved_end:?}");
}
