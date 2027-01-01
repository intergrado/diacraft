//! The attributes of the `document` element and of its `props`.

use diacraft_doc::LineMeasure;

use super::{AttrDef, at, text, u32_};

/// The attributes of the `document` element, in the order they are written.
pub(super) const DOCUMENT_ATTRS: &[AttrDef] = &[
    u32_(at::VERSION, Some("1"), "the model version"),
    text(at::TITLE, Some(""), "the document's title"),
    text(
        LineMeasure::ATTRIBUTE,
        None,
        "`font` for a drawing whose lines are measured by the height of their font; absent is the size of the letters",
    ),
];

/// The attributes of the document's properties, in the order they are written.
pub(super) const PROPS_ATTRS: &[AttrDef] = &[
    text(at::SUBJECT, None, "subject"),
    text(at::CREATOR, None, "creator"),
    text(at::LAST_MODIFIED_BY, None, "last modified by"),
    text(at::KEYWORDS, None, "keywords"),
    text(at::DESCRIPTION, None, "description"),
    text(at::CATEGORY, None, "category"),
    text(at::COMPANY, None, "company"),
    text(at::MANAGER, None, "manager"),
    text(at::HYPERLINK_BASE, None, "hyperlink base"),
    text(at::APP_VERSION, None, "application version"),
    text(at::CREATED, None, "creation time, as text"),
    text(at::MODIFIED, None, "modification time, as text"),
    text(at::LAST_PRINTED, None, "last printed time, as text"),
    text(at::LANGUAGE, None, "language"),
];
