//! The five rules.

use super::Severity;

/// The five rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    MissingShapeAltText,
    MissingPageAltText,
    AltTextIsFileName,
    DefaultPageName,
    HyperlinkNoDescription,
}

impl Rule {
    /// Every rule, in the order the pane lists them.
    pub const ALL: [Rule; 5] =
        [Rule::MissingShapeAltText, Rule::MissingPageAltText, Rule::AltTextIsFileName, Rule::DefaultPageName, Rule::HyperlinkNoDescription];

    /// The stable id a program reads.
    pub const fn id(self) -> &'static str {
        match self {
            Rule::MissingShapeAltText => "alt_text_missing_on_shape",
            Rule::MissingPageAltText => "alt_text_missing_on_page",
            Rule::AltTextIsFileName => "alt_text_is_file_name",
            Rule::DefaultPageName => "page_has_default_name",
            Rule::HyperlinkNoDescription => "hyperlink_has_no_description",
        }
    }

    pub const fn severity(self) -> Severity {
        match self {
            Rule::MissingShapeAltText | Rule::MissingPageAltText | Rule::AltTextIsFileName => Severity::Error,
            Rule::DefaultPageName | Rule::HyperlinkNoDescription => Severity::Warning,
        }
    }

    /// What the rule finds, as the pane's group lists it.
    pub const fn title(self) -> &'static str {
        match self {
            Rule::MissingShapeAltText => crate::said!("Missing alt text on a shape"),
            Rule::MissingPageAltText => crate::said!("Missing alt text on a page"),
            Rule::AltTextIsFileName => crate::said!("Alt text that is a file name or a web address"),
            Rule::DefaultPageName => crate::said!("Page with a default name"),
            Rule::HyperlinkNoDescription => crate::said!("Hyperlink with no description"),
        }
    }

    /// Why it matters and how to put it right, in DiaCraft's own words (the pane's Additional Information).
    pub const fn advice(self) -> &'static str {
        match self {
            Rule::MissingShapeAltText => {
                crate::said!(
                    "A screen reader says a shape's alt text in place of the shape. Give it a title, a description, or both: say what the shape shows or does."
                )
            }
            Rule::MissingPageAltText => {
                crate::said!(
                    "A screen reader says a page's alt text when it reaches the page. Give the page a title that says what it shows, in Page Setup."
                )
            }
            Rule::AltTextIsFileName => {
                crate::said!("A file name or a web address says nothing about what is shown. Replace it with a sentence that describes the picture.")
            }
            Rule::DefaultPageName => crate::said!("A name such as Page-1 does not say what the page holds. Rename the page."),
            Rule::HyperlinkNoDescription => {
                crate::said!("A link that only shows its address, or nothing, tells a reader nothing about where it leads. Give it a description.")
            }
        }
    }
}
