//! **The deepest nesting a drawing may have is read on a small stack.** The stack is that of the other readers' tests (`diacraft_testkit_base::stack::SMALL_STACK`).

use diacraft_svg::read::{Limits, read};

/// The stack of the thread that reads, in bytes.
const STACK: usize = 512 * 1024;

/// The most groups inside the `svg` element that the default limits read, the XML of a drawing being 64 elements deep at most.
const GROUPS: usize = 62;

#[test]
fn the_deepest_groups_are_read_on_a_small_stack() {
    let file = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">{}<rect width="10" height="10"/>{}</svg>"#,
        "<g>".repeat(GROUPS),
        "</g>".repeat(GROUPS)
    );
    std::thread::scope(|scope| {
        let run = std::thread::Builder::new().stack_size(STACK).spawn_scoped(scope, || read(file.as_bytes(), &Limits::default()).map(drop));
        run.unwrap().join().unwrap().unwrap();
    });
}
