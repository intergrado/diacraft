//! The bench of the BPMN rules: a page drawn by commands, shape by shape, and what a rule or an expression says of it.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_calc::{Budget, CellError, Evaluation, Expression, Value as Calc};
use diacraft_doc::{Connect, Document, Owner, RuleSet, SheetRef, Validation};
use diacraft_engine::Session;
use diacraft_engine::draw::takes_points_only;
use diacraft_engine::validate::{self, rule_sets::bpmn::bpmn};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, run};

/// The page everything is drawn on, 11 inches wide and 8.5 high.
pub(in crate::validate) const PAGE: u32 = 1;

/// The kinds of flow, as their Shape Data row holds them.
pub(in crate::validate) const SEQUENCE: &str = "Sequence Flow";
pub(in crate::validate) const MESSAGE: &str = "Message Flow";
pub(in crate::validate) const ASSOCIATION: &str = "Association";

/// Where a flow is dropped before its ends are glued: under every shape, so that no container takes it for its own.
const CLEAR: (f64, f64) = (10.2, 0.2);

/// A page with a rule's vectors on it, or an expression's.
pub(in crate::validate) struct Bench {
    session: Session,
    /// The records of the events attached to a task or a collapsed sub-process.
    attached: Vec<Connect>,
}

/// An end of a flow: glued to a shape, or loose at a place in inches.
#[derive(Clone, Copy, Debug)]
pub(in crate::validate) enum End {
    On(u32),
    Loose(f64, f64),
}

/// A pool of one lane.
#[derive(Clone, Copy, Debug)]
pub(in crate::validate) struct Pool {
    pub(in crate::validate) frame: u32,
    pub(in crate::validate) list: u32,
    pub(in crate::validate) lane: u32,
}

/// A vector: a page, and the shapes that a rule raises an issue on there.
pub(in crate::validate) struct Vector {
    /// The rule as the specification numbers it.
    pub(in crate::validate) rule: &'static str,
    /// What the page holds.
    pub(in crate::validate) page: &'static str,
    /// Draws the page, and answers what the issues are on: the shapes, or for a rule about pages the pages. None is a page the rule says nothing of.
    pub(in crate::validate) draw: fn(&mut Bench) -> Vec<u32>,
}

impl Bench {
    pub(in crate::validate) fn new() -> Bench {
        Bench { session: blank_session(), attached: Vec::new() }
    }

    /// The session that the page is drawn in, for the commands that are not about the page.
    pub(in crate::validate) fn session(&mut self) -> &mut Session {
        &mut self.session
    }

    // ---- drawing --------------------------------------------------------------------------------------------------------------------------

    /// Runs `command` on the page.
    pub(in crate::validate) fn run(&mut self, command: &str, mut params: Value) -> Value {
        params["page"] = json!(PAGE);
        run(&mut self.session, command, params)
    }

    /// The master `master` of BPMN Shapes, dropped with its middle at a place in inches. A shape whose middle is in a container joins it.
    pub(in crate::validate) fn shape(&mut self, master: &str, (x, y): (f64, f64)) -> u32 {
        id_of(&self.run("shape.drop", json!({"master": master, "stencil": "bpmn", "x": x, "y": y})))
    }

    /// Gives the Shape Data row `row` a value: the kind of a shape is in its rows.
    pub(in crate::validate) fn set(&mut self, id: u32, row: &str, value: &str) {
        self.run("shapedata.set", json!({"id": id, "row": row, "value": value}));
    }

    /// A start event with no trigger.
    pub(in crate::validate) fn start(&mut self, at: (f64, f64)) -> u32 {
        self.shape("bpmn.start-event", at)
    }

    /// An end event with no result.
    pub(in crate::validate) fn end(&mut self, at: (f64, f64)) -> u32 {
        self.shape("bpmn.end-event", at)
    }

    /// An event of the type `kind` with the trigger or result `trigger`, both as their rows hold them.
    pub(in crate::validate) fn event(&mut self, kind: &str, trigger: &str, at: (f64, f64)) -> u32 {
        let master = match kind {
            "Start" | "Start (Non-Interrupting)" => "bpmn.start-event",
            "End" => "bpmn.end-event",
            _ => "bpmn.intermediate-event",
        };
        let id = self.shape(master, at);
        self.set(id, "BpmnEventType", kind);
        if trigger != "None" {
            self.set(id, "BpmnTriggerOrResult", trigger);
        }
        id
    }

    /// A task with no task type.
    pub(in crate::validate) fn task(&mut self, at: (f64, f64)) -> u32 {
        self.shape("bpmn.task", at)
    }

