//! The law of the readers of process models for any bytes, and the BPMN files the fuzzer's bytes stand for; [`xpdl`] has the packages, and [`write`] the law of the writer. The crate's tests
//! include this file (`integration-tests/crates/bpmn/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the case count is bounded and fits in a u64"
)]

mod details;
pub mod settings;
pub mod write;
pub mod xpdl;

use diacraft_bpmn::model::{End, Frame, Label, LinkKind, Page, Place, Point};
use diacraft_bpmn::notes::xpdl_class::DETAILS_LEFT_OUT;
use diacraft_bpmn::{
    CASES_KEPT, Drawing, Error, ErrorKind, MAX_COORDINATE, MAX_LANES, MAX_LINKS, MAX_NODES, MAX_PAGES, MAX_POOLS, MAX_ROWS_EACH,
    MAX_SUB_PROCESS_DEPTH, MAX_TEXT_CHARS, MAX_WAYPOINTS_EACH, Named, read,
};

/// How many kinds of detail an XPDL file can hold.
const DETAILS_KEPT: usize = 14;

/// What a read may hold: enough for any small file, so that a refusal for memory is a finding.
const ROOM: usize = 256 << 20;

/// Most characters of a refusal.
const REFUSAL_CHARS: usize = 500;

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:o="urn:o" xmlns:y="urn:app.diacraft:extension" xmlns:v="http://www.bpsim.org/schemas/2.0" xmlns:w="http://www.bpsim.org/schemas/1.0" id="z" targetNamespace="urn:t">"#;

