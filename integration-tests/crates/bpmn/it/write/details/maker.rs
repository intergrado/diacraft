//! Details made from the table of the schema and its types, with a seeded stream: everything that an element may have beside what the drawing says of it.
//!
//! The tests of the engine include this file (`integration-tests/crates/engine/it/io/formats/bpmnfile/details_round/composed.rs`), so it uses nothing of the tests round it.

use diacraft_bpmn::model::{NamedRoot, Of, Part, Root, RootRef, Settings};
use diacraft_bpmn::schema::{Child as Spot, Content, Element, Form, Holds, Is, Kind, element};
use diacraft_container::xml::{El, Node as Child, parse};
use diacraft_testkit_base::rng::SplitMix;

const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";
const TYPES: &str = "urn:example:types";
const ACME: &str = "urn:example:acme";

/// The kinds of the root elements that [`Maker::roots`] makes, one of each.
const ROOTS: [&str; 14] = [
    "itemDefinition",
    "message",
    "error",
    "signal",
    "escalation",
    "endPoint",
    "interface",
    "correlationProperty",
    "timerEventDefinition",
    "linkEventDefinition",
    "conditionalEventDefinition",
    "compensateEventDefinition",
    "partnerEntity",
    "partnerRole",
];

/// What the process of the file holds for others to name, beside what is made.
pub const OF_PROCESS: [&str; 2] = [
    r#"<bpmn:ioSpecification id="Io"><bpmn:dataInput id="In"/><bpmn:inputSet id="InSet"><bpmn:dataInputRefs>In</bpmn:dataInputRefs><bpmn:outputSetRefs>OutSet</bpmn:outputSetRefs></bpmn:inputSet><bpmn:outputSet id="OutSet"/></bpmn:ioSpecification>"#,
    r#"<bpmn:property id="Prop" name="total"/>"#,
];

/// A maker of details.
pub struct Maker {
    pub rng: SplitMix,
    pub targets: Targets,
    /// How many ids were made.
    ids: usize,
}

