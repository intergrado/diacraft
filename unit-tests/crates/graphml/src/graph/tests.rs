use crate::notes::class;
use crate::{Drawing, Notes, read};

fn file(body: &str) -> Drawing {
    let text = format!(r#"<graphml xmlns:y="http://www.yworks.com/xml/graphml">{body}</graphml>"#);
    read(text.as_bytes(), 1 << 30).unwrap_or_else(|error| panic!("{error}"))
}

fn noted(notes: &Notes, class: &str) -> (u64, Vec<String>) {
    notes.get(class).map(|noted| (noted.count, noted.cases.clone())).unwrap_or_default()
}

fn one(case: &str) -> (u64, Vec<String>) {
    (1, vec![case.to_owned()])
}

fn texts(found: &Drawing) -> Vec<String> {
    found.graphs[0].nodes.iter().map(|node| node.label.as_ref().map_or(String::new(), |label| label.lines.join("/"))).collect()
}

#[test]
fn edges_are_directed_as_their_graph_says_unless_they_say_otherwise() {
    let directed = |body: &str| file(body).graphs[0].edges.iter().map(|edge| edge.is_directed).collect::<Vec<_>>();
    let edge = r#"<edge source="a" target="a"/>"#;
    let nodes = r#"<node id="a"/>"#;
    assert_eq!(directed(&format!("<graph>{nodes}{edge}</graph>")), [true], "none given at the top");
    let inner = |of: &str| format!(r#"<graph edgedefault="undirected">{nodes}<node id="b"><graph{of}>{edge}</graph></node>{edge}</graph>"#);
    assert_eq!(directed(&inner("")), [false, false], "a graph inside takes it from the one round it");
    assert_eq!(directed(&inner(r#" edgedefault="directed""#)), [true, false]);
    let found = file(&format!(
        r#"<graph edgedefault="both">{nodes}<edge source="a" target="a" directed="0"/><edge source="a" target="a" directed="no"/></graph>"#
    ));
    assert_eq!(found.graphs[0].edges.iter().map(|edge| edge.is_directed).collect::<Vec<_>>(), [false, true]);
    assert_eq!(noted(&found.notes, class::VALUE_INVALID), (2, vec!["edgedefault=both".to_owned(), "directed=no".to_owned()]));
}

#[test]
fn a_single_directed_endpoint_sets_the_way_of_a_two_ended_hyperedge() {
    let found = file(
        r#"<graph edgedefault="undirected"><node id="a"/><node id="b"/>
        <hyperedge><endpoint node="a" type="in"/><endpoint node="b"/></hyperedge>
        <hyperedge><endpoint node="b"/><endpoint node="a" type="in"/></hyperedge>
        <hyperedge><endpoint node="a" type="undir"/><endpoint node="b" type="out"/></hyperedge>
        <hyperedge><endpoint node="b" type="out"/><endpoint node="a" type="undir"/></hyperedge>
        </graph>"#,
    );
    let edges: Vec<_> = found.graphs[0].edges.iter().map(|edge| (edge.source.node, edge.target.node, edge.is_directed)).collect();
    assert_eq!(edges, [(0, 1, true); 4]);
}

/// An `in` end is where the edge comes from, and an `out` end is where it goes. Two ends that point the same way are taken in the order of the file.
#[test]
fn a_hyperedge_of_two_ends_runs_from_its_in_end_to_its_out_end() {
    let ways = ["", r#" type="undir""#, r#" type="in""#, r#" type="out""#];
    let (on, back) = ((0, 1), (1, 0));
    // The way of the first end goes down, and that of the second across.
    let runs = [[on, on, back, on], [on, on, back, on], [on, on, on, on], [back, back, back, on]];
    for default in ["directed", "undirected"] {
        for (first, row) in runs.iter().enumerate() {
            for (second, run) in row.iter().enumerate() {
                let (one, other) = (ways[first], ways[second]);
                let found = file(&format!(
                    r#"<graph edgedefault="{default}"><node id="a"/><node id="b"/><hyperedge><endpoint node="a" port="p"{one}/><endpoint node="b"{other}/></hyperedge></graph>"#
                ));
                let edge = &found.graphs[0].edges[0];
                assert_eq!((edge.source.node, edge.target.node), *run, "{default}:{one},{other}");
                assert_eq!(edge.is_directed, first > 1 || second > 1, "{default}:{one},{other}");
                assert_eq!([edge.source, edge.target].map(|end| end.names_port), [run.0 == 0, run.1 == 0], "the port stays with its node");
            }
        }
    }
}

#[test]
fn an_end_with_a_way_that_is_none_has_no_way() {
    let found = file(r#"<graph><node id="a"/><node id="b"/><hyperedge><endpoint node="a" type="OUT"/><endpoint node="b"/></hyperedge></graph>"#);
    let edge = &found.graphs[0].edges[0];
    assert_eq!((edge.source.node, edge.target.node, edge.is_directed), (0, 1, false));
    assert_eq!(noted(&found.notes, class::VALUE_INVALID), one("type=OUT"));
}

#[test]
fn a_node_with_no_name_goes_with_all_that_is_in_it() {
    let found = file(
        r#"<graph><node><graph><node id="in"/><edge source="in" target="in"/></graph></node><node id="a"/><node id=""/><node id="a"><data key="none"/></node><edge source="a" target="in"/></graph><graph><node id="a"/><edge source="b" target="b"/></graph>"#,
    );
    assert_eq!(found.graphs.iter().map(|graph| (graph.nodes.len(), graph.edges.len())).collect::<Vec<_>>(), [(1, 0), (0, 0)]);
    assert_eq!(noted(&found.notes, class::NODE_INVALID), (4, vec!["a".to_owned()]));
    assert_eq!(noted(&found.notes, class::EDGE_INVALID), (2, vec!["a->in".to_owned(), "b->b".to_owned()]));
    assert!(found.notes.get(class::DATA_KEY_UNKNOWN).is_none(), "what is in a node that is left out is not looked at");
}

/// A node is in the nearest group, and a plain node that holds a graph is no group.
#[test]
fn a_node_is_in_the_nearest_group_round_it() {
    let found = file(
        r#"<graph><node id="g" yfiles.foldertype="group"><graph><node id="plain"><graph><node id="deep"/></graph></node>
        <node id="h" yfiles.foldertype="folder"><graph><node id="i"/></graph></node></graph></node><node id="o"/></graph>"#,
    );
    let nodes: Vec<_> = found.graphs[0].nodes.iter().map(|node| (node.id.as_str(), node.parent, node.is_group)).collect();
    assert_eq!(
        nodes,
        [("g", None, true), ("plain", Some(0), false), ("deep", Some(0), false), ("h", Some(0), true), ("i", Some(3), false), ("o", None, false)]
    );
    assert_eq!(noted(&found.notes, class::NESTING_UNFRAMED), one("plain"));
    assert_eq!(noted(&found.notes, class::GROUP_OPENED), one("h"));
}

#[test]
fn keys_that_cannot_be_told_apart_or_read_are_counted() {
    let found = file(
        r#"<key id="a" for="node"/><key id="a" for="edge"/><key for="node"/><key id="b" for="nodes" attr.type="decimal"/>
        <graph><node id="n"><data key="b">1</data><data key="b">2</data><data/></node></graph><key id="late" for="node"><default>x</default></key>"#,
    );
    assert_eq!(noted(&found.notes, class::KEY_INVALID), (2, vec!["a".to_owned()]));
    assert_eq!(noted(&found.notes, class::VALUE_INVALID), (2, vec!["for=nodes".to_owned(), "attr.type=decimal".to_owned()]));
    assert_eq!(noted(&found.notes, class::DATA_KEY_UNKNOWN), (2, vec!["b".to_owned()]), "a second value of one key, and one with none");
    let values: Vec<_> = found.graphs[0].nodes[0].values.iter().map(|value| value.label.to_string()).collect();
    assert_eq!(values, ["b", "late"], "a key after the graph is read too");
}

#[test]
fn a_value_that_is_no_shapes_is_counted_when_it_says_something() {
    let found = file(
        r#"<key id="d" for="all" attr.name="note"/><key id="r" for="graphml" yfiles.type="resources"/><key id="p" for="port" yfiles.type="portgraphics"/>
        <data key="d">root</data><data key="r"><y:Resources><y:Resource id="1"/><y:Resource id="2"/></y:Resources></data>
        <graph><data key="d"> </data><node id="a"><data key="d"><x/></data><port name="p"><data key="d">at a port</data><data key="p"/><port name="q"><data key="d">x</data></port></port></node>
        <hyperedge><data key="d">h</data><endpoint node="a"><data key="d">e</data></endpoint><endpoint node="a"/></hyperedge></graph>"#,
    );
    assert_eq!(noted(&found.notes, class::DATA_UNPLACED), (5, vec!["note".to_owned()]));
    assert_eq!(noted(&found.notes, class::DATA_STRUCTURED), one("note"));
    assert_eq!(found.notes.get(class::IMAGE_DROPPED).unwrap().count, 2);
    assert_eq!(found.graphs[0].edges.len(), 1);
    assert!(found.notes.get(class::DATA_KEY_UNKNOWN).is_none(), "{:?}", found.notes);
}

#[test]
fn a_node_shows_its_label_else_a_key_called_label_or_name_else_its_id() {
    let look = r#"<key id="ng" for="node" yfiles.type="nodegraphics"/>"#;
    let nodes = r#"<graph><node id="a"><data key="n">by name</data></node><node id="b"><data key="ng"><y:ShapeNode><y:NodeLabel>look</y:NodeLabel><y:Shape type="ellipse"/></y:ShapeNode></data><data key="n">by name</data></node><node id="c"/><node id="d"><data key="ng"><y:ShapeNode><y:Shape type="ellipse"/></y:ShapeNode></data></node><node id="e"><data key="n">  </data></node></graph>"#;
    let name = r#"<key id="n" for="node" attr.name="NAME"/>"#;
    assert_eq!(texts(&file(&format!("{look}{name}{nodes}"))), ["by name", "look", "c", "d", "e"]);
    let both = r#"<key id="l" for="all" attr.name="Label"/>"#;
    assert_eq!(texts(&file(&format!("{look}{name}{both}{nodes}"))), ["a", "look", "c", "d", "e"], "a file with a key called label shows no other");
    let number = r#"<key id="n" for="node" attr.name="label" attr.type="int"/>"#;
    assert_eq!(texts(&file(&format!("{look}{number}{nodes}")))[0], "a", "only a key of texts");
}

#[test]
fn what_is_not_known_is_counted_by_its_name_and_what_is_anothers_is_not() {
    let found = file(
        r#"<graph xmlns:o="urn:o"><o:thing/><thing/><node id="a"><thing/><o:thing/></node><edge source="a" target="a"><graph/><thing/></edge><hyperedge id="h"><graph/></hyperedge></graph><other/>"#,
    );
    assert_eq!(noted(&found.notes, class::ELEMENT_UNKNOWN), (6, ["thing", "edge/graph", "hyperedge/graph", "other"].map(str::to_owned).to_vec()));
    assert_eq!(noted(&found.notes, class::HYPEREDGE_DROPPED), one("h"));
}
