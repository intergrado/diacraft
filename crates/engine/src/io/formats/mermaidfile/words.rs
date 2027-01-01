//! What the open or the paste of a Mermaid diagram tells the person: a sentence for each class of note that applied.

use diacraft_mermaid::notes::class;

use crate::import::{Note, SentenceParts, cases_of, counted_parts};
use crate::{counted, said};

/// What stands before the reason a sequence diagram's page was not fitted, so that its sentence speaks of that diagram.
pub(super) const PAGE_FIT: &str = "page: ";

/// What stands before the reason a class diagram's classes were not laid out, or its page not fitted.
pub(super) const CLASS_ROWS: &str = "classes: ";
pub(super) const CLASS_FIT: &str = "class page: ";

/// What follows a count of one, what follows any other count, and whether the cases are named after it.
fn words(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        class::SUBGRAPHS_UNFRAMED => (counted!("{n} subgraph is drawn without its frame", "{n} subgraphs are drawn without their frames"), true),
        class::LINK_TO_SUBGRAPH_DROPPED => {
            (counted!("{n} link to or from a subgraph is not drawn", "{n} links to or from subgraphs are not drawn"), true)
        }
        class::SHAPE_APPROXIMATED => {
            (counted!("{n} node has a shape that is drawn as a similar one", "{n} nodes have shapes that are drawn as similar ones"), true)
        }
        class::ARROW_APPROXIMATED => (counted!("{n} arrow is drawn as a similar one", "{n} arrows are drawn as similar ones"), true),
        class::STYLE_UNSUPPORTED => (counted!("{n} style is not applied", "{n} styles are not applied"), true),
        class::COLOUR_UNKNOWN => {
            (counted!("{n} color is not known, and the usual one is used", "{n} colors are not known, and the usual ones are used"), true)
        }
        class::LABEL_MARKUP_AS_TEXT => {
            (counted!("{n} label holds HTML tags, which are shown as text", "{n} labels hold HTML tags, which are shown as text"), true)
        }
        class::LABEL_FORMAT_DROPPED => (
            counted!(
                "{n} label is drawn without its bold, italics or other text formats",
                "{n} labels are drawn without their bold, italics or other text formats"
            ),
            true,
        ),
        class::ICON_AS_TEXT => (counted!("{n} label names an icon, which is shown as text", "{n} labels name icons, which are shown as text"), true),
        class::ENTITY_UNKNOWN => (
            counted!(
                "{n} character code is not known and is shown as it is written",
                "{n} character codes are not known and are shown as they are written"
            ),
            true,
        ),
        class::LABEL_CUT => (counted!("{n} label is too long and is cut", "{n} labels are too long and are cut"), true),
        class::METADATA_IGNORED => (counted!("{n} setting of a node is left out", "{n} settings of nodes are left out"), true),
        class::EDGE_OPTION_IGNORED => (counted!("{n} setting of a link is left out", "{n} settings of links are left out"), true),
        class::DIRECTION_IGNORED => (
            counted!(
                "{n} subgraph asks for a direction of its own, which it does not get",
                "{n} subgraphs ask for a direction of their own, which they do not get"
            ),
            true,
        ),
        class::CLICK_IGNORED => (counted!("{n} click action is left out", "{n} click actions are left out"), true),
        class::EXTERNAL_IGNORED => (
            counted!(
                "{n} icon or picture is not fetched, and a box stands for it",
                "{n} icons or pictures are not fetched, and boxes stand for them"
            ),
            true,
        ),
        class::CONFIG_IGNORED => {
            (counted!("{n} setting at the start of the text is not applied", "{n} settings at the start of the text are not applied"), true)
        }
        class::DIRECTIVE_IGNORED => (counted!("{n} directive is not applied", "{n} directives are not applied"), true),
        _ => return sequence_words(class),
    })
}

/// [`words`] of the classes a sequence diagram adds.
fn sequence_words(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        class::PARTICIPANT_TYPE_IGNORED => (
            counted!(
                "{n} participant type is not drawn, and a lifeline stands for it",
                "{n} participant types are not drawn, and lifelines stand for them"
            ),
            true,
        ),
        class::WRAP_IGNORED => {
            (counted!("{n} text that asks to be wrapped is not wrapped", "{n} texts that ask to be wrapped are not wrapped"), false)
        }
        class::ACTIVATION_IGNORED => (
            counted!("{n} activation of a name that is no participant is left out", "{n} activations of names that are no participants are left out"),
            true,
        ),
        class::END_NOT_GLUED => {
            (counted!("{n} end of a message is not glued and stays where it is", "{n} ends of messages are not glued and stay where they are"), false)
        }
        class::LIFETIME_IGNORED => (
            counted!(
                "{n} participant that is created or destroyed has a lifeline from top to foot",
                "{n} participants that are created or destroyed have lifelines from top to foot"
            ),
            true,
        ),
        class::BOX_UNDRAWN => (counted!("{n} box round participants is not drawn", "{n} boxes round participants are not drawn"), true),
        class::HIGHLIGHT_UNDRAWN => (counted!("{n} highlight is not drawn", "{n} highlights are not drawn"), false),
        class::USED_AFTER_DESTROY => (
            counted!(
                "{n} participant is used after it is destroyed, and its lifeline ends at the last use",
                "{n} participants are used after they are destroyed, and their lifelines end at the last use"
            ),
            true,
        ),
        _ => return class_words(class),
    })
}

/// [`words`] of the classes a class diagram adds.
fn class_words(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        class::LABEL_NOT_TIED => (counted!("{n} multiplicity does not follow its line", "{n} multiplicities do not follow their lines"), false),
        class::LOLLIPOP_APPROXIMATED => {
            (counted!("{n} lollipop interface is drawn as a class", "{n} lollipop interfaces are drawn as classes"), true)
        }
        class::NAMESPACES_UNFRAMED => (counted!("{n} namespace is drawn without its frame", "{n} namespaces are drawn without their frames"), true),
        class::NOTE_IGNORED => (counted!("{n} note is not drawn", "{n} notes are not drawn"), true),
        _ => return None,
    })
}

/// What `note` says, apart; `None` for a class that is no Mermaid diagram's.
pub(crate) fn parts(note: &Note) -> Option<SentenceParts> {
    if note.class == class::LAYOUT_REFUSED {
        return Some(SentenceParts::whole_of(refused_layout(&cases_of(note))));
    }
    words(&note.class).map(|said| counted_parts(note, said))
}

/// What is said of a diagram that is not laid out or a page that is not fitted round one, for the reason `why`, whose first words say which.
fn refused_layout(why: &str) -> String {
    let ends = |why: &str| why.trim_end_matches('.').to_owned();
    if let Some(why) = why.strip_prefix(PAGE_FIT) {
        return format!(said!("The page is not fitted round the sequence diagram: {why}."), why = ends(why));
    }
    if let Some(why) = why.strip_prefix(CLASS_FIT) {
        return format!(said!("The page is not fitted round the class diagram: {why}."), why = ends(why));
    }
    if let Some(why) = why.strip_prefix(CLASS_ROWS) {
        return format!(said!("The classes are not laid out, and stand in rows: {why}."), why = ends(why));
    }
    if why.is_empty() {
        return said!("The flowchart is not laid out, and its shapes stand in rows.").to_owned();
    }
    format!(said!("The flowchart is not laid out, and its shapes stand in rows: {why}."), why = ends(why))
}

/// The card's first sentence for a Mermaid file, by its name: `None` for any other file.
pub(crate) fn opened(name: &str) -> Option<String> {
    super::is_named(name).then(|| crate::import::opened_for_good(name))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/words/tests.rs"]
mod tests;
