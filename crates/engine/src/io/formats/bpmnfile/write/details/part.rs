//! What of one part of an entry still fits the element that it goes back on.

use diacraft_bpmn::MAX_TEXT_CHARS;
use diacraft_bpmn::model::{Of, Part};
use diacraft_bpmn::schema::element;
use diacraft_container::xml::{El, Node};

/// The activities whose `implementation`, `operationRef` and `messageRef` mean the same.
const CALLING: [&str; 3] = ["serviceTask", "sendTask", "receiveTask"];

/// The element of the model that holds the elements of other programs.
const EXTENSIONS: &str = "bpmn:extensionElements";

/// What the drawing shows where a part stands.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Shown<'a> {
    /// The name that the writer gives the element, the page or the drawing by itself.
    pub(super) name: &'a str,
    /// The notes of the element in the drawing.
    pub(super) documentation: &'a str,
    /// The text of an annotation, or the script of a task.
    pub(super) words: Option<&'a str>,
    /// The element of an activity.
    pub(super) activity: Option<&'static str>,
    /// The element of the global task that a call activity calls.
    pub(super) called: Option<&'static str>,
    /// The element of the global task that its entry holds.
    pub(super) held: Option<&'a str>,
}

/// What of the drawing decides what of one part stays: holders of one entry that agree in these get the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Facts {
    /// The element of an activity.
    activity: Option<&'static str>,
    /// Whether the element calls the global task that its entry holds, or its entry holds none.
    is_called: bool,
    /// Whether the drawing gives another name than the one beside which the part's was kept.
    is_renamed: bool,
    /// Whether the kept forms of the notes, and of the text, still say what the drawing says.
    documentation: bool,
    words: bool,
}

/// The kept forms of the notes and of the text of a part, as far as they are compared with the drawing's. Each is joined once, however many holders share the part.
#[derive(Debug, Default)]
pub(super) struct Texts {
    /// The notes, and whether they are more than one row of plain text can hold.
    documentation: Option<(String, bool)>,
    words: Option<String>,
    /// The name beside which the part's was kept.
    beside: Option<String>,
}

impl Texts {
    pub(super) fn of(part: &Part) -> Texts {
        let beside = part.beside.as_deref().map(|beside| beside.trim().to_owned());
        let Some(details) = &part.details else { return Texts { beside, ..Texts::default() } };
        let of = |wanted: &str| details.elements().filter(|child| child.local() == wanted).collect::<Vec<_>>();
        let notes = of("documentation");
        let words = [of("text"), of("script")].concat();
        // An element whose notes are a detail has none in the drawing.
        let has_notes = matches!(part.of, Of::Element | Of::Process | Of::Collaboration)
            && part.was.as_deref().and_then(element).is_none_or(|element| element.detail_child("documentation").is_none());
        Texts {
            documentation: (has_notes && !notes.is_empty()).then(|| (joined(&notes), is_rich(&notes))),
            words: (!words.is_empty()).then(|| joined(&words)),
            beside,
        }
    }
}

/// The element of the global task that `part` is the details of.
pub(super) fn global_task(part: &Part) -> Option<&str> {
    part.was.as_deref().filter(|was| part.of == Of::Behind && was.starts_with("global"))
}

/// What decides what of a part whose kept texts are `texts` stays where `shown` says it stands.
pub(super) fn facts(texts: &Texts, shown: &Shown<'_>) -> Facts {
    // What the drawing has no notes of can be plain only when the file's are in no row.
    let documentation =
        texts.documentation.as_ref().is_none_or(|(kept, is_rich)| (!is_rich && shown.documentation.is_empty()) || kept == shown.documentation.trim());
    Facts {
        activity: shown.activity,
        is_called: shown.held.is_none_or(|held| shown.called == Some(held)),
        is_renamed: texts.beside.as_deref().is_some_and(|beside| beside != shown.name.trim()),
        documentation,
        words: texts.words.as_ref().zip(shown.words).is_none_or(|(kept, held)| kept == held.trim()),
    }
}

