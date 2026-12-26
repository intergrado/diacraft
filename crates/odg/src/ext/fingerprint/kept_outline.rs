//! The fingerprint of the outline that a kept geometry element says.

use std::collections::HashMap;

use diacraft_doc::{RawAttrs, RawElement, RawNode};

use crate::ext::fingerprint::{Fp, Outline, OutlineKind, outline_fp};
use crate::read::values::names::{Ns, ns_of_uri};
use crate::write::markup::kept::declared_by;

/// The namespaces that prefixes stand for in a kept element: those it declares itself, and those of the place where it is written, each asked for once.
struct Scope<'a, F> {
    own: HashMap<&'a str, Ns>,
    around: HashMap<&'a str, Option<Ns>>,
    uri_of: F,
}

impl<'a, F: Fn(&str) -> Option<String>> Scope<'a, F> {
    /// The namespace of `prefix` in a child that declares `inner`.
    fn ns(&mut self, inner: &HashMap<&str, Ns>, prefix: &'a str) -> Option<Ns> {
        if let Some(ns) = inner.get(prefix).or_else(|| self.own.get(prefix)) {
            return Some(*ns);
        }
        *self.around.entry(prefix).or_insert_with(|| (self.uri_of)(prefix).map(|uri| ns_of_uri(&uri)))
    }

    /// The attributes `attrs` of an element that declares `inner`, each by its namespace and its local name, without the declarations; `None` where the namespace of a prefix is not known.
    fn named(&mut self, inner: &HashMap<&str, Ns>, attrs: &'a RawAttrs) -> Option<Vec<(Ns, &'a str, &'a str)>> {
        let mut found = Vec::new();
        for (name, value) in attrs.iter().filter(|(name, _)| declared_by(name).is_none()) {
            match name.split_once(':') {
                Some((prefix, local)) => found.push((self.ns(inner, prefix)?, local, value)),
                None => found.push((Ns::None, name, value)),
            }
        }
        Some(found)
    }
}

/// The namespaces that `attrs` declare, by their prefixes.
fn declared(attrs: &RawAttrs) -> HashMap<&str, Ns> {
    attrs.iter().filter_map(|(name, uri)| Some((declared_by(name)?, ns_of_uri(uri)))).collect()
}

/// The fingerprint of the outline that the kept geometry element `el` says, as the reader makes it of the element written. `uri_of` gives the namespace of a prefix that the element
/// does not bind itself; `None` where the namespace of a name is not known. `steps` takes the attributes and the nodes looked at.
pub(crate) fn kept_outline_fp(el: &RawElement, uri_of: impl Fn(&str) -> Option<String>, steps: &mut usize) -> Option<Fp> {
    *steps = steps.saturating_add(el.attrs.len()).saturating_add(el.children.len());
    let mut scope = Scope { own: declared(&el.attrs), around: HashMap::new(), uri_of };
    let mut outline = Outline::new(OutlineKind::Custom);
    for (ns, local, value) in scope.named(&HashMap::new(), &el.attrs)? {
        let part = match (ns, local) {
            (Ns::Draw, "enhanced-path") => &mut outline.path,
            (Ns::Svg, "viewBox") => &mut outline.view_box,
            (Ns::Draw, "type") => &mut outline.shape_type,
            (Ns::Draw, "modifiers") => &mut outline.modifiers,
            _ => continue,
        };
        // Of an attribute said under two prefixes the reader takes the first.
        part.get_or_insert(value);
    }
    for node in &el.children {
        let RawNode::Element(child) = node else { continue };
        let (prefix, local) = child.name.split_once(':').unwrap_or(("", &*child.name));
        if !matches!(local, "equation" | "handle") {
            continue;
        }
        *steps = steps.saturating_add(child.attrs.len());
        let inner = declared(&child.attrs);
        if scope.ns(&inner, prefix)? != Ns::Draw {
            continue;
        }
        let attrs = scope.named(&inner, &child.attrs)?;
        if local == "handle" {
            outline.handles.push(attrs.into_iter().map(|(_, local, value)| (local, value)).collect());
        } else {
            let of = |wanted: &str| attrs.iter().find(|(ns, local, _)| *ns == Ns::Draw && *local == wanted).map_or("", |(_, _, value)| *value);
            outline.equations.push((of("name"), of("formula")));
        }
    }
    Some(outline_fp(&outline))
}
