//! The fuzz target `model_open` of `crates/engine/fuzz` run here: its law (`fuzz/src/model.rs`, included below) held to crafted files, and to BPMN models and
//! XPDL packages made of random elements.

#[path = "../../../../../../../crates/engine/fuzz/src/model.rs"]
mod law;

use diacraft_testkit_base::parts::Part;

#[test]
fn the_law_holds_for_crafted_files() {
    for text in [
        "",
        "<a/>",
        r#"<task id="a"/><task id="a"/><sequenceFlow sourceRef="a" targetRef="a"/>"#,
        r#"<laneSet><lane id="l"><flowNodeRef>a</flowNodeRef></lane></laneSet><task id="a"/><boundaryEvent attachedToRef="a"/>"#,
        "PK\u{3}\u{4}",
        "<svg content=\"",
        "<!DOCTYPE a><a/>",
    ] {
        for first in [0, 1, 2, 3, 16, 17, 18, 19, 253, 255] {
            law::model_open(&[&[first], text.as_bytes()].concat());
        }
    }
}

/// A root, elements of a process and shapes of its diagram, chosen at random.
#[test]
fn the_law_holds_for_models_made_of_elements() {
    const ELEMENTS: [&str; 20] = [
        r#"<task id="a" name="Check"/>"#,
        r#"<userTask id="b" default="f"/>"#,
        r#"<exclusiveGateway id="c" name="Is it there?"/>"#,
        r#"<startEvent id="d"><timerEventDefinition/></startEvent>"#,
        r#"<boundaryEvent id="e" attachedToRef="a"><messageEventDefinition/></boundaryEvent>"#,
        r#"<boundaryEvent attachedToRef="b"/>"#,
        r#"<subProcess id="s"><task id="x"/><sequenceFlow sourceRef="x" targetRef="a"/></subProcess>"#,
        r#"<textAnnotation id="n"><text>Look</text></textAnnotation>"#,
        r#"<group id="g"/>"#,
        r#"<dataObjectReference id="r" name="Order"/>"#,
        r#"<dataStoreReference id="t" name="Store"/>"#,
        r#"<sequenceFlow id="f" sourceRef="a" targetRef="b" name="go"/>"#,
        r#"<sequenceFlow sourceRef="b" targetRef="c"/>"#,
        r#"<sequenceFlow sourceRef="c" targetRef="a" name="again"/>"#,
        r#"<sequenceFlow sourceRef="a" targetRef="a"/>"#,
        r#"<sequenceFlow sourceRef="e" targetRef="b"/>"#,
        r#"<association id="h" sourceRef="n" targetRef="f"/>"#,
        r#"<association sourceRef="r" targetRef="h"/>"#,
        r#"<association sourceRef="t" targetRef="b" associationDirection="Both"/>"#,
        r#"<task><dataInputAssociation><sourceRef>r</sourceRef></dataInputAssociation></task>"#,
    ];
    const LANES: &str = r#"<laneSet><lane id="l" name="One"><flowNodeRef>a</flowNodeRef><flowNodeRef>c</flowNodeRef></lane><lane><flowNodeRef>b</flowNodeRef></lane></laneSet>"#;
    const PLANE: &str = r#"<d:BPMNDiagram><d:BPMNPlane>
        <d:BPMNShape bpmnElement="l"><c:Bounds x="0" y="0" width="400" height="90"/></d:BPMNShape><d:BPMNShape bpmnElement="a"><c:Bounds x="50" y="5" width="80" height="60"/></d:BPMNShape>
        <d:BPMNShape bpmnElement="b"><c:Bounds x="200" y="5" width="80" height="60"/></d:BPMNShape><d:BPMNShape bpmnElement="n"/>
        <d:BPMNEdge bpmnElement="f"><i:waypoint x="130" y="35"/><i:waypoint x="200" y="35"/></d:BPMNEdge><d:BPMNEdge bpmnElement="h"/></d:BPMNPlane></d:BPMNDiagram>"#;
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    for round in 0..40 {
        let mut text = String::from(
            r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI"><process id="p">"#,
        );
        if round % 2 == 0 {
            text.push_str(LANES);
        }
        for _ in 0..12 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(ELEMENTS[usize::try_from(state % 20).unwrap()]);
        }
        text.push_str("</process>");
        if round % 3 == 0 {
            text.push_str(PLANE);
        }
        text.push_str("</definitions>");
        law::model_open(&[&[0], text.as_bytes()].concat());
        assert!(diacraft_engine::bpmnfile::read_unattended(text.as_bytes(), "a.bpmn").unwrap().is_some(), "{text}");
    }
}

