//! The formatting of the words of one shape, as a read of the file just made finds it.

use std::sync::Arc;

use crate::ext::fingerprint::Fp;
use crate::index::PageSource;

/// The fingerprint of the formatting that the markup gives the words of a shape, and the graphic style that the shape names, whose data the writer stamps with it.
pub(crate) struct WordsOutput {
    pub source: PageSource,
    pub ordinal: u32,
    pub style: Arc<str>,
    pub format: Fp,
}
