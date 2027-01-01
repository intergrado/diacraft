use std::fmt::Write as _;

use super::*;
use crate::limits::{MAX_DEPTH, MAX_HELD_TEXT, MAX_ID_BYTES, MAX_STATEMENTS};

const ROOM: usize = 1 << 30;

fn graph(text: &str) -> Graph {
    read(text.as_bytes(), ROOM).unwrap_or_else(|error| panic!("{error}: {}", text.chars().take(200).collect::<String>()))
}

fn refusal(bytes: &[u8]) -> Error {
    read(bytes, ROOM).expect_err("the file is refused")
}

fn names(graph: &Graph) -> Vec<&str> {
    graph.nodes.iter().map(|node| node.name.as_ref()).collect()
}

fn pairs(graph: &Graph) -> Vec<String> {
    graph.edges.iter().map(|edge| graph.edge_name(edge, 100)).collect()
}

fn count(graph: &Graph, class: &str) -> u64 {
    graph.notes.get(class).map_or(0, |noted| noted.count)
}

#[test]
fn scoped_defaults_chains_sets_and_quoted_labels_are_read() {
    let graph = graph(
        r#"digraph "map" {
            rankdir=LR
            node [shape=ellipse]
            edge [color=blue]
            a [label=<<B>A &amp; B</B>>]
            subgraph cluster_ex { node [shape=box]; b; c; }
            a:p:e -> { b c } -> d [label="calls " + "twice"]
        }"#,
    );
    assert!(graph.directed);
    assert_eq!(graph.name.as_ref(), "map");
    assert_eq!(graph.attributes.text("rankdir"), Some("LR"));
    assert_eq!(graph.clusters.len(), 1);
    assert_eq!(names(&graph), ["a", "b", "c", "d"]);
    assert_eq!(graph.nodes[0].attributes.written("label"), Some(&Value { text: "<B>A &amp; B</B>".into(), html: true }));
    assert_eq!(graph.nodes[1].attributes.text("shape"), Some("box"));
    assert_eq!(graph.nodes[3].attributes.text("shape"), Some("ellipse"));
    assert_eq!(pairs(&graph), ["a->b", "a->c", "b->d", "c->d"]);
    assert!(graph.edges.iter().all(|edge| edge.attributes.text("label") == Some("calls twice") && edge.attributes.text("color") == Some("blue")));
    assert_eq!(graph.edges[0].tail_port, Some(Port { first: "p".into(), second: Some("e".into()) }));
}

#[test]
fn strict_undirected_edges_are_deduplicated_and_explicit_attributes_update() {
    let graph = graph("strict graph { a -- b [color=red]; b:n -- a [label=renamed]; }");
    assert!(!graph.directed);
    assert_eq!(pairs(&graph), ["a--b"]);
    assert_eq!(graph.edges[0].attributes.text("color"), Some("red"));
    assert_eq!(graph.edges[0].attributes.text("label"), Some("renamed"));
    assert_eq!(graph.edges[0].head_port, Some(Port { first: "n".into(), second: None }), "the port stays with its node");
}

#[test]
fn node_lists_expand_and_html_ids_and_comments_do_not_hide_nodes() {
    let graph = graph("digraph { a,b -> c,d [label=<<!-- x > y --><B>go</B>>]; <a> -> <<B>a</B>>; }");
    assert_eq!(graph.nodes.len(), 5, "`<a>` and `a` are one name");
    assert_eq!(graph.edges.len(), 5);
    let edge = graph.edges.last().unwrap();
    assert_ne!(edge.tail, edge.head);
    assert_eq!(graph.nodes[edge.tail].name.as_ref(), "a");
}

