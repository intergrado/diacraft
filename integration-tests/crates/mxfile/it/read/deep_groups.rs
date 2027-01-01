//! **The deepest nesting a drawing may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_mxfile::limits::MAX_CELL_DEPTH;
use diacraft_mxfile::{Limits, read};
use diacraft_testkit_base::stack::on_small_stack;

/// Cells each inside the one before, down to the most a read takes, as a group of a group holds them.
fn deepest() -> String {
    let mut cells = String::from(r#"<mxCell id="0"/><mxCell id="1" parent="0"/>"#);
    let mut parent = "1".to_owned();
    for level in 0..MAX_CELL_DEPTH - 1 {
        cells.push_str(&format!(
            r#"<mxCell id="g{level}" style="group" vertex="1" parent="{parent}"><mxGeometry width="100" height="100" as="geometry"/></mxCell>"#
        ));
        parent = format!("g{level}");
    }
    cells.push_str(&format!(r#"<mxCell id="leaf" vertex="1" parent="{parent}"><mxGeometry width="10" height="10" as="geometry"/></mxCell>"#));
    format!(r#"<mxfile><diagram id="p"><mxGraphModel><root>{cells}</root></mxGraphModel></diagram></mxfile>"#)
}

#[test]
fn the_deepest_cells_are_read_on_a_small_stack() {
    let file = deepest();
    on_small_stack(|| {
        read(file.as_bytes(), &Limits::default()).unwrap();
    });
}
