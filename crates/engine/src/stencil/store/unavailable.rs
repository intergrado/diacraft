//! A built-in stencil whose master could not be had, and why.

use std::fmt;

use super::Why;

/// A built-in stencil whose master could not be had, and why. What it displays is what a person reads, the stencil's title first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unavailable {
    /// The stencil's id.
    pub stencil: &'static str,
    /// The stencil's title.
    pub title: &'static str,
    pub why: Why,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // What went wrong while the file was fetched is told as "could not be loaded", the rest as "could not be opened". Each is one whole sentence.
        let title = self.title;
        match &self.why {
            Why::NotLoaded => write!(f, "{title} is not loaded yet."),
            Why::Server(status) => write!(f, "{title} could not be loaded: the server answered {status}."),
            Why::Network => write!(f, "{title} could not be loaded: the network is not reachable. Check the connection and try again."),
            Why::NotFetched => write!(f, "{title} could not be loaded. Check the connection and try again, or reload the page."),
            Why::NoFolder(dir) => write!(
                f,
                "{title} could not be opened: the stencil files are not installed (looked in `{}`). Reinstall DiaCraft to repair it.",
                dir.display()
            ),
            Why::NoFile(dir) => {
                write!(f, "{title} could not be opened: its file is missing from `{}`. Reinstall DiaCraft to repair it.", dir.display())
            }
            Why::WrongFile => {
                write!(f, "{title} could not be opened: its file is from another version of DiaCraft, or damaged. Reinstall DiaCraft to repair it.")
            }
            Why::Memory => write!(f, "{title} could not be opened: there is not enough memory for it. Close a stencil or a drawing and try again."),
            Why::Unreadable(words) => write!(f, "{title} could not be opened: {words}"),
            Why::NoLoader => write!(f, "{title} could not be opened: this copy of DiaCraft cannot load stencil files."),
            Why::OtherVersion => write!(
                f,
                "{title} could not be opened: its file is from another version of DiaCraft, or damaged. Reload the page to update DiaCraft."
            ),
        }
    }
}

impl std::error::Error for Unavailable {}
