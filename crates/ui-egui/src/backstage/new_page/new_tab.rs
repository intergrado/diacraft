//! The headings of the New page, in order.

use diacraft_i18n::n_;

/// The headings of the New page, in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum NewTab {
    Personal,
    #[default]
    Featured,
    Templates,
    Samples,
}

impl NewTab {
    pub(super) const ALL: [NewTab; 4] = [NewTab::Featured, NewTab::Templates, NewTab::Personal, NewTab::Samples];

    /// The heading's words.
    pub const fn heading(self) -> &'static str {
        match self {
            NewTab::Personal => n_!("Personal"),
            NewTab::Templates => n_!("Templates"),
            NewTab::Featured => n_!("Featured"),
            NewTab::Samples => n_!("Sample Diagrams"),
        }
    }

    /// Whether the heading has anything behind it: Personal needs a folder of the person's own templates, which the window has no setting for yet.
    pub(super) const fn works(self) -> bool {
        !matches!(self, NewTab::Personal)
    }
}
