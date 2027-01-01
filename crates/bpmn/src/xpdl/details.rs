//! What a package says that a drawing has no place for: each kind of detail once, each extended attribute by its name, and each element no rule reads.

use super::part::Part;
use crate::notes::{Notes, class, xpdl_class};

/// The kinds of detail, in the order and with the words of the table.
const DETAILS: [(Detail, &str); 14] = [
    (Detail::Performers, "performers"),
    (Detail::Participants, "participants"),
    (Detail::Applications, "applications"),
    (Detail::Fields, "data fields"),
    (Detail::Parameters, "parameters"),
    (Detail::Types, "data types"),
    (Detail::Assignments, "assignments"),
    (Detail::Rules, "input and output rules"),
    (Detail::Execution, "execution settings"),
    (Detail::Simulation, "simulation figures"),
    (Detail::WebServices, "web service links"),
    (Detail::Transactions, "transactions"),
    (Detail::Icons, "icons"),
    (Detail::Looks, "colors and line styles"),
];

/// The attributes of a shape's or a connector's graphics that say how it looks.
const LOOKS: [&str; 4] = ["BorderColor", "FillColor", "Style", "Shape"];

/// A kind of detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Detail {
    Performers,
    Participants,
    Applications,
    Fields,
    Parameters,
    Types,
    Assignments,
    Rules,
    Execution,
    Simulation,
    WebServices,
    Transactions,
    Icons,
    Looks,
}

/// What becomes of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// The reader takes it, and what is in it is looked at in its turn.
    Read,
    /// The reader takes it with all that is in it, or the specification passes over it.
    Whole,
    /// It is told by its kind.
    Told(Detail),
    /// It names another file.
    Import,
    /// No rule reads it.
    Unknown,
}

/// What was met so far.
struct Tally<'n> {
    notes: &'n mut Notes,
    details: Vec<Detail>,
}

impl Tally<'_> {
    /// Looks at what is in `part`. The tree is no deeper than the XML reader's limit.
    fn walk(&mut self, part: &Part<'_>) {
        for inner in &part.parts {
            let fate = fate(part.name(), inner.name());
            match fate {
                Fate::Read | Fate::Whole => {}
                Fate::Told(_) if inner.is_empty() => {}
                Fate::Told(detail) => self.tell(detail),
                // Where the other file is may be a secret, as an address with a password in it is.
                Fate::Import => self.notes.add(class::IMPORT_IGNORED, ""),
                Fate::Unknown => self.notes.add(class::ELEMENT_UNSUPPORTED, inner.name()),
            }
            if fate == Fate::Read {
                self.attributes(inner);
                self.walk(inner);
            } else {
                self.extended(inner);
            }
        }
    }

    /// Looks at what the attributes of `part` say that is a detail.
    fn attributes(&mut self, part: &Part<'_>) {
        match part.name() {
            "Activity" => {
                let is_transaction = part.flag("IsATransaction", false) || part.part("Transaction").is_some();
                if is_transaction && part.part("BlockActivity").is_none() {
                    self.tell(Detail::Transactions);
                }
                if part.word("StartMode").is_some() || part.word("FinishMode").is_some() {
                    self.tell(Detail::Execution);
                }
            }
            "NodeGraphicsInfo" | "ConnectorGraphicsInfo" if LOOKS.iter().any(|name| part.word(name).is_some()) => self.tell(Detail::Looks),
            _ => {}
        }
    }

    /// Counts the extended attributes in `part`, however deep, each by its name.
    fn extended(&mut self, part: &Part<'_>) {
        if part.name() == "ExtendedAttribute" {
            return self.notes.add(xpdl_class::EXTENDED_LEFT_OUT, part.word("Name").unwrap_or_default());
        }
        part.parts.iter().for_each(|inner| self.extended(inner));
    }

    fn tell(&mut self, detail: Detail) {
        if !self.details.contains(&detail) {
            self.details.push(detail);
        }
    }
}

/// Counts in `notes` what `package` holds that is left out.
pub(super) fn tell(package: &Part<'_>, notes: &mut Notes) {
    let mut tally = Tally { notes, details: Vec::new() };
    tally.walk(package);
    let details = tally.details;
    for (_, word) in DETAILS.iter().filter(|(detail, _)| details.contains(detail)) {
        notes.add(xpdl_class::DETAILS_LEFT_OUT, word);
    }
}

