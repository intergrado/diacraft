//! What a layout of text is made from, as the key that the layout is kept under.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use diacraft_text::{BlockFormat, Run, hash_input, same_input};

/// All that a layout is given but the faces: what a kept layout is found by. Two are equal only if they are the same, bit for bit, so that
/// two texts that hash alike are still two layouts.
#[derive(Clone, Debug)]
pub(super) struct LayoutInput {
    pub(super) runs: Arc<Vec<Run>>,
    pub(super) block: BlockFormat,
    pub(super) width: f64,
}

impl PartialEq for LayoutInput {
    fn eq(&self, other: &LayoutInput) -> bool {
        // One list is the same runs without a look; the blocks are compared as ever.
        let (runs, others): (&[Run], &[Run]) = if Arc::ptr_eq(&self.runs, &other.runs) { (&[], &[]) } else { (&self.runs, &other.runs) };
        self.width.to_bits() == other.width.to_bits() && same_input((runs, &self.block), (others, &other.block))
    }
}

impl Eq for LayoutInput {}

impl Hash for LayoutInput {
    fn hash<H: Hasher>(&self, state: &mut H) {
        hash_input(&self.runs, &self.block, state);
        state.write_u64(self.width.to_bits());
    }
}