/// The pieces a byte below their number stands for: elements of every kind, whose ids are few so that references meet, and tags that open and close.
pub const PIECES: &[&str] = &[
    "<process id=\"p\">",
    "<process id=\"q\" name=\"Q\">",
    "</process>",
    "<collaboration id=\"k\">",
    "</collaboration>",
    "<participant id=\"P\" name=\"Shop\" processRef=\"p\"/>",
    "<participant id=\"R\" processRef=\"q\"><participantMultiplicity/></participant>",
    "<participant id=\"N\"/>",
    "<messageFlow id=\"m\" sourceRef=\"a\" targetRef=\"N\"/>",
    "<laneSet><lane id=\"L\" name=\"L\"><flowNodeRef>a</flowNodeRef></lane><lane id=\"M\"><flowNodeRef>b</flowNodeRef></lane></laneSet>",
    "<laneSet><lane id=\"L\"><childLaneSet><lane id=\"M\"/></childLaneSet></lane></laneSet>",
    "<task id=\"a\" name=\"A\"/>",
    "<userTask id=\"b\" default=\"f\"><documentation>why</documentation></userTask>",
    "<scriptTask id=\"a\"><script>x</script></scriptTask>",
    "<receiveTask id=\"b\" instantiate=\"true\"/>",
    "<subProcess id=\"s\">",
    "</subProcess>",
    "<transaction id=\"s\"/>",
    "<adHocSubProcess id=\"s\" ordering=\"Sequential\"/>",
    "<callActivity id=\"b\" calledElement=\"q\"/>",
    "<globalUserTask id=\"b\"/>",
    "<startEvent id=\"a\"><timerEventDefinition/></startEvent>",
    "<startEvent id=\"a\"><eventDefinitionRef>z</eventDefinitionRef></startEvent>",
    "<signalEventDefinition id=\"z\"/>",
    "<endEvent id=\"b\"><terminateEventDefinition/><messageEventDefinition/></endEvent>",
    "<boundaryEvent id=\"e\" attachedToRef=\"a\" cancelActivity=\"0\"/>",
    "<boundaryEvent id=\"e\" attachedToRef=\"e\"/>",
    "<exclusiveGateway id=\"g\" default=\"f\"/>",
    "<eventBasedGateway id=\"g\" instantiate=\"1\" eventGatewayType=\"Parallel\"/>",
    "<dataObject id=\"o\" isCollection=\"true\"/>",
    "<dataObjectReference id=\"r\" name=\"R\" dataObjectRef=\"o\"><dataState name=\"old\"/></dataObjectReference>",
    "<dataStore id=\"y\" name=\"Y\"/>",
    "<dataStoreReference id=\"r\" dataStoreRef=\"y\"/>",
    "<task id=\"b\"><dataInputAssociation id=\"h\"><sourceRef>r</sourceRef><targetRef>none</targetRef></dataInputAssociation></task>",
    "<textAnnotation id=\"n\"><text>Look</text></textAnnotation>",
    "<association id=\"h\" sourceRef=\"n\" targetRef=\"f\" associationDirection=\"Both\"/>",
    "<association id=\"h\" sourceRef=\"h\" targetRef=\"a\"/>",
    "<category name=\"C\"><categoryValue id=\"v\" value=\"V\"/></category>",
    "<group id=\"g\" categoryValueRef=\"v\"/>",
    "<sequenceFlow id=\"f\" sourceRef=\"a\" targetRef=\"b\" name=\"go\"/>",
    "<sequenceFlow id=\"f\" sourceRef=\"b\" targetRef=\"a\"><conditionExpression>x</conditionExpression></sequenceFlow>",
    "<sequenceFlow id=\"f\" sourceRef=\"a\" targetRef=\"a\"/>",
    "<sequenceFlow id=\"f\" sourceRef=\"g\" targetRef=\"o:a\"/>",
    "<d:BPMNDiagram name=\"D\"><d:BPMNPlane bpmnElement=\"p\">",
    "<d:BPMNDiagram resolution=\"72\"><d:BPMNPlane bpmnElement=\"k\">",
    "<d:BPMNDiagram resolution=\"1e9\"><d:BPMNPlane bpmnElement=\"s\">",
    "</d:BPMNPlane></d:BPMNDiagram>",
    "<d:BPMNShape id=\"Sa\" bpmnElement=\"a\"><c:Bounds x=\"1\" y=\"2\" width=\"30\" height=\"40\"/></d:BPMNShape>",
    "<d:BPMNShape id=\"Sb\" bpmnElement=\"b\"><c:Bounds x=\"-1e6\" y=\"1e6\" width=\"1e6\" height=\"0\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"b\"><c:Bounds x=\"NaN\" y=\"9\" width=\"inf\" height=\"-3\"/></d:BPMNShape>",
    "<d:BPMNShape id=\"Ss\" bpmnElement=\"s\" isExpanded=\"true\"><c:Bounds x=\"0\" y=\"0\" width=\"99\" height=\"99\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"P\" isHorizontal=\"false\"><c:Bounds x=\"0\" y=\"0\" width=\"300\" height=\"90\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"L\"><c:Bounds x=\"30\" y=\"0\" width=\"270\" height=\"40\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"M\"><c:Bounds x=\"30\" y=\"40\" width=\"270\" height=\"50\"/></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"none\"/>",
    "<d:BPMNEdge id=\"Ef\" bpmnElement=\"f\" sourceElement=\"Sa\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"9\" y=\"0\"/><i:waypoint x=\"9\" y=\"9\"/></d:BPMNEdge>",
    "<d:BPMNEdge bpmnElement=\"f\"><i:waypoint x=\"0\" y=\"z\"/></d:BPMNEdge>",
    "<d:BPMNEdge bpmnElement=\"h\" targetElement=\"Ef\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"0\" y=\"0\"/></d:BPMNEdge>",
    "<d:BPMNEdge bpmnElement=\"m\" messageVisibleKind=\"initiating\"/>",
    "<extensionElements><o:x/></extensionElements>",
    "<task id=\"a\"><extensionElements><o:x/><y:shapeData><y:row name=\"Cost\" type=\"number\" value=\"12.5\"/><y:row name=\"BpmnTaskType\" value=\"User\"/></y:shapeData></extensionElements></task>",
    "<extensionElements><y:pageData><y:row name=\"BpmnVersion\" value=\"1\" hidden=\"no\"/><y:row/></y:pageData><y:shapeData><y:row name=\"=x\" ask=\"1\"/></y:shapeData></extensionElements>",
    "<callActivity id=\"b\"><extensionElements><y:shapeData><y:row name=\"BpmnActivityType\" value=\"Sub-Process\"/></y:shapeData></extensionElements></callActivity>",
    "<intermediateThrowEvent id=\"b\"/>",
    "<d:BPMNDiagram id=\"D\"><d:BPMNPlane bpmnElement=\"p\" y:pageX=\"-5\" y:pageY=\"0\" y:pageWidth=\"816\" y:pageHeight=\"0.001\"><i:extension><y:x/></i:extension>",
    "<d:BPMNDiagram resolution=\"1\"><d:BPMNPlane bpmnElement=\"k\" y:pageX=\"1e6\" y:pageY=\"-1e6\" y:pageWidth=\"1e6\" y:pageHeight=\"1e6\">",
    "<d:BPMNDiagram><d:BPMNPlane bpmnElement=\"p\" y:pageX=\"1\" y:pageY=\"NaN\" y:pageWidth=\"1\" y:pageHeight=\"-1\">",
    "<d:BPMNEdge bpmnElement=\"h\" y:name=\"see\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"5\" y=\"0\"/></d:BPMNEdge>",
    "<choreography id=\"w\"/>",
    "<import location=\"x\"/>",
    "<multiInstanceLoopCharacteristics><loopCardinality>3</loopCardinality></multiInstanceLoopCharacteristics>",
    "text &amp; more ",
    "<message id=\"M\" name=\"Bill\"/>",
    "<messageFlow id=\"m\" sourceRef=\"a\" targetRef=\"P\" messageRef=\"M\"/>",
    "<d:BPMNShape id=\"Sr\" bpmnElement=\"r\"><c:Bounds x=\"9\" y=\"9\" width=\"30\" height=\"40\"/></d:BPMNShape>",
    "<d:BPMNEdge id=\"X_di\" sourceElement=\"Sr\" targetElement=\"Ef\" y:name=\"on\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"9\" y=\"4\"/></d:BPMNEdge>",
    "<d:BPMNEdge sourceElement=\"Ef\" targetElement=\"Sr\"/>",
    "<d:BPMNEdge id=\"Em\" bpmnElement=\"m\" messageVisibleKind=\"non_initiating\"><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"9\" y=\"0\"/></d:BPMNEdge>",
    "<process id=\"p\" isExecutable=\"true\"><startEvent id=\"a\"><timerEventDefinition><timeDate>x</timeDate></timerEventDefinition></startEvent><property id=\"x\" name=\"y\"/></process>",
    "<relationship type=\"BPSimData\"><extensionElements><v:BPSimData><v:Scenario id=\"S\"><v:ElementParameters elementRef=\"a\"/><v:ElementParameters elementRef=\"o:b\"/><v:Calendar id=\"C\">x</v:Calendar></v:Scenario></v:BPSimData></extensionElements><source>p</source><target>p</target></relationship>",
    "<extensionElements><w:BPSimData><w:Scenario id=\"S\" inherits=\"S\"><w:ElementParameters elementRef=\"f\"><o:x/></w:ElementParameters></w:Scenario></w:BPSimData><v:Scenario/></extensionElements>",
    "<resource id=\"R\" name=\"Clerk\"/><process id=\"q\"><extensionElements><BPSimData xmlns=\"http://www.bpsim.org/schemas/2.0\"><Scenario><ElementParameters elementRef=\"J\"/><ElementParameters elementRef=\"R\"/></Scenario></BPSimData></extensionElements><task id=\"b\"><performer id=\"J\"><resourceRef>R</resourceRef></performer></task></process>",
    "<task id=\"a\" o:topic=\"pay\" xml:lang=\"en\"><extensionElements><o:in k=\"1\">s3cret<o:x/></o:in><o:in>a</o:in></extensionElements></task>",
    "<userTask id=\"b\" xmlns:o=\"urn:p\" o:mode=\"o:a\"><extensionElements><o:x xmlns:o=\"urn:q\"/><n xmlns=\"urn:r\"/><n xmlns=\"\"/><o:s xmlns:s=\"http://www.w3.org/2001/XMLSchema-instance\" s:type=\"o:T\"/></extensionElements></userTask>",
    "<sequenceFlow id=\"f\" sourceRef=\"a\" targetRef=\"b\" o:w=\"s3cret\"><extensionElements><o:x/></extensionElements><conditionExpression o:w=\"2\">x<extensionElements><o:y/></extensionElements></conditionExpression></sequenceFlow>",
    "<task id=\"a\"><extensionElements><task id=\"b\"/><o:x><task id=\"g\" name=\"s3cret\"/><y:shapeData><y:row name=\"Evil\"/></y:shapeData></o:x></extensionElements><multiInstanceLoopCharacteristics o:each=\"r\"><extensionElements><o:x/></extensionElements></multiInstanceLoopCharacteristics></task>",
    "<process id=\"p\" o:days=\"30\"><extensionElements><o:x/></extensionElements><laneSet o:w=\"1\"><lane id=\"L\" o:w=\"1\"><extensionElements><o:x>L</o:x></extensionElements><flowNodeRef>a</flowNodeRef></lane></laneSet><task id=\"a\"/></process>",
    "<startEvent id=\"a\"><timerEventDefinition o:w=\"1\"><extensionElements><o:x/></extensionElements></timerEventDefinition></startEvent>",
    "<d:BPMNShape id=\"Sa\" bpmnElement=\"a\" o:tint=\"red\"><i:extension><o:x/></i:extension><c:Bounds x=\"1\" y=\"2\" width=\"30\" height=\"40\"/><d:BPMNLabel o:w=\"1\"><i:extension><o:x/></i:extension></d:BPMNLabel></d:BPMNShape>",
    "<d:BPMNShape bpmnElement=\"b\" xmlns:q=\"http://www.omg.org/spec/BPMN/non-normative/color/1.0\" q:background-color=\"s3cret\" q:border-color=\"#00ff00\" q:color=\"#000000\"><c:Bounds x=\"90\" y=\"2\" width=\"30\" height=\"40\"/></d:BPMNShape>",
    "<d:BPMNEdge id=\"Ef\" bpmnElement=\"f\" o:w=\"1\"><i:extension><o:x/></i:extension><i:waypoint x=\"0\" y=\"0\"/><i:waypoint x=\"9\" y=\"0\"/></d:BPMNEdge>",
    "<d:BPMNDiagram o:w=\"1\"><d:BPMNPlane bpmnElement=\"p\" o:w=\"2\"><i:extension><o:x/></i:extension>",
    "<extensionElements>",
    "</extensionElements>",
    "<o:n xmlns:o=\"urn:n\" o:n=\"o:n\">",
    "</o:n>",
    "<!--c--><?go now?><![CDATA[<b>]]>",
    "<itemDefinition id=\"I\" structureRef=\"o:Order\" isCollection=\"true\"/><message id=\"M\" name=\"Paid\" itemRef=\"I\"/><error id=\"X\" errorCode=\"s3cret\" structureRef=\"I\"/>",
    "<interface id=\"F\" name=\"Orders\" implementationRef=\"o:F\"><operation id=\"O\" name=\"take\"><inMessageRef>M</inMessageRef><outMessageRef>none</outMessageRef><errorRef>X</errorRef></operation></interface>",
    "<signal id=\"G\" structureRef=\"I\"/><timerEventDefinition id=\"z\"><timeDate>s3cret</timeDate></timerEventDefinition><linkEventDefinition id=\"u\" name=\"u\"><source>w</source></linkEventDefinition><linkEventDefinition id=\"w\" name=\"w\"><target>u</target></linkEventDefinition>",
    "<message id=\"M\" itemRef=\"M\"/><itemDefinition id=\"I\" itemKind=\"Odd\"/><itemDefinition id=\"I\"/><partnerRole id=\"Pr\" name=\"s3cret\"><participantRef>P</participantRef></partnerRole>",
    "<import importType=\"urn:x\" location=\"http://example.invalid/s3cret\" namespace=\"urn:x\"/><extension mustUnderstand=\"true\" definition=\"o:x\"/>",
    "<serviceTask id=\"a\" implementation=\"s3cret\" operationRef=\"O\" startQuantity=\"2\"><property id=\"Pt\" name=\"total\" itemSubjectRef=\"I\"/><ioSpecification><dataInput id=\"In\"/><inputSet id=\"Is\"><dataInputRefs>In</dataInputRefs></inputSet><outputSet/></ioSpecification></serviceTask>",
    "<startEvent id=\"a\"><messageEventDefinition messageRef=\"M\"><operationRef>O</operationRef></messageEventDefinition></startEvent>",
    "<startEvent id=\"a\" isInterrupting=\"false\"><timerEventDefinition><timeDate>s3cret</timeDate></timerEventDefinition></startEvent>",
    "<endEvent id=\"b\"><compensateEventDefinition activityRef=\"a\" waitForCompletion=\"false\"/><signalEventDefinition signalRef=\"none\"/></endEvent>",
    "<intermediateThrowEvent id=\"b\"><eventDefinitionRef>z</eventDefinitionRef><eventDefinitionRef>u</eventDefinitionRef><errorEventDefinition errorRef=\"X\"/></intermediateThrowEvent>",
    "<sequenceFlow id=\"f\" sourceRef=\"a\" targetRef=\"b\" isImmediate=\"true\"><conditionExpression xmlns:s=\"http://www.w3.org/2001/XMLSchema-instance\" s:type=\"tFormalExpression\" language=\"urn:l\" evaluatesToTypeRef=\"I\">s3cret</conditionExpression></sequenceFlow>",
    "<userTask id=\"b\"><documentation textFormat=\"text/html\">a<b xmlns=\"\">s3cret</b></documentation><potentialOwner id=\"J\"><resourceRef>R</resourceRef><resourceParameterBinding parameterRef=\"Rp\"><formalExpression>s3cret</formalExpression></resourceParameterBinding></potentialOwner></userTask><task id=\"a\"><multiInstanceLoopCharacteristics behavior=\"One\" oneBehaviorEventRef=\"z\"><loopCardinality>s3cret</loopCardinality><completionCondition>x</completionCondition></multiInstanceLoopCharacteristics></task>",
    "<resource id=\"R\" name=\"Clerk\"><resourceParameter id=\"Rp\" name=\"rank\" type=\"I\" isRequired=\"maybe\"/></resource>",
    "<process id=\"p\" isExecutable=\"true\" isClosed=\"true\" definitionalCollaborationRef=\"k\"><property id=\"Pp\"/><correlationSubscription correlationKeyRef=\"Ck\"/><complexGateway id=\"g\" gatewayDirection=\"Mixed\"><activationCondition>s3cret</activationCondition></complexGateway><task id=\"a\"/></process>",
    "<collaboration id=\"k\" isClosed=\"1\"><participant id=\"P\" processRef=\"p\"><interfaceRef>F</interfaceRef><participantMultiplicity minimum=\"2\" maximum=\"5\"/></participant><correlationKey id=\"Ck\" name=\"s3cret\"/></collaboration>",
    "<dataObject id=\"o\" itemSubjectRef=\"I\"/><task id=\"b\"><dataInputAssociation id=\"h\"><sourceRef>r</sourceRef><targetRef>In</targetRef><transformation>s3cret</transformation><assignment><from>s3cret</from><to>b</to></assignment></dataInputAssociation></task>",
    "<property id=\"x\"><task id=\"b\"/><laneSet/></property><auditing><documentation>s3cret</documentation></auditing><monitoring/><supportedInterfaceRef>F</supportedInterfaceRef>",
];

