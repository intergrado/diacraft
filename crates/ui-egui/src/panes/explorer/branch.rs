//! A branch of the tree.

use diacraft_i18n::{n_, nc_};

/// A branch of the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Branch {
    ForegroundPages,
    BackgroundPages,
    Masters,
    Styles,
    FillPatterns,
    LinePatterns,
    LineEnds,
}

impl Branch {
    /// The branches in the order R20 lists them: foreground pages, background pages, styles, masters, fill patterns, line patterns and line ends.
    pub const ALL: [Branch; 7] = [
        Branch::ForegroundPages,
        Branch::BackgroundPages,
        Branch::Styles,
        Branch::Masters,
        Branch::FillPatterns,
        Branch::LinePatterns,
        Branch::LineEnds,
    ];

    /// The word the window command and `ui.elements` call it.
    pub const fn word(self) -> &'static str {
        match self {
            Branch::ForegroundPages => "foreground_pages",
            Branch::BackgroundPages => "background_pages",
            Branch::Masters => "masters",
            Branch::Styles => "styles",
            Branch::FillPatterns => "fill_patterns",
            Branch::LinePatterns => "line_patterns",
            Branch::LineEnds => "line_ends",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Branch::ForegroundPages => n_!("Foreground Pages"),
            Branch::BackgroundPages => n_!("Background Pages"),
            Branch::Masters => n_!("Masters"),
            Branch::Styles => nc_!("ribbon", "Styles"),
            Branch::FillPatterns => n_!("Fill Patterns"),
            Branch::LinePatterns => n_!("Line Patterns"),
            Branch::LineEnds => n_!("Line Ends"),
        }
    }

    pub fn from_name(name: &str) -> Option<Branch> {
        let name = name.trim();
        Branch::ALL.into_iter().find(|b| b.word().eq_ignore_ascii_case(name) || b.title().eq_ignore_ascii_case(name))
    }

    /// Whether the branch is unfolded before the person has chosen: the pages are, the rest is not.
    pub(super) const fn unfolded_at_first(self) -> bool {
        matches!(self, Branch::ForegroundPages | Branch::BackgroundPages)
    }

    /// Whether the branch is listed with nothing in it: the foreground pages, which a drawing always has, and the folders whose menu makes the first master or pattern of the drawing. The
    /// window of a master (`of_a_master`) has no masters and no patterns of its own.
    pub(super) const fn listed_when_empty(self, of_a_master: bool) -> bool {
        match self {
            Branch::ForegroundPages => true,
            Branch::Masters | Branch::FillPatterns | Branch::LinePatterns | Branch::LineEnds => !of_a_master,
            _ => false,
        }
    }

    /// The branch a master with these pattern flags is listed under, by their bits:
    /// 4 a fill pattern, 1 a line pattern, 2 a line end, and the other bits say how it covers.
    pub(super) fn of_master(flags: Option<u32>) -> Branch {
        let flags = flags.unwrap_or(0);
        [(4, Branch::FillPatterns), (1, Branch::LinePatterns), (2, Branch::LineEnds)]
            .into_iter()
            .find(|(bit, _)| flags & bit != 0)
            .map_or(Branch::Masters, |(_, branch)| branch)
    }
}

impl Branch {
    /// Where the branch is in [`Branch::ALL`].
    pub(super) fn at(self) -> usize {
        Branch::ALL.iter().position(|b| *b == self).unwrap_or(0)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/explorer/branch/tests.rs"]
mod tests;
