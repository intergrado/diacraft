use diacraft_container::xml::parse;

use super::*;
use crate::schema::{Form, Kind, element};

/// What the test says of `text`, an element whose names without a prefix are the model's. `x` is another program's prefix.
fn tested(text: &str) -> Result<(), Unfit> {
    let el = held(text);
    test(&el, element(el.local()).unwrap())
}

/// `text` with the declarations of the model, of another program, and of the instances of a schema.
fn held(text: &str) -> El {
    let end = text.find(['>', ' ', '/']).unwrap();
    let (name, rest) = text.split_at(end);
    let spaces = format!(r#"xmlns="{MODEL}" xmlns:bpmn="{MODEL}" xmlns:x="urn:x" xmlns:xsi="{INSTANCE}""#);
    parse(format!("{name} {spaces}{rest}").as_bytes()).unwrap()
}

/// What the test says of `text` as a child of the element called `of`.
fn as_child(of: &str, text: &str) -> Result<(), Unfit> {
    let el = held(text);
    test_child(&el, element(of).unwrap().child(el.local()).unwrap().1)
}

#[track_caller]
fn all_fit(texts: &[&str]) {
    for text in texts {
        assert_eq!(tested(text), Ok(()), "{text}");
    }
}

#[track_caller]
fn none_fits(why: Unfit, texts: &[&str]) {
    for text in texts {
        assert_eq!(tested(text), Err(why), "{text}");
    }
}

#[test]
fn bpmndet_r24_what_the_schema_lets_stand_fits() {
    all_fit(&[
        r#"<itemDefinition id="Item" structureRef="x:Order" isCollection="1" itemKind="Physical"/>"#,
        r#"<message id="m" name="" itemRef="x:Item"><documentation>a <b xmlns="urn:h">c</b> d</documentation></message>"#,
        r#"<import namespace="any thing" location="" importType="://"/>"#,
        r#"<interface name="i"><operation name="o"><inMessageRef>m</inMessageRef><errorRef>a</errorRef></operation></interface>"#,
        r#"<ioSpecification><dataInput/><dataInput id="b"/><inputSet><dataInputRefs> b </dataInputRefs></inputSet><outputSet/></ioSpecification>"#,
        r#"<timerEventDefinition><timeDate xsi:type="tFormalExpression" language="" evaluatesToTypeRef="x:D">1</timeDate></timerEventDefinition>"#,
        r#"<timerEventDefinition><timeCycle xsi:type="bpmn:tFormalExpression">R3/PT1H</timeCycle></timerEventDefinition>"#,
        r#"<dataInputAssociation><targetRef>in</targetRef><assignment><from>a</from><to>b</to></assignment></dataInputAssociation>"#,
        r#"<complexBehaviorDefinition><condition/><event><signalEventDefinition/></event></complexBehaviorDefinition>"#,
        r#"<resourceAssignmentExpression><formalExpression>x</formalExpression></resourceAssignmentExpression>"#,
        "<script>a &lt; b</script>",
    ]);
}

/// The wrong values, one of each type.
#[test]
fn bpmndet_v16_a_value_that_is_none_of_its_type_does_not_fit() {
    none_fits(
        Unfit::Value,
        &[
            r#"<userTask completionQuantity="two"/>"#,
            r#"<process isClosed="maybe"/>"#,
            r#"<multiInstanceLoopCharacteristics behavior="Some"/>"#,
            r#"<participantMultiplicity minimum="2147483648"/>"#,
            r#"<message id="1"/>"#,
            r#"<message itemRef="a b"/>"#,
            r#"<itemDefinition structureRef=""/>"#,
            r#"<inputSet><dataInputRefs>x:a</dataInputRefs></inputSet>"#,
            r#"<inputSet><dataInputRefs/></inputSet>"#,
        ],
    );
}

#[test]
fn a_child_stands_in_its_place_and_no_oftener_than_it_may() {
    let timer = |children: &str| tested(&format!("<timerEventDefinition>{children}</timerEventDefinition>"));
    assert_eq!(timer("<timeDate>a</timeDate><timeCycle>b</timeCycle>"), Err(Unfit::Many), "the schema lets one of them stand");
    assert_eq!(timer("<timeDate>a</timeDate><timeDate>b</timeDate>"), Err(Unfit::Many));
    none_fits(
        Unfit::Order,
        &[
            "<message><extensionElements/><documentation/></message>",
            "<ioSpecification><dataOutput/><dataInput/><inputSet/><outputSet/></ioSpecification>",
            "<dataInputAssociation><targetRef>a</targetRef><sourceRef>b</sourceRef></dataInputAssociation>",
        ],
    );
    none_fits(
        Unfit::Child,
        &[
            "<message><task/></message>",
            "<message><nothing/></message>",
            "<operation name='o'><inMessageRef>m</inMessageRef><operation name='p'/></operation>",
            "<script><flowNode/></script>",
            "<message><extensionElements><message/></extensionElements></message>",
            "<inputSet><dataInputRefs><dataInput/></dataInputRefs></inputSet>",
        ],
    );
    none_fits(Unfit::Many, &["<documentation><x:a/><x:b/></documentation>", "<message><extensionElements/><extensionElements/></message>"]);
}

#[test]
fn what_the_schema_requires_is_there() {
    none_fits(
        Unfit::Missing,
        &[
            r#"<import namespace="n" location="l"/>"#,
            "<ioSpecification><inputSet/></ioSpecification>",
            "<ioSpecification><outputSet/></ioSpecification>",
            r#"<interface name="i"/>"#,
            "<dataInputAssociation/>",
            "<dataInputAssociation><sourceRef>a</sourceRef><transformation/></dataInputAssociation>",
            "<assignment><from/></assignment>",
            "<assignment><to/></assignment>",
            // The fault may stand further in.
            r#"<interface name="i"><operation name="o"/></interface>"#,
        ],
    );
}

/// A role names a resource with what it asks of that, or has an expression in place of both.
#[test]
fn a_role_has_a_resource_or_an_expression() {
    let role = |children: &str| tested(&format!("<potentialOwner>{children}</potentialOwner>"));
    let binding = r#"<resourceParameterBinding parameterRef="p"><expression>x</expression></resourceParameterBinding>"#;
    let expression = "<resourceAssignmentExpression><expression/></resourceAssignmentExpression>";
    for children in ["", "<resourceRef>r</resourceRef>", expression, &format!("<resourceRef>r</resourceRef>{binding}{binding}")] {
        assert_eq!(role(children), Ok(()), "{children}");
    }
    assert_eq!(role(binding), Err(Unfit::Child));
    assert_eq!(role(&format!("<resourceRef>r</resourceRef>{expression}")), Err(Unfit::Child));
    assert_eq!(role(&format!("<resourceRef>r</resourceRef>{binding}{expression}")), Err(Unfit::Child));
    assert_eq!(role(&format!("<documentation/>{expression}")), Ok(()));
}

#[test]
fn an_attribute_that_the_element_does_not_have_does_not_fit() {
    none_fits(
        Unfit::Attribute,
        &[
            r#"<message date="x"/>"#,
            r#"<message bpmn:name="x"/>"#,
            r#"<script scriptFormat="x"/>"#,
            r#"<timerEventDefinition><timeDate name="x"/></timerEventDefinition>"#,
            r#"<inputSet><dataInputRefs id="x">a</dataInputRefs></inputSet>"#,
        ],
    );
}

#[test]
fn a_text_stands_only_where_one_may() {
    let inside = "<ioSpecification>a<inputSet/><outputSet/></ioSpecification>";
    none_fits(Unfit::Text, &["<message>a</message>", inside, "<endPoint><![CDATA[a]]></endPoint>"]);
    all_fit(&["<message> \n </message>", "<message><!--a--><?b c?></message>"]);
}

/// The settings of other programs are passed over wherever they stand, and are as valid as they came.
#[test]
fn what_is_another_programs_is_passed_over() {
    all_fit(&[
        r#"<message x:a="b" xml:space="preserve"/>"#,
        r#"<message><extensionElements>text<x:a completionQuantity="two"><message a="x"/></x:a><b xmlns=""/></extensionElements></message>"#,
        r#"<message><x:a><task/></x:a></message>"#,
    ]);
}

/// An element may say that it is of a type which extends the one that may stand there, and has the children of that then.
#[test]
fn an_element_may_be_of_a_type_that_extends_its_own() {
    let timer = |kind: &str, more: &str| tested(&format!(r#"<timerEventDefinition><timeDate xsi:type="{kind}"{more}/></timerEventDefinition>"#));
    assert_eq!(timer("bpmn:tFormalExpression", r#" language="l""#), Ok(()));
    assert_eq!(timer("bpmn:tExpression", r#" language="l""#), Err(Unfit::Attribute), "only a formal one names its language");
    for kind in ["bpmn:tTask", "bpmn:tNothing", "bpmn:formalExpression", "x:tFormalExpression", "none:tExpression", "", "t", "bpmn:t"] {
        assert_eq!(timer(kind, ""), Err(Unfit::Type), "{kind:?}");
    }
    assert_eq!(as_child("lane", r#"<partitionElement/>"#), Err(Unfit::Type), "nothing is of the basic type itself");
    assert_eq!(as_child("lane", r#"<partitionElement xsi:type="tBaseElement"/>"#), Err(Unfit::Type));
    assert_eq!(as_child("lane", r#"<partitionElement xsi:type="tResource" name="r"/>"#), Ok(()));
    assert_eq!(as_child("lane", r#"<partitionElement xsi:type="tInputOutputSpecification"/>"#), Err(Unfit::Missing));
}

#[test]
fn a_child_that_is_a_value_is_tested_as_one() {
    assert_eq!(as_child("messageEventDefinition", "<operationRef>x:o</operationRef>"), Ok(()));
    assert_eq!(as_child("messageEventDefinition", "<operationRef>o<!--c-->p</operationRef>"), Ok(()));
    assert_eq!(as_child("messageEventDefinition", "<operationRef>o p</operationRef>"), Err(Unfit::Value));
    assert_eq!(as_child("messageEventDefinition", "<operationRef><x:o/>o</operationRef>"), Err(Unfit::Child));
    assert_eq!(as_child("multiInstanceLoopCharacteristics", r#"<inputDataItem id="i" name="n"/>"#), Ok(()));
    let place = element("lane").unwrap().child("flowNodeRef").unwrap().1;
    assert_eq!(place.holds, Holds::Value(Form::Bare(Kind::Any)));
}

/// The walk leaves every declaration of the element behind it, whether it came to the end or stopped at a fault.
#[test]
fn a_walk_leaves_the_names_as_they_were() {
    let good = held(r#"<message><documentation xmlns:y="urn:y"><y:a/></documentation></message>"#);
    let bad = held(r#"<message><documentation xmlns:y="urn:y" a="b"><y:a/></documentation></message>"#);
    let place = element("definitions").unwrap().child("message").unwrap().1;
    let mut names = Names::default();
    names.bind("y", "urn:outer");
    assert_eq!(test_within(&good, place, &mut names), Ok(()));
    assert_eq!(test_within(&bad, place, &mut names), Err(Unfit::Attribute));
    assert_eq!((names.binding("y"), names.binding("bpmn"), names.binding("")), (Some("urn:outer"), None, None));
}

/// Twice the children cost twice the work, and an element as deep as the reader lets one be ends.
#[test]
fn the_work_grows_with_the_children_alone() {
    let steps = |count: usize| {
        let inputs = r#"<dataInput xmlns:y="urn:y"/>"#.repeat(count);
        let el = held(&format!("<ioSpecification>{inputs}<inputSet/><outputSet/></ioSpecification>"));
        let mut names = Names::default();
        let place = element("process").unwrap().child("ioSpecification").unwrap().1;
        assert_eq!(test_within(&el, place, &mut names), Ok(()));
        names.steps
    };
    let (one, two) = (steps(500), steps(1_000));
    assert!(two <= one.saturating_mul(22) / 10, "{one} {two}");
    let deep = format!("<documentation>{}{}</documentation>", "<documentation>".repeat(120), "</documentation>".repeat(120));
    all_fit(&[&deep]);
}
