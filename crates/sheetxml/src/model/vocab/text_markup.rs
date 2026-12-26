//! The elements of what a text keeps of its OpenDocument markup: the paragraphs the file had, and where the links among them stand.

use super::{AttrDef, ElDef, Kind, at, el, required, text, u32_};

/// One paragraph of the file, by its place.
pub(super) const PARAGRAPH: ElDef = ElDef {
    name: el::PARAGRAPH,
    inside: &[el::ODF],
    attrs: &[AttrDef {
        name: at::CHARACTERS,
        kind: Kind::Stamp,
        default: None,
        required: false,
        about: "the stamp of the paragraph's characters when read; absent for none",
    }],
    holds: "text-style (the style the paragraph names), element (its own element, when it is not a plain text:p), level (one for each list round it, outermost first) and run, in order",
};

/// What wraps a stretch of a paragraph's characters.
pub(super) const RUN: ElDef = ElDef {
    name: el::RUN,
    inside: &[el::PARAGRAPH],
    attrs: &[
        u32_(at::FROM, Some("0"), "where the run starts, in characters of its paragraph"),
        u32_(at::TO, Some("0"), "where it ends, in characters of its paragraph"),
    ],
    holds: "text-style (the style the run names) and element (the element it is made of, when it is not a plain text:span)",
};

/// Where the links of a text stand.
pub(super) const TEXT_LINKS: ElDef = ElDef {
    name: el::TEXT_LINKS,
    inside: &[el::ODF],
    attrs: &[
        required(at::CHARACTERS, Kind::Stamp, "the stamp of all the characters of the text that the places are of"),
        u32_(at::LOST, Some("0"), "how many links have no place, because the text round them was replaced"),
    ],
    holds: "text-link, one for each place, in the order they have in the text; absent when each link stands where the file's paragraphs have it",
};

/// One place of a link.
pub(super) const TEXT_LINK: ElDef = ElDef {
    name: el::TEXT_LINK,
    inside: &[el::TEXT_LINKS],
    attrs: &[
        u32_(at::TEXT_PARAGRAPH, Some("0"), "the link: the number of its paragraph among those of the odf, from 0"),
        u32_(at::TEXT_RUN, Some("0"), "the link: the number of its run in that paragraph, from 0"),
        u32_(at::AT, Some("0"), "where it stands: the number of the paragraph of the text, from 0"),
        u32_(at::FROM, Some("0"), "where it starts, in characters of that paragraph"),
        u32_(at::TO, Some("0"), "where it ends, in characters of that paragraph"),
    ],
    holds: "nothing",
};

/// The style that a paragraph or a run names.
pub(super) const TEXT_STYLE: ElDef = ElDef {
    name: el::TEXT_STYLE,
    inside: &[el::PARAGRAPH, el::RUN],
    attrs: &[
        text(at::NAME, None, "the style name a paragraph or run names; absent: it names none"),
        AttrDef {
            name: at::STAMP,
            kind: Kind::Stamp,
            default: None,
            required: false,
            about: "the stamp of the row's cells when read; absent for none",
        },
    ],
    holds: "held-style, one for each held value; the element is absent for a style that names nothing, has no stamp and holds nothing",
};

/// The element of a paragraph or of a run.
pub(super) const ELEMENT: ElDef = ElDef {
    name: el::ELEMENT,
    inside: &[el::PARAGRAPH, el::RUN],
    attrs: &[],
    holds: "one el: the element of the paragraph or the run, with its name and attributes as the file had them and none of its children",
};

/// One list round a paragraph.
pub(super) const LEVEL: ElDef = ElDef {
    name: el::LEVEL,
    inside: &[el::PARAGRAPH],
    attrs: &[],
    holds: "list and item, each one el, and each there only for the paragraph that opens that list or item",
};

/// The list of a level.
pub(super) const LIST: ElDef = ElDef {
    name: el::LIST,
    inside: &[el::LEVEL],
    attrs: &[],
    holds: "one el: a text:list, with its name and attributes as the file had them and none of its children",
};

/// The item of a level.
pub(super) const ITEM: ElDef = ElDef {
    name: el::ITEM,
    inside: &[el::LEVEL],
    attrs: &[],
    holds: "one el: a text:list-item or text:list-header, with its name and attributes as the file had them and none of its children",
};
