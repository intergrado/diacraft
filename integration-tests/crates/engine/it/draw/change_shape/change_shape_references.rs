//! What holds the `ID` of a shape in a form of its own goes on naming it when Change Shape gives it another (`docs/commands/shapes.md` "The shape's `ID`").

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::change_shape_ids::{formula, id_on, near, now_of, set_formula, value};
use crate::draw::group::metafile_convert::{convert, group_id, inserted, v30_emf};
use crate::draw::relayout::org_families::three_levels;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run};

/// The sub-address and the kind of each link of shape `id` of page `page`.
fn links(s: &mut Session, page: u32, id: u32) -> Vec<(String, String)> {
    let text = |link: &Json, of: &str| link[of].as_str().unwrap_or_default().to_owned();
    run(s, "hyperlink.list", json!({"page": page, "id": id}))["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| (text(l, "sub_address"), text(l, "kind")))
        .collect()
}

fn to_shape(sub_address: &str) -> (String, String) {
    (sub_address.to_owned(), "shape".to_owned())
}

/// The issues of the drawing on a shape for the rule `name_u`, the ignored ones too: each the shape and whether it is ignored.
fn issues_of(s: &mut Session, name_u: &str) -> Vec<(u32, bool)> {
    let all = run(s, "process.issues", json!({"show_ignored": true}))["issues"].as_array().unwrap().clone();
    let shape = |issue: &Json| u32::try_from(issue["shape"].as_u64().unwrap()).unwrap();
    all.iter().filter(|issue| issue["name_u"] == name_u).map(|issue| (shape(issue), issue["ignored"] == true)).collect()
}

#[test]
fn spaces_around_bangs_keep_the_width_of_the_shape_on_the_other_page() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    run(&mut s, "page.add", json!({"name": "Other"}));
    let first = id_on(&mut s, 2, "rectangle", 2.0, 3.0);
    assert_eq!(first, a);
    set_formula(&mut s, 2, first, "Width", "73 mm");
    id_on(&mut s, 2, "rectangle", 4.0, 3.0);
    let third = id_on(&mut s, 2, "rectangle", 6.0, 3.0);
    set_formula(&mut s, 2, third, "Width", "58 mm");
    let text = format!("Pages[Other]! Sheet.{a}!Width");
    set_formula(&mut s, 1, b, "Width", &text);
    let had = value(doc(&s), 1, b, "Width");
    let r = run(&mut s, "shape.change", json!({"page": 1, "ids": [a], "master": "ellipse"}));
    assert_eq!(now_of(&r, a), third);
    assert_eq!(formula(doc(&s), 1, b, "Width"), Some(text));
    assert!(near(value(doc(&s), 1, b, "Width"), had));
}

/// A link goes to the result of a change by the new `ID`, whether it named the old shape by its `ID` or by a name that went with it. Catches a link left on a shape that is gone, on the
/// same page and on another, and a rewritten link to another shape, to a page, of a web address or of a formula that a person wrote.
#[test]
fn a_link_to_a_changed_shape_goes_to_the_result() {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let second = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    let holder = drop_shape(&mut s, "ellipse", 8.0, 2.0);
    run(&mut s, "page.add", json!({"name": "Two"}));
    let away = id_on(&mut s, 2, "ellipse", 3.0, 3.0);
    let other = format!("Page-1/Sheet.{second}");
    let rows = json!([
        {"sub_address": "Page-1/Rectangle"}, {"sub_address": format!("Page-1/Sheet.{target}")}, {"sub_address": other}, {"sub_address": "Two"},
        {"address": "https://example.org/", "sub_address": "Page-1/Rectangle"}, {"sub_address": "Nowhere"}
    ]);
    run(&mut s, "hyperlink.set", json!({"page": 1, "id": holder, "links": rows}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": holder, "cell": "Hyperlink.Row_6.SubAddress", "formula": "=\"Page-1/\"&\"Rectangle\""}));
    run(&mut s, "hyperlink.set", json!({"page": 2, "id": away, "links": [{"sub_address": "Page-1/Rectangle"}]}));
    let (near, far) = (links(&mut s, 1, holder), links(&mut s, 2, away));
    let before = doc(&s).clone();
    let said = run(&mut s, "shape.change", json!({"page": 1, "ids": [target], "master": "diamond"}));
    let result = format!("Page-1/Sheet.{}", now_of(&said, target));
    let now = links(&mut s, 1, holder);
    assert_eq!(now[..2], [to_shape(&result), to_shape(&result)], "by the name and by the ID");
    assert_eq!(now[2..5], near[2..5], "a link to another shape, to a page and of the web");
    assert_eq!(now[5].0, near[5].0, "a formula of a person's own");
    assert_eq!(links(&mut s, 2, away), [to_shape(&result)], "a link of another page");
    check_session(&s).unwrap();
    run(&mut s, "page.rename", json!({"id": 1, "name": "First"}));
    assert_eq!(links(&mut s, 2, away), [to_shape(&result.replace("Page-1", "First"))], "the link still follows the page's name");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives the links back with the shape");
    assert_eq!((links(&mut s, 1, holder), links(&mut s, 2, away)), (near, far));
}