/// And a side that names an older node after a newer one.
#[test]
fn edges_are_made_in_the_order_the_sides_mention_their_nodes() {
    let first = graph("digraph { {a b} -> {c d}; e, f -> g; subgraph s { h } -> i }");
    assert_eq!(names(&first), ["a", "b", "c", "d", "e", "f", "g", "h", "i"]);
    assert_eq!(pairs(&first), ["a->c", "a->d", "b->c", "b->d", "e->g", "f->g", "h->i"]);
    let second = graph("digraph { a; b; {d a} -> {c b a} }");
    assert_eq!(pairs(&second), ["d->c", "d->b", "d->a", "a->c", "a->b", "a->a"]);
}

#[test]
fn defaults_hold_from_where_they_are_set_to_the_end_of_their_braces() {
    let graph = graph("digraph { x; node [shape=box, color=blue]; a; subgraph s { node [color=red]; b } c; a -> d; x [fillcolor=yellow] }");
    let look = |at: usize| (graph.nodes[at].attributes.text("shape"), graph.nodes[at].attributes.text("color"));
    assert_eq!(names(&graph), ["x", "a", "b", "c", "d"]);
    assert_eq!(
        [0, 1, 2, 3, 4].map(look),
        [(None, None), (Some("box"), Some("blue")), (Some("box"), Some("red")), (Some("box"), Some("blue")), (Some("box"), Some("blue")),]
    );
    assert_eq!(graph.nodes[0].attributes.text("fillcolor"), Some("yellow"));
}

#[test]
fn a_graph_that_is_not_strict_keeps_every_edge() {
    let body = "graph { a -- b; a -- b; b -- a [color=blue] }";
    assert_eq!(pairs(&graph(body)), ["a--b", "a--b", "b--a"]);
    let strict = graph(&format!("strict {body}"));
    assert_eq!(pairs(&strict), ["a--b"]);
    assert_eq!(strict.edges[0].attributes.text("color"), Some("blue"));
    assert_eq!(pairs(&graph("strict digraph { a -> b; b -> a; a -> a; a -> a }")), ["a->b", "b->a", "a->a"]);
}

#[test]
fn the_forms_of_a_name_are_one_name_each() {
    let graph = graph("DiGraph {\n  \"node\" -> \"a\\\"b\";\n  \"x\" + \"y\" -> -.5;\n  \"long\\\nname\" -> 2.34;\n  \"2.34\" -> \"-.5\";\n}\n");
    assert_eq!(names(&graph), ["node", "a\"b", "xy", "-.5", "longname", "2.34"]);
    assert_eq!(pairs(&graph), ["node->a\"b", "xy->-.5", "longname->2.34", "2.34->-.5"]);
}

#[test]
fn comments_stand_between_words_and_not_in_strings() {
    let graph = graph("# 1 \"generated.gv\"\ndigraph { // one\n  a /* b -> c */ -> d # trailing\n  e [label=\"#not a comment // nor this\"]\n}\n");
    assert_eq!(names(&graph), ["a", "d", "e"]);
    assert_eq!(pairs(&graph), ["a->d"]);
    assert_eq!(graph.nodes[2].attributes.text("label"), Some("#not a comment // nor this"));
    assert_eq!(names(&self::graph("digraph { // a\r b # c\r}")), ["b"], "a comment ends at a CR alone");
}

/// The language half.
#[test]
fn a_cluster_is_told_by_its_name_or_its_attribute_and_counted_once() {
    let clusters = |text: &str| graph(text).clusters.iter().map(|cluster| cluster.name.to_string()).collect::<Vec<_>>();
    assert_eq!(clusters("digraph { subgraph cluster_x { a b } subgraph y { cluster=true; c } subgraph z { d } }"), ["cluster_x", "y"]);
    assert_eq!(
        clusters("digraph { subgraph cluster_x { a } subgraph cluster_x { b } subgraph Cluster_y { c } { graph [cluster=yes] d } }"),
        ["cluster_x", ""]
    );
}

#[test]
fn a_subgraph_named_again_goes_on() {
    let graph = graph("digraph { subgraph X { a } subgraph X { b } -> c; subgraph X { subgraph X { d } } -> e }");
    assert_eq!(pairs(&graph), ["a->c", "b->c", "a->e", "b->e", "d->e"]);
}

