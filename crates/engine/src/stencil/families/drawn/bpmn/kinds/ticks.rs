//! The ticks of the BPMN menus: the `Checked` cell of each menu row that says a kind is a formula of the Shape Data row that holds the kind.
//!
//! So the tick is right whichever way the row got its value, a menu item, the Shape Data window or an import, and another program that reads the ticks of a file finds the kinds. A formula asks
//! for the row's word, not for its place in the row's list: an event set to another type may hold a trigger that its own general list has not (a Start Event set to End, with Terminate).

/// `STRSAME(Prop.<row>,"<word>")`: the Shape Data row holds the word.
macro_rules! says {
    ($row:literal, $word:literal) => {
        concat!("STRSAME(Prop.", $row, ",\"", $word, "\")")
    };
}

/// The activity is a task, and of this type. A sub-process has no task type, whatever its row holds.
macro_rules! task {
    ($word:literal) => {
        concat!("AND(", says!("BpmnActivityType", "Task"), ",", says!("BpmnTaskType", $word), ")")
    };
}

/// The gateway is an exclusive one that decides by data or by events, with what else is asked of it.
macro_rules! exclusive {
    ($by:literal $(, $more:literal)*) => {
        concat!("AND(", says!("BpmnGatewayType", "Exclusive"), ",", says!("BpmnExclusiveType", $by), $(",", $more,)* ")")
    };
}

/// The ticks of an activity's menu, with the one of its Collapsed Sub-Process item.
macro_rules! activity {
    ($collapsed:expr) => {
        &[
            ("NoLoop", says!("BpmnLoopType", "None")),
            ("StandardLoop", says!("BpmnLoopType", "Standard")),
            ("ParallelLoop", says!("BpmnLoopType", "Parallel MultiInstance")),
            ("SequentialLoop", says!("BpmnLoopType", "Sequential MultiInstance")),
            ("NoTaskType", task!("None")),
            ("Service", task!("Service")),
            ("Receive", task!("Receive")),
            ("Send", task!("Send")),
            ("User", task!("User")),
            ("Script", task!("Script")),
            ("InstantiatingReceive", task!("Instantiating Receive")),
            ("Manual", task!("Manual")),
            ("BusinessRule", task!("Business Rule")),
            ("AdHoc", "Prop.BpmnAdHoc"),
            ("Compensation", "Prop.BpmnIsForCompensation"),
            ("Transaction", "Prop.BpmnIsATransaction"),
            ("Collapsed", "Prop.BpmnIsCollapsed"),
            ("Task", says!("BpmnActivityType", "Task")),
            ("CollapsedSubProcess", $collapsed),
            ("BoundaryDefault", says!("BpmnBoundaryType", "Default")),
            ("BoundaryEvent", says!("BpmnBoundaryType", "Event")),
            ("BoundaryCall", says!("BpmnBoundaryType", "Call")),
        ]
    };
}

/// The Task, the Sub-Process and the Call Activity.
pub(in super::super) const ACTIVITY: &[(&str, &str)] = activity!(says!("BpmnActivityType", "Sub-Process"));
/// The Expanded Sub-Process, which is a sub-process and not a collapsed one.
pub(in super::super) const EXPANDED: &[(&str, &str)] = activity!(concat!("AND(", says!("BpmnActivityType", "Sub-Process"), ",Prop.BpmnIsCollapsed)"));

pub(in super::super) const GATEWAY: &[(&str, &str)] = &[
    ("ExclusiveData", exclusive!("Data", "NOT(Prop.BpmnMarkerVisible)")),
    ("ExclusiveDataWithMarker", exclusive!("Data", "Prop.BpmnMarkerVisible")),
    ("ExclusiveEvent", exclusive!("Event")),
    ("Inclusive", says!("BpmnGatewayType", "Inclusive")),
    ("Parallel", says!("BpmnGatewayType", "Parallel")),
    ("Complex", says!("BpmnGatewayType", "Complex")),
    ("ExclusiveInstantiate", says!("BpmnGatewayType", "Exclusive Event (Instantiate)")),
    ("ParallelInstantiate", says!("BpmnGatewayType", "Parallel Event (Instantiate)")),
];

/// The three events. The trigger is read from the general row, which the figure reads too.
pub(in super::super) const EVENT: &[(&str, &str)] = &[
    ("Start", says!("BpmnEventType", "Start")),
    ("StartNonInterrupting", says!("BpmnEventType", "Start (Non-Interrupting)")),
    ("Intermediate", says!("BpmnEventType", "Intermediate")),
    ("IntermediateNonInterrupting", says!("BpmnEventType", "Intermediate (Non-Interrupting)")),
    ("IntermediateThrowing", says!("BpmnEventType", "Intermediate (Throwing)")),
    ("End", says!("BpmnEventType", "End")),
    ("NoTriggerResult", says!("BpmnTriggerOrResult", "None")),
    ("Message", says!("BpmnTriggerOrResult", "Message")),
    ("Timer", says!("BpmnTriggerOrResult", "Timer")),
    ("Error", says!("BpmnTriggerOrResult", "Error")),
    ("Cancel", says!("BpmnTriggerOrResult", "Cancel")),
    ("Compensation", says!("BpmnTriggerOrResult", "Compensation")),
    ("Conditional", says!("BpmnTriggerOrResult", "Conditional")),
    ("Link", says!("BpmnTriggerOrResult", "Link")),
    ("Signal", says!("BpmnTriggerOrResult", "Signal")),
    ("Terminate", says!("BpmnTriggerOrResult", "Terminate")),
    ("Multiple", says!("BpmnTriggerOrResult", "Multiple")),
    ("Escalation", says!("BpmnTriggerOrResult", "Escalation")),
    ("ParallelMultiple", says!("BpmnTriggerOrResult", "Parallel Multiple")),
];

/// The Text Annotation: the side the bracket is asked to stand on, and whether the height follows the words.
pub(in super::super) const ANNOTATION: &[(&str, &str)] = &[
    ("OrientTop", "User.Orientation=1"),
    ("OrientBottom", "User.Orientation=2"),
    ("OrientLeft", "User.Orientation=3"),
    ("OrientRight", "User.Orientation=4"),
    ("OrientAuto", "User.Orientation=0"),
    ("ResizeWithText", "User.ResizeWithText"),
];
