//! What the open of a GraphML file tells the person: a sentence for each class of note that applied.

use diacraft_graphml::notes::class;

use crate::import::{Note, SentenceParts, cases_of, counted_parts};
use crate::{counted, said};

/// What follows a count of one, what follows any other count, and whether the cases are named after it.
#[expect(clippy::too_many_lines, reason = "a table of sentences")]
fn words(class: &str) -> Option<((&'static str, &'static str), bool)> {
    Some(match class {
        class::GRAPHS_PAGED => (counted!("{n} more graph in the file has a page of its own", "{n} more graphs in the file have a page each"), false),
        class::ELEMENT_UNKNOWN => {
            (counted!("{n} part of the graph is not known and is left out", "{n} parts of the graph are not known and are left out"), true)
        }
        class::NODE_INVALID => (
            counted!(
                "{n} node has no name of its own, or one already used, and is left out",
                "{n} nodes have no name of their own, or one already used, and are left out"
            ),
            true,
        ),
        class::EDGE_INVALID => {
            (counted!("{n} edge names a node that is not there and is left out", "{n} edges name a node that is not there and are left out"), true)
        }
        class::KEY_INVALID => (
            counted!("{n} kind of data has no name of its own and is left out", "{n} kinds of data have no name of their own and are left out"),
            true,
        ),
        class::DATA_KEY_UNKNOWN => (
            counted!(
                "{n} value is of a kind the file does not describe there and is left out",
                "{n} values are of a kind the file does not describe there and are left out"
            ),
            true,
        ),
        class::DATA_STRUCTURED => (
            counted!("{n} value holds another program's structure and is left out", "{n} values hold another program's structure and are left out"),
            true,
        ),
        class::DATA_UNPLACED => (counted!("{n} value belongs to no shape and is left out", "{n} values belong to no shape and are left out"), true),
        class::DATA_CUT => {
            (counted!("{n} value is too long, or one too many, and is cut", "{n} values are too long, or too many for a shape, and are cut"), true)
        }
        class::VALUE_INVALID => (
            counted!(
                "{n} value could not be read, and is kept as text or replaced by the usual one",
                "{n} values could not be read, and are kept as text or replaced by the usual ones"
            ),
            true,
        ),
        class::NESTING_UNFRAMED => (
            counted!(
                "{n} node holds a graph of its own, which is drawn beside it",
                "{n} nodes hold a graph of their own, which is drawn beside them"
            ),
            true,
        ),
        class::GROUP_OPENED => {
            (counted!("{n} closed group is drawn open, with its members", "{n} closed groups are drawn open, with their members"), true)
        }
        class::HYPEREDGE_DROPPED => (
            counted!("{n} edge between more or fewer than two nodes is not drawn", "{n} edges between more or fewer than two nodes are not drawn"),
            true,
        ),
        class::PORT_UNSUPPORTED => {
            (counted!("{n} edge end at a port is glued to the whole shape", "{n} edge ends at a port are glued to the whole shape"), true)
        }
        class::SHAPE_APPROXIMATED => {
            (counted!("{n} node or edge is drawn as a simpler or a similar shape", "{n} nodes or edges are drawn as simpler or similar shapes"), true)
        }
        class::GRADIENT_APPROXIMATED => {
            (counted!("{n} fill of two colors is drawn in its first color", "{n} fills of two colors are drawn in their first color"), true)
        }
        class::ARROW_APPROXIMATED => (counted!("{n} arrow is drawn as the nearest mark", "{n} arrows are drawn as the nearest marks"), true),
        class::EDGE_CURVE_APPROXIMATED => {
            (counted!("{n} curved edge is drawn with straight lines", "{n} curved edges are drawn with straight lines"), true)
        }
        class::LABEL_DROPPED => {
            (counted!("{n} further label of a node or an edge is not drawn", "{n} further labels of nodes or edges are not drawn"), true)
        }
        class::LABEL_MOVED => {
            (counted!("{n} label from outside its node is drawn inside it", "{n} labels from outside their nodes are drawn inside them"), true)
        }
        class::LABEL_CUT => (counted!("{n} label is too long and is cut", "{n} labels are too long and are cut"), true),
        class::LABEL_HTML_AS_TEXT => (counted!("{n} HTML label is shown as plain text", "{n} HTML labels are shown as plain text"), true),
        class::LABEL_STYLE_DROPPED => {
            (counted!("{n} border, turn or icon of a label is not drawn", "{n} borders, turns or icons of labels are not drawn"), true)
        }
        class::EXTERNAL_IGNORED => (counted!("{n} address the file names is not opened", "{n} addresses the file names are not opened"), true),
        class::IMAGE_DROPPED => (counted!("{n} picture in the file is not drawn", "{n} pictures in the file are not drawn"), false),
        _ => return None,
    })
}

/// What `note` says, apart; `None` for a class that is no GraphML file's.
pub(crate) fn parts(note: &Note) -> Option<SentenceParts> {
    let cases = cases_of(note);
    // These two are said of the whole file.
    let said = match note.class.as_str() {
        class::LAYOUT_PARTIAL if cases.is_empty() => {
            said!("The file gives no place for some of its nodes, so DiaCraft laid the graph out.").to_owned()
        }
        class::LAYOUT_PARTIAL => {
            format!(said!("The file gives no place for some of its nodes ({cases}), so DiaCraft laid the graph out."), cases = cases)
        }
        class::LAYOUT_REFUSED if cases.is_empty() => said!("DiaCraft could not arrange the whole drawing.").to_owned(),
        class::LAYOUT_REFUSED => format!(said!("DiaCraft could not arrange the whole drawing: {why}."), why = cases.trim_end_matches('.')),
        _ => return words(&note.class).map(|said| counted_parts(note, said)),
    };
    Some(SentenceParts::whole_of(said))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/graphmlfile/words/tests.rs"]
mod tests;