#[test]
fn reopening_a_subgraph_keeps_its_node_and_edge_defaults_over_the_parents() {
    let graph = graph(
        r#"digraph {
            node [shape=ellipse color=blue]
            edge [color=black]
            subgraph X { node [shape=box]; edge [color=red]; a }
            node [shape=diamond color=green]
            subgraph "X" { b -> a; node [shape=ellipse]; edge [color=blue] }
            subgraph X { c -> b }
            d -> c
        }"#,
    );
    assert_eq!(names(&graph), ["a", "b", "c", "d"]);
    let looks: Vec<_> = graph.nodes.iter().map(|n| (n.attributes.text("shape"), n.attributes.text("color"))).collect();
    assert_eq!(looks, [("box", "blue"), ("box", "green"), ("ellipse", "green"), ("diamond", "green")].map(|(s, c)| (Some(s), Some(c))));
    let colours: Vec<_> = graph.edges.iter().map(|e| e.attributes.text("color")).collect();
    assert_eq!(colours, [Some("red"), Some("blue"), Some("black")]);
}

#[test]
fn local_defaults_do_not_cross_distinct_parent_subgraphs() {
    let graph = graph(
        r#"digraph {
            node [shape=diamond]
            edge [color=black]
            subgraph A { subgraph X { node [shape=box]; edge [color=red]; a } }
            subgraph B { subgraph X { b -> c } }
        }"#,
    );
    let shapes: Vec<_> = graph.nodes.iter().map(|n| n.attributes.text("shape")).collect();
    let colours: Vec<_> = graph.edges.iter().map(|e| e.attributes.text("color")).collect();
    assert_eq!((shapes, colours), (vec![Some("box"), Some("diamond"), Some("diamond")], vec![Some("black")]));
}

#[test]
fn reopening_a_child_reuses_only_members_of_that_parent() {
    let graph = graph(
        r#"digraph {
            subgraph A { subgraph X { a } }
            subgraph B { subgraph X { b } -> c }
            subgraph "A" { subgraph "X" { d } -> e }
        }"#,
    );
    assert_eq!(pairs(&graph), ["b->c", "a->e", "d->e"]);
}

/// Whatever its statements are and wherever it is cut, a subgraph in two parts is the whole one.
#[test]
fn a_subgraph_in_two_parts_reads_as_the_whole_one() {
    let statements =
        ["a", "b -> c", "node [shape=box]", "node [color=red]", "edge [color=blue]", "cluster=true", "graph [rank=same]", "subgraph z { d -> a }"];
    let read = |parts: &str| graph(&format!("digraph {{ node [color=green, style=bold]; {parts} -> q }}"));
    for one in statements {
        for two in statements {
            for three in statements {
                let whole = read(&format!("subgraph X {{ {one}; {two}; {three} }}"));
                assert_eq!(read(&format!("subgraph X {{ {one} }} subgraph X {{ {two}; {three} }}")), whole, "{one} | {two}; {three}");
                assert_eq!(read(&format!("subgraph X {{ {one}; {two} }} subgraph X {{ {three} }}")), whole, "{one}; {two} | {three}");
            }
        }
    }
}

