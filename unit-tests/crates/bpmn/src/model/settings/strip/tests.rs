use diacraft_container::xml::parse;

use super::*;
use crate::model::Of;

const DETAILS: &str = concat!(
    r#"<details xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:a="urn:a" "#,
    r#"xsi:type="bpmn:tExpression" a:x="1" plain="2"><bpmn:property id="p" a:y="3"><bpmn:extensionElements><a:n/></bpmn:extensionElements></bpmn:property></details>"#
);

#[test]
fn what_other_programs_have_goes_and_the_types_of_the_standard_stay() {
    let part =
        Part { attributes: vec![("a:z".to_owned(), "4".to_owned())], details: Some(parse(DETAILS.as_bytes()).unwrap()), ..Part::new(Of::Element) };
    let less = part.without_settings();
    assert!(less.attributes.is_empty() && less.content.is_empty());
    let details = less.details.unwrap();
    assert_eq!((details.attr("a:x"), details.attr("plain"), details.attr("xsi:type")), (None, Some("2"), Some("bpmn:tExpression")));
    let property = details.elements().next().unwrap();
    assert_eq!((property.attr("a:y"), property.attr("id"), property.elements().count()), (None, Some("p"), 0));
}
