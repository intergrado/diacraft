//! The validation part of a VSDX package: read into the
//! model, written by the splice writer, the model writer and for a new drawing, and the hostile parts the reader leaves as the bytes they are.

use std::sync::Arc;

use diacraft_doc::{Document, Issue, PartRole, Properties, Rule, RuleSet};
use diacraft_testkit::package::{NS_2012, PageSpec, Pkg, VIS, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, Variant, WriteOptions, Written, read, write_with};

use crate::read_ok;

const DOC: &str = "/visio/document.xml";
const VALIDATION: &str = "/visio/validation.xml"; // brand-ok: a part name the format defines
const CT: &str = "application/vnd.ms-visio.validation+xml"; // brand-ok: a content type the format defines
const PK: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/";
const THUMBNAIL: &str = "/docProps/thumbnail.emf";
const SIGNATURE_ORIGIN: &str = "http://schemas.openxmlformats.org/package/2006/relationships/digital-signature/origin";

/// A part with two rule sets, a hidden one, a rule that uses a function the model has no word for, one issue and an element the model has no field for.
fn validation_xml(ignored: &str) -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><ValidationProperties ShowIgnored="0"/><RuleSets><RuleSet ID="1" Name="Flowchart" NameU="Flowchart" Description="d1" Enabled="1"><Rule ID="1" NameU="Unglued" Category="Connectivity" Description="A connector is loose" RuleTarget="0" Ignored="0"><RuleFilter>ROLE()=1</RuleFilter><RuleTest>AGGCOUNT(GLUEDSHAPES(3))=2</RuleTest></Rule><Rule ID="2" NameU="Bound" Category="Layout" Description="On a boundary" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>AGGCOUNT(ONBOUNDARYOF())&gt;0</RuleTest></Rule></RuleSet><RuleSet ID="2" Name="Other" NameU="Other" Description="d2" Enabled="0"><RuleSetFlags Hidden="1"/><Rule ID="1" NameU="Served" Category="" Description="Served by code" RuleTarget="1" Ignored="0"><RuleFilter/><RuleTest/></Rule></RuleSet></RuleSets><Issues><Issue ID="1" Ignored="{ignored}"><IssueTarget PageID="1" ShapeID="3"/><RuleInfo RuleSetID="1" RuleID="2"/></Issue></Issues><x:Extra xmlns:x="urn:x" k="v"/></Validation>"#
    )
}

