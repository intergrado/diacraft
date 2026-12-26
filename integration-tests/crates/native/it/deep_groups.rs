//! **The deepest nesting a drawing may have is read, and written back, on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_doc::MAX_SHAPE_DEPTH;
use diacraft_testkit_base::stack::on_small_stack;

use crate::util::{open_ok, package, page_1, replace, vector_1, write_doc};

/// Shapes each inside the one before, down to the most the model holds.
fn deepest() -> Vec<u8> {
    let mut inner = format!(r#"<diacraft:shape id="{MAX_SHAPE_DEPTH}"><diacraft:sheet/></diacraft:shape>"#);
    for id in (1..MAX_SHAPE_DEPTH).rev() {
        inner = format!(r#"<diacraft:shape id="{id}" type="Group"><diacraft:sheet/>{inner}</diacraft:shape>"#);
    }
    let mut items = vector_1();
    replace(&mut items, "pages/page1.xml", page_1(&inner));
    package(&items)
}

#[test]
fn the_deepest_groups_are_read_and_written_on_a_small_stack() {
    let bytes = deepest();
    on_small_stack(|| {
        let (doc, _) = open_ok(&bytes);
        let written = write_doc(&doc);
        open_ok(&written);
    });
}