/// What becomes of the element `name` in an element `holder`.
fn fate(holder: &str, name: &str) -> Fate {
    if let Some(fate) = fate_of_detail(holder, name) {
        return fate;
    }
    match (holder, name) {
        ("Package", "PackageHeader" | "ConformanceClass" | "Script")
        | ("Package" | "WorkflowProcess", "RedefinableHeader")
        | ("WorkflowProcess", "ProcessHeader")
        | ("Pages", "Page")
        | ("Activity", "Loop" | "Transaction" | "DataInputOutputs")
        | ("Group", "Category")
        | ("Route", "IncomingCondition" | "OutgoingCondition")
        | ("Split", "TransitionRefs")
        | ("Object", "Categories")
        | ("Event", "StartEvent" | "IntermediateEvent" | "EndEvent")
        | ("TaskScript", "Script")
        | ("Transition", "Condition")
        | ("NodeGraphicsInfo" | "ConnectorGraphicsInfo", "Coordinates")
        | (_, "Message" | "MessageIn" | "MessageOut" | "EndPoint")
        | (_, "Description" | "Documentation" | "ExtendedAttributes" | "ExtendedAttribute" | "Extensions")
        | (_, "Status" | "ProcessType" | "AccessLevel" | "Execution" | "Quantity") => Fate::Whole,
        ("ExternalPackages", "ExternalPackage") => Fate::Import,
        ("Package", "Pages" | "Pools" | "MessageFlows" | "WorkflowProcesses" | "GlobalActivities" | "DataStores" | "ExternalPackages")
        | ("Package" | "WorkflowProcess" | "ActivitySet", "Artifacts" | "Associations")
        | ("WorkflowProcess", "ActivitySets")
        | ("WorkflowProcess" | "ActivitySet", "Activities" | "Transitions" | "DataObjects" | "DataStoreReferences")
        | ("WorkflowProcess" | "ActivitySet", "DataInputOutputs" | "DataAssociations")
        | ("Pools", "Pool")
        | ("Pool", "Lanes")
        | ("Lanes", "Lane")
        | ("Lane", "NestedLane")
        | ("MessageFlows", "MessageFlow")
        | ("Associations", "Association")
        | ("Artifacts", "Artifact")
        | ("Artifact", "DataObject" | "Group")
        | ("WorkflowProcesses", "WorkflowProcess")
        | ("GlobalActivities", "GlobalActivity")
        | ("DataStores", "DataStore")
        | ("ActivitySets", "ActivitySet")
        | ("Activities", "Activity")
        | ("Transitions", "Transition")
        | ("DataObjects", "DataObject")
        | ("DataStoreReferences", "DataStoreReference")
        | ("DataInputOutputs", "DataInput" | "DataOutput")
        | ("DataAssociations", "DataAssociation")
        | ("Activity", "Route" | "Implementation" | "BlockActivity" | "Event" | "TransitionRestrictions")
        | ("TransitionRestrictions", "TransitionRestriction")
        | ("TransitionRestriction", "Split" | "Join")
        | ("Implementation", "No" | "Task" | "Tool" | "SubFlow" | "GlobalActivityReference" | "Reference")
        | ("GlobalActivity", "Task" | "Implementation")
        | ("Task", "TaskService" | "TaskSend" | "TaskReceive" | "TaskUser" | "TaskManual" | "TaskScript" | "TaskBusinessRule")
        | ("Task", "TaskReference" | "TaskApplication")
        | (_, "Object")
        | (_, "NodeGraphicsInfos" | "ConnectorGraphicsInfos")
        | ("NodeGraphicsInfos", "NodeGraphicsInfo")
        | ("ConnectorGraphicsInfos", "ConnectorGraphicsInfo") => Fate::Read,
        _ => Fate::Unknown,
    }
}

/// What becomes of the element `name` in an element `holder` when it is a technical detail or a list of such details.
fn fate_of_detail(holder: &str, name: &str) -> Option<Fate> {
    let is_data = matches!(holder, "DataObject" | "DataInput" | "DataOutput");
    Some(match name {
        "DataFields" | "DataField" | "FormalParameters" | "FormalParameter" if is_data => Fate::Whole,
        "Performers" | "Participants" | "Applications" | "DataFields" | "FormalParameters" | "ActualParameters" | "DataMappings" => Fate::Read,
        "TypeDeclarations" | "Assignments" | "InputSets" | "OutputSets" | "PartnerLinkTypes" | "PartnerLinks" => Fate::Read,
        "Performer" => Fate::Told(Detail::Performers),
        "Participant" => Fate::Told(Detail::Participants),
        "Application" => Fate::Told(Detail::Applications),
        "DataField" => Fate::Told(Detail::Fields),
        "FormalParameter" | "ActualParameter" | "DataMapping" => Fate::Told(Detail::Parameters),
        "TypeDeclaration" => Fate::Told(Detail::Types),
        "Assignment" => Fate::Told(Detail::Assignments),
        "InputSet" | "OutputSet" | "IORules" => Fate::Told(Detail::Rules),
        "Deadline" | "Limit" | "Priority" | "StartMode" | "FinishMode" => Fate::Told(Detail::Execution),
        "SimulationInformation" | "TimeEstimation" => Fate::Told(Detail::Simulation),
        "PartnerLinkType" | "PartnerLink" | "WebServiceOperation" | "WebServiceFaultCatch" => Fate::Told(Detail::WebServices),
        "Icon" => Fate::Told(Detail::Icons),
        _ => return None,
    })
}