/// Elements of a process with the settings of other programs, some of which look like elements of the standard and of DiaCraft, and a diagram that has settings too. What they say is `s3cret`,
/// which no word about the file holds.
#[test]
fn the_law_holds_for_models_with_settings_of_other_programs() {
    const ELEMENTS: [&str; 12] = [
        r#"<task id="a" name="Check" o:topic="pay"><extensionElements><o:in k="1">s3cret</o:in></extensionElements></task>"#,
        r#"<userTask id="b" xmlns:o="urn:p" o:form="o:s3cret"><extensionElements><o:x xmlns:o="urn:q"/><n xmlns=""/></extensionElements></userTask>"#,
        r#"<exclusiveGateway id="c" o:w="1"/>"#,
        r#"<startEvent id="d"><timerEventDefinition o:w="1"><extensionElements><o:x/></extensionElements></timerEventDefinition></startEvent>"#,
        r#"<task id="e"><extensionElements><task id="g" name="s3cret"/><o:x><task id="g" name="s3cret"/><y:shapeData><y:row name="Evil" value="s3cret"/></y:shapeData></o:x></extensionElements></task>"#,
        r#"<task id="e"><multiInstanceLoopCharacteristics o:each="s3cret"/></task>"#,
        r#"<subProcess id="s"><extensionElements><o:x/></extensionElements><task id="x" o:w="1"/><sequenceFlow sourceRef="x" targetRef="a"/></subProcess>"#,
        r#"<textAnnotation id="n" o:w="1"><text>Look</text></textAnnotation>"#,
        r#"<dataObjectReference id="r" name="Order" dataObjectRef="i" o:w="1"/><dataObject id="i" o:w="2"><extensionElements><o:x/></extensionElements></dataObject>"#,
        r#"<sequenceFlow id="f" sourceRef="a" targetRef="b" name="go"><extensionElements><o:x>s3cret</o:x></extensionElements><conditionExpression o:w="1">x</conditionExpression></sequenceFlow>"#,
        r#"<association id="h" sourceRef="n" targetRef="f"><extensionElements><o:x/></extensionElements></association>"#,
        r#"<extensionElements><o:x>s3cret</o:x><!--s3cret--></extensionElements>"#,
    ];
    const PLANE: &str = r#"<d:BPMNDiagram o:w="1"><d:BPMNPlane o:w="2"><d:BPMNShape bpmnElement="a" o:tint="s3cret"><i:extension><o:x/></i:extension><c:Bounds x="50" y="5" width="80" height="60"/><d:BPMNLabel o:w="1"/></d:BPMNShape>
        <d:BPMNShape bpmnElement="b"><c:Bounds x="200" y="5" width="80" height="60"/></d:BPMNShape>
        <d:BPMNEdge bpmnElement="f" o:w="1"><i:extension><o:x/></i:extension><i:waypoint x="130" y="35"/><i:waypoint x="200" y="35"/></d:BPMNEdge></d:BPMNPlane></d:BPMNDiagram>"#;
    let mut state = 0x1656_67B1_9E37_79F9_u64;
    for round in 0..40 {
        let mut text = String::from(
            r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:o="urn:o" xmlns:y="urn:app.diacraft:extension" o:w="s3cret"><process id="p" o:days="30">"#,
        );
        for _ in 0..10 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(ELEMENTS[usize::try_from(state % 12).unwrap()]);
        }
        text.push_str("</process>");
        if round % 2 == 0 {
            text.push_str(PLANE);
        }
        text.push_str("</definitions>");
        law::model_open(&[&[0], text.as_bytes()].concat());
        let (doc, imported) = diacraft_engine::bpmnfile::read_unattended(text.as_bytes(), "a.bpmn").unwrap().unwrap();
        assert!(doc.diacraft_child_as_given("bpmn_settings").is_some(), "{text}");
        assert!(!diacraft_engine::import::what_changed(&imported).concat().contains("s3cret"), "{text}");
    }
}

