//! **The deepest nesting a flowchart may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_mermaid::read;
use diacraft_testkit_base::stack::on_small_stack;

/// The most subgraphs inside one another that a read takes.
const DEPTH: usize = 32;

#[test]
fn the_deepest_subgraphs_are_read_on_a_small_stack() {
    let mut file = "flowchart TD\n".to_owned();
    for level in 0..DEPTH {
        file.push_str(&format!("subgraph s{level}\n"));
    }
    file.push_str("a --> b\n");
    file.push_str(&"end\n".repeat(DEPTH));
    on_small_stack(|| {
        read(file.as_bytes()).unwrap();
    });
}
