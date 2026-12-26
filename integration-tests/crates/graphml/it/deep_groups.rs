//! **The deepest nesting a graph may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_graphml::read;
use diacraft_testkit_base::stack::on_small_stack;

/// The most graphs inside one another that are kept as groups.
const DEPTH: usize = 32;

#[test]
fn the_deepest_graphs_are_read_on_a_small_stack() {
    let mut body = r#"<node id="leaf"/>"#.to_owned();
    for level in (0..DEPTH).rev() {
        body = format!(r#"<node id="n{level}"><graph id="g{level}">{body}</graph></node>"#);
    }
    let file = format!(r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph id="top">{body}</graph></graphml>"#);
    on_small_stack(|| {
        read(file.as_bytes(), 1 << 30).unwrap();
    });
}