/// Four files read as Graphviz 15.1.1 reads them.
#[test]
fn a_subgraph_opened_again_is_the_one_graphviz_makes() {
    let two_parents = graph("digraph { subgraph A { subgraph X { a } } subgraph B { subgraph X { b } -> c } }");
    assert_eq!(pairs(&two_parents), ["b->c"], "a name is opened again only below the same parent");
    let looks = graph("digraph { node [color=blue] subgraph X { node [shape=box] a } node [color=green] subgraph X { b } }");
    let look = |at: usize| (looks.nodes[at].attributes.text("color"), looks.nodes[at].attributes.text("shape"));
    assert_eq!([look(0), look(1)], [(Some("blue"), Some("box")), (Some("green"), Some("box"))], "its own defaults over its parent's of now");
    let lines = graph("digraph { subgraph X { edge [color=red] a -> b } subgraph X { c -> d } e -> f }");
    assert_eq!(pairs(&lines), ["a->b", "c->d", "e->f"]);
    let colours: Vec<_> = lines.edges.iter().map(|edge| edge.attributes.text("color")).collect();
    assert_eq!(colours, [Some("red"), Some("red"), None], "an edge with no colour is black");
    let no_name = graph("digraph { subgraph X { a } { subgraph X { b } -> c } }");
    assert_eq!(pairs(&no_name), ["b->c"], "braces with no name are another parent");
}

/// Braces with no name are a parent of their own, and so is each pair of them.
#[test]
fn a_name_inside_braces_with_no_name_is_another_subgraph() {
    let graph = graph("digraph { subgraph X { a } { subgraph X { b } -> p } { subgraph X { c } -> q } subgraph X {} -> r }");
    assert_eq!(pairs(&graph), ["b->p", "c->q", "a->r"]);
}

#[test]
fn a_subgraph_is_opened_again_as_often_as_a_file_has_statements() {
    let again = "subgraph s {}".repeat(MAX_STATEMENTS - 6);
    let graph = graph(&format!("digraph {{ node [color=green] subgraph s {{ node [shape=box] edge [color=red] }} {again} subgraph s {{ a }} }}"));
    assert_eq!((graph.nodes[0].attributes.text("shape"), graph.nodes[0].attributes.text("color")), (Some("box"), Some("green")));
}

/// What an opening takes up again is charged each time, so a small file cannot make the reader copy without end.
#[test]
fn the_defaults_a_subgraph_takes_up_again_are_charged() {
    let list = (0..60).fold(String::new(), |mut list, at| {
        let _ = write!(list, "k{at}=v ");
        list
    });
    let opened = |times: usize| format!("graph {{ node [z=1] subgraph s {{ node [{list}] }} {} }}", "subgraph s {}".repeat(times));
    assert!(read(opened(100).as_bytes(), 1 << 20).is_ok());
    let error = read(opened(1_000).as_bytes(), 1 << 20).unwrap_err();
    assert!(error.kind == ErrorKind::OutOfMemory && error.words.contains("memory"), "{error}");
}

#[test]
fn repeated_subgraphs_expand_both_edge_operands_from_their_current_members() {
    let graph = graph(
        r#"digraph {
            subgraph s { a }
            subgraph s { b } -> c
            d -> subgraph "s" { a; e }
        }"#,
    );
    assert_eq!(pairs(&graph), ["a->c", "b->c", "d->a", "d->b", "d->e"]);
}

#[test]
fn reopening_a_subgraph_costs_its_full_membership_only_as_a_side_of_an_edge() {
    let reopened = (0..1_700).fold(String::new(), |mut list, at| {
        let _ = writeln!(list, "subgraph s {{ n{at} }}");
        list
    });
    let graph = graph(&format!("digraph {{ {reopened} subgraph s {{}} -> z }}"));
    assert_eq!(graph.edges.len(), 1_700);
    assert!(graph.edges.iter().enumerate().all(|(at, edge)| (edge.tail, edge.head) == (at, 1_700)));
}