/// A reader of one of the formats, given the bytes of a file and what it may hold.
type Reader = fn(&[u8], usize) -> Result<Drawing, Error>;

/// The body the fuzzer's bytes stand for: a piece for a byte below their number, else the byte.
pub fn spelled(data: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    for byte in data.iter().take(1_024) {
        match PIECES.get(usize::from(*byte)) {
            Some(piece) => text.extend_from_slice(piece.as_bytes()),
            None => text.push(*byte),
        }
    }
    text
}

/// The files `data` stands for: the bytes themselves, and behind a first byte that picks the place, their pieces at the root of a model or in a process before its diagrams.
pub fn files(data: &[u8]) -> Vec<Vec<u8>> {
    let mut files = vec![data.to_vec()];
    if let Some((place, rest)) = data.split_first() {
        let (before, after) = match place % 3 {
            0 => ("", ""),
            1 => ("<process id=\"p\">", "</process>"),
            _ => ("<process id=\"p\"><task id=\"a\"/><task id=\"b\"/></process><d:BPMNDiagram><d:BPMNPlane>", "</d:BPMNPlane></d:BPMNDiagram>"),
        };
        files.push([HEAD.as_bytes(), before.as_bytes(), &spelled(rest), after.as_bytes(), b"</definitions>"].concat());
    }
    files
}

