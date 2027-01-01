//! The link from shapes to a page: the row added or written anew, and who is passed over.

use diacraft_doc::{Document, Resolver, ShapeRef};

use super::takes::{LINE, Standing, Taken};
use super::{Lead, SubProcessLink, SubProcessLinks};
use crate::draw::Problem;
use crate::draw::links::set_phases::rewrite_rows;
use crate::draw::links::{self, LinkSpec};

/// What is said of a background page as the page to link to.
const BACKGROUND_TARGET: &str = "A background page cannot be a sub-process page.";

/// What linking shapes to a page did.
pub(crate) struct Linked {
    /// The page's name.
    pub name: String,
    /// The shapes whose rows changed, in the order named.
    pub ids: Vec<u32>,
    /// The rows made.
    pub added: usize,
    /// The rows written anew, each a shape's sub-process link to another page.
    pub replaced: usize,
    /// The shapes passed over, each with why.
    pub skipped: Vec<(u32, String)>,
}

/// What a shape needs for its link to lead to the page.
enum Change {
    /// A new row after the rows it has.
    Add,
    /// The row of this name, which is its sub-process link to another page, written anew.
    Replace(String),
}

/// Makes each shape of `taken`, on the page `page`, lead to the page `to`: the sub-process link of a shape is written anew where it stands and a shape with none gains a row. A
/// shape that leads there already is left as it is, and one on a locked layer is passed over.
pub(crate) fn link_to_page(doc: &mut Document, page: u32, taken: &Taken, to: u32) -> Result<Linked, Problem> {
    let name = target_name(doc, to)?;
    let mut linked = Linked { name, ids: Vec::new(), added: 0, replaced: 0, skipped: Vec::new() };
    linked.skipped.extend(taken.lines.iter().map(|&id| (id, LINE.to_owned())));
    let (mut adds, mut rewrites) = (Vec::new(), Vec::new());
    {
        let resolver = Resolver::new(doc);
        let mut links = SubProcessLinks::new(doc);
        for shape in &taken.shapes {
            let Some(change) = change_for(doc, &resolver, &mut links, page, shape, to)? else { continue };
            if let Some(words) = &shape.locked {
                linked.skipped.push((shape.id, words.clone()));
                continue;
            }
            linked.ids.push(shape.id);
            match change {
                Change::Add => adds.push(shape.id),
                Change::Replace(row) => rewrites.push((shape.at.clone(), row)),
            }
        }
    }
    linked.replaced = rewrites.len();
    if !rewrites.is_empty() {
        rewrite_rows(doc, page, &rewrites, &linked.name)?;
    }
    if !adds.is_empty() {
        let spec = LinkSpec { sub_address: Some(linked.name.clone()), ..LinkSpec::default() };
        linked.added = links::add_links(doc, page, &adds, &[spec])?.added;
    }
    Ok(linked)
}

/// What the shape needs for its link to lead to the page `to`: `None` when it is left as it is, which is when its sub-process link names that page, or when it has none
/// and a visible row names it.
fn change_for(
    doc: &Document,
    resolver: &Resolver<'_>,
    links: &mut SubProcessLinks<'_>,
    page: u32,
    shape: &Standing,
    to: u32,
) -> Result<Option<Change>, Problem> {
    if let Some(Lead { link: SubProcessLink::Page(led), row, .. }) = links.lead(page, shape.id) {
        return Ok((led != to).then_some(Change::Replace(row)));
    }
    Ok((!leads_to(doc, resolver, &shape.at, to)?).then_some(Change::Add))
}

/// The name of the page `to`, which a link can write and find again.
fn target_name(doc: &Document, to: u32) -> Result<String, Problem> {
    let page = doc.page(to).ok_or_else(|| Problem::bad(format!("there is no page {to}")))?;
    if page.background {
        return Err(Problem::bad(BACKGROUND_TARGET));
    }
    let name = page.name.to_string();
    let found = links::page_in(doc, name.trim()).is_some_and(|found| found.page == to && found.shape.is_none());
    if !found {
        return Err(Problem::failed("a link cannot name this page: give it a name of its own"));
    }
    Ok(name)
}

/// Whether a visible row of the shape already names the page `to`.
fn leads_to(doc: &Document, resolver: &Resolver<'_>, at: &ShapeRef, to: u32) -> Result<bool, Problem> {
    let rows = links::read_links_with(doc, resolver, at)?;
    Ok(rows.iter().any(|link| {
        !link.invisible
            && !link.cut
            && link.address.trim().is_empty()
            && links::page_in(doc, link.sub_address.trim()).is_some_and(|found| found.page == to && found.shape.is_none())
    }))
}