#[test]
fn a_refusal_names_its_line_and_what_was_wrong() {
    let table: [(&[u8], usize, &str, ErrorKind); 14] = [
        (b"graph {\n a -> b\n}", 2, "edge operator", ErrorKind::Syntax),
        (b"digraph {\r\n\ra -- b }", 3, "edge operator", ErrorKind::Syntax),
        (b"digraph { a [label=\"x }", 1, "closing quotation mark", ErrorKind::Syntax),
        (b"digraph { /* a -> b }", 1, "*/", ErrorKind::Syntax),
        (b"digraph { a -> b", 1, "closing brace", ErrorKind::Syntax),
        (b"digraph {\n a [label=<<b>x] }", 2, "closing >", ErrorKind::Syntax),
        (b"digraph {\na\0 }", 2, "not a text file", ErrorKind::NotDot),
        (b"", 1, "not a graph", ErrorKind::NotDot),
        (b"hello { }", 1, "not a graph", ErrorKind::NotDot),
        (b"digraph { node; }", 1, "quotation marks", ErrorKind::Syntax),
        (b"digraph { a -> strict }", 1, "quotation marks", ErrorKind::Syntax),
        (b"digraph { a [x] }", 1, "= and a value", ErrorKind::Syntax),
        (b"digraph { a + b }", 1, "+ joins", ErrorKind::Syntax),
        (b"digraph { a [b=-] }", 1, "digit", ErrorKind::Syntax),
    ];
    for (bytes, line, words, kind) in table {
        let error = refusal(bytes);
        assert_eq!((error.line, error.kind), (line, kind), "{error}: {}", String::from_utf8_lossy(bytes));
        assert!(error.words.contains(words), "{error}");
        assert!(error.to_string().starts_with(&format!("line {line}: ")));
    }
    assert_eq!(names(&graph("digraph { \"node\"; \"strict\" }")), ["node", "strict"]);
}

#[test]
fn a_graph_is_told_by_its_first_word() {
    for yes in ["graph{}", "\u{feff}digraph {}", " // x\n# y\n/* z */ STRICT graph {}", "Graph x"] {
        assert!(sniff(yes.as_bytes()), "{yes}");
    }
    for no in ["", "graphs {}", "\"graph\" {}", "{", "/* graph", "PK\u{3}\u{4}", "subgraph {}"] {
        assert!(!sniff(no.as_bytes()), "{no}");
    }
}

/// And the byte order mark.
#[test]
fn text_is_read_in_the_encoding_the_graph_names() {
    let label = |bytes: &[u8]| {
        let graph = read(bytes, ROOM).unwrap();
        (graph.nodes[0].attributes.text("label").unwrap().to_owned(), count(&graph, notes::class::TEXT_NOT_UTF8))
    };
    assert_eq!(label(b"digraph { graph [charset=latin1]; a [label=\"caf\xE9\"] }"), ("caf\u{e9}".to_owned(), 0));
    assert_eq!(
        label(b"digraph { a [label=\"caf\xE9\"]; charset=\"ISO-8859-1\" }"),
        ("caf\u{e9}".to_owned(), 0),
        "the last one counts, wherever it is"
    );
    assert_eq!(label(b"digraph { a [label=\"caf\xE9\"] }"), ("caf\u{fffd}".to_owned(), 1));
    assert_eq!(label("\u{feff}digraph { a [label=\"caf\u{e9}\"]; charset=\"UTF-8\" }".as_bytes()), ("caf\u{e9}".to_owned(), 0));
    let big5 = graph("digraph { charset=big5 }");
    assert_eq!(big5.notes.get(notes::class::VALUE_INVALID).unwrap().cases, ["charset=big5"]);
    assert_eq!(names(&graph("digraph { caf\u{e9}\u{a0}x }")), ["caf\u{e9}\u{a0}x"], "every character outside ASCII is a letter");
}

#[test]
fn the_first_graph_is_read_and_the_others_are_counted() {
    let ignored = |text: &str| {
        let graph = graph(text);
        assert_eq!(names(&graph), ["a"], "{text}");
        count(&graph, notes::class::GRAPHS_IGNORED)
    };
    assert_eq!(ignored("digraph { a } graph { b } digraph { c }"), 2);
    assert_eq!(ignored("digraph { a } strict graph x { graph [b=c] }"), 1);
    assert_eq!(ignored("digraph { a } what \"is this"), 1);
    assert_eq!(ignored("digraph { a } \"x"), 1);
    assert_eq!(ignored("digraph { a } @"), 1);
    assert_eq!(ignored("digraph { a } // nothing\n"), 0);
    assert_eq!(refusal(b"digraph { a @ }").kind, ErrorKind::Syntax);
    assert_eq!(refusal(b"digraph { subgraph s { a } @ }").kind, ErrorKind::Syntax);
    assert_eq!(refusal(b"digraph { a } /*").kind, ErrorKind::Syntax);
}