/// The ids of a file that a reference of each kind may lead to.
pub type Targets = Vec<(Kind, Vec<&'static str>)>;

impl Maker {
    /// A maker for the file of `whole`.
    pub fn new(seed: u64) -> Maker {
        Maker::of(seed, of_whole())
    }

    /// A maker for a file that has `targets` and the root elements of [`Maker::roots`].
    pub fn of(seed: u64, mut targets: Targets) -> Maker {
        targets.extend(of_roots());
        Maker { rng: SplitMix(seed), targets, ids: 0 }
    }

    pub fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.rng.below(of.len())]
    }

    pub fn chance(&mut self, of: usize) -> bool {
        self.rng.below(of) == 0
    }

    fn id(&mut self) -> String {
        self.ids += 1;
        format!("Made{}", self.ids)
    }

    /// A value of the form `form`. `None` for a reference to what the file has none of.
    fn value(&mut self, form: Form) -> Option<String> {
        Some(match form {
            Form::Text => self.one(&["s3cret", "a & b", "<1>", "", " two  words "]).to_owned(),
            Form::Address => self.one(&["http://example.invalid/s3cret?a=1&b=2", "##WebService", "urn:x"]).to_owned(),
            Form::Yes => self.one(&["true", "false", "1", "0"]).to_owned(),
            Form::Whole => self.one(&["0", "3", "123456789012345678901234567890"]).to_owned(),
            Form::Int => self.one(&["0", "7"]).to_owned(),
            Form::Word(words) => self.one(words).to_owned(),
            Form::Id => self.id(),
            Form::Bare(kind) | Form::Closed(kind) => self.target(kind)?.to_owned(),
            Form::Open(_) => self.one(&["ty:Flag", "Elsewhere", "Root_itemDefinition"]).to_owned(),
        })
    }

    /// The id of an element that such a reference may lead to. `None` when the file has none.
    fn target(&mut self, kind: Kind) -> Option<&'static str> {
        let (_, ids) = self.targets.iter().find(|(of, _)| *of == kind)?;
        match ids.as_slice() {
            [] => None,
            [one] => Some(one),
            _ => {
                let ids = ids.clone();
                Some(self.one(&ids))
            }
        }
    }

    /// An element called `name`, one of those that may stand at `spot`. `None` when it has to name what the file has none of.
    fn element(&mut self, name: &str, spot: &Spot, depth: usize) -> Option<El> {
        let mut made = El { name: format!("bpmn:{name}"), ..El::default() };
        let Some(mut kind) = spot.element(name) else {
            let Holds::Value(form) = spot.holds else { panic!("{name} is neither an element nor a value") };
            made.children.push(Child::Text(self.value(form)?));
            return Some(made);
        };
        // An element that is only said to be one says of which type it is.
        let typed = match kind.name {
            "expression" if self.chance(2) => Some(("bpmn:tFormalExpression", "formalExpression")),
            "baseElement" => Some(("bpmn:tProperty", "property")),
            _ => None,
        };
        if let Some((said, name)) = typed {
            made.attrs.push(("xsi:type".to_owned(), said.to_owned()));
            kind = element(name).unwrap();
        }
        for attribute in kind.attributes() {
            if attribute.is_required || self.chance(2) {
                match self.value(attribute.form) {
                    Some(value) => made.attrs.push((attribute.name.to_owned(), value)),
                    None if attribute.is_required => return None,
                    None => {}
                }
            }
        }
        match kind.content {
            Content::Texts | Content::Words => {
                let text = self.one(&["s3cret", "x > 1 && y", " total\n", "ty:Flag"]);
                made.children.push(Child::Text(text.to_owned()));
            }
            Content::Settings => made.children.push(Child::El(parse(format!("<acme:x xmlns:acme=\"{ACME}\" k=\"s3cret\"/>").as_bytes()).unwrap())),
            Content::Nothing => {}
        }
        for child in kind.children().filter(|child| child.is != Is::Left) {
            let names: Vec<&str> = child.names.to_vec();
            made.children.extend(self.children(&names, child, depth + 1)?.into_iter().map(Child::El));
        }
        belong_together(&mut made.children);
        Some(made)
    }

    /// As many elements as may stand at `spot`, each called one of `names`: at least one when the schema asks for it, and few in the depth.
    fn children(&mut self, names: &[&str], spot: &Spot, depth: usize) -> Option<Vec<El>> {
        if !spot.is_required && (depth > 3 || !self.chance(if depth == 0 { 2 } else { 4 })) {
            return Some(Vec::new());
        }
        let count = if spot.is_many { 1 + self.rng.below(2) } else { 1 };
        let made: Vec<El> = (0..count).filter_map(|_| self.one_of(names, spot, depth)).collect();
        (!made.is_empty() || !spot.is_required).then_some(made)
    }

    fn one_of(&mut self, names: &[&str], spot: &Spot, depth: usize) -> Option<El> {
        let name = self.one(names);
        self.element(name, spot, depth)
    }

    /// The details of an element that stands in the file as `plain`, without any. Each child carries the declarations that it needs.
    pub fn details(&mut self, plain: &El, may_have_id: bool) -> El {
        let kind = element(plain.local()).unwrap();
        let mut made = El { name: "details".to_owned(), ..El::default() };
        if may_have_id && self.chance(2) {
            made.attrs.push(("id".to_owned(), self.id()));
        }
        for attribute in kind.attributes().filter(|attribute| is_kept(plain, kind, attribute.name)) {
            let is_said = plain.attr(attribute.name).is_some();
            if attribute.name == "gatewayDirection" {
                made.attrs.extend(self.direction(plain));
            } else if is_said || self.chance(2) {
                made.attrs.extend(self.value(attribute.form).map(|value| (attribute.name.to_owned(), value)));
            }
        }
        if plain.is("conditionExpression") && plain.attr("language").is_none() && made.attr("evaluatesToTypeRef").is_none() && self.chance(2) {
            made.attrs.push(("xsi:type".to_owned(), "bpmn:tExpression".to_owned()));
        }
        for spot in kind.children() {
            let names: Vec<&str> = spot.names.iter().copied().filter(|name| is_kept_child(plain, kind, name)).collect();
            if !names.is_empty() {
                made.children.extend(self.children(&names, spot, 0).unwrap_or_default().into_iter().map(Child::El));
            }
        }
        belong_together(&mut made.children);
        declare(&mut made);
        made
    }

    /// A direction that the flows of the gateway `plain` allow, when there is one.
    fn direction(&mut self, plain: &El) -> Option<(String, String)> {
        let count = |name: &str| plain.elements().filter(|child| child.is(name)).count();
        let (joins, splits) = (count("incoming") > 1, count("outgoing") > 1);
        let word = match (joins, splits) {
            (true, true) => "Mixed",
            (true, false) => "Converging",
            (false, true) => "Diverging",
            (false, false) => self.one(&["Converging", "Diverging"]),
        };
        Some(("gatewayDirection".to_owned(), word.to_owned()))
    }

    /// The root elements of the file, one of each kind, and what names them: an operation too, which stands in its interface.
    pub fn roots(&mut self) -> Vec<Root> {
        let definitions = element("definitions").unwrap();
        let mut made = Vec::new();
        for kind in ROOTS {
            let (_, spot) = definitions.child(kind).unwrap();
            let mut el = (0..50).find_map(|_| self.element(kind, spot, 0)).unwrap();
            el.set_attr("id", &format!("Root_{kind}"));
            if let Some(Child::El(operation)) = el.children.iter_mut().find(|child| matches!(child, Child::El(el) if el.is("operation"))) {
                operation.set_attr("id", "Operation");
            }
            made.push(Root { id: "".into(), settings: Settings { parts: vec![Part::new(Of::Root)], ..Settings::default() }, is_of_document: true });
            put_root(made.last_mut().unwrap(), el);
        }
        name_all(&mut made);
        made
    }
}

