//! The formulas of the members' places, one made for each share of the group's size and shared by the members that stand at it.

use std::collections::HashMap;

use diacraft_doc::{Cell, Value};

/// The formulas of the members of one group: the ties to the group's size (`Sheet.<group>!Width*<factor>` and its like) and the middle of a member's own box.
#[derive(Debug)]
pub(crate) struct Ties {
    /// The group's `ID`.
    group: u32,
    /// The cell made for each share of each size, by the size's name and the factor's bits.
    made: HashMap<(&'static str, u64), Cell>,
    /// `Width*0.5` and `Height*0.5`, with no value yet.
    middles: [Cell; 2],
}

impl Ties {
    /// The ties to the group `group`, none made yet.
    pub fn new(group: u32) -> Ties {
        let middles = ["Width*0.5", "Height*0.5"].map(|formula| Cell::with_formula(formula, None).with_unit("IN"));
        Ties { group, made: HashMap::new(), middles }
    }

    /// The cell at `factor` of the group's `size` (`Width` or `Height`), which is `extent` inches.
    pub fn share(&mut self, size: &'static str, factor: f64, extent: f64) -> Cell {
        let group = self.group;
        self.made
            .entry((size, factor.to_bits()))
            .or_insert_with(|| Cell::with_formula(&format!("Sheet.{group}!{size}*{factor}"), Some(Value::number9(extent * factor))).with_unit("IN"))
            .clone()
    }

    /// `LocPinX` of a member `width` inches wide and `LocPinY` of one `height` inches high: the middle.
    pub fn middle(&self, width: f64, height: f64) -> [Cell; 2] {
        let [x, y] = &self.middles;
        [(x, width), (y, height)].map(|(cell, length)| Cell { value: Some(Value::number9(length / 2.0)), ..cell.clone() })
    }
}