#[test]
fn a_numeral_ends_where_its_digits_do() {
    let graph = graph("digraph { 1a -> b }");
    assert_eq!(names(&graph), ["1", "a", "b"]);
    assert_eq!(pairs(&graph), ["a->b"]);
    let noted = graph.notes.get(notes::class::NUMBER_SPLIT).unwrap();
    assert_eq!((noted.count, noted.cases.as_slice()), (1, ["1a".to_owned()].as_slice()));
}

#[test]
fn nesting_is_followed_to_its_limit_and_no_further() {
    let nested = |levels: usize| format!("digraph {{ {} a {} }}", "{".repeat(levels), "}".repeat(levels));
    const { assert!(MAX_DEPTH >= 16) };
    assert_eq!(names(&graph(&nested(MAX_DEPTH))), ["a"]);
    for levels in [MAX_DEPTH + 1, 100_000] {
        let error = refusal(nested(levels).as_bytes());
        assert!(error.words.contains("nested") && error.words.contains(&MAX_DEPTH.to_string()), "{error}");
    }
}

#[test]
fn a_name_is_as_long_as_its_limit_and_no_longer() {
    let named = |bytes: usize| format!("digraph {{ {} }}", "x".repeat(bytes));
    assert_eq!(graph(&named(MAX_ID_BYTES)).nodes.len(), 1);
    let error = refusal(named(MAX_ID_BYTES + 1).as_bytes());
    assert!(error.words.contains("too long") && error.kind == ErrorKind::TooLarge, "{error}");
    let half = "y".repeat(MAX_ID_BYTES / 2 + 1);
    assert!(refusal(format!("digraph {{ \"{half}\" + \"{half}\" }}").as_bytes()).words.contains("too long"));
    assert!(refusal(named(20 << 20).as_bytes()).words.contains("too large"));
}