/// A name that a person gave stays on the result, so a link by it goes there as it is written.
#[test]
fn a_link_by_a_name_that_the_result_keeps_is_not_written_again() {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let holder = drop_shape(&mut s, "ellipse", 6.0, 2.0);
    run(&mut s, "shape.rename", json!({"id": target, "name": "Front door"}));
    run(&mut s, "hyperlink.set", json!({"id": holder, "links": [{"sub_address": "Page-1/Front door"}]}));
    run(&mut s, "shape.change", json!({"ids": [target], "master": "diamond"}));
    assert_eq!(links(&mut s, 1, holder), [to_shape("Page-1/Front door")]);
}

#[test]
fn a_link_to_a_picture_goes_to_the_group_it_is_converted_to() {
    let (mut s, _dir, picture) = inserted(&v30_emf());
    let holder = drop_shape(&mut s, "ellipse", 8.0, 2.0);
    run(&mut s, "hyperlink.set", json!({"id": holder, "links": [{"sub_address": format!("Page-1/Sheet.{picture}")}]}));
    let answer = convert(&mut s, &[picture]);
    assert_eq!(links(&mut s, 1, holder), [to_shape(&format!("Page-1/Sheet.{}", group_id(&answer, 0)))]);
}

/// A change of the family keeps the `ID` of each position and gives an automatic name again.
#[test]
fn a_link_to_a_position_by_its_name_goes_to_it_after_a_change_of_the_charts_family() {
    let mut s = blank_session();
    let [_, _, report] = three_levels(&mut s);
    let name = |s: &Session| doc(s).page(1).unwrap().shapes.iter().find(|shape| shape.id == report).unwrap().name.as_deref().unwrap().to_owned();
    let was = name(&s);
    let holder = drop_shape(&mut s, "ellipse", 1.0, 1.0);
    let by_id = format!("Page-1/Sheet.{report}");
    run(&mut s, "hyperlink.set", json!({"id": holder, "links": [{"sub_address": format!("Page-1/{was}")}, {"sub_address": by_id}]}));
    run(&mut s, "orgchart.change_family", json!({"family": "compact", "layout": false}));
    assert_ne!(name(&s), was, "the other family's card for a position has another name");
    assert_eq!(links(&mut s, 1, holder), [to_shape(&by_id), to_shape(&by_id)]);
}

/// An issue that a person ignored stays ignored on the result, in the list and after a new check. Catches an issue left on the old `ID`, which selects nothing and comes back.
#[test]
fn an_ignored_issue_of_a_changed_shape_stays_ignored_on_the_result() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = doc(&s).first_foreground_page().unwrap().id;
    let [alone, other] = [2.0, 6.0].map(|x| id_on(&mut s, page, "process", x, 4.0));
    run(&mut s, "process.check_diagram", json!({}));
    let of_alone = run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().iter().find(|i| i["shape"] == alone).unwrap().clone();
    let rule = of_alone["name_u"].as_str().unwrap().to_owned();
    run(&mut s, "process.ignore_issue", json!({"issue": of_alone["id"]}));
    let mut wanted = issues_of(&mut s, &rule);
    assert!(wanted.contains(&(alone, true)) && wanted.contains(&(other, false)), "{wanted:?}");
    let said = run(&mut s, "shape.change", json!({"page": page, "ids": [alone], "master": "decision"}));
    let now = now_of(&said, alone);
    for issue in wanted.iter_mut().filter(|(shape, _)| *shape == alone) {
        issue.0 = now;
    }
    assert_eq!(issues_of(&mut s, &rule), wanted, "the issues list the result");
    run(&mut s, "process.check_diagram", json!({}));
    let again = issues_of(&mut s, &rule);
    assert!(again.contains(&(now, true)) && again.contains(&(other, false)), "after a new check: {again:?}");
}

/// An ignored issue holds for its rule and not for the shape: a rule that only the new kind breaks, and one that was broken and not ignored, are raised on the result. Catches an
/// ignore that every rule of the changed shape takes.
#[test]
fn a_rule_that_only_the_result_breaks_is_not_ignored_with_the_one_that_was() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = doc(&s).first_foreground_page().unwrap().id;
    let was = id_on(&mut s, page, "process", 2.0, 4.0);
    run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(issues_of(&mut s, "UnconnectedShape"), [(was, false)]);
    assert_eq!(issues_of(&mut s, "StartWithoutTerminator"), [(was, false)]);
    assert!(issues_of(&mut s, "TooFewOutConns").is_empty(), "the rule is for a decision");
    let all = run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().clone();
    let unconnected = all.iter().find(|issue| issue["name_u"] == "UnconnectedShape").unwrap();
    run(&mut s, "process.ignore_issue", json!({"issue": unconnected["id"]}));
    let said = run(&mut s, "shape.change", json!({"page": page, "ids": [was], "master": "decision"}));
    let now = now_of(&said, was);
    run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(issues_of(&mut s, "UnconnectedShape"), [(now, true)], "the ignored one");
    assert_eq!(issues_of(&mut s, "TooFewOutConns"), [(now, false)], "the rule that the process did not break");
    assert_eq!(issues_of(&mut s, "StartWithoutTerminator"), [(now, false)], "the rule that both break");
}
