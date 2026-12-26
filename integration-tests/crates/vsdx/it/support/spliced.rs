//! A save into a file whose page and master parts are spliced from their bytes, and written from their trees: the two hold the same.

use std::collections::BTreeMap;

use diacraft_container::xml::{self, El, Node};
use diacraft_doc::Document;
use diacraft_vsdx::{OriginalBytes, WriteError, WriteOptions, Written, work, write_with};

use crate::write::model::model_writer::parts;

/// The save of `doc` into the file `original`, **which is made again with each page and master part patched in one tree of it**: the same parts, relationships and page contents, or the same refusal.
/// The second save is made on a thread of its own, so that no count of the test's moves.
pub(crate) fn save_into(doc: &Document, original: &OriginalBytes<'_>, options: &WriteOptions) -> Result<Written, WriteError> {
    let made = write_with(doc, Some(original), options);
    let from_trees = || work::from_trees(|| write_with(doc, Some(original), options));
    let of_trees = std::thread::scope(|scope| scope.spawn(from_trees).join()).expect("the save from the trees ends");
    match (&made, of_trees) {
        (Ok(made), Ok(of_trees)) => check_the_same(&parts(&made.bytes), &parts(&of_trees.bytes)),
        (Err(made), Err(of_trees)) => assert_eq!(made.to_string(), of_trees.to_string(), "another refusal"),
        (Ok(_), Err(refused)) => panic!("spliced, and refused from its trees: {refused}"),
        (Err(refused), Ok(_)) => panic!("written from its trees, and refused as a splice: {refused}"),
    }
    made
}

/// Checks that the parts of two files have the same names, that the same relationships leave them, and that their pages and masters hold the same.
fn check_the_same(made: &BTreeMap<String, Vec<u8>>, of_trees: &BTreeMap<String, Vec<u8>>) {
    assert_eq!(made.keys().collect::<Vec<_>>(), of_trees.keys().collect::<Vec<_>>(), "other parts");
    for (name, bytes) in made {
        let of_trees = of_trees.get(name).unwrap();
        if name.ends_with(".rels") {
            assert_eq!(String::from_utf8_lossy(bytes), String::from_utf8_lossy(of_trees), "{name}");
        } else {
            assert_eq!(contents(bytes), contents(of_trees), "{name}: the splice, and the tree");
        }
    }
}

/// The tree of a page or master part without the white space beside the rows of its two lists: a splice takes the white space before a row that is gone, and a tree leaves it. `None` for another part.
fn contents(bytes: &[u8]) -> Option<El> {
    let mut root = xml::parse(bytes).ok().filter(|root| root.is("PageContents") || root.is("MasterContents"))?;
    for node in &mut root.children {
        if let Node::El(list) = node
            && (list.is("Shapes") || list.is("Connects"))
        {
            list.children = std::mem::take(&mut list.children).into_iter().filter_map(without_blanks).collect();
        }
    }
    Some(root)
}

/// `node` without the white space at the ends of a text, or nothing for a text of white space alone.
fn without_blanks(node: Node) -> Option<Node> {
    let Node::Text(text) = node else { return Some(node) };
    let text = text.trim();
    (!text.is_empty()).then(|| Node::Text(text.to_owned()))
}
