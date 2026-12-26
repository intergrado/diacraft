//! The translations of the help and of the website: what a catalog lacks, the work sheets, the catalogs written from them and what a release may not leave out.

pub mod entries;
pub mod fill;
pub mod gate;
pub mod held;
pub mod order;
pub mod report;
pub mod select;
pub mod sheet;

/// A piece of a page of the website: its English, the context of its row (none for a page's words, `site` for the site tool's own), what it is, and whether a
/// release needs it. An older section of the changelog stays English.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SitePiece {
    pub english: String,
    pub context: &'static str,
    pub kind: &'static str,
    pub required: bool,
}

/// A page of the website by the name of its catalog (`features`, `guides/getting-started`, `common` for the words of every page) and its pieces in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SitePage {
    pub name: String,
    pub pieces: Vec<SitePiece>,
}

/// What reads the pages of the website, which the program's own tool does: the pages of the website whose words a catalog of `i18n/site/` may translate.
pub type Site<'a> = dyn Fn() -> Result<Vec<SitePage>, String> + 'a;
