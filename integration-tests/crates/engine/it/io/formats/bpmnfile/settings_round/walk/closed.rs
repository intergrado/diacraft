//! The closed references of a BPMN file, by the table of the schema: each leads to an element of the file.

use std::collections::HashSet;

use diacraft_bpmn::schema::{Element, Form, Holds, element};
use diacraft_container::xml::{El, parse};

use crate::io::formats::bpmnfile::settings_round::everything;

/// The closed references of `file` that name no element of it, each as the name of the element and what it says.
pub(super) fn led_nowhere(file: &str) -> Vec<String> {
    let root = parse(file.as_bytes()).unwrap();
    let ids: HashSet<&str> = everything(&root).into_iter().filter_map(|el| el.attr("id")).collect();
    let mut found = Vec::new();
    visit(&root, element("definitions"), &ids, &mut found);
    found
}

fn visit(el: &El, kind: Option<&'static Element>, ids: &HashSet<&str>, found: &mut Vec<String>) {
    let Some(kind) = kind else { return };
    let mut test = |form: Form, value: &str| {
        if matches!(form, Form::Closed(_) | Form::Bare(_)) && !ids.contains(value.trim()) {
            found.push(format!("{} {value:?}", el.name));
        }
    };
    for (name, value) in &el.attrs {
        if let Some(attribute) = kind.attribute(name) {
            test(attribute.form, value);
        }
    }
    let places = el.elements().filter(|child| child.prefix() == "bpmn").filter_map(|child| Some((child, kind.child(child.local())?.1)));
    let places: Vec<_> = places.collect();
    for (child, place) in &places {
        if let Holds::Value(form) = place.holds {
            test(form, &child.text());
        }
    }
    for (child, place) in places {
        visit(child, place.element(child.local()), ids, found);
    }
}
