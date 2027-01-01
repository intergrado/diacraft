//! The reader of a class diagram held to its test vectors as far as they end in values. The engine's tests hold the drawings.

mod limits;
mod marks;
mod members;
mod refusals;
mod vectors;

use crate::{Class, ClassDiagram, Error, Member, read_class};

/// The diagram of the header and `body`.
fn diagram(body: &str) -> ClassDiagram {
    whole(&format!("classDiagram\n{body}"))
}

fn whole(text: &str) -> ClassDiagram {
    read_class(text.as_bytes()).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn refused(body: &str) -> Error {
    let text = format!("classDiagram\n{body}");
    read_class(text.as_bytes()).map(|_| ()).expect_err(&text)
}

/// The count of `class` and its cases.
fn noted(diagram: &ClassDiagram, class: &str) -> (u64, Vec<String>) {
    diagram.notes.get(class).map(|noted| (noted.count, noted.cases.clone())).unwrap_or_default()
}

fn labels(diagram: &ClassDiagram) -> Vec<&str> {
    diagram.classes.iter().map(|class| class.label.as_str()).collect()
}

fn names(diagram: &ClassDiagram) -> Vec<&str> {
    diagram.classes.iter().map(|class| class.name.as_str()).collect()
}

/// The class `name`, the first of that name.
fn class_of<'a>(diagram: &'a ClassDiagram, name: &str) -> &'a Class {
    diagram.classes.iter().find(|class| class.name == name).unwrap_or_else(|| panic!("no class {name} in {:?}", names(diagram)))
}

fn texts(members: &[Member]) -> Vec<&str> {
    members.iter().map(|member| member.text.as_str()).collect()
}