/// `part` as the file takes it where `facts` say it stands, and whether a detail of it was left out that is told. `None` when all of it goes as it is. With `settings` off what other programs
/// have is left out too.
pub(super) fn fit(part: &Part, facts: Facts, settings: bool) -> Option<(Part, bool)> {
    let strip = !settings && (part.details.is_some() || !part.attributes.is_empty() || !part.content.is_empty());
    let Some(details) = &part.details else { return strip.then(|| (part.clone().without_settings(), false)) };
    // An activity of another type of task calls another global task, or none.
    if !facts.is_called && global_task(part).is_some() {
        let less = Part { details: None, was: None, beside: None, ..part.clone() };
        return Some((if strip { less.without_settings() } else { less }, true));
    }
    let mut told = false;
    let mut less = details.clone();
    less.attrs.retain(|(name, _)| {
        let lost = !keeps_attribute(name, part, facts) || name == "textFormat" && !facts.words;
        told |= lost;
        // Where the drawing says another name than the one that the file gave, the writer's own stands, without a word.
        !lost && !(name == "name" && part.of != Of::Multiplicity && facts.is_renamed)
    });
    less.children.retain(|node| {
        let Node::El(child) = node else { return true };
        let lost = !keeps_child(child.local(), part, facts);
        told |= lost;
        !lost
    });
    if less == *details && !strip {
        return None;
    }
    let is_empty = less.attrs.iter().all(|(name, _)| name.starts_with("xmlns")) && less.children.is_empty();
    let mut part = Part { details: (!is_empty).then_some(less), ..part.clone() };
    if strip {
        part = part.without_settings();
    }
    Some((part, told))
}

/// Whether the attribute `name` still means what it did where the part was read.
fn keeps_attribute(name: &str, part: &Part, facts: Facts) -> bool {
    if name == "calledElement" && part.of == Of::Element {
        return facts.is_called;
    }
    let Some(now) = facts.activity.filter(|_| part.of == Of::Element) else { return true };
    let was = part.was.as_deref();
    match name {
        "implementation" | "operationRef" if was.is_some_and(|was| CALLING.contains(&was)) => CALLING.contains(&now),
        "messageRef" if matches!(was, Some("sendTask" | "receiveTask")) => matches!(now, "sendTask" | "receiveTask"),
        "implementation" | "operationRef" | "messageRef" | "scriptFormat" | "method" | "cancelRemainingInstances" => was == Some(now),
        _ => true,
    }
}

fn keeps_child(local: &str, part: &Part, facts: Facts) -> bool {
    match local {
        "rendering" | "completionCondition" if part.of == Of::Element => facts.activity.is_none_or(|now| part.was.as_deref() == Some(now)),
        "documentation" => facts.documentation,
        "text" | "script" => facts.words,
        _ => true,
    }
}

/// Whether notes are more than one row of plain text can hold: several, of a type, or with markup.
fn is_rich(notes: &[&El]) -> bool {
    let is_typed = |el: &El| el.attr("textFormat").is_some_and(|format| !matches!(format.trim(), "" | "text/plain"));
    notes.len() > 1 || notes.iter().any(|el| is_typed(el) || el.elements().next().is_some())
}

/// The text of `elements`, joined by a line end, as far as the drawing holds a text.
fn joined(elements: &[&El]) -> String {
    let mut text = String::new();
    for (at, el) in elements.iter().enumerate() {
        if at > 0 {
            text.push('\n');
        }
        let mut open = vec![el.children.iter()];
        while let Some(children) = open.last_mut() {
            match children.next() {
                Some(Node::Text(more) | Node::CData(more)) => text.push_str(more),
                Some(Node::El(inner)) if inner.name != EXTENSIONS => open.push(inner.children.iter()),
                Some(_) => {}
                None => {
                    open.pop();
                }
            }
        }
    }
    text.chars().take(MAX_TEXT_CHARS).collect::<String>().trim().to_owned()
}