    /// A collapsed sub-process.
    pub(in crate::validate) fn collapsed(&mut self, at: (f64, f64)) -> u32 {
        self.shape("bpmn.sub-process", at)
    }

    /// An exclusive data gateway that does not show its X.
    pub(in crate::validate) fn gateway(&mut self, at: (f64, f64)) -> u32 {
        self.shape("bpmn.gateway", at)
    }

    /// An expanded sub-process of a width and a height, a member of the container `inside` where one is given.
    pub(in crate::validate) fn sub_process(&mut self, at: (f64, f64), (width, height): (f64, f64), inside: Option<u32>) -> u32 {
        let id = self.shape("bpmn.expanded-sub-process", at);
        self.run("shape.size", json!({"ids": [id], "width": width, "height": height}));
        if let Some(container) = inside {
            self.run("container.add_member", json!({"ids": [id], "container": container}));
        }
        id
    }

    /// A pool of one lane, 7.27 inches wide and 1.25 high, its middle at a place in inches.
    pub(in crate::validate) fn pool(&mut self, at: (f64, f64)) -> Pool {
        let frame = self.shape("bpmn.pool", at);
        let info = self.run("swimlane.info", json!({}));
        let made = info["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == frame).unwrap();
        let id = |value: &Value| u32::try_from(value.as_u64().unwrap()).unwrap();
        Pool { frame, list: id(&made["lane_list"]), lane: id(&made["lanes"][0]["id"]) }
    }

    /// A flow of the kind `kind` from one end to the other. **It is drawn as an association and then given its kind**: an association may join any two shapes, so the page can hold a flow that
    /// the tools would not draw.
    pub(in crate::validate) fn flow(&mut self, kind: &str, from: impl Into<End>, to: impl Into<End>) -> u32 {
        let id = self.shape("bpmn.association", CLEAR);
        for (end, at) in [("begin", from.into()), ("end", to.into())] {
            let target = match at {
                // A container takes glue at a point of its edge only.
                End::On(shape) if takes_points_only(doc(&self.session), PAGE, shape) => json!({"id": shape, "point": 0}),
                End::On(shape) => json!({"id": shape}),
                End::Loose(x, y) => json!({"x": x, "y": y}),
            };
            self.run("connector.reconnect", json!({"id": id, "end": end, "target": target}));
        }
        self.set(id, "BpmnConnectingObjectType", kind);
        id
    }

    /// Puts `event` on the edge `edge` of the expanded sub-process `container`.
    pub(in crate::validate) fn on_edge(&mut self, event: u32, container: u32, edge: &str) {
        self.run("container.attach_edge", json!({"id": event, "container": container, "edge": edge}));
    }

    /// Attaches `event` to `activity` as a file holds it: the event's text handle glued to a connection point of the activity. A command makes this record for no
    /// expanded sub-process, so it goes into the copy of the drawing that is checked.
    pub(in crate::validate) fn attach(&mut self, event: u32, activity: u32) {
        self.attached.push(Connect {
            from_sheet: event,
            from_cell: Some("Controls.Row_1".into()),
            from_part: Some(100),
            to_sheet: activity,
            to_cell: Some("Connections.X11".into()),
            to_part: Some(110),
            ..Connect::default()
        });
    }

    // ---- asking ---------------------------------------------------------------------------------------------------------------------------

    /// The drawing, with the events that are attached.
    pub(in crate::validate) fn drawing(&self) -> Document {
        let mut drawing = doc(&self.session).clone();
        let at = drawing.pages.iter().position(|page| page.id == PAGE).unwrap();
        let records = &mut Arc::make_mut(drawing.pages.get_mut(at).unwrap()).connects;
        self.attached.iter().for_each(|record| records.push(record.clone()));
        drawing
    }

    /// The top-level shapes of the page, in its order.
    pub(in crate::validate) fn shapes(&self) -> Vec<u32> {
        doc(&self.session).page(PAGE).unwrap().shapes.iter().map(|shape| shape.id).collect()
    }

    /// [`raised_on`] of the drawing.
    pub(in crate::validate) fn raises(&self, rule: &str) -> Vec<u32> {
        raised_on(self.drawing(), rule)
    }

    /// `expression` worked out on a sheet of the drawing.
    fn value(&self, sheet: impl Fn(&Document) -> SheetRef, expression: &str) -> (Document, Calc) {
        let drawing = self.drawing();
        let value = Evaluation::new(&drawing, Budget::default()).evaluate(&sheet(&drawing), &Expression::parse(expression));
        (drawing, value)
    }

    fn on_shape(&self, id: u32, expression: &str) -> (Document, Calc) {
        self.value(|drawing| SheetRef::Shape(drawing.find_shape(Owner::Page(PAGE), id).unwrap()), expression)
    }

    /// What `condition` says of the shape `id`, or `None` where it cannot be worked out.
    pub(in crate::validate) fn answers(&self, id: u32, condition: &str) -> Option<bool> {
        said(&self.on_shape(id, condition).1)
    }

    /// Whether `condition` is true of the shape `id`. One that names a Shape Data row the shape lacks is not, and any other must be able to say.
    pub(in crate::validate) fn is(&self, id: u32, condition: &str) -> bool {
        let value = self.on_shape(id, condition).1;
        said(&value).unwrap_or_else(|| if value == Calc::Error(CellError::Ref) { false } else { panic!("{condition} is {value:?} on shape {id}") })
    }

    pub(in crate::validate) fn number(&self, id: u32, expression: &str) -> f64 {
        let (_, value) = self.on_shape(id, expression);
        let Calc::Number(q) = value else { panic!("{expression} is {value:?} on shape {id}") };
        q.stored
    }

    /// The shapes that `set` finds from the shape `id`, in ascending order.
    pub(in crate::validate) fn found(&self, id: u32, set: &str) -> Vec<u32> {
        ids_in(self.on_shape(id, set), set)
    }

    /// The shapes that `set` finds from the page, in ascending order.
    pub(in crate::validate) fn found_on_page(&self, set: &str) -> Vec<u32> {
        ids_in(self.value(|_| SheetRef::Page(PAGE), set), set)
    }
}

impl From<u32> for End {
    fn from(shape: u32) -> End {
        End::On(shape)
    }
}

impl From<(f64, f64)> for End {
    fn from((x, y): (f64, f64)) -> End {
        End::Loose(x, y)
    }
}

/// What the value of a condition says.
fn said(value: &Calc) -> Option<bool> {
    match value {
        Calc::Bool(yes) => Some(*yes),
        Calc::Number(q) => Some(q.stored != 0.0),
        _ => None,
    }
}

/// The `ID`s of the shapes a set of the drawing holds, in ascending order.
fn ids_in((drawing, value): (Document, Calc), set: &str) -> Vec<u32> {
    let Calc::Set(found) = value else { panic!("{set} is no set: {value:?}") };
    let id = |sheet: &SheetRef| if let SheetRef::Shape(at) = sheet { drawing.shape(at).unwrap().id } else { panic!("{set} holds {sheet:?}") };
    let mut ids: Vec<u32> = found.iter().map(id).collect();
    ids.sort_unstable();
    ids
}

/// What the issues of the rule `rule` (such) are on in the drawing, in ascending order: shapes, or the page for a rule about pages.
pub(in crate::validate) fn raised_on(mut drawing: Document, rule: &str) -> Vec<u32> {
    let place: u32 = rule.strip_prefix("BR-").and_then(|place| place.parse().ok()).unwrap_or_else(|| panic!("{rule} is no rule"));
    let mut set = RuleSet { id: 1, ..bpmn() };
    set.rules.retain(|held| held.id == place);
    assert_eq!(set.rules.len(), 1, "the set holds {rule}");
    drawing.validation = Arc::new(Validation { rule_sets: vec![Arc::new(set)], ..Validation::default() });
    let checked = validate::run(&drawing, None);
    assert_eq!((checked.rules_run, checked.cut, checked.notes), (1, None, Vec::<String>::new()), "{rule} is run to its end");
    let mut on: Vec<u32> = checked.validation.issues.iter().map(|issue| issue.shape.or(issue.page).unwrap()).collect();
    on.sort_unstable();
    on
}

/// Draws each vector and holds its rule to it. Each rule must have a page that raises it and one that does not.
pub(in crate::validate) fn hold(vectors: &[Vector]) {
    hold_by(vectors, Bench::raises);
}

/// [`hold`] for rules that `raises` runs.
pub(in crate::validate) fn hold_by(vectors: &[Vector], raises: fn(&Bench, &str) -> Vec<u32>) {
    let mut wrong: Vec<String> = Vec::new();
    let mut seen: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for vector in vectors {
        let mut bench = Bench::new();
        let mut want = (vector.draw)(&mut bench);
        want.sort_unstable();
        let got = raises(&bench, vector.rule);
        if got != want {
            wrong.push(format!("{}, {}: raised on {got:?} and not on {want:?}", vector.rule, vector.page));
        }
        let (raised, silent) = seen.entry(vector.rule).or_default();
        *(if want.is_empty() { silent } else { raised }) = true;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let half: Vec<&str> = seen.iter().filter(|(_, both)| **both != (true, true)).map(|(rule, _)| *rule).collect();
    assert!(half.is_empty(), "rules with no page that raises them, or none that does not: {half:?}");
}