pub fn exercise(data: &[u8]) {
    files(data).iter().for_each(|file| check(file));
}

/// What holds for every BPMN file: [`check_read`], no file with a document type is read, and what is kept beside the drawing is what may be ([`check_kept`]).
fn check(bytes: &[u8]) {
    if let Ok(mut drawing) = check_read(read, bytes) {
        check_kept(&mut drawing);
        assert!(!bytes.windows(9).any(|part| part == b"<!DOCTYPE") || bytes.windows(4).any(|part| part == b"<!--" || part == b"<![C"));
    }
}

/// What holds for the settings of other programs and the technical details that `drawing` keeps ([`settings`], [`details`]). They are taken out of it.
fn check_kept(drawing: &mut Drawing) {
    let (roots, settings) = (details::take(drawing), settings::take(drawing));
    settings::check(&settings);
    details::check(&settings, &roots);
}

/// What holds for every file that `reader` reads: it is read the same twice, a refusal is in few words, and a drawing is inside the limits with every place a number and every end something that
/// is there. → what was read.
fn check_read(reader: Reader, bytes: &[u8]) -> Result<Drawing, Error> {
    let found = reader(bytes, ROOM);
    assert_eq!(found, reader(bytes, ROOM), "the same bytes are read the same");
    match &found {
        Ok(drawing) => check_drawing(drawing),
        Err(error) => {
            assert!((1..=REFUSAL_CHARS).contains(&error.words.chars().count()) && error.kind != ErrorKind::OutOfMemory, "{error}");
        }
    }
    found
}

