use super::super::fixtures::{constant, data, data_of, drawing, entry, put, with};
use super::*;
use crate::draw::shape_mut;

const PART: &str = r#"<part of="element"><attributes xmlns:a="urn:a" a:b="1"/></part>"#;

/// The drawing with the entries `inside`, whose shape 1 names `a` and whose page 5 names `b`.
fn holding(inside: &str) -> Document {
    let mut doc = with(drawing(), &data("1", inside));
    put(&mut shape_mut(&mut doc, 0, &[0]).unwrap().sheet, "bpmn_settings", constant("a"));
    let page = crate::draw::page_mut(&mut doc, 5).unwrap();
    put(&mut page.sheet, "bpmn_settings", constant("b"));
    doc
}

fn entries(keys: &[&str]) -> String {
    keys.iter().map(|key| entry(key, PART)).collect()
}

#[test]
fn an_entry_that_nothing_names_is_left_out_and_the_drawing_keeps_it() {
    let doc = holding(&entries(&["a", "gone", "b"]));
    let Cow::Owned(less) = without_unnamed(&doc) else { panic!("an entry goes") };
    assert_eq!(data_of(&less), data("1", &entries(&["a", "b"])));
    assert_eq!(data_of(&doc), data("1", &entries(&["a", "gone", "b"])));
    assert!(matches!(without_unnamed(&less), Cow::Borrowed(_)), "what is no different is no copy");
}

#[test]
fn what_the_file_reads_as_gets_back_the_entries_that_only_the_drawing_keeps() {
    let doc = holding(&entries(&["a", "gone", "b"]));
    let reading = without_unnamed(&doc).into_owned();
    assert_eq!(data_of(&with_entries_of(reading, &doc)), data_of(&doc));
    let of_none = with(drawing(), &data("1", &entries(&["gone"])));
    let reading = without_unnamed(&of_none).into_owned();
    assert_eq!((data_of(&reading), data_of(&with_entries_of(reading, &of_none))), (String::new(), data_of(&of_none)));
    assert_eq!(data_of(&with_entries_of(drawing(), &drawing())), "", "a drawing with no entry gives none");
}

#[test]
fn a_drawing_without_entries_is_no_copy() {
    for doc in [drawing(), with(drawing(), r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:snap glue="0"/></dc:Data>"#)] {
        assert!(matches!(without_unnamed(&doc), Cow::Borrowed(_)));
    }
    let newer = with(drawing(), &data("2", &entries(&["gone"])));
    assert!(matches!(without_unnamed(&newer), Cow::Borrowed(_)), "data of another version stays as it is");
}

#[test]
fn the_element_goes_with_its_last_entry_unless_it_holds_what_this_build_does_not_know() {
    let less = |data: &str| data_of(&without_unnamed(&with(drawing(), data)));
    assert_eq!(less(&data("1", &entries(&["gone"]))), "");
    let beside = data("1", "").replace("<dc:bpmn_settings/>", "").replace("<dc:bpmn_settings></dc:bpmn_settings>", "");
    let gone = entries(&["gone"]);
    let beside = beside.replace("</dc:Data>", &format!(r#"<dc:bpmn_settings>{gone}</dc:bpmn_settings><dc:snap glue="0"/></dc:Data>"#));
    assert_eq!(less(&beside), r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:snap glue="0"/></dc:Data>"#);
    let foreign = r#"<entry xmlns="urn:x" key="gone"/>"#;
    let unknown = format!("{}<dc:later/>{foreign}", entries(&["gone"]));
    assert_eq!(less(&data("1", &unknown)), data("1", &format!("<dc:later/>{foreign}")));
    let marked = data("1", &entries(&["gone"])).replace("<dc:bpmn_settings>", r#"<dc:bpmn_settings level="2">"#);
    assert!(less(&marked).contains(r#"level="2""#));
}

/// B: of two entries with one key the first counts, so nothing names the second.
#[test]
fn a_second_entry_with_one_key_and_one_without_a_key_are_left_out() {
    let second = entry("a", r#"<part of="loop"/>"#);
    let doc = holding(&format!(r#"{}{second}<entry xmlns="urn:app.diacraft:extension">{PART}</entry>"#, entries(&["a"])));
    assert_eq!(data_of(&without_unnamed(&doc)), data("1", &entries(&["a"])));
}

/// An entry that a named one leads to stays, however far, and a ring of them ends.
#[test]
fn an_entry_that_a_named_one_leads_to_stays() {
    let leads = |key: &str, to: &[&str]| {
        let names: String = to.iter().map(|to| format!(r#"<names id="m" entry="{to}"/>"#)).collect();
        entry(key, &format!("{PART}{names}"))
    };
    let stay = [leads("a", &["c", "nowhere", "c"]), entry("b", PART), leads("c", &["d"]), leads("d", &["a", "c"])].concat();
    let doc = holding(&format!("{stay}{}", leads("gone", &["far"])));
    assert_eq!(data_of(&without_unnamed(&doc)), data("1", &stay));
}

#[test]
fn a_save_with_no_edit_writes_what_the_file_has_and_the_next_one_after_an_edit_what_is_named() {
    let doc = holding(&entries(&["a", "gone", "b"]));
    let (filed, less) = (doc.clone(), data("1", &entries(&["a", "b"])));
    assert!(matches!(to_save(&doc, Some(&filed), false), Cow::Borrowed(_)), "the file has the entry");
    let read_again = with(doc.clone(), &data_of(&doc));
    assert!(matches!(to_save(&doc, Some(&read_again), false), Cow::Borrowed(_)), "the same content in another element");
    let edited = to_save(&doc, Some(&filed), true);
    assert_eq!(data_of(&edited), less);
    // The drawing has the entry still, and the file that was just written has not: a save with no edit since does not bring it back.
    let filed = edited.into_owned();
    assert_eq!(data_of(&to_save(&doc, Some(&filed), false)), less);
    assert_eq!(data_of(&to_save(&doc, None, false)), less, "a drawing with no file has none to be like");
}

#[test]
fn a_shared_drawing_is_the_same_drawing_when_nothing_is_left_out() {
    let doc = Arc::new(holding(&entries(&["a", "b"])));
    assert!(Arc::ptr_eq(&to_save_shared(Arc::clone(&doc), None, true), &doc));
    let doc = Arc::new(holding(&entries(&["gone"])));
    assert!(to_save_shared(doc, None, true).diacraft.is_none());
}
