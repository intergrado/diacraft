//! Every word a process report shows of its own, with the key a caller gives another text for and its English.

/// Makes the enum of the words and their table from one list, so that no word is without a key or a text.
macro_rules! labels {
    ($($label:ident $key:literal $english:literal,)*) => {
        /// A word of the report's own. One with `{}` in its English is a pattern: another text stands in that place.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Label {
            $(#[doc = $english] $label,)*
        }

        impl Label {
            /// Every word, in the order of the list.
            pub const ALL: &'static [Label] = &[$(Label::$label,)*];

            /// The key of the word.
            pub fn key(self) -> &'static str {
                match self {
                    $(Label::$label => $key,)*
                }
            }

            /// The word in English.
            pub fn english(self) -> &'static str {
                match self {
                    $(Label::$label => $english,)*
                }
            }
        }
    };
}

labels! {
    Contents "contents" "Contents",
    Author "author" "Author",
    Version "version" "Version",
    PictureOf "picture_of" "Diagram of {}",
    OutsidePools "outside_pools" "Outside the pools",
    Kind "kind" "Kind",
    Lane "lane" "Lane",
    Responsible "responsible" "Responsible",
    Accountable "accountable" "Accountable",
    Consulted "consulted" "Consulted",
    Informed "informed" "Informed",
    SubProcessPage "sub_process_page" "Sub-process page",
    Branch "branch" "Branch",
    Condition "condition" "Condition",
    GoesTo "goes_to" "Goes to",
    Otherwise "otherwise" "Otherwise",
    Messages "messages" "Messages",
    From "from" "From",
    Message "message" "Message",
    To "to" "To",
    Notes "notes" "Notes",
    Note "note" "Note",
    About "about" "About",
    Resources "resources" "Resources",
    Name "name" "Name",
    Activities "activities" "Activities",
    Role "role" "Role",
    Entity "entity" "Entity",
    Shape "shape" "Shape",
    ShapeData "shape_data" "Shape Data",
    Task "task" "Task",
    ServiceTask "service_task" "Service Task",
    SendTask "send_task" "Send Task",
    ReceiveTask "receive_task" "Receive Task",
    InstantiatingReceiveTask "instantiating_receive_task" "Instantiating Receive Task",
    UserTask "user_task" "User Task",
    ManualTask "manual_task" "Manual Task",
    ScriptTask "script_task" "Script Task",
    BusinessRuleTask "business_rule_task" "Business Rule Task",
    SubProcess "sub_process" "Sub-Process",
    EventSubProcess "event_sub_process" "Event Sub-Process",
    Transaction "transaction" "Transaction",
    AdHocSubProcess "ad_hoc_sub_process" "Ad-Hoc Sub-Process",
    CallActivity "call_activity" "Call Activity",
    Loop "loop" "loop",
    ParallelMultiInstance "parallel_multi_instance" "parallel multi-instance",
    SequentialMultiInstance "sequential_multi_instance" "sequential multi-instance",
    ForCompensation "for_compensation" "compensation",
    AdHoc "ad_hoc" "ad hoc",
    ExclusiveGateway "exclusive_gateway" "Exclusive Gateway",
    EventBasedGateway "event_based_gateway" "Event-Based Gateway",
    InclusiveGateway "inclusive_gateway" "Inclusive Gateway",
    ParallelGateway "parallel_gateway" "Parallel Gateway",
    ComplexGateway "complex_gateway" "Complex Gateway",
    ExclusiveStartGateway "exclusive_start_gateway" "Exclusive Event-Based Start Gateway",
    ParallelStartGateway "parallel_start_gateway" "Parallel Event-Based Start Gateway",
    StartEvent "start_event" "Start Event",
    StartEventOf "start_event_of" "{} Start Event",
    NonInterruptingStartEvent "non_interrupting_start_event" "Non-Interrupting Start Event",
    NonInterruptingStartEventOf "non_interrupting_start_event_of" "Non-Interrupting {} Start Event",
    IntermediateEvent "intermediate_event" "Intermediate Event",
    IntermediateEventOf "intermediate_event_of" "{} Intermediate Event",
    NonInterruptingEvent "non_interrupting_intermediate_event" "Non-Interrupting Intermediate Event",
    NonInterruptingEventOf "non_interrupting_intermediate_event_of" "Non-Interrupting {} Intermediate Event",
    ThrowingEvent "throwing_intermediate_event" "Throwing Intermediate Event",
    ThrowingEventOf "throwing_intermediate_event_of" "Throwing {} Intermediate Event",
    EndEvent "end_event" "End Event",
    EndEventOf "end_event_of" "{} End Event",
    TriggerMessage "trigger_message" "Message",
    TriggerTimer "trigger_timer" "Timer",
    TriggerError "trigger_error" "Error",
    TriggerEscalation "trigger_escalation" "Escalation",
    TriggerCancel "trigger_cancel" "Cancel",
    TriggerCompensation "trigger_compensation" "Compensation",
    TriggerConditional "trigger_conditional" "Conditional",
    TriggerLink "trigger_link" "Link",
    TriggerSignal "trigger_signal" "Signal",
    TriggerTerminate "trigger_terminate" "Terminate",
    TriggerMultiple "trigger_multiple" "Multiple",
    TriggerParallelMultiple "trigger_parallel_multiple" "Parallel Multiple",
    DataObject "data_object" "Data Object",
    DataStore "data_store" "Data Store",
    TextAnnotation "text_annotation" "Text Annotation",
    Group "group" "Group",
    Pool "pool" "Pool",
}