/// What holds for every drawing, whichever format it is read from.
pub fn check_drawing(drawing: &Drawing) {
    assert!((1..=MAX_PAGES).contains(&drawing.pages.len()));
    assert!(drawing.pages.iter().map(|page| page.nodes.len()).sum::<usize>() <= MAX_NODES);
    assert!(drawing.pages.iter().map(|page| page.links.len()).sum::<usize>() <= MAX_LINKS);
    assert!(drawing.pages.iter().map(|page| page.pools.len()).sum::<usize>() <= MAX_POOLS);
    drawing.pages.iter().for_each(check_page);
    check_ids(drawing);
    check_simulation(drawing);
    for (class, noted) in drawing.notes.iter() {
        // The kinds of detail are told whole.
        let most = if class == DETAILS_LEFT_OUT { DETAILS_KEPT } else { CASES_KEPT };
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= most, "{class}: {noted:?}");
    }
}

/// What is taken of simulation data is the data itself, in the number that is taken at the most, and each name in it stands for a resource and a page's thing that is there.
fn check_simulation(drawing: &Drawing) {
    let simulation = &drawing.simulation;
    assert!(simulation.data.len() <= 16 && simulation.data.iter().all(|data| data.is("BPSimData")));
    assert_eq!(simulation.resources.len(), if simulation.data.is_empty() { 0 } else { drawing.resources.len() });
    assert!(!simulation.data.is_empty() || simulation.names.is_empty());
    for named in simulation.names.values() {
        if let Named::Resource(at) | Named::Role { resource: Some(at), .. } = named {
            assert!(*at < drawing.resources.len(), "{named:?}");
        }
    }
}

