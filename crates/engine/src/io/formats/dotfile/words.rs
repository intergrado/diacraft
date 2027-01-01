//! What the open of a graph tells the person: a sentence for each class of note that applied.

use diacraft_dot::notes::class;

use crate::import::{Note, SentenceParts, cases_of, counted_parts};
use crate::{counted, said};

/// What follows a count of one, what follows any other count, and whether the cases are named after it.
fn words(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        class::CLUSTERS_UNFRAMED => (counted!("{n} cluster is drawn without its frame", "{n} clusters are drawn without their frames"), true),
        class::PORT_UNSUPPORTED => (
            counted!("{n} edge end names a port and is glued to the whole shape", "{n} edge ends name a port and are glued to the whole shape"),
            true,
        ),
        class::LOOP_PORT_MOVED => (
            counted!(
                "{n} loop leaves and returns at one port, and its end is moved to the next free side of the node",
                "{n} loops leave and return at one port, and their ends are moved to the next free side of the node"
            ),
            true,
        ),
        class::SHAPE_APPROXIMATED => {
            (counted!("{n} node has a shape that is drawn as a simpler one", "{n} nodes have a shape that is drawn as a simpler one"), true)
        }
        class::ATTRIBUTE_UNSUPPORTED => {
            (counted!("{n} attribute has no place in a drawing and is left out", "{n} attributes have no place in a drawing and are left out"), true)
        }
        class::STYLE_UNSUPPORTED => (counted!("{n} style is not drawn", "{n} styles are not drawn"), true),
        class::COLOUR_UNKNOWN => {
            (counted!("{n} color is not known, and the usual one is used", "{n} colors are not known, and the usual ones are used"), true)
        }
        class::COLOUR_LIST_APPROXIMATED => {
            (counted!("{n} list of colors is drawn in its first color", "{n} lists of colors are drawn in their first color"), true)
        }
        class::ARROW_APPROXIMATED => {
            (counted!("{n} arrow is drawn as the nearest mark, or without one", "{n} arrows are drawn as the nearest mark, or without one"), true)
        }
        class::LABEL_HTML_AS_TEXT => (
            counted!("{n} HTML-like label is shown as text, a line for each cell", "{n} HTML-like labels are shown as text, a line for each cell"),
            true,
        ),
        class::LABEL_RECORD_AS_TEXT => {
            (counted!("{n} record label is shown as text, a line for each field", "{n} record labels are shown as text, a line for each field"), true)
        }
        class::LABEL_DROPPED => (
            counted!(
                "{n} label beside a node or an edge, or of the graph, is not drawn",
                "{n} labels beside nodes and edges, or of the graph, are not drawn"
            ),
            true,
        ),
        class::LABEL_CUT => (counted!("{n} label is too long and is cut", "{n} labels are too long and are cut"), true),
        class::VALUE_INVALID => {
            (counted!("{n} value could not be read, and the usual one is used", "{n} values could not be read, and the usual ones are used"), true)
        }
        class::EDGE_PATH_EXTRA => {
            (counted!("{n} edge has more than one path, and the first is drawn", "{n} edges have more than one path, and the first is drawn"), true)
        }
        class::EDGE_PATH_INVALID => (
            counted!(
                "{n} edge has a path that could not be read and is routed anew",
                "{n} edges have a path that could not be read and are routed anew"
            ),
            true,
        ),
        class::GRAPHS_IGNORED => (counted!("{n} more graph in the file is not opened", "{n} more graphs in the file are not opened"), false),
        class::TEXT_NOT_UTF8 => {
            (counted!("{n} text holds characters that could not be read", "{n} texts hold characters that could not be read"), false)
        }
        class::NUMBER_SPLIT => {
            (counted!("{n} name starts with a digit and is read as two names", "{n} names start with a digit and are read as two names each"), true)
        }
        class::EXTERNAL_IGNORED => (
            counted!("{n} picture, file or folder the graph names is not opened", "{n} pictures, files or folders the graph names are not opened"),
            true,
        ),
        _ => return None,
    })
}

/// What `note` says, apart; `None` for a class that is no graph's.
pub(crate) fn parts(note: &Note) -> Option<SentenceParts> {
    let cases = cases_of(note);
    // These two are said of the whole graph, and their case is the reason.
    let said = match note.class.as_str() {
        class::LAYOUT_PARTIAL if cases.is_empty() => {
            said!("The file gives no place for some of its nodes, so DiaCraft laid the graph out.").to_owned()
        }
        class::LAYOUT_PARTIAL => {
            format!(said!("The file gives no place for some of its nodes ({cases}), so DiaCraft laid the graph out."), cases = cases)
        }
        class::LAYOUT_REFUSED if cases.is_empty() => said!("The graph is not laid out, and its shapes stand in rows.").to_owned(),
        class::LAYOUT_REFUSED => {
            format!(said!("The graph is not laid out, and its shapes stand in rows: {why}."), why = cases.trim_end_matches('.'))
        }
        _ => return words(&note.class).map(|said| counted_parts(note, said)),
    };
    Some(SentenceParts::whole_of(said))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/dotfile/words/tests.rs"]
mod tests;
