//! The limits of a read, each inside the range the specification gives it.
//!
//! A text past a limit is refused in words that name the limit. A label alone is cut instead, and counted. No limit is a time.

/// Most bytes of a text, checked before a file is read whole.
pub const MAX_FILE_BYTES: usize = 1 << 20;

/// Most nodes.
pub const MAX_NODES: usize = 10_000;

/// Most links, counted for a whole statement before any of its links is made.
pub const MAX_LINKS: usize = 10_000;

/// Most participants of a sequence diagram.
pub const MAX_PARTICIPANTS: usize = 500;

/// Most messages of a sequence diagram, and most of its notes.
pub const MAX_MESSAGES: usize = 5_000;
pub const MAX_NOTES: usize = 5_000;

/// Most classes of a class diagram, the interfaces of its lollipops counted among them.
pub const MAX_DIAGRAM_CLASSES: usize = 1_000;

/// Most members of one class, and of all classes together.
pub const MAX_CLASS_MEMBERS: usize = 500;
pub const MAX_ALL_MEMBERS: usize = 10_000;

/// Most relations of a class diagram, and most of its notes.
pub const MAX_RELATIONS: usize = 5_000;
pub const MAX_REMARKS: usize = 1_000;

/// Most namespaces.
pub const MAX_NAMESPACES: usize = 500;

/// Most annotations of one class.
pub const MAX_ANNOTATIONS: usize = 16;

/// Most blocks, boxes and highlights of a sequence diagram together.
pub(crate) const MAX_BLOCKS: usize = 2_000;

/// Most sections of all its blocks.
pub(crate) const MAX_SECTIONS: usize = 5_000;

/// Most activations.
pub(crate) const MAX_ACTIVATIONS: usize = 5_000;

/// Largest number of `autonumber`.
pub(crate) const MAX_NUMBER: u64 = 1_000_000_000;

/// Most statements.
pub(crate) const MAX_STATEMENTS: usize = 65_536;

/// Most subgraphs open inside one another, most blocks of a sequence diagram, and most levels of namespaces.
pub(crate) const MAX_DEPTH: usize = 32;

/// Most subgraphs.
pub(crate) const MAX_SUBGRAPHS: usize = 1_024;

/// Most characters of one id.
pub(crate) const MAX_ID_CHARS: usize = 1_024;

/// Most characters of a label's shown text. A longer label is cut and counted.
pub const MAX_LABEL_CHARS: usize = 8_192;

/// Most bytes of the styles of one statement, and of one metadata body.
pub(crate) const MAX_LIST_BYTES: usize = 32_768;

/// Most class definitions.
pub(crate) const MAX_CLASSES: usize = 4_096;

/// Most times a class is attached to a node or a link.
pub(crate) const MAX_ATTACHMENTS: usize = 100_000;

/// Most digits or letters of an entity code. A longer one is text.
pub(crate) const MAX_ENTITY_BYTES: usize = 32;

/// Most bytes of the attributes of an HTML tag that is left out of a label: a longer one is text.
pub(crate) const MAX_TAG_BYTES: usize = 4_096;

/// Most bytes of a colour.
pub(crate) const MAX_COLOUR_BYTES: usize = 128;

/// Widest line a style asks for, in points.
pub(crate) const MAX_LINE_POINTS: f64 = 1_000.0;

/// Largest and smallest letters a style asks for, in points.
pub(crate) const LETTER_POINTS: std::ops::RangeInclusive<f64> = 1.0..=1_000.0;