fn package(xml: Option<&str>) -> Vec<u8> {
    let mut extra = Pkg::new();
    if let Some(xml) = xml {
        extra = extra.part(VALIDATION, CT, xml).rel(DOC, "rId94", &format!("{VIS}validation"), "validation.xml");
    }
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

fn part(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let pkg = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    pkg.part(name).map(<[u8]>::to_vec)
}

fn save(doc: &Document, original: &[u8], baseline: &Document) -> Vec<u8> {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
        .bytes
}

fn rule(name: &str) -> Rule {
    Rule {
        name_u: Arc::from(name),
        description: Arc::from(name),
        category: Arc::from("C"),
        filter: Arc::from("TRUE"),
        test: Arc::from("FALSE"),
        ..Rule::default()
    }
}

fn a_set(name_u: &str) -> RuleSet {
    RuleSet { name: Arc::from(name_u), name_u: Arc::from(name_u), enabled: true, rules: vec![rule("R1")], ..RuleSet::default() }
}

#[test]
fn the_rule_sets_rules_and_issues_are_read_and_the_part_is_the_models_not_a_held_part() {
    let (doc, report) = read_ok(&package(Some(&validation_xml("0"))));
    let v = &doc.validation;
    assert_eq!(v.rule_sets.len(), 2);
    let flow = v.rule_set(1).unwrap();
    assert_eq!((&*flow.name_u, flow.enabled, flow.hidden()), ("Flowchart", true, false));
    assert_eq!(flow.rules.len(), 2);
    assert_eq!(&*flow.rules[0].filter, "ROLE()=1");
    assert_eq!(&*flow.rules[1].test, "AGGCOUNT(ONBOUNDARYOF())>0");
    let other = v.rule_set(2).unwrap();
    assert!(other.hidden() && !other.enabled);
    assert_eq!(other.rules[0].target, 1);
    assert_eq!((&*other.rules[0].filter, &*other.rules[0].test), ("", ""), "a rule served by code has empty expressions");
    assert_eq!(v.issues.len(), 1);
    let issue = &v.issues[0];
    assert_eq!((issue.page, issue.shape, issue.rule_set, issue.rule, issue.ignored), (Some(1), Some(3), 1, 2, false));
    assert_eq!(v.last_validated(), None, "LastValidated is optional on read");
    assert!(!v.kept.kept.is_empty(), "the element the model has no field for is kept");
    assert_eq!(v.kept.raw.get("xml:space"), Some("preserve"));
    assert_eq!(v.part.as_deref(), Some(VALIDATION));
    assert!(doc.parts.iter().all(|p| &*p.name != VALIDATION), "the part is the model's now");
    assert_eq!(report.warning_count("validation_unreadable"), 0);
}

/// A part whose three issues are about the document, the page 5 and the shape 12 on page 5, with 4294967295 standing for no page and no shape.
fn issue_targets_xml() -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}"><RuleSets><RuleSet ID="1" Name="S" NameU="S" Description="" Enabled="1"><Rule ID="1" NameU="R" Category="" Description="" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule></RuleSet></RuleSets><Issues><Issue ID="1" Ignored="0"><IssueTarget PageID="4294967295" ShapeID="4294967295"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue><Issue ID="2" Ignored="0"><IssueTarget PageID="5" ShapeID="4294967295"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue><Issue ID="3" Ignored="0"><IssueTarget PageID="5" ShapeID="12"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue></Issues></Validation>"#
    )
}

#[test]
fn a_target_of_4294967295_is_read_as_no_page_and_no_shape() {
    let (doc, report) = read_ok(&package(Some(&issue_targets_xml())));
    let targets: Vec<(Option<u32>, Option<u32>)> = doc.validation.issues.iter().map(|i| (i.page, i.shape)).collect();
    assert_eq!(targets, [(None, None), (Some(5), None), (Some(5), Some(12))]);
    assert_eq!(report.warning_count("validation_unreadable"), 0);
}