/// What the file of `whole` has beside its root elements.
fn of_whole() -> Targets {
    vec![
        (Kind::Activity, vec!["K20", "K21", "K28"]),
        (Kind::Any, vec!["Prop", "In"]),
        (Kind::Collaboration, vec!["Talk"]),
        (Kind::CorrelationKey, vec!["Key"]),
        (Kind::Data, vec!["Prop", "In", "K72"]),
        (Kind::InputSet, vec!["InSet"]),
        (Kind::MessageFlow, vec!["K40"]),
        (Kind::OutputSet, vec!["OutSet"]),
        (Kind::Participant, vec!["K2", "K3"]),
        (Kind::Process, vec!["Shop"]),
        (Kind::Resource, vec!["Clerk"]),
        (Kind::ResourceParameter, vec!["Param"]),
    ]
}

/// What the root elements of [`Maker::roots`] are to a reference.
fn of_roots() -> Targets {
    vec![
        (Kind::CorrelationProperty, vec!["Root_correlationProperty"]),
        (Kind::EndPoint, vec!["Root_endPoint"]),
        (Kind::Error, vec!["Root_error"]),
        (Kind::Escalation, vec!["Root_escalation"]),
        (Kind::EventDefinition, vec!["Root_timerEventDefinition", "Root_linkEventDefinition", "Root_conditionalEventDefinition"]),
        (Kind::Interface, vec!["Root_interface"]),
        (Kind::Item, vec!["Root_itemDefinition"]),
        (Kind::LinkDefinition, vec!["Root_linkEventDefinition"]),
        (Kind::Message, vec!["Root_message"]),
        (Kind::Operation, vec!["Operation"]),
        (Kind::Signal, vec!["Root_signal"]),
    ]
}

