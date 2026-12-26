//! The words that a help page says beside its topic's, and those of the What's New topic's header and first paragraph. A language's shared catalog of the
//! website gives each with the context [`CONTEXT`]; `{…}` is a place that the page fills.

/// The context of the rows.
pub const CONTEXT: &str = "help";

pub const GUIDES: &str = "Guides";
pub const HELP: &str = "Help";
pub const DRAWING_GUIDES: &str = "Drawing guides";
pub const START_HERE: &str = "Start here";
pub const READ: &str = "Read";
pub const ON_THIS_PAGE: &str = "On this page";
pub const PLACE: &str = "{n} of {count}";
pub const NEXT_GUIDE: &str = "Next guide · {n} of {count}";
pub const READ_ALL: &str = "You have read all {all}";
pub const DOWNLOAD: &str = "Download DiaCraft";
pub const MORE_GUIDES: &str = "More guides";
pub const OVERVIEW: &str = "Overview";
pub const ALL_GUIDES: &str = "All guides";
pub const BOTH_KEYS: &str = "{pc}, or {mac} on a Mac";
pub const MAC_KEYS: &str = "{mac} on a Mac";
pub const SAVED_AS: &str = "What each drawing can be saved as";
pub const EXIT_STATUSES: &str = "Exit statuses";
pub const ENTRIES: &str = "The entries of a .diacraft file";
pub const SHAPE_OF: &str = "The shape of {stencil}";
pub const SHAPES_OF: &str = "The {count} shapes of {stencil}";
pub const TERMINAL: &str = "Terminal";
pub const CLIENT_SETTINGS: &str = "MCP client settings";
pub const MOVED_TITLE: &str = "Page moved";
pub const MOVED: &str = "This page has moved to {title}.";
pub const WHATS_NEW: &str = "What's New";
pub const WHATS_NEW_SUMMARY: &str = "The release notes of DiaCraft {version} and of the versions before it.";
pub const WHATS_NEW_KEYWORDS: &str = "what's new, new, release, release notes, changes, changelog, version, update, updated";
pub const WHATS_NEW_INTRO: &str = "These are the notes of DiaCraft {version} and of the releases before it. [All release notes](https://diacraft.dev/changelog) are on the website.";

/// Every phrase, in the order a sheet lists them.
pub const PHRASES: [&str; 28] = [
    GUIDES,
    HELP,
    DRAWING_GUIDES,
    START_HERE,
    READ,
    ON_THIS_PAGE,
    PLACE,
    NEXT_GUIDE,
    READ_ALL,
    DOWNLOAD,
    MORE_GUIDES,
    OVERVIEW,
    ALL_GUIDES,
    BOTH_KEYS,
    MAC_KEYS,
    SAVED_AS,
    EXIT_STATUSES,
    ENTRIES,
    SHAPE_OF,
    SHAPES_OF,
    TERMINAL,
    CLIENT_SETTINGS,
    MOVED_TITLE,
    MOVED,
    WHATS_NEW,
    WHATS_NEW_SUMMARY,
    WHATS_NEW_KEYWORDS,
    WHATS_NEW_INTRO,
];