/// Elements of a process with technical details, whose references lead to root elements, to each other and to nothing, and with elements of a process where a detail may stand. What the details
/// say is `s3cret`, which no word about the file holds.
#[test]
fn the_law_holds_for_models_with_technical_details() {
    const ROOTS: &str = r#"<import importType="urn:x" location="http://example.invalid/s3cret" namespace="urn:x"/><itemDefinition id="I" structureRef="o:s3cret"/><message id="M" name="Paid" itemRef="I"/><error id="X" errorCode="s3cret" structureRef="I"/><interface id="F" name="s3cret"><operation id="O" name="take"><inMessageRef>M</inMessageRef><errorRef>X</errorRef></operation></interface><timerEventDefinition id="Z"><timeDate>s3cret</timeDate></timerEventDefinition><message id="N" itemRef="N"/>"#;
    const ELEMENTS: [&str; 14] = [
        r#"<serviceTask id="a" name="Check" implementation="s3cret" operationRef="O" startQuantity="2"/>"#,
        r#"<userTask id="b"><documentation textFormat="text/s3cret">why</documentation><potentialOwner><resourceAssignmentExpression><formalExpression>s3cret</formalExpression></resourceAssignmentExpression></potentialOwner></userTask>"#,
        r#"<exclusiveGateway id="c" gatewayDirection="Mixed"/>"#,
        r#"<startEvent id="d" isInterrupting="false"><timerEventDefinition><timeCycle>s3cret</timeCycle></timerEventDefinition></startEvent>"#,
        r#"<startEvent id="d"><messageEventDefinition messageRef="M"><operationRef>O</operationRef></messageEventDefinition></startEvent>"#,
        r#"<intermediateThrowEvent id="e"><eventDefinitionRef>Z</eventDefinitionRef><compensateEventDefinition activityRef="a" waitForCompletion="false"/></intermediateThrowEvent>"#,
        r#"<task id="e"><property id="P" name="s3cret" itemSubjectRef="I"/><ioSpecification><dataInput id="In"/><inputSet><dataInputRefs>In</dataInputRefs></inputSet><outputSet/></ioSpecification></task>"#,
        r#"<task id="g"><ioSpecification><dataInput id="Q"><task id="s3cret" name="s3cret"/></dataInput><inputSet/><outputSet/></ioSpecification><property id="R"><laneSet/></property></task>"#,
        r#"<task id="g"><multiInstanceLoopCharacteristics behavior="One" oneBehaviorEventRef="Z"><loopCardinality>s3cret</loopCardinality></multiInstanceLoopCharacteristics></task>"#,
        r#"<callActivity id="h" calledElement="o:s3cret"/>"#,
        r#"<sequenceFlow id="f" sourceRef="a" targetRef="b" name="go" isImmediate="true"><conditionExpression language="urn:s3cret" evaluatesToTypeRef="I">x</conditionExpression></sequenceFlow>"#,
        r#"<dataObjectReference id="r" name="Order" dataObjectRef="i"/><dataObject id="i" itemSubjectRef="I"/>"#,
        r#"<property id="p1" name="s3cret" itemSubjectRef="none"/>"#,
        r#"<adHocSubProcess id="s" cancelRemainingInstances="false"><task id="x"/><completionCondition>s3cret</completionCondition></adHocSubProcess>"#,
    ];
    const PLANE: &str = r#"<d:BPMNDiagram documentation="s3cret"><d:BPMNPlane><d:BPMNShape bpmnElement="a"><c:Bounds x="50" y="5" width="80" height="60"/></d:BPMNShape>
        <d:BPMNShape bpmnElement="b"><c:Bounds x="200" y="5" width="80" height="60"/></d:BPMNShape>
        <d:BPMNEdge bpmnElement="f"><i:waypoint x="130" y="35"/><i:waypoint x="200" y="35"/></d:BPMNEdge></d:BPMNPlane></d:BPMNDiagram>"#;
    let mut state = 0x4A7C_15F3_9D2B_E681_u64;
    for round in 0..40 {
        let mut text = format!(
            r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:o="urn:o" expressionLanguage="urn:s3cret">{ROOTS}<process id="p" isExecutable="true" isClosed="true">"#
        );
        for _ in 0..10 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            text.push_str(ELEMENTS[usize::try_from(state % 14).unwrap()]);
        }
        text.push_str("</process>");
        if round % 2 == 0 {
            text.push_str(PLANE);
        }
        text.push_str("</definitions>");
        law::model_open(&[&[0], text.as_bytes()].concat());
        let (doc, imported) = diacraft_engine::bpmnfile::read_unattended(text.as_bytes(), "a.bpmn").unwrap().unwrap();
        assert!(doc.diacraft_child_as_given("bpmn_settings").is_some(), "{text}");
        assert!(!diacraft_engine::import::what_changed(&imported).concat().contains("s3cret"), "{text}");
        assert!(
            !doc.pages
                .iter()
                .flat_map(|page| page.shapes.walk())
                .any(|(shape, _)| shape.text.as_ref().is_some_and(|text| format!("{text:?}").contains("s3cret"))),
            "{text}"
        );
    }
}