/// Each id that no shape shows is held once.
fn check_ids(drawing: &Drawing) {
    let of_pages = drawing.pages.iter().flat_map(|page| {
        let own = [&page.ids.process, &page.ids.collaboration, &page.ids.diagram];
        own.into_iter().chain(page.pools.iter().map(|pool| &pool.process))
    });
    let mut ids: Vec<&str> = of_pages.chain([&drawing.definitions_id]).map(AsRef::as_ref).filter(|id: &&str| !id.is_empty()).collect();
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert!(ids.len() == count && ids.iter().all(|id| id.chars().count() <= 255 && !id.contains(':')), "{ids:?}");
}

fn check_page(page: &Page) {
    assert!(page.size.is_none_or(|size| size.0 > 0.0 && size.1 > 0.0 && is_place(size)), "{:?}", page.size);
    assert!(page.origin.is_none_or(|(x, y)| x.is_finite() && y.is_finite() && page.size.is_some()), "{:?}", page.origin);
    assert!(page.resolution.is_none_or(|units| (1.0..=10_000.0).contains(&units)) && page.rows.len() <= MAX_ROWS_EACH);
    for pool in &page.pools {
        assert!((1..=MAX_LANES).contains(&pool.lanes.len()) && pool.strip.is_none_or(|strip| strip > 0.0 && strip.is_finite()));
        assert!(pool.lanes.iter().all(|lane| lane.thickness >= 0.0 && lane.thickness.is_finite()));
        check_place(pool.place);
        pool.lanes.iter().map(|lane| &lane.label).chain([&pool.label]).for_each(check_label);
    }
    for (at, node) in page.nodes.iter().enumerate() {
        check_label(&node.label);
        check_place(node.place);
        assert!(node.attached.is_none_or(|activity| activity < at), "an event is in front of its activity");
        let holder = |at: usize| page.nodes.get(at).and_then(|node| node.inside);
        assert!(
            node.inside.is_none_or(|holder| page.nodes.get(holder).is_some_and(|holder| holder.is_expanded)),
            "a shape stands in one that is open"
        );
        assert!(std::iter::successors(holder(at), |at| holder(*at)).nth(MAX_SUB_PROCESS_DEPTH).is_none(), "the sub-processes round a shape end");
    }
    for (at, link) in page.links.iter().enumerate() {
        check_label(&link.label);
        assert!(link.path.len() != 1 && link.path.len() <= MAX_WAYPOINTS_EACH && link.path.iter().all(|point| is_place(*point)));
        assert!(link.envelope.is_none() || link.kind == LinkKind::Message, "an envelope is on a message flow");
        link.envelope.iter().for_each(|envelope| check_label(&envelope.label));
        for end in [link.from, link.to] {
            match end {
                End::Node(node) => assert!(node < page.nodes.len()),
                End::Pool(pool) => assert!(pool < page.pools.len()),
                End::Lane { pool, lane } => assert!(page.pools.get(pool).is_some_and(|pool| lane < pool.lanes.len())),
                End::Link(link) => assert!(link < page.links.len() && link != at),
                End::Flow(link) => assert!(page.links.get(link).is_some_and(|link| matches!(link.kind, LinkKind::Sequence(_) | LinkKind::Message))),
                End::Free => {}
            }
        }
    }
    let sizes = page.nodes.iter().map(|node| node.text_size).chain(page.links.iter().map(|link| link.text_size));
    let lanes = page.pools.iter().flat_map(|pool| pool.lanes.iter().map(|lane| lane.text_size).chain([pool.text_size]));
    // At most the largest size of a font, at the least units to an inch.
    assert!(sizes.chain(lanes).flatten().all(|size| size > 0.0 && size <= 400.0));
    let mut stood = vec![false; page.nodes.len()];
    for area in &page.areas {
        let lanes = area.pool.map_or(1, |pool| page.pools.get(pool).map_or(0, |pool| pool.lanes.len()));
        for node in area.steps.iter().map(|step| step.node).chain(area.loose.iter().copied()) {
            assert!(!std::mem::replace(&mut stood[node], true), "a shape stands in one area");
        }
        assert!(area.steps.iter().all(|step| step.lane < lanes && step.rank <= page.nodes.len()));
    }
}

fn check_label(label: &Label) {
    // A state follows a name, and a category its value.
    assert!([&label.name, &label.documentation].iter().all(|text| text.chars().count() <= MAX_TEXT_CHARS));
    assert!(label.text.chars().count() <= 2 * MAX_TEXT_CHARS + 8);
    assert!(label.rows.len() <= MAX_ROWS_EACH && label.rows.iter().all(|row| !row.name.is_empty()));
}

/// Whether `point` is on a page that can be drawn.
fn is_place((x, y): Point) -> bool {
    // The least units to an inch is 1, so a length in inches is no larger than the file's, and the extent is two of the largest.
    let most = 4.0 * MAX_COORDINATE;
    x.is_finite() && y.is_finite() && x.abs() <= most && y.abs() <= most
}

fn check_place(place: Place) {
    match place {
        Place::At(Frame { centre, size }) => assert!(is_place(centre) && size.0 > 0.0 && size.1 > 0.0 && is_place(size)),
        Place::Corner(corner) => assert!(is_place(corner)),
        Place::Open => {}
    }
}
