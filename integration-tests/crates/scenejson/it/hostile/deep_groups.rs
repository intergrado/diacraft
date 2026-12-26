//! **The deepest nesting a scene may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_scenejson::{Limits, read};
use diacraft_testkit_base::stack::on_small_stack;
use serde_json::json;

use crate::support::{encoded, rect};

#[test]
fn the_deepest_groups_are_read_on_a_small_stack() {
    let depth = Limits::default().max_group_depth;
    let groups: Vec<String> = (0..depth).map(|level| format!("g{level}")).collect();
    let mut shape = rect("a", 0., 0., 96., 48.);
    shape["groupIds"] = json!(groups);
    let file = encoded(&[shape]);
    on_small_stack(|| {
        read(&file, &Limits::default()).unwrap();
    });
}