/// Steps of a process, chosen at random, beside a set that a block opens, flows, a pool and associations of which one says no end. The file may give the steps places.
fn the_law_holds_for_packages_made_of_elements(part: Part) {
    const STEPS: [&str; 12] = [
        r#"<Activity Id="a" Name="Check"><Implementation><Task/></Implementation></Activity>"#,
        r#"<Activity Id="b"><Route GatewayType="Parallel"/></Activity>"#,
        r#"<Activity Id="c" Name="Order in"><Event><StartEvent Trigger="Timer"/></Event></Activity>"#,
        r#"<Activity Id="d"><Event><IntermediateEvent Trigger="Message" Target="a"/></Event></Activity>"#,
        r#"<Activity Id="e"><BlockActivity ActivitySetId="s"/></Activity>"#,
        r#"<Activity Id="g"><Implementation><SubFlow Id="p" View="EXPANDED"/></Implementation></Activity>"#,
        r#"<Activity Id="h" Name="Bill"><Implementation><Task><TaskUser/></Task></Implementation><NodeGraphicsInfos><NodeGraphicsInfo Width="100" Height="80" LaneId="L"><Coordinates XCoordinate="90" YCoordinate="40"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#,
        r#"<Activity Id="a"><Implementation><Task/></Implementation><NodeGraphicsInfos><NodeGraphicsInfo Width="100" Height="80"><Coordinates XCoordinate="300" YCoordinate="40"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#,
        r#"<Activity Id="e"><BlockActivity ActivitySetId="s" View="EXPANDED"/><NodeGraphicsInfos><NodeGraphicsInfo Width="300" Height="200"><Coordinates XCoordinate="500" YCoordinate="40"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#,
        r#"<Activity Id="d"><Event><IntermediateEvent Trigger="Timer" Target="h"/></Event><NodeGraphicsInfos><NodeGraphicsInfo><Coordinates XCoordinate="120" YCoordinate="110"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#,
        r#"<Activity Id="b"><Route/><NodeGraphicsInfos><NodeGraphicsInfo IsVisible="false"><Coordinates XCoordinate="0" YCoordinate="0"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>"#,
        r#"<Activity Id="z"><Event><EndEvent Result="Terminate"/></Event></Activity>"#,
    ];
    const POOL: &str = r#"<Pools><Pool Id="P" Name="Shop" Process="p"><Lanes><Lane Id="L" Name="Sales"/><Lane Id="M"/></Lanes><NodeGraphicsInfos><NodeGraphicsInfo Width="900" Height="300"><Coordinates XCoordinate="0" YCoordinate="0"/></NodeGraphicsInfo></NodeGraphicsInfos></Pool><Pool Id="Q"/></Pools><MessageFlows><MessageFlow Id="m" Source="a" Target="Q"/></MessageFlows>"#;
    const NOTE: &str = r#"<Associations><Association Id="k" Source="n" Target="a"/><Association Id="l" Source="n"><ConnectorGraphicsInfos><ConnectorGraphicsInfo><Coordinates XCoordinate="100" YCoordinate="400"/><Coordinates XCoordinate="140" YCoordinate="122"/></ConnectorGraphicsInfo></ConnectorGraphicsInfos></Association></Associations><Artifacts><Artifact Id="n" ArtifactType="Annotation" TextAnnotation="Look"/></Artifacts>"#;
    const SET: &str = r#"<ActivitySets><ActivitySet Id="s"><Activities><Activity Id="x"><NodeGraphicsInfos><NodeGraphicsInfo Width="60" Height="40"><Coordinates XCoordinate="560" YCoordinate="90"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity><Activity Id="y"/></Activities><Transitions><Transition Id="i" From="x" To="y"/></Transitions></ActivitySet></ActivitySets>"#;
    const FLOWS: &str = r#"<Transitions><Transition Id="f" From="a" To="b" Name="go"/><Transition Id="j" From="h" To="a"><ConnectorGraphicsInfos><ConnectorGraphicsInfo><Coordinates XCoordinate="190" YCoordinate="80"/><Coordinates XCoordinate="300" YCoordinate="80"/></ConnectorGraphicsInfo></ConnectorGraphicsInfos></Transition><Transition From="a" To="a"/><Transition From="d" To="none"/></Transitions>"#;
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let rounds: Vec<(u32, String)> = (0..40_u32)
        .map(|round| {
            let mut steps = String::new();
            for _ in 0..8 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                steps.push_str(STEPS[usize::try_from(state % 12).unwrap()]);
            }
            (round, steps)
        })
        .collect();
    for (round, steps) in part.of(rounds) {
        let (pool, note) = (if round % 2 == 0 { POOL } else { "" }, if round % 3 == 0 { NOTE } else { "" });
        let process = format!("{SET}<Activities>{steps}</Activities>{FLOWS}");
        law::model_open(&[&[3], process.as_bytes()].concat());
        let text = format!(
            r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2">{pool}{note}<WorkflowProcesses><WorkflowProcess Id="p">{process}</WorkflowProcess></WorkflowProcesses></Package>"#
        );
        law::model_open(&[&[2], text.as_bytes()].concat());
        assert!(diacraft_engine::bpmnfile::xpdl::read_unattended(text.as_bytes(), "a.xpdl").unwrap().is_some(), "{text}");
    }
}
diacraft_testkit_base::in_parts!(the_law_holds_for_packages_made_of_elements: part_1, part_2, part_3);
