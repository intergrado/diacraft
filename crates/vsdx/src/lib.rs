//! DiaCraft VSDX: reads a VSDX package into the ShapeSheet document model, and writes one back.
//!
//! [`read()`] takes a `.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx` or `.vstm` file, whose container `opc` reads, and gives a [`diacraft_doc::Document`] and a
//! [`ReadReport`], or a [`VsdxError`] with its class word. A cell is kept as the strings the file gave and never evaluated,
//! every cap of [`limits`] is checked before what it counts is stored, both namespaces are one vocabulary ([`Ns`]), and nothing a file names is fetched,
//! opened or run. [`LazyStencil`] reads a stencil's masters one at a time, when they are asked for. What no field reads is held beside the model, so
//! [`write_with`] writes a model back from itself alone, [`write_with_threads`] gives the same bytes at any count of threads, and both carry the other
//! format's data in DiaCraft's solution part: `docs/architecture.md` ("The document model", "Threads") and `docs/diacraft-format.md` (3.12 to 3.14, 7.2)
//! say how. [`theme_part_bytes`] writes a theme part. The oracle harness (`diacraft-cli oracle`, `docs/cli.md`) joins [`read_partial`], the report, the
//! class words and [`part_label`] to `diacraft-calc`'s comparer: this crate compares and scores nothing.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod limits;
pub mod passthrough;

mod ahead;
mod canon;
mod carry;
mod error;
#[cfg(not(any(test, feature = "test-support")))]
mod fault;
mod let_go;
mod ns;
pub(crate) mod pages;
pub(crate) mod parts;
mod read;
mod report;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;
mod theme;
mod write;

pub use canon::{CANON_RULES, compare_content, compare_content_counted};
pub use carry::carried_data_fits;
pub use diacraft_opc::ErrorKind;
pub use error::{LimitKind, VsdxError};
pub use let_go::{Unshown, UnshownKind, UnshownRow, held_with, let_go, unshown, without_unshown};
pub use limits::{
    Limits, MAX_CARRY_STEPS, MAX_CELLS, MAX_FORMULA_NODES, MAX_ITEMS, MAX_MEDIA_BYTES, MAX_MEMORY, MAX_PART_ITEMS, MAX_REPORT_ENTRIES, MAX_SHAPES,
    MAX_SMALL_PART_BYTES, MAX_SOLUTION_PART_BYTES, MAX_THEME_BYTES, MAX_THEMES, MAX_XML_BYTES, RUN_SHAPES, STREAM_FROM_BYTES,
};
pub use ns::Ns;
pub use pages::AddedCells;
pub use pages::common_form::in_common_form;
pub use pages::names::{KeptNames, Renamed, keep_page_names};
pub use pages::path_rows::paths_in_order;
pub use pages::plain_languages::plain_languages;
pub use pages::text_runs::on_first_rows_again;
pub use parts::comments;
pub use parts::validation;
#[cfg(not(any(test, feature = "test-support")))]
pub use read::cost;
pub use read::lazy::{CACHED_BYTES, CACHED_MASTERS, CacheUse, LazyStencil, MasterRead, Visit};
pub use read::string_units::{Fitted, string_units, string_units_in_file};
pub use read::unheld::part_label;
pub use read::use_calls::{MasterNames, sheet_use_names};
pub use read::{read, read_opened, read_partial};
pub use report::{CarryReport, DiacraftPart, Kind, NamespaceUse, ReadReport, RefusedAt, Skipped, Stats, Variant, check_extension};
pub use test_support::work;
pub use theme::compose::{CustomColours, compose_colour_scheme, compose_theme_part, custom_colour_part};
pub use theme::scheme_guids::with_scheme_guids;
pub use theme::write::{ThemeDef, ThemeWriteError, theme_part_bytes};
pub use theme::{ThemeRead, read_theme_part, read_theme_part_reported};
pub use write::{
    Carried, ContentSize, Moved, OriginalBytes, Say, WriteError, WriteOptions, Written, allowance, as_saved_alone, content_sizes, largest_part,
    moved_shapes, new_windows_part, numbered_as_saved, picture_attributes_as_saved, write, write_with, write_with_threads,
};
#[cfg(any(test, feature = "test-support"))]
pub use {
    parts::data_parts::{Rowset, RowsetRow, seams::rowset_of_bytes},
    test_support::cost,
    test_support::holds::{Holds, HoldsWork, holds, holds_counted, holds_of},
};

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/vsdx/src/lib/fault.rs"]
mod fault;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/vsdx/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/vsdx/src/lib/kani_proofs.rs"]
mod kani_proofs;
