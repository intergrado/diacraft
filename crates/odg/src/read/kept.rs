//! What the reader keeps beside the cells for a later save: a shape's held values with their stamps (`held.rs`), what a style stated of its text
//! (`spelled.rs`), the document's own ODF data (`odfdoc.rs`), the package's entries and small parts (`keep.rs`), what containers hold that no field
//! reads (`unread.rs`), a stale link's inherited rows (`links.rs`) with the outputs it is judged by (`outputs.rs`), the title and the description that
//! are a master's (`master_alt.rs`), the masters' geometry that shapes say is theirs (`master_geometry.rs`), the relationships its shapes name (`named_leads.rs`), the line ends that a drawing of an earlier DiaCraft shows otherwise than its kept markers (`ends_judged.rs`), and the reader's answer to whether it reads an attribute's text (`readback.rs`). `docs/diacraft-format.md` 3.15 says where each piece is held in the model.

pub(super) mod apart;
pub(crate) mod ends_judged;
pub(super) mod held;
pub(crate) mod keep;
pub(super) mod links;
pub(super) mod master_alt;
pub(crate) mod master_geometry;
pub(super) mod named_leads;
pub(crate) mod no_path;
pub(crate) mod odfdoc;
pub(super) mod outputs;
pub(crate) mod readback;
pub(crate) mod shape_way;
pub(super) mod spelled;
pub(crate) mod stamps;
pub(super) mod style_names;
pub(super) mod unread;
