//! A bullet's size in inches, said as the share of the letters that the level of its list states.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Row;

use super::Props;
use crate::read::values::label_widths::LETTERS;

/// The bytes of row keys that the conversions of one text may copy: a key names every cell of its row, so it stands for the size of the row.
const MOST_COPIED: usize = 4 << 20;

/// What a conversion is counted at beside the key of its row, so that small rows are bounded in number too.
const EACH_COPY: usize = 512;

/// The conversions made for the paragraph rows of one text: one for each row and share, so that the paragraphs of a long list share one, and no more than [`MOST_COPIED`] in all.
#[derive(Default)]
pub(crate) struct Shares {
    made: HashMap<(u32, u64), Arc<Props>>,
    copied: usize,
}

impl Shares {
    /// `props`, the paragraph row `ix`, for a paragraph whose first character is on the `Character` row `letters`: a bullet size in inches is said as its share of those letters, as a share is held,
    /// below 0. The letters are 12 points where their row states no size. `props` itself where its bullet has no size in inches, and past the budget, where the level then says the share of letters of
    /// 12 points.
    pub(crate) fn said(&mut self, ix: u32, props: Arc<Props>, letters: Option<&Row>) -> Arc<Props> {
        let Some(size) = props.list.as_ref().and_then(|list| list.size).filter(|size| *size > 0.0) else { return props };
        let stated = letters.and_then(|row| row.cells.get("Size")).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
        let share = -size / stated.filter(|letters| letters.is_finite() && *letters > 0.0).unwrap_or(LETTERS);
        if let Some(made) = self.made.get(&(ix, share.to_bits())) {
            return Arc::clone(made);
        }
        let copied = self.copied.saturating_add(props.key.len()).saturating_add(EACH_COPY);
        if copied > MOST_COPIED {
            return props;
        }
        self.copied = copied;
        let mut said = Props::clone(&props);
        if let Some(list) = said.list.as_mut() {
            list.size = Some(share);
        }
        said.key.push_str(&format!("share~{share}|"));
        let said = Arc::new(said);
        self.made.insert((ix, share.to_bits()), Arc::clone(&said));
        said
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/bullet_share/tests.rs"]
mod tests;
