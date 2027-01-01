//! The removal a cut and a move to another page make ([`take_off`]).

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Document, Owner, ShapeRef};

use crate::draw::Problem;
use crate::draw::heal::Since;
use crate::draw::shapes::delete_paths_with_callouts;

/// Takes the shapes at `paths` off page `page` (`gone` holds their `ID`s and those of all inside them) as a cut does, refused in words with `verb` ("cut", "moved") and the page as it
/// was when a lock keeps one that goes along: the callouts and the data graphics that follow them go too, and the containers and lists that held them are brought to their setting.
/// `named` are the shapes asked for; `since` is given where a connector was glued anew first ([`crate::draw::heal::leading_on`]). → how many shapes went, not counting their members.
pub(super) fn take_off(
    doc: &mut Document,
    page: u32,
    named: &[u32],
    paths: Vec<Vec<u32>>,
    gone: &BTreeSet<u32>,
    verb: &str,
    since: Option<Since<'_>>,
) -> Result<usize, Problem> {
    // What a container holds goes with it, and so does a callout tied to a shape cut: one on a locked layer is not cut. A locked member that stays
    // is no follower: its layer refuses nothing.
    let named: HashSet<u32> = named.iter().copied().collect();
    let followers = paths.iter().filter_map(|path| {
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        let shape = doc.shape(&at).filter(|s| !named.contains(&s.id))?;
        Some((shape.id, at, &**shape))
    });
    crate::draw::layers::refuse_locked_followers(doc, page, followers, verb)?;
    // A group that holds a shape on a locked layer is not cut.
    let taken: Vec<u32> =
        paths.iter().filter_map(|path| doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.clone() }).map(|s| s.id)).collect();
    crate::draw::layers::refuse_locked_in_group(doc, page, &taken, verb)?;
    // The containers and the lists that held what is cut are brought to their setting after it, as a delete does (the lanes after a lane cut close the gap).
    let gone_ids: Vec<u32> = gone.iter().copied().collect();
    let holders = crate::draw::container::holding(doc, page, &gone_ids)?;
    let count = paths.len();
    delete_paths_with_callouts(doc, page, paths, gone, since)?;
    crate::draw::container::fit_after(doc, page, &holders)?;
    Ok(count)
}
