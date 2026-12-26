//! What the pane's Filter by list lists.

use diacraft_i18n::{tc, tl};

use super::{Author, Row};

/// What the pane's Filter by list lists. The window's own: no command, no undo step, not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Filter {
    /// Every thread of the drawing.
    #[default]
    All,
    /// The threads of the page on view.
    Page,
    /// Every thread; choosing it brings the page of the newest comment into view.
    Recent,
    /// The comment that is collapsed: the one whose card has had Expand Comment, its button reading Collapse Comment.
    Collapsed,
    /// The comments and replies that are not collapsed, each reply on its own.
    Expanded,
    /// The comments and replies one author wrote, a reply without the comment it answers.
    By(Author),
}

impl Filter {
    /// The entries every drawing's list has, top to bottom; one for each author follows them.
    pub(super) const FIXED: [Filter; 5] = [Filter::All, Filter::Page, Filter::Recent, Filter::Collapsed, Filter::Expanded];

    /// The words of its row, which the box shows when it is chosen.
    pub(super) fn words(&self) -> String {
        match self {
            Filter::All => tc!("comments.pane", "All").to_owned(),
            Filter::Page => tl!("Page").to_owned(),
            Filter::Recent => tl!("Recent").to_owned(),
            Filter::Collapsed => tl!("Collapsed").to_owned(),
            Filter::Expanded => tc!("comments.pane", "Expanded").to_owned(),
            Filter::By(author) => author.words(),
        }
    }

    /// The end of the element's name of one of the [`Filter::FIXED`] entries, `comments.filter.<key>`. An author's is `author.<n>`.
    pub(super) fn key(&self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Page => "page",
            Filter::Recent => "recent",
            Filter::Collapsed => "collapsed",
            Filter::Expanded => "expanded",
            Filter::By(_) => "author",
        }
    }

    /// Whether a comment or reply shows under the entry while `expanded` is the comment that has had Expand Comment.
    pub(super) fn shows(&self, row: &Row, expanded: Option<u32>) -> bool {
        match self {
            Filter::All | Filter::Page | Filter::Recent => true,
            Filter::Collapsed => expanded == Some(row.id),
            Filter::Expanded => expanded != Some(row.id),
            Filter::By(author) => author.wrote(row),
        }
    }

    /// Whether the thread of `root` is listed while the page `on_view` shows: Page lists the threads of that page, and every other entry the threads it
    /// shows something of (`shows_something`).
    pub(super) fn lists(&self, root: &Row, shows_something: bool, on_view: Option<u32>) -> bool {
        match self {
            Filter::Page => Some(root.page) == on_view,
            Filter::All | Filter::Recent | Filter::Collapsed | Filter::Expanded | Filter::By(_) => shows_something,
        }
    }

    /// What the pane says when the drawing has comments and the entry lists none of them.
    pub(super) fn none_listed(&self) -> &'static str {
        match self {
            Filter::Collapsed => tl!("No comments are collapsed."),
            Filter::Expanded => tl!("No comments are expanded."),
            Filter::All | Filter::Page | Filter::Recent | Filter::By(_) => tl!("No comments on this page."),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/comments/filter/tests.rs"]
mod tests;
