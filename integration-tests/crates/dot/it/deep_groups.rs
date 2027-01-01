//! **The deepest nesting a graph may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_dot::read;
use diacraft_testkit_base::stack::on_small_stack;

/// The most subgraphs inside one another that a read takes, the graph itself counted.
const DEPTH: usize = 24;

#[test]
fn the_deepest_subgraphs_are_read_on_a_small_stack() {
    let mut file = "a -> b".to_owned();
    for level in (0..DEPTH - 1).rev() {
        file = format!("subgraph cluster{level} {{ {file} }}");
    }
    let file = format!("digraph g {{ {file} }}");
    on_small_stack(|| {
        read(file.as_bytes(), 1 << 30).unwrap();
    });
}
