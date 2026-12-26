//! The report's own words in the window's language, by the keys `process.document_options` lists: the report is written in the language the window is shown in.

use diacraft_i18n::{context_text, n_, nc_, text};
use serde_json::{Map, Value};

/// The most characters the engine takes for a word.
const MAX_CHARS: usize = 200;

/// The place of another text in a word that is a pattern.
const PLACE: &str = "{}";

/// Each word: its key and its English, which is the engine's, marked here so that a catalog holds it.
const WORDS: [(&str, &str); 85] = [
    ("contents", n_!("Contents")),
    ("author", n_!("Author")),
    ("version", n_!("Version")),
    ("picture_of", n_!("Diagram of {}")),
    ("outside_pools", n_!("Outside the pools")),
    ("kind", n_!("Kind")),
    ("lane", n_!("Lane")),
    ("responsible", n_!("Responsible")),
    ("accountable", n_!("Accountable")),
    ("consulted", n_!("Consulted")),
    ("informed", n_!("Informed")),
    ("sub_process_page", n_!("Sub-process page")),
    ("branch", n_!("Branch")),
    ("condition", n_!("Condition")),
    // i18n: A heading of the process document: where a flow leads.
    ("goes_to", n_!("Goes to")),
    ("otherwise", n_!("Otherwise")),
    ("messages", n_!("Messages")),
    ("from", n_!("From")),
    ("message", n_!("Message")),
    ("to", n_!("To")),
    ("notes", n_!("Notes")),
    ("note", n_!("Note")),
    ("about", n_!("About")),
    ("resources", n_!("Resources")),
    ("name", n_!("Name")),
    ("activities", n_!("Activities")),
    ("role", n_!("Role")),
    ("entity", n_!("Entity")),
    ("shape", n_!("Shape")),
    ("shape_data", n_!("Shape Data")),
    ("task", n_!("Task")),
    ("service_task", n_!("Service Task")),
    ("send_task", n_!("Send Task")),
    ("receive_task", n_!("Receive Task")),
    ("instantiating_receive_task", n_!("Instantiating Receive Task")),
    ("user_task", n_!("User Task")),
    ("manual_task", n_!("Manual Task")),
    ("script_task", n_!("Script Task")),
    ("business_rule_task", n_!("Business Rule Task")),
    ("sub_process", n_!("Sub-Process")),
    ("event_sub_process", n_!("Event Sub-Process")),
    ("transaction", n_!("Transaction")),
    ("ad_hoc_sub_process", n_!("Ad-Hoc Sub-Process")),
    ("call_activity", n_!("Call Activity")),
    ("loop", n_!("loop")),
    ("parallel_multi_instance", n_!("parallel multi-instance")),
    ("sequential_multi_instance", n_!("sequential multi-instance")),
    ("for_compensation", n_!("compensation")),
    ("ad_hoc", n_!("ad hoc")),
    ("exclusive_gateway", n_!("Exclusive Gateway")),
    ("event_based_gateway", n_!("Event-Based Gateway")),
    ("inclusive_gateway", n_!("Inclusive Gateway")),
    ("parallel_gateway", n_!("Parallel Gateway")),
    ("complex_gateway", n_!("Complex Gateway")),
    ("exclusive_start_gateway", n_!("Exclusive Event-Based Start Gateway")),
    ("parallel_start_gateway", n_!("Parallel Event-Based Start Gateway")),
    ("start_event", n_!("Start Event")),
    ("start_event_of", n_!("{} Start Event")),
    ("non_interrupting_start_event", n_!("Non-Interrupting Start Event")),
    ("non_interrupting_start_event_of", n_!("Non-Interrupting {} Start Event")),
    ("intermediate_event", n_!("Intermediate Event")),
    ("intermediate_event_of", n_!("{} Intermediate Event")),
    ("non_interrupting_intermediate_event", n_!("Non-Interrupting Intermediate Event")),
    ("non_interrupting_intermediate_event_of", n_!("Non-Interrupting {} Intermediate Event")),
    ("throwing_intermediate_event", n_!("Throwing Intermediate Event")),
    ("throwing_intermediate_event_of", n_!("Throwing {} Intermediate Event")),
    ("end_event", n_!("End Event")),
    ("end_event_of", n_!("{} End Event")),
    ("trigger_message", nc_!("bpmn.trigger", "Message")),
    ("trigger_timer", nc_!("bpmn.trigger", "Timer")),
    ("trigger_error", nc_!("bpmn.trigger", "Error")),
    ("trigger_escalation", nc_!("bpmn.trigger", "Escalation")),
    ("trigger_cancel", nc_!("bpmn.trigger", "Cancel")),
    ("trigger_compensation", nc_!("bpmn.trigger", "Compensation")),
    ("trigger_conditional", nc_!("bpmn.trigger", "Conditional")),
    ("trigger_link", nc_!("bpmn.trigger", "Link")),
    ("trigger_signal", nc_!("bpmn.trigger", "Signal")),
    ("trigger_terminate", nc_!("bpmn.trigger", "Terminate")),
    ("trigger_multiple", nc_!("bpmn.trigger", "Multiple")),
    ("trigger_parallel_multiple", nc_!("bpmn.trigger", "Parallel Multiple")),
    ("data_object", n_!("Data Object")),
    ("data_store", n_!("Data Store")),
    ("text_annotation", n_!("Text Annotation")),
    ("group", n_!("Group")),
    ("pool", n_!("Pool")),
];

/// Every word of the report by its key, as `words` of `process.document` takes them. A translation the engine would refuse, a longer one or a pattern without its `{}`, is left
/// out, so the word is told in English.
pub(super) fn words() -> Map<String, Value> {
    table().into_iter().filter(|(_, english, word)| is_taken(english, word)).map(|(key, _, word)| (key.to_owned(), Value::from(word))).collect()
}

/// Whether the engine takes `word` for the word whose English is `english`.
fn is_taken(english: &str, word: &str) -> bool {
    word.chars().nth(MAX_CHARS).is_none() && (!english.contains(PLACE) || word.contains(PLACE))
}

/// Each word: its key, its English and the same in the window's language. The word of a trigger has a context of its own, since "Cancel", "Error" or "Link" mean other
/// things elsewhere in the window.
fn table() -> [(&'static str, &'static str, &'static str); 85] {
    WORDS.map(|(key, english)| (key, english, if key.starts_with("trigger_") { context_text("bpmn.trigger", english) } else { text(english) }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/process_document/words/tests.rs"]
mod tests;
