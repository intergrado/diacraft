//! The words of a row or a section of a ShapeSheet that cannot be added or deleted, and of a sheet by its kind.

use diacraft_doc::{DisplaySection, SheetKind};

fn who(kind: SheetKind) -> &'static str {
    match kind {
        SheetKind::Shape => "a shape",
        SheetKind::Page => "a page",
        SheetKind::Document => "the document",
        SheetKind::Style => "a style",
    }
}

fn the(kind: SheetKind) -> &'static str {
    match kind {
        SheetKind::Shape => "the shape",
        SheetKind::Page => "the page",
        SheetKind::Document => "the document",
        SheetKind::Style => "the style",
    }
}

/// Why rows of the section cannot be added or deleted (the words of a refusal), for an entry whose rules allow none. The window greys its Insert Row and Delete Row with these words.
pub fn rows_refusal(entry: &DisplaySection) -> String {
    let label = entry.label;
    match entry.element {
        Some("Character" | "Paragraph" | "Tabs") => {
            format!(crate::said!("{label} rows are made by the text: format the text instead (text.format)"), label = label)
        }
        Some("Field") => crate::said!("Text Fields rows are made by the text: insert a field instead (text.insert_field)").to_owned(),
        Some("Layer") => crate::said!("Layers rows are made by layer.add and layer.delete, which keep the members' numbers right").to_owned(),
        Some("Reviewer" | "Annotation") => {
            format!(crate::said!("{label} rows are made by the comments (comment.add), not here"), label = label)
        }
        _ => format!(crate::said!("{label} rows cannot be added or deleted here"), label = label),
    }
}

/// Why the section cannot be inserted or deleted on a sheet of this kind; `None` when it can. The window greys its Delete Section with these words.
pub fn section_refusal(entry: &DisplaySection, kind: SheetKind) -> Option<String> {
    if entry.rules.insertable && entry.rules.deletable && entry.rules.can_insert_on(kind) {
        return None;
    }
    let label = entry.label;
    Some(match entry.element {
        _ if label == "Shape Transform" => crate::said!("Shape Transform cannot be inserted or deleted: a shape always has one").to_owned(),
        Some("Character" | "Paragraph" | "Tabs") => {
            format!(crate::said!("{label} cannot be inserted or deleted here: the text makes them"), label = label)
        }
        Some("Field") => crate::said!("Text Fields cannot be inserted or deleted here: the text makes them").to_owned(),
        Some("Layer") => crate::said!("Layers cannot be inserted or deleted here: layer.add and layer.delete make them").to_owned(),
        Some("Reviewer" | "Annotation") => {
            format!(crate::said!("{label} cannot be inserted or deleted here: the comments make them"), label = label)
        }
        Some("FillGradient") => crate::said!("Fill Gradient Stops belongs to the fill: shape.gradient makes it").to_owned(),
        Some("LineGradient") => crate::said!("Line Gradient Stops belongs to the line: format the line instead").to_owned(),
        _ if entry.rules.insertable => format!(
            // i18n: kind = a page | the document | a style
            crate::said!("{kind} has no {label} sections: only a shape has"),
            kind = who(kind),
            label = label
        ),
        _ => format!(crate::said!("{label} cannot be inserted or deleted"), label = label),
    })
}

/// The refusal to add the section `entry`, which a sheet of `kind` has: a section other than Geometry is there once.
pub(super) fn taken_section_words(kind: SheetKind, entry: &DisplaySection) -> String {
    format!(
        // i18n: kind = the shape | the page | the document | the style
        "{kind} already has {label}: a section other than Geometry is there once",
        kind = the(kind),
        label = entry.label
    )
}

/// The refusal to delete the section `entry` of a sheet of `kind` whose master gives it, with nothing of its own.
pub(super) fn held_by_master_words(kind: SheetKind, entry: &DisplaySection) -> String {
    format!(
        // i18n: kind = the shape | the page | the document | the style
        "{kind} holds none of {label} of its own: a master gives it",
        kind = the(kind),
        label = entry.label
    )
}
