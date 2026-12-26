//! The words of what a run goes on without.

use super::*;
use crate::solutions::process::simulation::fixtures::{GATEWAY, SEQUENCE, TASK, connector, element};

/// What is said of a flow called `name` between the elements `from` and `to`.
fn told(name: &str, from: Option<&Element>, to: Option<&Element>) -> String {
    let flow = Connector { name: name.to_owned(), ..connector(7, SEQUENCE, None, None) };
    let note = LeftOut::flow(2, &flow, from, to);
    assert_eq!((note.at, note.kind), (Place::Shape { page: 2, id: 7 }, LeftOutKind::Flow));
    note.words
}

#[test]
fn a_flow_is_told_by_its_name_or_by_what_it_is_glued_to() {
    let (check, bare) = (element(1, TASK, "Check"), element(2, GATEWAY, ""));
    for (name, from, to, words) in [
        ("Yes", Some(&check), None, "The flow Yes leads nowhere."),
        ("Yes", None, Some(&check), "The flow Yes comes from nowhere."),
        ("", Some(&check), None, "The flow from Check leads nowhere."),
        ("", None, Some(&check), "The flow to Check comes from nowhere."),
        ("", None, None, "A flow without a name leads nowhere."),
        ("", Some(&bare), None, "The flow from a gateway without a name leads nowhere."),
        (
            "",
            Some(&check),
            Some(&bare),
            "The flow from Check to a gateway without a name leads from one process or sub-process into another. The run leaves it out.",
        ),
    ] {
        assert_eq!(told(name, from, to), words);
    }
}

#[test]
fn a_value_is_told_by_the_words_of_its_parameter_or_by_the_parameter_itself() {
    let at = Place::Resource(3);
    let known = LeftOut::value(at, "Pack", "ProcessingTime", "The value is an expression.");
    assert_eq!((known.at, known.words.as_str()), (at, "Pack, processing time: The value is an expression."));
    assert_eq!(known.kind, LeftOutKind::Value("ProcessingTime".to_owned()));
    assert_eq!(LeftOut::value(at, "Pack", "WaitTime", "Not used.").words, "Pack, WaitTime: Not used.");
}
