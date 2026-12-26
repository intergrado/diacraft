//! **The deepest nesting a drawing may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_testkit_base::stack::on_small_stack;
use diacraft_vdx::{Limits, read};

use crate::hostile::nested;

/// The most groups inside one another that a read takes.
const DEPTH: usize = 64;

#[test]
fn the_deepest_groups_are_read_on_a_small_stack() {
    let file = nested(DEPTH, "");
    on_small_stack(|| {
        let imported = read(file.as_bytes(), &Limits::default()).unwrap();
        let mut list = &imported.document().pages.get(0).unwrap().shapes;
        let mut levels = 0;
        while let Some(shape) = list.get(0) {
            levels += 1;
            list = &shape.children;
        }
        assert_eq!(levels, DEPTH);
    });
}