/// Lets `el` be the element of `root`.
pub fn put_root(root: &mut Root, el: El) {
    let mut held = El { name: "details".to_owned(), children: vec![Child::El(el)], ..El::default() };
    declare(&mut held);
    root.settings.parts[0].details = Some(held);
}

/// The names of all of `roots`, as each entry of the file has them.
pub fn names_of(roots: &[Root]) -> Vec<NamedRoot> {
    let mut names = Vec::new();
    for (place, root) in roots.iter().enumerate() {
        let Some(el) = root.settings.parts[0].details.as_ref().and_then(|details| details.elements().next()) else { continue };
        let own = [el].into_iter().chain(el.elements().filter(|child| child.is("operation")));
        names.extend(own.filter_map(|el| el.attr("id")).map(|id| NamedRoot { id: id.into(), root: RootRef::Place(place) }));
    }
    names
}

/// Lets each of `roots` name all of them.
pub fn name_all(roots: &mut [Root]) {
    let names = names_of(roots);
    roots.iter_mut().for_each(|root| root.settings.names.clone_from(&names));
}

/// A role has a resource with what is asked of it, or an expression in place of both.
fn belong_together(children: &mut Vec<Child>) {
    let has_resource = children.iter().any(|child| matches!(child, Child::El(el) if el.is("resourceRef")));
    children.retain(|child| match child {
        Child::El(el) if el.is("resourceParameterBinding") => has_resource,
        Child::El(el) if el.is("resourceAssignmentExpression") => !has_resource,
        _ => true,
    });
}

/// Whether the attribute `name` of an element of the kind `kind`, which stands in the file as `plain` without any detail, is a detail that is written: the drawing does not say it, or the file
/// says it better.
pub fn is_kept(plain: &El, kind: &Element, name: &str) -> bool {
    kind.detail(name).is_some() && (plain.attr(name).is_none() || ["isExecutable", "maximum", "name"].contains(&name))
}

/// [`is_kept`], for a child called `name`.
pub fn is_kept_child(plain: &El, kind: &Element, name: &str) -> bool {
    let is_of_file = plain.is("definitions") && !["extension", "import", "relationship"].contains(&name);
    let is_there = plain.elements().any(|child| child.is(name)) && name != "condition";
    kind.detail_child(name).is_some() && !is_of_file && !is_there
}

/// Lets `details` declare what its attributes need, and each child of it what that needs, in the order in which the reader says it.
pub fn declare(details: &mut El) {
    let spaces = [("bpmn", MODEL), ("xsi", INSTANCE), ("ty", TYPES), ("acme", ACME)];
    let own: Vec<(String, String)> = spaces.iter().filter(|(prefix, _)| has_attribute(details, prefix)).map(declaration).collect();
    details.attrs.splice(0..0, own);
    for child in &mut details.children {
        let Child::El(child) = child else { continue };
        let is_missing = |prefix: &str| child.attr(&format!("xmlns:{prefix}")).is_none();
        let needs: Vec<(String, String)> =
            spaces.iter().filter(|(prefix, _)| is_missing(prefix) && mentions(child, prefix)).map(declaration).collect();
        child.attrs.splice(0..0, needs);
    }
}

fn declaration((prefix, uri): &(&str, &str)) -> (String, String) {
    (format!("xmlns:{prefix}"), (*uri).to_owned())
}

fn has_attribute(el: &El, prefix: &str) -> bool {
    let start = format!("{prefix}:");
    el.attrs.iter().filter(|(name, _)| !name.starts_with("xmlns:")).any(|(name, value)| name.starts_with(&start) || value.starts_with(&start))
}

/// Whether a name, a value or a text in `el` has the prefix `prefix`.
fn mentions(el: &El, prefix: &str) -> bool {
    let start = format!("{prefix}:");
    el.name.starts_with(&start)
        || has_attribute(el, prefix)
        || el.children.iter().any(|child| match child {
            Child::El(child) => mentions(child, prefix),
            Child::Text(text) => text.starts_with(&start),
            _ => false,
        })
}
