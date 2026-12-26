use super::TriggerNotes;

fn said(notes: &TriggerNotes) -> Vec<String> {
    notes.notes().collect()
}

#[test]
fn each_sentence_is_said_once_with_how_many_events_it_is_said_of() {
    let mut notes = TriggerNotes::default();
    assert_eq!(said(&notes), Vec::<String>::new());
    notes.back("Timer");
    assert_eq!(said(&notes), ["The trigger is Timer again."]);
    let mut more = TriggerNotes::default();
    more.back("timer");
    more.lacked("Error");
    notes.merge(&more);
    assert_eq!(said(&notes), ["This type of event has no Error trigger. The trigger is now None.", "The trigger is Timer again. (2 events)"]);
    notes.back("Message");
    assert_eq!(said(&notes).last().map(String::as_str), Some("3 events have their trigger again."));
}