#[test]
fn a_validation_part_in_another_namespace_stays_a_part_held_as_bytes() {
    let (doc, report) = read_ok(&package(Some(r#"<Validation xmlns="urn:someone-else"><x/></Validation>"#)));
    assert!(doc.validation.is_empty());
    let held = doc.parts.iter().find(|p| &*p.name == VALIDATION).unwrap();
    assert_eq!(held.role, PartRole::Other);
    assert_eq!(report.warning_count("validation_unreadable"), 0, "another writer's part is kept with no word");
}

#[test]
fn a_part_the_model_cannot_hold_exactly_stays_a_part_held_as_bytes_and_is_said() {
    for bad in [
        r#"<Validation xmlns="{ns}"><RuleSets><RuleSet ID="x" Name="n" NameU="n" Description="" Enabled="1"/></RuleSets></Validation>"#,
        r#"<Validation xmlns="{ns}"><RuleSets><RuleSet ID="1" Name="n" NameU="n" Description="" Enabled="maybe"/></RuleSets></Validation>"#,
        r#"<Validation xmlns="{ns}"><RuleSets><RuleSet ID="1" Name="n" NameU="n" Description="" Enabled="1"/><RuleSet ID="1" Name="m" NameU="m" Description="" Enabled="1"/></RuleSets></Validation>"#,
        r#"<Validation xmlns="{ns}"><Issues><Issue ID="1" Ignored="0"><IssueTarget PageID="1" Other="x"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue></Issues></Validation>"#,
        r#"<Validation xmlns="{ns}"><Issues><Issue ID="1" Ignored="0"><IssueTarget PageID="1"/></Issue></Issues></Validation>"#,
        r#"<Validation xmlns="{ns}"><ValidationProperties Extra="1"/></Validation>"#,
    ] {
        let xml = bad.replace("{ns}", NS_2012);
        let (doc, report) = read_ok(&package(Some(&xml)));
        assert!(doc.validation.is_empty(), "{xml}");
        assert!(doc.parts.iter().any(|p| &*p.name == VALIDATION), "held as bytes: {xml}");
        assert_eq!(report.warning_count("validation_unreadable"), 1, "{xml}");
    }
}

#[test]
fn a_save_that_changes_no_validation_keeps_the_part_byte_for_byte() {
    let original = package(Some(&validation_xml("0")));
    let (doc, _) = read_ok(&original);
    let saved = save(&doc, &original, &doc);
    assert_eq!(part(&saved, VALIDATION), part(&original, VALIDATION));
}

#[test]
fn an_issue_ignored_is_written_into_the_files_part_and_only_that_attribute_differs() {
    let original = package(Some(&validation_xml("0")));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let v = Arc::make_mut(&mut doc.validation);
    let mut changed: Issue = (*v.issues[0]).clone();
    changed.ignored = true;
    v.issues[0] = Arc::new(changed);
    let saved = save(&doc, &original, &base);
    let (back, _) = read_ok(&saved);
    // The model is the model, with the one attribute.
    assert_eq!(back.validation, doc.validation);
    assert!(back.validation.issues[0].ignored);
    // What else the part held is there: the hidden set, the served rule, the element no field holds, `xml:space`.
    assert!(back.validation.rule_set(2).unwrap().hidden());
    assert_eq!(back.validation.kept.kept, base.validation.kept.kept);
    assert_eq!(back.validation.kept.raw.get("xml:space"), Some("preserve"));
    // As text, the issue says `Ignored="1"`, and no other element does: a value that is a default is left out of a part written again.
    let text = String::from_utf8(part(&saved, VALIDATION).unwrap()).unwrap();
    let issue_at = text.find("<Issue ").unwrap();
    assert!(text[issue_at..].starts_with("<Issue ID=\"1\" Ignored=\"1\">"), "{text}");
    assert_eq!(text.matches("Ignored=\"1\"").count(), 1, "{text}");
    // The rest of the package is the original's.
    assert_eq!(part(&saved, "/visio/pages/page1.xml"), part(&original, "/visio/pages/page1.xml"));
}

#[test]
fn last_validated_is_written_when_a_check_sets_it() {
    let original = package(Some(&validation_xml("0")));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.validation).properties_mut().last_validated = Some(Arc::from("2031-03-07T20:05:09"));
    let (back, _) = read_ok(&save(&doc, &original, &base));
    assert_eq!(back.validation.last_validated(), Some("2031-03-07T20:05:09"));
    assert!(!back.validation.show_ignored());
}

#[test]
fn a_file_with_no_validation_part_gets_one_when_a_rule_set_is_imported() {
    let original = package(None);
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let v = Arc::make_mut(&mut doc.validation);
    let id = v.import_rule_set(a_set("Mine")).unwrap();
    v.add_issue(Issue { rule_set: id, rule: 1, page: Some(1), shape: Some(1), ..Issue::default() }).unwrap();
    v.properties = Some(Properties { last_validated: Some(Arc::from("2031-03-07T20:05:09")), show_ignored: Some(true) });
    let saved = save(&doc, &original, &base);
    assert!(part(&saved, VALIDATION).is_some());
    let (back, _) = read_ok(&saved);
    assert_eq!(back.validation.properties, doc.validation.properties);
    assert_eq!(back.validation.rule_sets, doc.validation.rule_sets);
    assert_eq!(back.validation.issues, doc.validation.issues);
    // A part made new says `xml:space="preserve"` on its root, and the read keeps it.
    assert_eq!(back.validation.kept.raw.get("xml:space"), Some("preserve"));
    assert!(back.validation.show_ignored());
    // The content type and the relationship are the format's.
    let pkg = diacraft_opc::Package::read(&saved, &diacraft_opc::Limits::default()).unwrap();
    assert_eq!(pkg.content_type(VALIDATION), Some(CT));
}

/// A new drawing whose validation holds three issues: of the document, of the page 5 and of the shape 12 on page 5.
fn issue_targets_doc() -> Document {
    let mut doc = Document::new_blank();
    let v = Arc::make_mut(&mut doc.validation);
    let set = v.import_rule_set(a_set("Mine")).unwrap();
    for (id, page, shape) in [(1, None, None), (2, Some(5), None), (3, Some(5), Some(12))] {
        v.issues.push(Arc::new(Issue { id, rule_set: set, rule: 1, page, shape, ..Issue::default() }));
    }
    doc
}

#[test]
fn every_issue_target_is_written_with_both_ids_where_4294967295_stands_for_none() {
    let doc = issue_targets_doc();
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let text = String::from_utf8(part(&written.bytes, VALIDATION).unwrap()).unwrap();
    assert!(text.contains(r#"<IssueTarget PageID="4294967295" ShapeID="4294967295"/>"#), "{text}");
    assert!(text.contains(r#"<IssueTarget PageID="5" ShapeID="4294967295"/>"#), "{text}");
    assert!(text.contains(r#"<IssueTarget PageID="5" ShapeID="12"/>"#), "{text}");
    let (back, _) = read_ok(&written.bytes);
    let targets: Vec<(Option<u32>, Option<u32>)> = back.validation.issues.iter().map(|i| (i.page, i.shape)).collect();
    assert_eq!(targets, [(None, None), (Some(5), None), (Some(5), Some(12))]);
}

#[test]
fn the_model_writer_writes_the_part_and_a_part_read_is_written_again_with_every_rule_and_issue() {
    let original = package(Some(&validation_xml("1")));
    let (doc, _) = read_ok(&original);
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.validation, doc.validation);
    assert!(back.validation.issues[0].ignored);
    assert_eq!(back.validation.rule_sets.len(), 2);
    // A new drawing with a validation gets a part of its own.
    let mut fresh = Document::new_blank();
    Arc::make_mut(&mut fresh.validation).import_rule_set(a_set("Mine")).unwrap();
    let written = write_with(&fresh, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.validation.rule_sets.len(), 1);
    assert_eq!(&*back.validation.rule_sets[0].name_u, "Mine");
}

#[test]
fn a_drawing_with_no_validation_writes_no_part() {
    let fresh = Document::new_blank();
    let written = write_with(&fresh, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(part(&written.bytes, VALIDATION).is_none());
}

/// A part whose root has no `xml:space`, and `xml:space="preserve"` on each of the six elements that carry an expression or sit under one.
fn validation_xml_with_space_on_each_element() -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}"><ValidationProperties xml:space="preserve"/><RuleSets xml:space="preserve"><RuleSet ID="1" Name="Flowchart" NameU="Flowchart" Description="" Enabled="1"><RuleSetFlags xml:space="preserve" Hidden="0"/><Rule ID="1" NameU="Spaces" Category="" Description="" RuleTarget="0" Ignored="0"><RuleFilter xml:space="preserve">TRUE</RuleFilter><RuleTest xml:space="preserve">  x </RuleTest></Rule></RuleSet></RuleSets><Issues xml:space="preserve"/></Validation>"#
    )
}

#[test]
fn xml_space_on_the_six_elements_survives_a_rewritten_part() {
    let original = package(Some(&validation_xml_with_space_on_each_element()));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.validation).properties_mut().last_validated = Some(Arc::from("2031-03-07T20:05:09Z"));
    let saved = save(&doc, &original, &base);
    let text = String::from_utf8(part(&saved, VALIDATION).unwrap()).unwrap();
    for tag in ["<ValidationProperties", "<RuleSets", "<Issues", "<RuleSetFlags", "<RuleFilter", "<RuleTest"] {
        let at = text.find(tag).unwrap_or_else(|| panic!("{tag} is in the part: {text}"));
        let end = text[at..].find('>').unwrap_or(0);
        let open = &text[at..at + end];
        assert!(open.contains("xml:space=\"preserve\""), "{tag} keeps it: {open}");
    }
    // The rule's text is as it was, blanks and all.
    assert!(text.contains(">  x </RuleTest>"), "{text}");
    let (back, _) = read_ok(&saved);
    assert_eq!(&*back.validation.rule_sets[0].rules[0].test, "  x ");
}

#[test]
fn an_empty_part_read_is_written_back_as_an_empty_part() {
    let original = package(Some(&format!(r#"<Validation xmlns="{NS_2012}"/>"#)));
    let (doc, _) = read_ok(&original);
    assert!(doc.validation.is_empty());
    assert_eq!(doc.validation.part.as_deref(), Some(VALIDATION));
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(part(&written.bytes, VALIDATION).is_some(), "the part the file had is still there");
    let (back, _) = read(&written.bytes, &diacraft_vsdx::Limits::default()).unwrap();
    assert!(back.validation.is_empty());
}

/// A part as the reference application writes a template's rule set: no `Name` and no `Enabled`, a bare `RuleSetFlags`, and no `RuleTarget` or `Ignored` that is 0. Beside it, a set that is off.
fn template_and_off_sets_xml() -> String {
    let rule = r#"<Rule ID="1" NameU="R" Category="C" Description="D"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule>"#;
    format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><RuleSets><RuleSet ID="1" NameU="Template" Description="d1"><RuleSetFlags/>{rule}</RuleSet><RuleSet ID="2" NameU="Off" Description="d2" Enabled="0">{rule}</RuleSet></RuleSets><Issues><Issue ID="1"><IssueTarget PageID="1" ShapeID="3"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue></Issues></Validation>"#
    )
}

#[test]
fn a_rule_set_with_no_enabled_is_active_and_one_with_enabled_0_is_not() {
    let (doc, report) = read_ok(&package(Some(&template_and_off_sets_xml())));
    let v = &doc.validation;
    assert!(v.rule_set(1).unwrap().enabled, "a set with no `Enabled` is active");
    assert!(!v.rule_set(2).unwrap().enabled, "a set with `Enabled=\"0\"` is off");
    assert_eq!((&*v.rule_set(1).unwrap().name, v.rule_set(1).unwrap().hidden), ("", Some(false)));
    assert_eq!(report.warning_count("validation_unreadable"), 0);
}

#[test]
fn a_template_set_part_that_did_not_change_is_written_byte_for_byte() {
    let original = package(Some(&template_and_off_sets_xml()));
    let (doc, _) = read_ok(&original);
    let saved = save(&doc, &original, &doc);
    assert_eq!(part(&saved, VALIDATION), part(&original, VALIDATION));
}

#[test]
fn a_set_turned_off_and_on_again_holds_no_enabled_and_only_the_set_that_is_off_does() {
    let original = package(Some(&template_and_off_sets_xml()));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let v = Arc::make_mut(&mut doc.validation);
    for on in [false, true] {
        Arc::make_mut(&mut v.rule_sets[0]).enabled = on;
    }
    v.import_rule_set(a_set("Third")).unwrap();
    let text = String::from_utf8(part(&save(&doc, &original, &base), VALIDATION).unwrap()).unwrap();
    assert_eq!(text.matches("Enabled=").count(), 1, "{text}");
    assert!(text.contains(r#"<RuleSet ID="2" NameU="Off" Description="d2" Enabled="0">"#), "{text}");
}

/// A part with every value written out that is a default, as a file of an earlier build holds them, and an attribute the model has no field for on the set and on the rule.
fn every_default_written_out_xml() -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><RuleSets><RuleSet ID="1" Name="" NameU="Template" Description="d1" Enabled="1" Extra="s"><RuleSetFlags Hidden="0"/><Rule ID="1" NameU="R" Category="C" Description="D" RuleTarget="0" Ignored="0" Extra="r"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule></RuleSet></RuleSets><Issues><Issue ID="1" Ignored="0"><IssueTarget PageID="1" ShapeID="3"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue></Issues></Validation>"#
    )
}

/// The part saved after a check time was set in the file `xml`, as text.
fn saved_after_a_change(xml: &str) -> String {
    let original = package(Some(xml));
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    Arc::make_mut(&mut doc.validation).properties_mut().last_validated = Some(Arc::from("2031-03-07T20:05:09"));
    String::from_utf8(part(&save(&doc, &original, &base), VALIDATION).unwrap()).unwrap()
}

#[test]
fn a_part_written_again_holds_none_of_the_values_the_reference_leaves_out() {
    let text = saved_after_a_change(&every_default_written_out_xml());
    for element in [
        r#"<RuleSet ID="1" NameU="Template" Description="d1" Extra="s">"#,
        "<RuleSetFlags/>",
        r#"<Rule ID="1" NameU="R" Category="C" Description="D" Extra="r">"#,
        r#"<Issue ID="1">"#,
    ] {
        assert!(text.contains(element), "{element} in {text}");
    }
}

#[test]
fn a_part_written_again_keeps_every_value_that_is_not_a_default() {
    let xml = format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><RuleSets><RuleSet ID="1" Name="Mine" NameU="Mine" Description="d" Enabled="0"><RuleSetFlags Hidden="1"/><Rule ID="1" NameU="R" Category="C" Description="D" RuleTarget="1" Ignored="1"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule></RuleSet></RuleSets><Issues><Issue ID="1" Ignored="1"><IssueTarget PageID="1" ShapeID="3"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue></Issues></Validation>"#
    );
    let text = saved_after_a_change(&xml);
    for element in [
        r#"<RuleSet ID="1" Name="Mine" NameU="Mine" Description="d" Enabled="0">"#,
        r#"<RuleSetFlags Hidden="1"/>"#,
        r#"<Rule ID="1" NameU="R" Category="C" Description="D" RuleTarget="1" Ignored="1">"#,
        r#"<Issue ID="1" Ignored="1">"#,
    ] {
        assert!(text.contains(element), "{element} in {text}");
    }
}

#[test]
fn an_issue_that_is_not_ignored_has_no_ignored_attribute_whatever_its_target() {
    let written = write_with(&issue_targets_doc(), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let text = String::from_utf8(part(&written.bytes, VALIDATION).unwrap()).unwrap();
    for (id, page, shape) in [(1, "4294967295", "4294967295"), (2, "5", "4294967295"), (3, "5", "12")] {
        let issue = format!(r#"<Issue ID="{id}"><IssueTarget PageID="{page}" ShapeID="{shape}"/><RuleInfo RuleSetID="1" RuleID="1"/></Issue>"#);
        assert!(text.contains(&issue), "{issue} in {text}");
    }
}

/// Both rule sets of a new BPMN drawing are written in the form of a template's set, with the numbers of their rules and no value that is a default, and are read back equal.
#[test]
fn the_rule_sets_of_a_new_bpmn_drawing_are_written_in_a_templates_form_and_read_back_equal() {
    let mut session = diacraft_testkit::fixtures::blank_session();
    session.execute("file.new", &r#"{"template": "bpmn_diagram", "units": "us"}"#.parse().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let text = String::from_utf8(part(&written.bytes, VALIDATION).unwrap()).unwrap();
    assert!(text.contains(r#"<RuleSet ID="1" NameU="BPMN 2.0" Description=""#), "{text}");
    assert!(text.contains(r#"<RuleSet ID="2" Name="DiaCraft BPMN Rule Set" NameU="DiaCraftBPMN" Description=""#), "{text}");
    assert_eq!(text.matches("<RuleSetFlags/>").count(), 2, "{text}");
    for left_out in ["Enabled=", "Hidden=", "Ignored=", r#"RuleTarget="0""#] {
        assert!(!text.contains(left_out), "{left_out} is not written: {text}");
    }
    let rules: Vec<&Rule> = doc.validation.rule_sets.iter().flat_map(|set| &set.rules).collect();
    assert_eq!((rules.len(), rules.iter().filter(|rule| rule.target == 1).count()), (98, text.matches(r#"RuleTarget="1""#).count()));
    for rule in &rules {
        let start = format!(r#"<Rule ID="{}" NameU="{}" Category="{}" Description=""#, rule.id, rule.name_u, rule.category);
        assert!(text.contains(&start), "{start} in {text}");
    }
    let (back, _) = read_ok(&written.bytes);
    assert_eq!(back.validation.rule_sets, doc.validation.rule_sets);
}

/// The `ValidationProperties` element of the package's part, as it is written.
fn properties_element(bytes: &[u8]) -> String {
    let text = String::from_utf8(part(bytes, VALIDATION).unwrap()).unwrap();
    let at = text.find("<ValidationProperties").unwrap_or_else(|| panic!("there is no ValidationProperties: {text}"));
    text[at..].split_inclusive('>').next().unwrap_or_default().to_owned()
}

/// A part with one rule set, an empty list of issues and `properties` as the text before `RuleSets`.
fn part_with(properties: &str) -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve">{properties}<RuleSets><RuleSet ID="1" NameU="S" Description="d"><Rule ID="1" NameU="R" Category="C" Description="D"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule></RuleSet></RuleSets><Issues/></Validation>"#
    )
}

/// A save of `doc` into the file `original` that was read as `baseline`, as the type of `extension`.
fn splice(doc: &Document, original: &[u8], baseline: &Document, extension: &str) -> Written {
    let options = WriteOptions { variant: Variant::from_extension(extension), ..WriteOptions::default() };
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &options).unwrap_or_else(|e| panic!("{e}"))
}

/// The reference application sets a whole part aside when `ValidationProperties` has no `ShowIgnored`, and says that a drawing was never checked when the time ends in `Z`.
#[test]
fn the_element_written_always_says_show_ignored_and_gives_the_time_with_no_zone() {
    for (show_ignored, written_as) in [(None, "0"), (Some(false), "0"), (Some(true), "1")] {
        let mut fresh = Document::new_blank();
        let v = Arc::make_mut(&mut fresh.validation);
        v.import_rule_set(a_set("Mine")).unwrap();
        v.properties = Some(Properties { last_validated: Some(Arc::from("2031-03-07T20:05:09Z")), show_ignored });
        let expected = format!(r#"<ValidationProperties LastValidated="2031-03-07T20:05:09" ShowIgnored="{written_as}"/>"#);
        // The model writer, of a drawing that was never a file.
        let by_model = write_with(&fresh, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(properties_element(&by_model.bytes), expected, "model writer");
        // A save into a file that had no part.
        let original = package(None);
        let (base, _) = read_ok(&original);
        let mut doc = base.clone();
        doc.validation = Arc::clone(&fresh.validation);
        assert_eq!(properties_element(&save(&doc, &original, &base)), expected, "splice");
    }
}

#[test]
fn a_part_in_the_old_form_is_written_right_at_the_next_save_with_no_edit_and_only_once() {
    let old = [
        (r#"<ValidationProperties/>"#, r#"<ValidationProperties ShowIgnored="0"/>"#),
        (
            r#"<ValidationProperties LastValidated="2026-12-24T17:29:58"/>"#,
            r#"<ValidationProperties LastValidated="2026-12-24T17:29:58" ShowIgnored="0"/>"#,
        ),
        (
            r#"<ValidationProperties LastValidated="2026-12-24T17:29:58Z"/>"#,
            r#"<ValidationProperties LastValidated="2026-12-24T17:29:58" ShowIgnored="0"/>"#,
        ),
        (
            r#"<ValidationProperties LastValidated="2026-12-24T17:29:58Z" ShowIgnored="1"/>"#,
            r#"<ValidationProperties LastValidated="2026-12-24T17:29:58" ShowIgnored="1"/>"#,
        ),
    ];
    for extension in ["vsdx", "vsdm", "vstx"] {
        for (had, written_as) in old {
            let original = package(Some(&part_with(had)));
            let (doc, _) = read_ok(&original);
            let first = splice(&doc, &original, &doc, extension);
            assert_eq!(properties_element(&first.bytes), written_as, "{extension} {had}");
            assert_eq!(read_ok(&first.bytes).0.validation.rule_sets, doc.validation.rule_sets, "{extension} {had}");
            // The next save starts from the drawing as it is, against what the first save wrote.
            let second = splice(&doc, &first.bytes, &first.document, extension);
            assert!(!second.rewritten.iter().any(|name| name == VALIDATION), "{extension} {had}: {:?}", second.rewritten);
            assert_eq!(part(&second.bytes, VALIDATION), part(&first.bytes, VALIDATION), "{extension} {had}");
        }
    }
}

#[test]
fn a_part_with_no_properties_or_in_the_right_form_is_kept_byte_for_byte_when_no_rule_changed() {
    for had in ["", r#"<ValidationProperties ShowIgnored="0"/>"#, r#"<ValidationProperties LastValidated="2026-12-24T17:29:58" ShowIgnored="1"/>"#] {
        let original = package(Some(&part_with(had)));
        let (doc, _) = read_ok(&original);
        for extension in ["vsdx", "vsdm", "vstx"] {
            let saved = splice(&doc, &original, &doc, extension);
            assert_eq!(part(&saved.bytes, VALIDATION), part(&original, VALIDATION), "{extension} {had}");
        }
    }
}

/// A drawing with a part in the old form, a thumbnail and, when `signed`, a signature.
fn old_form_with_thumbnail(signed: bool) -> Vec<u8> {
    let mut extra = Pkg::new()
        .part(VALIDATION, CT, part_with("<ValidationProperties/>"))
        .rel(DOC, "rId94", &format!("{VIS}validation"), "validation.xml")
        .part(THUMBNAIL, "image/x-emf", [3u8, 3, 3, 3])
        .rel("/", "rId10", &format!("{PK}thumbnail"), "docProps/thumbnail.emf");
    if signed {
        extra = extra.part("/_xmlsignatures/origin.sigs", "application/vnd.openxmlformats-package.digital-signature-origin", [4u8]).rel(
            "/",
            "rId12",
            SIGNATURE_ORIGIN,
            "_xmlsignatures/origin.sigs",
        );
    }
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

#[test]
fn putting_the_part_right_keeps_the_thumbnail_and_a_signed_file_is_told_that_its_signature_no_longer_holds() {
    for signed in [false, true] {
        let original = old_form_with_thumbnail(signed);
        let (doc, _) = read_ok(&original);
        let written = splice(&doc, &original, &doc, "vsdx");
        assert_eq!(properties_element(&written.bytes), r#"<ValidationProperties ShowIgnored="0"/>"#);
        let told = written.warnings.iter().any(|w| w.contains("signature no longer holds"));
        assert_eq!(told, signed, "{:?}", written.warnings);
        // The drawing did not change, so its picture is not stale: it goes only with a signature that fails, which is an edit of the file.
        assert_eq!(part(&written.bytes, THUMBNAIL).is_some(), !signed, "signed: {signed}");
    }
}
