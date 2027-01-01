//! What a page must hold before any text is made of it: the reader's limits and what a flowchart can have.

use std::collections::HashSet;

use super::{Form, Item, Page, ids};
use crate::arrow::Stroke;
use crate::error::{Error, ErrorKind};
use crate::limits::{MAX_DEPTH, MAX_LINKS, MAX_NODES, MAX_STATEMENTS, MAX_SUBGRAPHS};
use crate::outline;

// No page inside the other limits has more statements than a reader takes: a node, a subgraph and a link each make two at most, the title and the description one each.
const _: () = assert!(2 * MAX_NODES + 3 * MAX_SUBGRAPHS + 2 * MAX_LINKS + 2 <= MAX_STATEMENTS, "a page inside the limits is inside this one");

/// Refuses `page` when it is past a limit, when an item's id cannot be written or stands twice, when a member does not follow its subgraph, or when a link has what no link of a flowchart
/// has.
pub(super) fn check(page: &Page) -> Result<(), Error> {
    counts(page)?;
    items(&page.items)?;
    links(page)
}

fn counts(page: &Page) -> Result<(), Error> {
    let subgraphs = page.items.iter().filter(|item| item.form == Form::Subgraph).count();
    let nodes = page.items.len().saturating_sub(subgraphs);
    for (found, most, what) in [(nodes, MAX_NODES, "nodes"), (subgraphs, MAX_SUBGRAPHS, "subgraphs"), (page.links.len(), MAX_LINKS, "links")] {
        if found > most {
            return Err(too_large(format!("it has more than {most} {what}")));
        }
    }
    Ok(())
}

fn items(items: &[Item]) -> Result<(), Error> {
    let mut seen = HashSet::with_capacity(items.len());
    // How many subgraphs each item is, or stands in, counting itself.
    let mut levels: Vec<usize> = Vec::with_capacity(items.len());
    for item in items {
        if !ids::has_form(&item.id) || !seen.insert(item.id.as_str()) {
            return Err(unwritable("the id of a node or a subgraph is not plain, or stands twice"));
        }
        if let Form::Named(name) = item.form
            && !outline::is_documented(name)
        {
            return Err(unwritable("a node names a shape that a flowchart has none of"));
        }
        let above = match item.parent {
            None => 0,
            Some(parent) => match items.get(parent).zip(levels.get(parent)) {
                Some((holder, level)) if holder.form == Form::Subgraph => *level,
                _ => return Err(unwritable("a member does not stand after the subgraph that holds it")),
            },
        };
        let level = above.saturating_add(usize::from(item.form == Form::Subgraph));
        if level > MAX_DEPTH {
            return Err(too_large(format!("its subgraphs are nested deeper than {MAX_DEPTH} levels")));
        }
        levels.push(level);
    }
    Ok(())
}

fn links(page: &Page) -> Result<(), Error> {
    for link in &page.links {
        if link.from >= page.items.len() || link.to >= page.items.len() {
            return Err(unwritable("a link ends at no node and no subgraph"));
        }
        let is_marked = link.begin.is_some() || link.end.is_some();
        let has_two_marks = link.begin.is_some() && link.end.is_some() && link.begin != link.end;
        if has_two_marks || (link.stroke == Stroke::Invisible && is_marked) {
            return Err(unwritable("a link has a pair of marks that no link of a flowchart has"));
        }
    }
    Ok(())
}

pub(super) fn too_large(words: String) -> Error {
    Error { kind: ErrorKind::TooLarge, line: None, words }
}

fn unwritable(words: &str) -> Error {
    Error { kind: ErrorKind::Unwritable, line: None, words: words.to_owned() }
}
