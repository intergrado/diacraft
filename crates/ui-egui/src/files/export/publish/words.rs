//! The words of the Publish as PDF card and its Options dialog.

use diacraft_i18n::{n_, nc_};

/// The title of the first card.
pub(super) const TITLE: &str = n_!("Publish as PDF");

/// The words over the two sizes of a file.
pub(super) const OPTIMIZE_FOR: &str = n_!("Optimize for:");

/// The first size: chosen at every opening.
pub(super) const STANDARD: &str = n_!("Standard (publishing online and printing)");

/// The second size.
pub(super) const MINIMUM: &str = n_!("Minimum size (publishing online)");

/// The tick that opens the file when it is written.
pub(super) const OPEN_AFTER: &str = n_!("Open file after publishing");

/// The button that opens the Options dialog.
pub(super) const OPTIONS_BUTTON: &str = n_!("Options...");

/// The button that writes the file.
pub(super) const PUBLISH: &str = n_!("Publish");

/// The title of the Options dialog.
pub(super) const OPTIONS_TITLE: &str = n_!("Options");

/// The heading of the choice of pages.
pub(super) const PAGE_RANGE: &str = n_!("Page range");

/// The page on view, cut to what the drawing area shows.
pub(super) const CURRENT_VIEW: &str = n_!("Current view");

/// The shapes selected.
pub(super) const SELECTION: &str = n_!("Selection");

/// The pages From and To name.
pub(super) const PAGES: &str = n_!("Page(s)");

/// The group of the choices of color and background, in its own context.
pub(super) const GROUP_PUBLISH: &str = nc_!("dialog.publish", "Publish");

/// Every color that is not white is black.
pub(super) const COLOR_AS_BLACK: &str = n_!("Color as black");

/// The background pages go with their pages.
pub(super) const INCLUDE_BACKGROUND: &str = n_!("Include background");

/// The heading over properties and tags.
pub(super) const NON_PRINTING: &str = n_!("Include non-printing information");

/// Title, subject, keywords and author.
pub(super) const PROPERTIES: &str = n_!("Document properties");

/// The structure tree for reading aloud.
pub(super) const TAGS: &str = n_!("Document structure tags for accessibility");

/// The heading over the archive choice.
pub(super) const PDF_OPTIONS: &str = n_!("PDF options");

/// An archive file.
pub(super) const ARCHIVE: &str = n_!("PDF/A compliant");

/// Why Selection is grayed.
pub(super) const NOTHING_SELECTED: &str = n_!("Nothing is selected.");

/// What a press by a program says of the tick.
pub(super) const PERSON_OPENS: &str = n_!("Only a person's click opens the file.");
