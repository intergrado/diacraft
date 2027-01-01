use super::fixtures::{data, data_of, drawing, entry, topic, with};
use super::*;

fn keys(doc: &mut Document, given: &[Settings]) -> Vec<String> {
    Store::add(doc, given).iter().map(|key| key.to_string()).collect()
}

fn entries(doc: &Document) -> usize {
    data_of(doc).matches("<entry ").count()
}

#[test]
fn equal_content_has_one_entry_and_every_key_leads_to_its_settings() {
    let mut doc = drawing();
    let given = [topic("a"), topic("b"), topic("a")];
    let made = keys(&mut doc, &given);
    assert!(made[0] == made[2] && made[0] != made[1], "{made:?}");
    assert_eq!(entries(&doc), 2);
    let store = Store::of(&doc);
    for (key, settings) in made.iter().zip(&given) {
        assert_eq!(store.get(key).as_ref(), Some(settings));
    }
    assert_eq!(store.get("0"), None);
    let before = doc.diacraft.clone();
    assert_eq!(keys(&mut doc, &[topic("b")]), made[1..2]);
    assert!(Arc::ptr_eq(before.as_ref().unwrap(), doc.diacraft.as_ref().unwrap()), "what is there is not written again");
    assert_eq!(keys(&mut doc, &[topic("c")]).len(), 1);
    assert_eq!(entries(&doc), 3);
}

#[test]
fn nothing_to_keep_gives_the_drawing_no_data() {
    let mut doc = drawing();
    assert_eq!(keys(&mut doc, &[]), [""; 0]);
    assert!(doc.diacraft.is_none());
    assert_eq!(Store::of(&doc).get("a"), None);
}

/// Two contents that meet in one key are told apart.
#[test]
fn other_content_under_a_taken_key_gets_the_next_number() {
    let key = keys(&mut drawing(), &[topic("a")]).remove(0);
    let other = |key: &str, value: &str| entry(key, &format!(r#"<part of="loop"><attributes a="{value}"/></part>"#));
    let taken = format!("{}{}", other(&key, "1"), other(&format!("{key}-3"), "3"));
    let mut doc = with(drawing(), &data("1", &taken));
    assert_eq!(keys(&mut doc, &[topic("a"), topic("a")]), [format!("{key}-2"), format!("{key}-2")]);
    assert_eq!(entries(&doc), 3);
    assert_eq!(keys(&mut doc, &[topic("a")]), [format!("{key}-2")], "and it is found there again");
    assert_eq!(entries(&doc), 3);
    let store = Store::of(&doc);
    assert_eq!(store.get(&format!("{key}-2")), Some(topic("a")));
    assert_eq!(store.get(&key).unwrap().parts[0].attributes, [("a".to_owned(), "1".to_owned())]);
}

/// An entry with something that this build does not know is other content than one without it, and what is not known stays where it is.
#[test]
fn what_this_build_does_not_know_stays_when_an_entry_is_added() {
    let known = keys(&mut drawing(), &[topic("a")]).remove(0);
    let mut held = drawing();
    keys(&mut held, &[topic("a")]);
    let marked = data_of(&held).replace("<part ", r#"<part later="t" "#).replace("</part>", r#"</part><later id="m" entry="k"/>"#);
    let marked = marked.replace("<dc:bpmn_settings>", r#"<dc:bpmn_settings level="2"><dc:later/>"#);
    let mut doc = with(drawing(), &marked);
    assert_eq!(keys(&mut doc, &[topic("a")]), [format!("{known}-2")]);
    let text = data_of(&doc);
    assert!(text.starts_with(marked.strip_suffix("</dc:bpmn_settings></dc:Data>").unwrap()), "{text}");
    assert_eq!(Store::of(&doc).get(&known), Some(topic("a")), "the entry is read for what is known of it");
}

#[test]
fn of_two_entries_with_one_key_the_first_counts() {
    let one = |value: &str| entry("k", &format!(r#"<part of="element"><attributes a="{value}"/></part>"#));
    let doc = with(drawing(), &data("1", &format!("{}{}", one("first"), one("second"))));
    assert_eq!(Store::of(&doc).get("k").unwrap().parts[0].attributes[0].1, "first");
}

#[test]
fn data_of_another_version_is_neither_read_nor_changed() {
    let newer = data("2", &entry("k", r#"<part of="element"/>"#));
    let mut doc = with(drawing(), &newer);
    assert_eq!(Store::of(&doc).get("k"), None);
    assert_eq!(keys(&mut doc, &[topic("a")]), [""; 0]);
    assert_eq!(data_of(&doc), newer);
}