#[test]
fn a_quoted_name_is_held_to_its_limit_across_escapes_and_joined_strings() {
    let most = "x".repeat(MAX_ID_BYTES - 3);
    assert_eq!(names(&graph(&format!(r#"graph {{ "{most}\"" + "é" }}"#))), [format!("{most}\"é")]);
    for over in [format!(r#"graph {{ "{most}\"é!" }}"#), format!(r#"graph {{ "{most}\"" + "é!" }}"#)] {
        assert!(refusal(over.as_bytes()).words.contains("too long"));
    }
}

/// And the count of nodes and statements.
#[test]
fn the_counts_are_held_before_anything_past_them_is_made() {
    let list = |letter: char, count: usize| {
        (0..count).fold(String::new(), |mut list, at| {
            let _ = write!(list, "{letter}{at} ");
            list
        })
    };
    let product = format!("digraph {{ {{{}}} -> {{{}}} }}", list('n', 1_000), list('m', 1_000));
    let error = refusal(product.as_bytes());
    assert!(error.words.contains("too many edges") && error.words.contains(&MAX_EDGES.to_string()), "{error}");
    let most = |more: &str| format!("digraph {{ {{{}}} -> {{{}}} {more} }}", list('n', 128), list('m', 128));
    assert_eq!(graph(&most("")).edges.len(), MAX_EDGES);
    assert!(refusal(most("; n0 -> m0").as_bytes()).words.contains("too many edges"));
    assert_eq!(graph(&format!("strict {}", most("; n0 -> m0"))).edges.len(), MAX_EDGES, "an edge a strict graph has already is none more");
    assert_eq!(graph(&format!("digraph {{ {} }}", list('n', MAX_NODES))).nodes.len(), MAX_NODES);
    assert!(refusal(format!("digraph {{ {} }}", list('n', MAX_NODES + 1)).as_bytes()).words.contains("too many nodes"));
    assert_eq!(graph(&format!("digraph {{ {} }}", "a;".repeat(MAX_STATEMENTS))).nodes.len(), 1);
    assert!(refusal(format!("digraph {{ {} }}", "a;".repeat(MAX_STATEMENTS + 1)).as_bytes()).words.contains("too many statements"));
}

#[test]
fn inherited_text_is_counted_for_every_object_that_holds_it() {
    let held = |edges: usize| format!("digraph {{ edge [label=\"{}\"]; {} }}", "x".repeat(1 << 16), "a -> b;".repeat(edges));
    let most = MAX_HELD_TEXT >> 16;
    assert_eq!(graph(&held(most)).edges.len(), most);
    assert!(refusal(held(most + 1).as_bytes()).words.contains("too much text"));
    let own = format!("digraph {{ edge [label=\"{}\"]; {} }}", "x".repeat(1 << 16), "a -> b [label=y];".repeat(most + 1));
    assert_eq!(graph(&own).edges.len(), most + 1, "a default an edge replaces is not held");
}

#[test]
fn the_points_of_a_path_are_counted_for_every_edge_that_inherits_it() {
    let path = "1,1 ".repeat(9_997);
    let edges = |count: usize| {
        let body = (0..count).fold(String::new(), |mut body, at| {
            let _ = write!(body, "n{at} [pos=\"5,5\"]; n{at} -> n0; ");
            body
        });
        format!("digraph {{ graph [bb=\"0,0,10,10\"]; edge [pos=\"{path}\"]; {body} }}")
    };
    let error = refusal(edges(2_000).as_bytes());
    assert!(error.words.contains("too many points") && error.words.contains(&MAX_POINTS.to_string()), "{error}");
    assert_eq!(graph(&edges(20)).edges.len(), 20);
}

#[test]
fn memory_is_refused_in_words() {
    let error = read(b"graph { a; b; }", 10).unwrap_err();
    assert_eq!(error.kind, ErrorKind::OutOfMemory);
    assert!(error.words.contains("memory"));
}

/// A large subgraph named again and again is walked a bounded number of times, whatever its sides make.
#[test]
fn subgraphs_that_make_no_edge_cost_a_bounded_number_of_steps() {
    let nodes = (0..MAX_NODES).fold(String::new(), |mut list, at| {
        let _ = write!(list, "n{at} ");
        list
    });
    let chain = format!("digraph {{ subgraph X {{ {nodes} }} {} }}", "subgraph X {} -> {} -> ".repeat(100_000) + "{}");
    let error = refusal(chain.as_bytes());
    assert!(error.words.contains("subgraphs too often"), "{error}");
    let few = format!("digraph {{ subgraph X {{ {nodes} }} {} }}", "subgraph X {} -> {} -> ".repeat(100) + "{}");
    assert!(graph(&few).edges.is_empty());
}

#[test]
fn an_object_has_a_bounded_number_of_attributes() {
    let list = |count: usize| {
        (0..count).fold(String::new(), |mut list, at| {
            let _ = write!(list, "k{at}=v ");
            list
        })
    };
    assert_eq!(graph(&format!("graph {{ a [{}] }}", list(128))).nodes[0].attributes.iter().count(), 128);
    assert!(refusal(format!("graph {{ a [{}] }}", list(129)).as_bytes()).words.contains("too many attributes"));
    assert!(refusal(format!("graph {{ node [z=1]; a [{}] }}", list(128)).as_bytes()).words.contains("too many attributes"), "a default counts");
    let reopened = format!("graph {{ subgraph s {{ node [z=1] }} node [{}] subgraph s {{ a }} }}", list(128));
    assert!(refusal(reopened.as_bytes()).words.contains("too many attributes"), "a reopened subgraph combines local and inherited defaults");
}
