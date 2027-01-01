use std::sync::Arc;

use crate::model::Part;
use crate::write::contents::Contents;
use crate::write::tests::make::{nodes, task};

use super::*;

#[test]
fn a_shared_entry_looks_at_64_parts_for_each_task() {
    let shared = Arc::new(Settings { parts: vec![Part::new(Of::Element); 1_000], ..Settings::default() });
    let file = nodes(
        (1..=100)
            .map(|shape| {
                let mut step = task(shape, "");
                step.common.settings = Arc::clone(&shared);
                step
            })
            .collect(),
    );
    let holders = Holders::of(&file, &Contents::of(&file));
    assert_eq!(holders.parts().count(), 100 * 65);
}
