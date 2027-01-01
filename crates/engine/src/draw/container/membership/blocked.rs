//! Why the rows **Add to Underlying Container** and **Remove from Container** of the right-click menu are grey for the shapes selected, in the words their tips say (`container.info`,
//! `docs/commands/containers.md`). A row is grey only when its command would change nothing: one the command would refuse stays live, and the refusal says why.

use super::removal::taken;
use super::{Graph, flow_ties};
use crate::draw::container::add_member_phases::place_members;
use crate::draw::container::page::Page;
use crate::draw::{Problem, page_index};

const NO_CONTAINER: &str = crate::said!("the shapes selected are in no container");

/// The reasons for the two rows: `add` and `remove`, each `None` where its row is live.
#[derive(Debug, Default)]
pub(crate) struct Blocked {
    pub add: Option<String>,
    pub remove: Option<String>,
}

/// What stops the two rows for the shapes `ids` of the page read as `p`. A read that fails leaves a row live, and its command says why.
pub(in crate::draw::container) fn blocked(p: &Page<'_>, ids: &[u32]) -> Blocked {
    if !page_index::ask(|index| index.may_hold_containers(p.doc, p.id)) {
        return Blocked { add: None, remove: Some(NO_CONTAINER.to_owned()) };
    }
    Blocked { add: add_blocked(p, ids).ok().flatten(), remove: remove_blocked(p, ids).ok().flatten() }
}

/// Add to Underlying Container is tried without writing its ties. It is grey when it would join no shape and pass over no container.
fn add_blocked(p: &Page<'_>, ids: &[u32]) -> Result<Option<String>, Problem> {
    let (mut joined, mut listed) = (Vec::new(), Vec::new());
    let Ok((_, _, passed, _)) = place_members(p, ids, None, &mut joined, &mut listed) else { return Ok(None) };
    if !joined.is_empty() || !passed.is_empty() {
        return Ok(None);
    }
    let mut graph = Graph::new();
    // Connectors glued between shapes that no container holds both of.
    let mut apart = !ids.is_empty();
    for id in ids {
        apart = apart && flow_ties::both_shapes(p, &mut graph, *id)?.is_some() && graph.containers_of(p, *id)?.is_empty();
    }
    let words = match (apart, ids.len()) {
        (true, _) => crate::said!("no container holds both shapes that the connector joins"),
        (false, 1) => crate::said!("every container under the shape holds it already"),
        (false, _) => crate::said!("every container under the shapes holds them already"),
    };
    Ok(Some(words.to_owned()))
}

/// Remove from Container is grey when no shape would leave a container.
fn remove_blocked(p: &Page<'_>, ids: &[u32]) -> Result<Option<String>, Problem> {
    let mut graph = Graph::new();
    let mut glued = false;
    for id in ids {
        if !taken(p, &mut graph, *id)?.is_empty() {
            return Ok(None);
        }
        glued |= p.has(*id) && flow_ties::both_shapes(p, &mut graph, *id)?.is_some() && !graph.containers_of(p, *id)?.is_empty();
    }
    let words = if glued { crate::said!("a connector glued to two shapes is in the containers that hold both") } else { NO_CONTAINER };
    Ok(Some(words.to_owned()))
}
