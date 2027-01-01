//! Styles as cells: the styles ODF holds (`styles.rs`), the root style and the style sheets (`sheets.rs`), the cells a property gives (`props.rs`),
//! values parsed once for every shape that names the style (`typed.rs`), strings shown in cells (`texts.rs`), what a style says of the lines of a
//! shape's words (`words.rs`), and the stand-in of a gradient (`gradient.rs`). A style is read once, with its part, and every run, paragraph and shape that shows it reads what was found.

pub(crate) mod angle_units;
pub(crate) mod dash;
pub(super) mod gradient;
pub(super) mod hatch;
pub(super) mod marker;
pub(crate) mod props;
pub(super) mod sheets;
pub(crate) mod stop_trans;
pub(crate) mod styles;
mod tab_places;
pub(super) mod texts;
pub(super) mod typed;
pub(crate) mod words;
