//! What holds for the settings of other programs that a reading keeps: nothing of the standard's is among them, each is inside the limits, and each stands alone.

use diacraft_bpmn::model::{Measure, Part, Settings, measure};
use diacraft_bpmn::{Drawing, KEEP_LIMITS, is_foreign_element};
use diacraft_container::xml::{El, Node};

/// What the prefix `xml` stands for, which no file has to say.
const XML: &str = "http://www.w3.org/XML/1998/namespace";

/// The settings and the details of all that `drawing` holds but its root elements, taken out of it. What is left is what the model says.
pub fn take(drawing: &mut Drawing) -> Vec<Settings> {
    let mut found = vec![std::mem::take(&mut drawing.settings)];
    let mut take = |settings: &mut Settings| found.push(std::mem::take(settings));
    drawing.resources.iter_mut().for_each(|resource| take(&mut resource.settings));
    for page in &mut drawing.pages {
        take(&mut page.settings);
        for pool in &mut page.pools {
            take(&mut pool.settings);
            pool.lanes.iter_mut().for_each(|lane| take(&mut lane.settings));
        }
        page.nodes.iter_mut().for_each(|node| take(&mut node.settings));
        for link in &mut page.links {
            take(&mut link.settings);
            link.envelope.iter_mut().for_each(|envelope| take(&mut envelope.settings));
        }
    }
    found
}

/// What holds for each entry of a drawing, `settings`.
pub(super) fn check(settings: &[Settings]) {
    for held in settings {
        assert!(held.parts.is_sorted_by_key(|part| part.of), "the parts stand in no order");
        held.parts.iter().for_each(check_part);
    }
}

fn check_part(part: &Part) {
    let scope = declared_in(&part.attributes);
    for (name, value) in part.attributes.iter().filter(|(name, _)| declared(name).is_none()) {
        assert!(name.contains(':') && uri(name, &scope).is_some_and(is_foreign_element), "an attribute that is no setting");
        assert!(Measure::of_attribute(name, value, &KEEP_LIMITS).is_ok(), "an attribute past a limit");
    }
    for node in &part.content {
        match node {
            // One whose prefix the file does not declare is in no namespace.
            Node::El(el) => assert!(is_foreign_element(uri(&el.name, &declared_in(&el.attrs)).unwrap_or_default()), "an element that is no setting"),
            Node::Comment(_) => {}
            Node::Text(_) | Node::CData(_) | Node::Pi { .. } => panic!("something that is no setting"),
        }
        assert!(measure(node, &KEEP_LIMITS).is_ok(), "an element past a limit");
    }
    assert!(part.content.is_empty() || part.content.iter().any(|node| matches!(node, Node::El(_))), "a comment beside no setting");
}

/// Whether every name in `settings`, and in the details beside them, has a prefix that is declared beside it or round it in the same part, or none. It is so for a file that declares all its
/// prefixes.
pub fn stand_alone(settings: &Settings) -> bool {
    settings.parts.iter().all(|part| {
        let scope = declared_in(&part.attributes);
        part.attributes.iter().all(|(name, _)| declared(name).is_some() || uri(name, &scope).is_some())
            && part.content.iter().all(|node| if let Node::El(el) = node { is_bound(el, &[]) } else { true })
            && part.details.as_ref().is_none_or(super::details::stand_alone)
    })
}

/// Whether every name in `el` has a prefix that is declared in it or in `scope`, or none.
pub(super) fn is_bound(el: &El, scope: &[(&str, &str)]) -> bool {
    let scope = [scope, declared_in(&el.attrs).as_slice()].concat();
    let is_known = |name: &str| !name.contains(':') || uri(name, &scope).is_some();
    is_known(&el.name)
        && el.attrs.iter().all(|(name, _)| declared(name).is_some() || is_known(name))
        && el.children.iter().all(|child| if let Node::El(child) = child { is_bound(child, &scope) } else { true })
}

/// The declarations among `attributes`: each prefix, empty for the default namespace, and what it stands for.
fn declared_in(attributes: &[(String, String)]) -> Vec<(&str, &str)> {
    attributes.iter().filter_map(|(name, value)| Some((declared(name)?, value.as_str()))).collect()
}

/// The prefix that the attribute `name` declares, when it is a declaration.
fn declared(name: &str) -> Option<&str> {
    if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") }
}

/// What the prefix of `name` stands for in `scope`, whose last declarations are the innermost.
fn uri<'a>(name: &str, scope: &[(&str, &'a str)]) -> Option<&'a str> {
    let prefix = name.split_once(':').map_or("", |(prefix, _)| prefix);
    if prefix == "xml" { Some(XML) } else { scope.iter().rev().find(|(known, _)| *known == prefix).map(|(_, uri)| *uri) }
}
