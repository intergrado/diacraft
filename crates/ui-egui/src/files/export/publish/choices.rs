//! What the Options dialog of Publish as PDF chooses.

/// Which pages a PDF is published of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PublishRange {
    /// Every page that prints.
    #[default]
    All,
    /// The page on view.
    Current,
    /// The part of the page on view that the drawing area shows.
    View,
    /// The shapes that were selected when Export was pressed.
    Selection,
    /// The pages From and To name, counted from 1 among the pages that print.
    Pages,
}

/// The choices of the Options dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishChoices {
    pub range: PublishRange,
    /// The text of the From box.
    pub from: String,
    /// The text of the To box.
    pub to: String,
    /// Color as black.
    pub black: bool,
    /// Include background.
    pub background: bool,
    /// Document properties.
    pub properties: bool,
    /// Document structure tags for accessibility.
    pub tags: bool,
    /// PDF/A compliant.
    pub archive: bool,
}

impl PublishChoices {
    /// The choices of a card that opens on a drawing of `pages` printing pages: all pages, color, background, properties and tags, and `archive`
    /// as it was left.
    pub(super) fn first(pages: usize, archive: bool) -> PublishChoices {
        PublishChoices {
            range: PublishRange::All,
            from: "1".to_owned(),
            to: pages.max(1).to_string(),
            black: false,
            background: true,
            properties: true,
            tags: true,
            archive,
        }
    }
}
