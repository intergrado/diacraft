//! The languages DiaCraft's window is offered in: the built-in catalogs, the current language, the lookups and the choice of a language.
//!
//! [`offered`] gives each language of `i18n/languages.toml` as a [`LangInfo`], English first; its catalog (`docs/translating.md`) is built in by
//! `build.rs`. [`Catalogs`] looks a text up by its context and English text and shows English for a text with no row: nothing here fails. The window
//! sets its language ([`set_language`]) before it draws a frame, and the macros [`tl!`], [`tc!`], [`tn!`], [`n_!`] and [`nc_!`] look texts
//! up in [`current`]. A reason arrives as a finished English sentence, from the engine or a reader of files, and [`reason()`] finds its row.
//! [`best_match`] and [`Catalogs::negotiate`] pick the offered language that fits the preferred ones,
//! which only the programs read ([`system_languages`]). [`use_folder`] reads a person's catalogs at start, and [`provide`] gives one
//! language's catalog while the program runs (the browser build carries none: [`CATALOG_ASSETS`]).
//!
//! **The crate holds no window type and never panics.** A catalog, a tag and a list are held to [`limits`] on every path they arrive by.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod limits;

mod active;
mod caps;
mod catalogs;
mod choice;
mod fetched;
mod fill;
mod folder;
mod help;
mod kept;
mod lang;
mod macros;
mod negotiate;
mod places;
mod system;

pub use active::{Tidy, catalogs, context_text, count, current, install, offered, reason, set_language, set_reason_tidy, text, tidied};
pub use caps::cap_catalog;
pub use catalogs::{CATALOG_ASSETS, Catalogs, HELP_ASSETS};
pub use choice::{asked_region, chosen_language, offered_codes};
pub use craft_i18n::{Digits, Format, Lang, Region, plural_forms};
pub use fetched::{has_rows, provide};
pub use fill::filled;
pub use folder::{HelpFile, folder_help, help_files, use_folder};
pub use help::{HELP_CONTEXT, HELP_ROWS, help_catalog, help_is_translated, help_text, one_line, show_help_in, shows_help};
pub use lang::{AUTO, DEFAULT_SETTING, ENGLISH, ENGLISH_CODE, LangInfo};
pub use negotiate::best_match;
pub use places::{FEWEST_LETTERS, is_checked_place};
pub use system::system_languages;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/i18n/test_support.rs"]
pub mod test_support;
