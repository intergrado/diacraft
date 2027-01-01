//! The papers a print knows: the table a page's `PaperKind` is looked up in, and the paper a page prints on when its code is not there.

/// The table, which the readers of other formats name a page's paper by.
pub use diacraft_doc::paper::{PAPERS, Paper, listed_papers, paper};

/// The paper a code that is not in [`PAPERS`] prints on: US Letter (**ours**, as a new drawing's page is Letter). Files hold such
/// codes: 0, 256 and 32767.
pub const DEFAULT_PAPER: u32 = 1;

/// US Letter, the paper of last resort. `PAPERS` always holds it, and the fallback is a literal so that no lookup can fail.
pub(super) const LETTER: Paper = Paper { kind: 1, name: "Letter", width: 8.5, height: 11.0 };
