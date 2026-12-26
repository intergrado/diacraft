//! What More Fields... chose for a value of a rule of an icon set.

use diacraft_engine::draw::data_graphic::definition::{Operand, OperandKind};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Gives the value `which` (0 the first) of rule `rule` what More Fields... chose: a label in braces is another field, any other text a formula. A blank value takes it as one that had a value.
    pub(crate) fn set_data_graphic_item_operand(&mut self, rule: usize, which: usize, field: String) {
        let Some(d) = self.ui.data_graphic_item.as_mut() else { return };
        d.commit_editing();
        d.error = None;
        let kind = if field.starts_with('{') && field.ends_with('}') { OperandKind::Field } else { OperandKind::Expression };
        if let Some(operand) = d.operand_mut(rule, which) {
            *operand = Some(Operand { kind, text: field });
        }
    }
}
