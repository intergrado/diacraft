use diacraft_container::xml::{El, parse};

use super::*;
use crate::limits::{KEEP_LIMITS, KeepLimits};
use crate::model::Trigger;

/// Two namespaces of programs that this test made up.
const TWO: &str = r#"xmlns:a="urn:example:one" xmlns:b="urn:example:two""#;

/// An entry with one part: the children of `<x>`, whose attributes are those of `more`.
fn entry(more: &str, content: &str) -> Settings {
    let root = parse(format!("<x {more}>{content}</x>").as_bytes()).unwrap();
    Settings { parts: vec![Part { attributes: root.attrs, content: root.children, ..Part::new(Of::Element) }], ..Settings::default() }
}

/// Whether the contents `a` and `b` say the same.
fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (entry("", a), entry("", b));
    assert_eq!(same(&a, &b), same(&b, &a), "one way as the other");
    assert!(same(&a, &a) && same(&b, &b));
    same(&a, &b)
}

fn root(text: &str) -> Node {
    Node::El(parse(text.as_bytes()).unwrap())
}

#[test]
fn a_name_is_its_namespace_and_its_local_name_whatever_its_prefix() {
    assert!(alike(r#"<a:t xmlns:a="u"/>"#, r#"<b:t xmlns:b="u"/>"#));
    assert!(alike(r#"<a:t xmlns:a="u"/>"#, r#"<t xmlns="u"/>"#));
    assert!(alike(r#"<a:t xmlns:a="u"><a:n/></a:t>"#, r#"<a:t xmlns:a="u"><n xmlns="u"/></a:t>"#), "the place of a declaration");
    assert!(alike(r#"<a:t xmlns:a="u" xmlns:c="v"/>"#, r#"<a:t xmlns:a="u"/>"#), "a declaration that nothing needs");
    assert!(!alike(r#"<a:t xmlns:a="u"/>"#, r#"<a:t xmlns:a="v"/>"#));
    assert!(!alike(r#"<a:t xmlns:a="u"/>"#, r#"<a:s xmlns:a="u"/>"#));
    assert!(!alike(r#"<t xmlns="u"/>"#, r#"<t xmlns=""/>"#));
    // The same prefix declared again further in stands for another namespace there.
    assert!(!alike(r#"<a:t xmlns:a="u"><a:n xmlns:a="v"/></a:t>"#, r#"<a:t xmlns:a="u"><a:n/></a:t>"#));
    // It is out of scope again behind its element.
    assert!(alike(r#"<a:t xmlns:a="u"><a:n xmlns:a="v"/><a:o/></a:t>"#, r#"<b:t xmlns:b="u"><c:n xmlns:c="v"/><b:o/></b:t>"#));
}

#[test]
fn attributes_are_a_set_with_their_values() {
    let one = |more: &str| format!(r#"<a:t xmlns:a="u" xmlns:b="u" xmlns:c="v" {more}/>"#);
    assert!(alike(&one(r#"a:x="1" y="2""#), &one(r#"y="2" b:x="1""#)));
    assert!(!alike(&one(r#"a:x="1""#), &one(r#"a:x="2""#)));
    assert!(!alike(&one(r#"a:x="1""#), &one(r#"c:x="1""#)));
    assert!(!alike(&one(r#"a:x="1""#), &one(r#"x="1""#)), "one without a prefix is in no namespace");
    assert!(!alike(&one(r#"a:x="1""#), &one("")));
    assert!(alike(&one(r#"xml:space="preserve""#), &one(r#"xml:space="preserve""#)));
    assert!(!alike(&one(r#"a:x="1&#10;2""#), &one(r#"a:x="1 2""#)), "a line feed that a reference writes is one");
    let list = |more: &str| entry(&format!("{TWO} {more}"), "");
    assert!(same(&list(r#"a:x="1" b:y="2""#), &list(r#"b:y="2" a:x="1""#)));
    assert!(!same(&list(r#"a:x="1""#), &list(r#"b:x="1""#)));
    assert!(same(&entry(r#"xmlns:a="u" a:x="1""#, ""), &entry(r#"xmlns:n1="u" n1:x="1""#, "")));
}

#[test]
fn a_text_is_the_same_as_cdata_and_keeps_its_blanks() {
    assert!(alike("<t>a &lt; b</t>", "<t><![CDATA[a < b]]></t>"));
    assert!(alike("<t>a<![CDATA[b]]>c</t>", "<t>abc</t>"), "side by side they are one text");
    assert!(alike("<t><![CDATA[]]></t>", "<t/>"), "a text of nothing is none");
    assert!(!alike("<t> a</t>", "<t>a</t>"));
    assert!(!alike("<t>\n<n/></t>", "<t><n/></t>"), "a blank in a setting is content");
    assert!(!alike("<t>a<n/>b</t>", "<t>ab<n/></t>"));
    assert!(!alike("<t>x&#13;y</t>", "<t>x\ny</t>"));
}

#[test]
fn children_comments_and_instructions_stand_in_their_order() {
    assert!(!alike("<t><n/><o/></t>", "<t><o/><n/></t>"));
    assert!(alike("<t><!--c--><?go now?></t>", "<t><!--c--><?go now?></t>"));
    assert!(!alike("<t><!--c--></t>", "<t><!--d--></t>"));
    assert!(!alike("<t><!--c--></t>", "<t/>"));
    assert!(!alike("<t><?go now?></t>", "<t><?go then?></t>"));
    assert!(!alike("<t><?go now?></t>", "<t><?stop now?></t>"));
    assert!(!alike("<t>a<!--c-->b</t>", "<t>ab<!--c--></t>"), "a comment parts two texts");
    assert!(!alike("<!--c--><t/>", "<t/>"), "the comment beside a setting too");
}

#[test]
fn an_entry_is_its_parts_in_their_order() {
    let of = |of: Of| Part { attributes: Vec::new(), content: vec![root("<t/>")], ..Part::new(of) };
    let entry = |parts: &[Of]| Settings { parts: parts.iter().copied().map(of).collect(), ..Settings::default() };
    let definition = |n: u32, kind: Trigger| Of::Definition { n, kind };
    assert!(same(&entry(&[Of::Element, Of::Shape]), &entry(&[Of::Element, Of::Shape])));
    assert!(!same(&entry(&[Of::Element, Of::Shape]), &entry(&[Of::Element])));
    assert!(!same(&entry(&[Of::Element]), &entry(&[Of::Shape])));
    assert!(!same(&entry(&[definition(1, Trigger::Timer)]), &entry(&[definition(2, Trigger::Timer)])));
    assert!(!same(&entry(&[definition(1, Trigger::Timer)]), &entry(&[definition(1, Trigger::Message)])));
    assert!(same(&Settings::default(), &Settings::default()));
}

#[test]
fn an_entry_is_its_details_and_what_they_name_besides() {
    let made = |details: &str| Part { details: Some(parse(details.as_bytes()).unwrap()), was: Some("task".into()), ..Part::new(Of::Element) };
    let entry = |part: Part| Settings { parts: vec![part], ..Settings::default() };
    let (one, other) = (r#"<details a="1" b="2"/>"#, r#"<details a="1" b="3"/>"#);
    assert!(same(&entry(made(one)), &entry(made(r#"<details b="2" a="1"/>"#))));
    assert!(!same(&entry(made(one)), &entry(made(other))) && !same(&entry(made(one)), &entry(Part { details: None, ..made(one) })));
    assert!(!same(&entry(made(one)), &entry(Part { was: Some("userTask".into()), ..made(one) })));
    // Two pages may give one process two names, and what the file says of it is the same all the while.
    let beside = Part { beside: Some("Page-1".into()), ..made(one) };
    assert!(beside.says_the_same_as(&made(one)) && !made(other).says_the_same_as(&beside));
    assert!(!same(&entry(beside), &entry(made(one))));
    let named = |id: &str, root: RootRef| Settings { names: vec![NamedRoot { id: id.into(), root }], ..entry(made(one)) };
    assert!(same(&named("Msg", RootRef::Place(0)), &named("Msg", RootRef::Place(0))));
    assert!(!same(&named("Msg", RootRef::Place(0)), &entry(made(one))));
    assert!(!same(&named("Msg", RootRef::Place(0)), &named("Msg", RootRef::Place(1))));
    assert!(!same(&named("Msg", RootRef::Key("k".into())), &named("Msg_1", RootRef::Key("k".into()))));
}

/// Of two shapes that stand for one element, the one that is called like it keeps no name of it.
#[test]
fn two_parts_may_differ_in_the_name_of_their_element_alone() {
    let made = |details: Option<&str>| Part { details: details.map(|text| parse(text.as_bytes()).unwrap()), ..Part::new(Of::Behind) };
    let (named, unnamed) = (made(Some(r#"<details id="G" name="Check"/>"#)), made(Some(r#"<details id="G"/>"#)));
    assert!(named.says_the_same_unnamed(&unnamed) && unnamed.says_the_same_unnamed(&named) && !named.says_the_same_as(&unnamed));
    assert!(!named.says_the_same_unnamed(&made(Some(r#"<details id="H" name="Check"/>"#))));
    assert!(made(Some(r#"<details name="Check"/>"#)).says_the_same_unnamed(&made(None)), "without the name there is nothing");
    assert_eq!((named.name(), unnamed.name(), made(None).name()), (Some("Check"), None, None));
}

/// An entry of a drawing that somebody made may hold a prefix that stands for nothing.
#[test]
fn a_prefix_that_nothing_declares_is_the_same_as_itself_alone() {
    let made = |name: &str| {
        let el = El { name: name.to_owned(), attrs: vec![(format!("{name}x"), "1".to_owned())], children: Vec::new() };
        Settings { parts: vec![Part { attributes: Vec::new(), content: vec![Node::El(el)], ..Part::new(Of::Element) }], ..Settings::default() }
    };
    assert!(same(&made("n:t"), &made("n:t")));
    assert!(!same(&made("n:t"), &made("m:t")) && !same(&made("n:t"), &made("t")));
}

#[test]
fn every_word_leads_back_to_its_part() {
    let kinds = ["Message", "Timer", "Error", "Escalation", "Cancel", "Compensation", "Conditional", "Link", "Signal", "Terminate"];
    let plain = "element multiplicity diagram plane collaboration process lanes loop behind state condition output input shape label root";
    let plain: Vec<&str> = plain.split(' ').collect();
    let mut parts = Vec::new();
    for word in plain.iter().copied() {
        let of = Of::of_word(word, None, None).unwrap_or_else(|| panic!("{word}"));
        assert_eq!((of.word(), of.kind_word()), (word, None));
        assert_eq!(Of::of_word(word, Some("x"), Some("x")), Some(of), "the two are a definition's");
        parts.push(of);
    }
    for (at, kind) in kinds.iter().enumerate() {
        let n = at.saturating_add(1).to_string();
        let of = Of::of_word("definition", Some(&n), Some(kind)).unwrap_or_else(|| panic!("{kind}"));
        assert_eq!((of.word(), of.kind_word()), ("definition", Some(*kind)));
        assert!(matches!(of, Of::Definition { n: held, .. } if held.to_string() == n));
        parts.push(of);
    }
    for (n, kind) in [(None, Some("Timer")), (Some("1"), None), (Some("0"), Some("Timer")), (Some("+1"), Some("Timer")), (Some(""), Some("Timer"))] {
        assert_eq!(Of::of_word("definition", n, kind), None, "{n:?} {kind:?}");
    }
    for (n, kind) in [("99999999999", "Timer"), ("1", "timer"), ("1", "Multiple"), ("1", "None")] {
        assert_eq!(Of::of_word("definition", Some(n), Some(kind)), None, "{n} {kind}");
    }
    for word in ["", "Element", "Root", "details"] {
        assert_eq!(Of::of_word(word, None, None), None, "{word}");
    }
    parts.sort_unstable();
    let words: Vec<&str> = parts.iter().map(|of| of.word()).collect();
    let (before, after) = (&words[..8], &words[18..]);
    assert_eq!(before, &plain[..8]);
    assert!(words[8..18].iter().all(|word| *word == "definition"));
    assert_eq!(after, &plain[8..]);
}

/// The size of the setting that `text` is, in small limits.
fn sized(text: &str, bytes_each: usize, items_each: usize, depth: usize) -> Result<Measure, Past> {
    measure(&root(text), &KeepLimits { bytes_each, items_each, depth, ..KEEP_LIMITS })
}

#[test]
fn the_size_of_a_setting_is_its_names_its_values_and_its_texts() {
    let measured = |text: &str| sized(text, 1_000, 1_000, 64).unwrap();
    assert_eq!(measured("<a/>"), Measure { bytes: 1, items: 1, depth: 1 });
    assert_eq!(measured(r#"<a b="cd">é</a>"#), Measure { bytes: 6, items: 3, depth: 1 });
    assert_eq!(measured("<a><!--bc--><?de fg?><![CDATA[h]]></a>"), Measure { bytes: 8, items: 4, depth: 1 });
    assert_eq!(measured(r#"<n:a xmlns:n="urn:long:name" xmlns="other"/>"#), Measure { bytes: 3, items: 1, depth: 1 }, "a declaration is no content");
    assert_eq!(measured("<a><b><c/></b><d/></a>"), Measure { bytes: 4, items: 4, depth: 3 });
    assert_eq!(measure(&Node::Comment("abc".to_owned()), &KEEP_LIMITS), Ok(Measure { bytes: 3, items: 1, depth: 0 }));
    assert_eq!(Measure::of_attribute("a:b", "cd", &KEEP_LIMITS), Ok(Measure { bytes: 5, items: 1, depth: 0 }));
}

#[test]
fn each_limit_lets_through_what_is_at_it_and_stops_what_is_one_past_it() {
    assert!(sized("<a>bcd</a>", 4, 9, 9).is_ok());
    assert_eq!(sized("<a>bcde</a>", 4, 9, 9), Err(Past::Bytes));
    assert!(sized("<a><b/><b/></a>", 9, 3, 9).is_ok());
    assert_eq!(sized("<a><b/><b/><b/></a>", 9, 3, 9), Err(Past::Items));
    assert!(sized("<a><b><c/></b></a>", 9, 9, 3).is_ok());
    assert_eq!(sized("<a><b><c><d/></c></b></a>", 9, 9, 3), Err(Past::Depth));
    let small = KeepLimits { bytes_each: 5, ..KEEP_LIMITS };
    assert!(Measure::of_attribute("a:b", "cd", &small).is_ok());
    assert_eq!(Measure::of_attribute("a:b", "cde", &small), Err(Past::Bytes));
}

#[test]
fn all_settings_together_have_a_limit_of_their_own() {
    let limits = KeepLimits { bytes: 10, items: 5, ..KEEP_LIMITS };
    let of = |bytes: usize, items: usize| Measure { bytes, items, depth: 2 };
    assert_eq!(of(4, 2).with(of(6, 3), &limits), Some(of(10, 5)));
    assert_eq!(of(4, 2).with(of(7, 1), &limits), None);
    assert_eq!(of(4, 2).with(of(1, 4), &limits), None);
    assert_eq!(of(4, 2).with(of(usize::MAX, usize::MAX), &limits), None, "no sum starts again at 0");
}

/// The namespaces of the settings of the part with the declarations `more` and the children of `<x>`, each told by itself.
fn each(more: &str, content: &str) -> Vec<String> {
    let entry = entry(more, content);
    singles(&entry.parts[0], &mut Spaces::default()).iter().map(|one| one.space.to_owned()).collect()
}

/// Whether the settings of the two entries have the same forms.
fn alike_forms(a: &Settings, b: &Settings) -> bool {
    let mut spaces = Spaces::default();
    let a: Vec<String> = singles(&a.parts[0], &mut spaces).into_iter().map(|one| one.form).collect();
    let b: Vec<String> = singles(&b.parts[0], &mut spaces).into_iter().map(|one| one.form).collect();
    a == b
}

#[test]
fn each_attribute_and_each_element_is_one_setting_in_the_order_of_the_part_and_a_comment_is_none() {
    let found = each(
        &format!(r#"{TWO} a:x="1" b:y="2" xml:space="preserve""#),
        r#"<!--by--><a:one xmlns:a="urn:example:one"/><b:two xmlns:b="urn:example:two" n="3">text</b:two>"#,
    );
    assert_eq!(found, ["urn:example:one", "urn:example:two", "urn:example:one", "urn:example:two"], "xml:space is no program's");
    assert_eq!(each("", r#"<plain xmlns=""/>"#), ["no namespace"]);
}

/// The form of a setting is the same exactly when `same` says that the two entries are: what the question before a file is replaced rests on.
#[test]
fn two_settings_have_one_form_exactly_when_same_says_that_they_are_the_same() {
    let contents = [
        r#"<a:t xmlns:a="u" p="1" q="2">x</a:t>"#,
        r#"<b:t xmlns:b="u" q="2" p="1"><![CDATA[x]]></b:t>"#,
        r#"<t xmlns="u" p="1" q="2">x</t>"#,
        r#"<a:t xmlns:a="u" p="1" q="2">y</a:t>"#,
        r#"<a:t xmlns:a="v" p="1" q="2">x</a:t>"#,
        r#"<a:t xmlns:a="u" p="12" q="">x</a:t>"#,
        r#"<a:t xmlns:a="u" p="1" q="2"><a:n/>x</a:t>"#,
        r#"<a:t xmlns:a="u" p="1" q="2">x<a:n/></a:t>"#,
        r#"<a:t xmlns:a="u" p="1" q="2"><!--x--></a:t>"#,
        r#"<a:t xmlns:a="u" p="1" q="2"><?x y?></a:t>"#,
        r#"<a:t xmlns:a="u"><a:n xmlns:a="v"/></a:t>"#,
        r#"<a:t xmlns:a="u"><a:n/></a:t>"#,
        r#"<a:t xmlns:a="u" xmlns:b="v" a:x="1" b:x="2"/>"#,
        r#"<a:t xmlns:a="u" xmlns:b="v" b:x="2" a:x="1"/>"#,
    ];
    for a in contents {
        for b in contents {
            let (first, second) = (entry("", a), entry("", b));
            assert_eq!(alike_forms(&first, &second), same(&first, &second), "{a} and {b}");
        }
    }
    let attributes = [r#"a:x="1""#, r#"a:x="2""#, r#"b:x="1""#, r#"a:y="1""#, r#"y="1""#];
    for a in attributes {
        for b in attributes {
            let (a, b) = (format!("{TWO} {a}"), format!("{TWO} {b}"));
            let (first, second) = (entry(&a, ""), entry(&b, ""));
            assert_eq!(alike_forms(&first, &second), same(&first, &second), "{a} and {b}");
        }
    }
}

/// An address may be long and stand once for thousands of names: no form repeats it.
#[test]
fn a_form_holds_no_address_of_a_namespace() {
    let long = "u".repeat(100_000);
    let children = "<a:n/>".repeat(1_000);
    let entry = entry("", &format!(r#"<a:t xmlns:a="{long}">{children}</a:t>"#));
    let found = singles(&entry.parts[0], &mut Spaces::default());
    assert_eq!(found.len(), 1);
    assert!(found[0].form.len() < long.len(), "{} bytes", found[0].form.len());
}

/// The way to a setting inside a detail may be long and lead to thousands of settings: no form repeats it, and two ways stay two.
#[test]
fn a_form_holds_no_path_through_the_details() {
    let long = "u".repeat(100_000);
    let attributes: String = (0..1_000).map(|n| format!(r#" a:x{n}="1""#)).collect();
    let within = |name: &str| {
        let details = format!(r#"<details xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" {TWO}><bpmn:{name}{attributes}/></details>"#);
        Part { details: Some(parse(details.as_bytes()).unwrap()), ..Part::new(Of::Element) }
    };
    let (first, second) = (within(&long), within("property"));
    let mut spaces = Spaces::default();
    let found = singles_within(&first, &mut spaces);
    assert_eq!(found.len(), 1_000);
    assert!(found.iter().all(|one| one.form.len() < 100), "{} bytes", found[0].form.len());
    assert!(found.iter().zip(singles_within(&second, &mut spaces)).all(|(one, other)| one.form != other.form), "two ways");
}

/// What other programs keep inside a detail is named by its namespace, once for each setting. A declaration, a word of the standard and what stands inside a setting are none.
#[test]
fn the_settings_within_details_are_found_by_their_namespaces() {
    let within = |attributes: &str, content: &str| {
        let details = format!(r#"<details xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" {TWO} {attributes}>{content}</details>"#);
        let part = Part { details: Some(parse(details.as_bytes()).unwrap()), ..Part::new(Of::Element) };
        singles_within(&part, &mut Spaces::default()).into_iter().map(|one| one.space.to_owned()).collect::<Vec<_>>()
    };
    let instance = r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance""#;
    assert!(within("", r#"<bpmn:property id="p" name="s3cret"/>"#).is_empty());
    assert!(within(&format!(r#"{instance} xsi:type="bpmn:tExpression""#), r#"<bpmn:script xml:space="preserve"/>"#).is_empty());
    let inner = r#"<bpmn:extensionElements><b:t a:x="1"><a:n/></b:t><plain/></bpmn:extensionElements>"#;
    let nested = format!(r#"<bpmn:ioSpecification a:x="1"><bpmn:dataInput id="i">{inner}</bpmn:dataInput></bpmn:ioSpecification>"#);
    assert_eq!(within("", &nested), ["urn:example:one", "urn:example:two", "no namespace"]);
    let again = r#"<bpmn:property xmlns:a="urn:example:three" a:x="1"/><bpmn:property a:x="1"/>"#;
    assert_eq!(within("", again), ["urn:example:three", "urn:example:one"], "a prefix that is declared again further in");
    let entry = entry(r#"xmlns:a="u" a:x="1""#, "");
    assert!(singles_within(&entry.parts[0], &mut Spaces::default()).is_empty(), "the settings of the part itself are not in a detail");
}
