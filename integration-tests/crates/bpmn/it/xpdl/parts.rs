//! The vectors on what a process, its pools and its connectors hold.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Besides, Condition, DataRole, Direction, End, Form, Gateway, Kind, LinkKind, Position, Repeats, Task, Trigger};
use diacraft_bpmn::notes::{class, xpdl_class};

use crate::support::{
    V1_0, V2_0, assert_told, block, flow, ids, kind, link, node, one_process, only, open, package, package_in, process, route, step, steps_and_flows,
    task, task_of,
};

/// The form of the activity `id`.
fn form<'d>(drawing: &'d Drawing, id: &str) -> &'d Form {
    match kind(drawing, id) {
        Kind::Activity { form, .. } => form,
        other => panic!("{id} is {other:?}"),
    }
}

fn plain() -> Form {
    Form::Task { task: Task::Plain, script: "".into() }
}

fn condition(drawing: &Drawing, id: &str) -> Condition {
    match link(drawing, id).kind {
        LinkKind::Sequence(condition) => condition,
        other => panic!("{id} is {other:?}"),
    }
}

/// Where and what each event of the drawing is, in the order of the file.
fn events(drawing: &Drawing) -> Vec<(Position, Trigger)> {
    let event = |kind: &Kind| match kind {
        Kind::Event { position, trigger } => (*position, *trigger),
        other => panic!("{other:?}"),
    };
    only(drawing).nodes.iter().map(|node| event(&node.kind)).collect()
}

#[test]
fn v5_a_task_is_of_the_kind_its_one_element_names() {
    let kinds = [
        ("", Task::Plain),
        ("<TaskService/>", Task::Service),
        ("<TaskSend/>", Task::Send),
        ("<TaskReceive/>", Task::Receive),
        (r#"<TaskReceive Instantiate="TRUE"/>"#, Task::InstantiatingReceive),
        ("<TaskUser/>", Task::User),
        ("<TaskManual/>", Task::Manual),
        ("<TaskScript><Script>x = 1</Script></TaskScript>", Task::Script),
        ("<TaskBusinessRule/>", Task::BusinessRule),
        ("<TaskApplication/>", Task::Plain),
        (r#"<TaskReference TaskRef=" t5 "/>"#, Task::User),
    ];
    let steps: String = kinds.iter().enumerate().map(|(at, (kind, _))| task_of(&format!("t{at}"), kind)).collect();
    let drawing = open(&one_process(&steps, ""));
    for (at, (_, task)) in kinds.into_iter().enumerate() {
        let script = if task == Task::Script { "x = 1" } else { "" };
        assert_eq!(*form(&drawing, &format!("t{at}")), Form::Task { task, script: script.into() });
    }
    assert_told(&drawing, &[(xpdl_class::TASK_KIND_UNSUPPORTED, 1, &["t9"])]);
}

#[test]
fn v6_a_step_that_runs_another_process_is_a_call() {
    let implementation = |id: &str, body: &str| step(id, &format!("<Implementation>{body}</Implementation>"));
    let steps = [
        step("a", ""),
        implementation("b", "<No/>"),
        implementation("c", r#"<Tool Id="x"/><Tool Id="y"/>"#),
        implementation("c1", r#"<SubFlow Id="q"/>"#),
        implementation("c2", r#"<SubFlow Id="far" PackageRef="other"/>"#),
        implementation("c3", r#"<SubFlow Id="q" View="EXPANDED"/>"#),
        implementation("c4", r#"<GlobalActivityReference GlobalActivityId="g"/>"#),
        implementation("c5", r#"<Reference ActivityId="u"/>"#),
        task_of("u", "<TaskManual/>"),
        implementation("d", ""),
    ];
    let globals = r#"<GlobalActivities><GlobalActivity Id="g"><Task><TaskUser/></Task></GlobalActivity></GlobalActivities>"#;
    let processes = format!(
        r#"<WorkflowProcesses><WorkflowProcess Id="p">{}</WorkflowProcess><WorkflowProcess Id="q"/></WorkflowProcesses>"#,
        steps_and_flows(&steps.concat(), "")
    );
    let drawing = open(&package(&(globals.to_owned() + &processes)));
    for id in ["a", "b", "c", "d"] {
        assert_eq!(*form(&drawing, id), plain(), "{id}");
    }
    for id in ["c1", "c2", "c3"] {
        assert_eq!((form(&drawing, id), node(&drawing, id).is_expanded), (&Form::CallOfProcess, false), "{id}");
    }
    assert_eq!(*form(&drawing, "c4"), Form::CallOfTask(Task::User));
    assert_eq!(*form(&drawing, "c5"), Form::Task { task: Task::Manual, script: "".into() });
    assert_told(&drawing, &[(xpdl_class::TASK_KIND_UNSUPPORTED, 1, &["c"])]);

    let lost = implementation("a", r#"<GlobalActivityReference GlobalActivityId="none"/>"#) + &task_of("b", r#"<TaskReference TaskRef="none"/>"#);
    let drawing = open(&one_process(&lost, ""));
    assert_eq!((form(&drawing, "a"), form(&drawing, "b")), (&Form::CallOfTask(Task::Plain), &plain()));
    assert_told(&drawing, &[(class::REFERENCE_UNRESOLVED, 2, &["a: GlobalActivityId", "b: TaskRef"])]);
}

#[test]
fn v7_a_step_says_how_it_repeats_and_whether_it_makes_up_for_another() {
    let steps = [
        step("a", r#"<Implementation><Task/></Implementation><Loop LoopType="None"/>"#),
        step("b", r#"<Loop LoopType="Standard"><LoopStandard LoopCondition="x"/></Loop>"#),
        step("c", r#"<Loop LoopType="MultiInstance"/>"#),
        step("d", r#"<Loop LoopType="multiinstance"><LoopMultiInstance MI_Ordering="Sequential"/></Loop>"#),
        r#"<Activity Id="e" IsForCompensation="true"/>"#.to_owned(),
    ];
    let drawing = open(&one_process(&steps.concat(), ""));
    let found: Vec<(Repeats, bool)> = only(&drawing)
        .nodes
        .iter()
        .map(|node| match node.kind {
            Kind::Activity { repeats, is_compensation, .. } => (repeats, is_compensation),
            _ => panic!("{node:?}"),
        })
        .collect();
    let expected = [(Repeats::No, false), (Repeats::Standard, false), (Repeats::Parallel, false), (Repeats::Sequential, false), (Repeats::No, true)];
    assert_eq!(found, expected);
    assert_told(&drawing, &[]);
}

#[test]
fn v8_a_block_is_the_sub_process_its_set_says_and_stays_closed_without_places() {
    let set =
        |id: &str, attributes: &str, steps: &str| format!(r#"<ActivitySet Id="{id}" {attributes}>{}</ActivitySet>"#, steps_and_flows(steps, ""));
    let sets = [
        set("S1", "", &(task("x") + &block("n", "S1"))),
        set("S2", r#"AdHoc="true" AdHocOrdering="Sequential""#, ""),
        set("S3", r#"TriggeredByEvent="true""#, ""),
        set("S4", "", &task("y")),
    ];
    let b4 = r#"<Activity Id="b4" IsATransaction="true"><BlockActivity ActivitySetId="S1"/></Activity>"#;
    let steps = block("b1", "S1") + &block("b2", "S2") + &block("b3", "S3") + b4;
    let file = package(&process("p", &format!("<ActivitySets>{}</ActivitySets>{}", sets.concat(), steps_and_flows(&steps, ""))));
    let drawing = open(&file);
    assert_eq!(ids(&drawing), ["b1", "b2", "b3", "b4"]);
    assert_eq!(*form(&drawing, "b1"), Form::SubProcess);
    assert_eq!(*form(&drawing, "b2"), Form::AdHoc { in_sequence: true, besides: Besides::Nothing });
    assert_eq!(*form(&drawing, "b3"), Form::EventSubProcess);
    assert_eq!(*form(&drawing, "b4"), Form::Transaction);
    assert!(only(&drawing).nodes.iter().all(|node| !node.is_expanded));
    assert_told(&drawing, &[(class::NOT_DEPICTED, 1, &["S4"]), (class::SUBPROCESS_CONTENT_HIDDEN, 2, &["b1", "b4"])]);
}

#[test]
fn an_ad_hoc_set_may_be_an_event_sub_process_or_a_transaction_besides() {
    let sets = r#"<ActivitySets><ActivitySet Id="S" AdHoc="1" TriggeredByEvent="1"/></ActivitySets>"#;
    let steps = block("a", "S") + &step("b", r#"<BlockActivity ActivitySetId="S"/><Transaction TransactionId="1"/>"#) + &block("c", "none");
    let drawing = open(&package(&process("p", &(sets.to_owned() + &steps_and_flows(&steps, "")))));
    assert_eq!(*form(&drawing, "a"), Form::AdHoc { in_sequence: false, besides: Besides::Event });
    assert_eq!(*form(&drawing, "b"), Form::AdHoc { in_sequence: false, besides: Besides::Transaction });
    assert_eq!(*form(&drawing, "c"), Form::SubProcess);
    assert_told(&drawing, &[(class::REFERENCE_UNRESOLVED, 1, &["c: ActivitySetId"])]);
    // Version 1.0 has another name for the set of a block.
    let older = step("a", r#"<BlockActivity BlockId="S"/>"#) + &step("b", r#"<BlockActivity BlockId="none"/>"#);
    let drawing = open(&package_in(V1_0, &process("p", &(sets.to_owned() + &steps_and_flows(&older, "")))));
    assert_eq!(*form(&drawing, "a"), Form::AdHoc { in_sequence: false, besides: Besides::Event });
    assert_told(&drawing, &[(class::REFERENCE_UNRESOLVED, 1, &["b: BlockId"])]);
}

#[test]
fn v9_a_route_is_the_gateway_its_words_name() {
    let kinds = [
        ("", Gateway::Exclusive),
        (r#"GatewayType="XOR" MarkerVisible="true""#, Gateway::Exclusive),
        (r#"GatewayType="Exclusive" ExclusiveType="Event""#, Gateway::EventBased),
        (r#"GatewayType="Exclusive" ExclusiveType="Event" Instantiate="true""#, Gateway::ExclusiveEventStart),
        (r#"GatewayType="Parallel""#, Gateway::Parallel),
        (r#"GatewayType="AND""#, Gateway::Parallel),
        (r#"GatewayType="Parallel" ParallelEventBased="true" Instantiate="true""#, Gateway::ParallelEventStart),
        (r#"GatewayType="Inclusive""#, Gateway::Inclusive),
        (r#"GatewayType="OR""#, Gateway::Inclusive),
        (r#"GatewayType=" complex ""#, Gateway::Complex),
    ];
    let steps: String = kinds.iter().enumerate().map(|(at, (words, _))| route(&format!("g{at}"), words)).collect();
    let drawing = open(&one_process(&steps, ""));
    for (at, (_, gateway)) in kinds.into_iter().enumerate() {
        let found = &only(&drawing).nodes[at];
        assert_eq!((&found.kind, found.has_marker), (&Kind::Gateway(gateway), at == 1), "{at}");
    }
    assert_told(&drawing, &[]);

    let says = |id: &str, attributes: &str, what: &str| {
        step(
            id,
            &format!("<Route {attributes}/><TransitionRestrictions><TransitionRestriction>{what}</TransitionRestriction></TransitionRestrictions>"),
        )
    };
    let older = says("g", r#"GatewayType="XOR""#, r#"<Split Type="XOREVENT"/>"#);
    let oldest =
        says("a", "", r#"<Join Type="XOR"/><Split Type="AND"/>"#) + &says("b", "", r#"<Join Type="XOR"/>"#) + &says("c", "", r#"<Join Type="AND"/>"#);
    for (space, steps, gateways) in
        [(V2_0, older, vec![Gateway::EventBased]), (V1_0, oldest, vec![Gateway::Parallel, Gateway::Exclusive, Gateway::Parallel])]
    {
        let drawing = open(&package_in(space, &process("p", &steps_and_flows(&steps, ""))));
        let found: Vec<_> = only(&drawing).nodes.iter().map(|node| node.kind.clone()).collect();
        assert_eq!(found, gateways.into_iter().map(Kind::Gateway).collect::<Vec<_>>());
        assert_told(&drawing, &[]);
    }

    let odd = route("g", r#"GatewayType="Round" IncomingCondition="x" OutgoingCondition="y""#);
    let drawing = open(&one_process(&odd, ""));
    assert_eq!(*kind(&drawing, "g"), Kind::Gateway(Gateway::Exclusive));
    let texts: &[&str] = &["g: IncomingCondition", "g: OutgoingCondition"];
    assert_told(&drawing, &[(class::ELEMENT_UNSUPPORTED, 1, &["GatewayType: Round"]), (class::EXPRESSION_NOT_KEPT, 2, texts)]);
}

#[test]
fn v10_a_step_that_chooses_or_waits_is_told_and_gets_no_gateway() {
    let says = |id: &str, what: &str| {
        step(id, &format!("<TransitionRestrictions><TransitionRestriction>{what}</TransitionRestriction></TransitionRestrictions>"))
    };
    let steps = [
        says("a", r#"<Split Type="Exclusive"/>"#),
        task("b"),
        task("c"),
        says("d", r#"<Join Type="AND"/>"#),
        says("h", r#"<Split Type="Parallel"/>"#),
        // One flow is no choice.
        says("i", r#"<Join Type="AND"/><Split Type="XOR"/>"#),
    ];
    let flows = [("1", "a", "b"), ("2", "a", "c"), ("3", "b", "d"), ("4", "c", "d"), ("5", "h", "b"), ("6", "h", "i"), ("7", "i", "c")];
    let flows: String = flows.iter().map(|(id, from, to)| flow(id, from, to)).collect();
    let drawing = open(&one_process(&steps.concat(), &flows));
    assert_eq!(ids(&drawing), ["a", "b", "c", "d", "h", "i"]);
    assert_told(&drawing, &[(xpdl_class::SPLIT_NOT_SHOWN, 2, &["a", "d"])]);
}

#[test]
fn v11_an_event_is_what_its_place_and_its_trigger_say() {
    let event = |at: usize, body: &str| step(&format!("e{at}"), &format!("<Event>{body}</Event>"));
    let throw = r#"<IntermediateEvent Trigger="Message"><TriggerResultMessage CatchThrow="THROW"/></IntermediateEvent>"#;
    let rows = [
        (r#"<StartEvent Trigger="None"/>"#, Position::Start, Trigger::None),
        (r#"<StartEvent Trigger="Message"/>"#, Position::Start, Trigger::Message),
        (r#"<StartEvent Trigger="Timer"/>"#, Position::Start, Trigger::Timer),
        (r#"<StartEvent Trigger="ParallelMultiple"/>"#, Position::Start, Trigger::ParallelMultiple),
        (r#"<StartEvent Trigger="Message" Interrupting="false"/>"#, Position::StartNonInterrupting, Trigger::Message),
        (r#"<IntermediateEvent Trigger="None"/>"#, Position::IntermediateThrowing, Trigger::None),
        (r#"<IntermediateEvent Trigger="Timer"/>"#, Position::Intermediate, Trigger::Timer),
        (r#"<IntermediateEvent Trigger="Message"/>"#, Position::Intermediate, Trigger::Message),
        (throw, Position::IntermediateThrowing, Trigger::Message),
        (r#"<IntermediateEvent Trigger="Compensation"/>"#, Position::IntermediateThrowing, Trigger::Compensation),
        (r#"<IntermediateEvent Trigger="Link"/>"#, Position::Intermediate, Trigger::Link),
        ("<EndEvent/>", Position::End, Trigger::None),
        (r#"<EndEvent Result="Terminate"/>"#, Position::End, Trigger::Terminate),
        (r#"<EndEvent Result="Error"/>"#, Position::End, Trigger::Error),
    ];
    let steps: String = rows.iter().enumerate().map(|(at, (body, ..))| event(at, body)).collect();
    let drawing = open(&one_process(&steps, ""));
    assert_eq!(events(&drawing), rows.map(|(_, position, trigger)| (position, trigger)));
    assert_told(&drawing, &[]);
    // Whether a master has a mark is the engine's to say: the reader gives the word as the file has it.
    let older = event(0, r#"<StartEvent Trigger="Rule"/>"#) + &event(1, r#"<StartEvent Trigger="Link"/>"#);
    let drawing = open(&package_in(V2_0, &process("p", &steps_and_flows(&older, ""))));
    assert_eq!(events(&drawing), [(Position::Start, Trigger::Conditional), (Position::Start, Trigger::Link)]);
    assert_told(&drawing, &[]);
    let odd = event(0, r#"<StartEvent Trigger="Whim"/>"#) + &event(1, "");
    let drawing = open(&one_process(&odd, ""));
    assert_eq!(events(&drawing), [(Position::Start, Trigger::None)]);
    assert_told(&drawing, &[(class::ELEMENT_UNSUPPORTED, 2, &["Trigger: Whim", "Event"])]);
}

#[test]
fn an_event_with_a_target_is_on_that_step() {
    let on =
        |id: &str, target: &str, more: &str| step(id, &format!(r#"<Event><IntermediateEvent Trigger="None" Target="{target}" {more}/></Event>"#));
    let steps = on("b", "t", "") + &task("t") + &on("c", "t", r#"Interrupting="0""#) + &on("d", "none", "") + &on("e", "g", "") + &route("g", "");
    let drawing = open(&one_process(&steps, ""));
    let t = ids(&drawing).iter().position(|id| *id == "t").unwrap();
    for (id, position, attached) in [
        ("b", Position::Intermediate, Some(t)),
        ("c", Position::IntermediateNonInterrupting, Some(t)),
        ("d", Position::Intermediate, None),
        ("e", Position::Intermediate, None),
    ] {
        assert_eq!((kind(&drawing, id), node(&drawing, id).attached), (&Kind::Event { position, trigger: Trigger::None }, attached), "{id}");
    }
    assert_told(&drawing, &[(class::BOUNDARY_UNATTACHED, 2, &["d", "e"]), (class::REFERENCE_UNRESOLVED, 2, &["d: Target", "e: Target"])]);
}

#[test]
fn v13_a_condition_is_told_and_its_kind_is_drawn() {
    let when = |id: &str, from: &str, condition: &str| format!(r#"<Transition Id="{id}" From="{from}" To="z">{condition}</Transition>"#);
    let flows = [
        when("1", "a", ""),
        when("2", "a", "<Condition/>"),
        when("3", "a", r#"<Condition Type="CONDITION">x &gt; 1</Condition>"#),
        when("4", "a", r#"<Condition Type="CONDITION"/>"#),
        when("5", "a", r#"<Condition Type="OTHERWISE"/>"#),
        when("6", "a", r#"<Condition Type="EXCEPTION"><Expression>late</Expression></Condition>"#),
        when("7", "g", r#"<Condition Type="CONDITION">yes</Condition>"#),
    ];
    let drawing = open(&one_process(&(task("a") + &route("g", "") + &task("z")), &flows.concat()));
    let found: Vec<Condition> = (1..=7).map(|id| condition(&drawing, &id.to_string())).collect();
    let (none, usual) = (Condition::None, Condition::Default);
    assert_eq!(found, [none, none, Condition::Expression, none, usual, none, none]);
    let texts: &[&str] = &["3: Condition", "6: Condition", "7: Condition"];
    assert_told(&drawing, &[(class::EXPRESSION_NOT_KEPT, 3, texts), (xpdl_class::FLOW_KIND_PLAIN, 1, &["6"])]);
}

#[test]
fn v14_message_flows_and_associations_join_pools_steps_and_artifacts() {
    let ways = [("1", "None"), ("2", "To"), ("3", "From"), ("4", "Both")];
    let associations: String = ways
        .iter()
        .map(|(id, way)| format!(r#"<Association Id="{id}" Source="n" Target="t" AssociationDirection="{way}"/>"#))
        .chain([r#"<Association Id="5" Source="n"/>"#.to_owned()])
        .collect();
    let body = format!(
        r#"<Pools><Pool Id="A" Process="p"/><Pool Id="B"/></Pools>
        <MessageFlows><MessageFlow Id="m1" Source="t" Target="B"/><MessageFlow Id="m2" Source="B" Target="A"/></MessageFlows>
        <Associations>{associations}</Associations><Artifacts><Artifact Id="n" ArtifactType="Annotation"/></Artifacts>{}"#,
        process("p", &steps_and_flows(&task("t"), ""))
    );
    let drawing = open(&package(&body));
    let place = |id: &str| End::Node(ids(&drawing).iter().position(|other| *other == id).unwrap());
    let ends = |id: &str| (link(&drawing, id).kind, link(&drawing, id).from, link(&drawing, id).to);
    assert_eq!(ends("m1"), (LinkKind::Message, place("t"), End::Pool(1)));
    assert_eq!(ends("m2"), (LinkKind::Message, End::Pool(1), End::Pool(0)));
    let (n, t) = (place("n"), place("t"));
    assert_eq!(ends("1"), (LinkKind::Association(Direction::None), n, t));
    assert_eq!(ends("2"), (LinkKind::Association(Direction::One), n, t));
    assert_eq!(ends("3"), (LinkKind::Association(Direction::One), t, n));
    assert_eq!(ends("4"), (LinkKind::Association(Direction::Both), n, t));
    assert_eq!(only(&drawing).links.len(), 6);
    assert_told(&drawing, &[(class::REFERENCE_UNRESOLVED, 1, &["5: Target"])]);
}

/// The group with a place is drawn once the places are read. Here none is, and each group without one is counted.
#[test]
fn v15_artifacts_and_data_are_drawn_by_their_kind() {
    let body = format!(
        r#"<DataStores><DataStore Id="D" Name="CRM"/></DataStores><Artifacts>
        <Artifact Id="n" ArtifactType="Annotation" TextAnnotation="Check stock"/>
        <Artifact Id="o" ArtifactType="DataObject"><DataObject Id="oo" Name="Order" State="open"/></Artifact>
        <Artifact Id="g" ArtifactType="Group"><Group Id="gg"/></Artifact></Artifacts>{}"#,
        process(
            "p",
            &format!(
                r#"<DataObjects><DataObject Id="b" Name="Bill"><DataField Id="f" IsArray="true"/></DataObject></DataObjects>
                <DataStoreReferences><DataStoreReference Id="r" DataStoreRef="D"/></DataStoreReferences>
                <DataAssociations><DataAssociation Id="a" From="b" To="t"/><DataAssociation Id="c" From="o" To="t"/></DataAssociations>{}"#,
                steps_and_flows(&task("t"), "")
            )
        )
    );
    let drawing = open(&package(&body));
    let data = |is_collection, state: &str| Kind::Data { is_collection, state: state.into(), role: DataRole::Plain };
    for (id, what, text) in [
        ("n", Kind::Annotation, "Check stock"),
        ("o", data(false, "open"), "Order\n[open]"),
        ("b", data(true, ""), "Bill"),
        ("r", Kind::Store, "CRM"),
    ] {
        assert_eq!((kind(&drawing, id), node(&drawing, id).label.text.as_ref()), (&what, text), "{id}");
    }
    let place = |id: &str| End::Node(ids(&drawing).iter().position(|other| *other == id).unwrap());
    for (id, from) in [("a", "b"), ("c", "o")] {
        assert_eq!((link(&drawing, id).kind, link(&drawing, id).from, link(&drawing, id).to), (LinkKind::Data, place(from), place("t")));
    }
    assert_told(&drawing, &[(class::NOT_DEPICTED, 1, &["g"])]);
}

/// A package with the pool `P` of the process `p`, whose lanes are `lanes`, and `t` in the lane `of`.
fn pooled(pool: &str, lanes: &str, of: &str) -> String {
    let place = format!(r#"<NodeGraphicsInfos><NodeGraphicsInfo LaneId="{of}"/></NodeGraphicsInfos>"#);
    let body = steps_and_flows(&step("t", &place), "");
    package(&format!(r#"<Pools><Pool Id="P" Process="p" {pool}><Lanes>{lanes}</Lanes></Pool></Pools>{}"#, process("p", &body)))
}

/// The headings of the lanes of the only pool, and the lane its one step is in.
fn lanes(drawing: &Drawing) -> (Vec<&str>, usize) {
    let page = only(drawing);
    assert_eq!((page.pools.len(), page.areas.len(), page.areas[0].pool), (1, 1, Some(0)));
    (page.pools[0].lanes.iter().map(|lane| lane.label.text.as_ref()).collect(), page.areas[0].steps[0].lane)
}

#[test]
fn v16_the_innermost_lanes_are_the_lanes_of_the_pool() {
    let lane = |id: &str, name: &str, more: &str| format!(r#"<Lane Id="{id}" Name="{name}" {more}/>"#);
    let shop = r#"Participant="S"><Lanes>"#;
    let with_shop = |file: String| {
        let file = file.replacen("><Lanes>", &format!(" {shop}"), 1);
        file.replacen("<Pools>", r#"<Participants><Participant Id="S" Name="Shop"/></Participants><Pools>"#, 1)
    };
    let by_inner =
        lane("L1", "Sales", "") + &lane("L2", "Stock", "") + &lane("L3", "North", r#"ParentLane="L2""#) + &lane("L4", "South", r#"ParentLane="L2""#);
    let nested = r#"<Lane Id="L2" Name="Stock"><NestedLane LaneId="L3"/><NestedLane LaneId="L4"/></Lane>"#;
    let by_outer = lane("L1", "Sales", "") + nested + &lane("L3", "North", "") + &lane("L4", "South", "");
    let told: &[(&str, u64, &[&str])] = &[(class::LANE_NESTING_FLATTENED, 1, &["Stock"]), (xpdl_class::DETAILS_LEFT_OUT, 1, &["participants"])];
    for lanes_of in [&by_inner, &by_outer] {
        // A step that names the outer lane is in the first lane inside it.
        let drawing = open(&with_shop(pooled("", lanes_of, "L2")));
        assert_eq!(only(&drawing).pools[0].label.text.as_ref(), "Shop");
        assert_eq!(lanes(&drawing), (vec!["Sales", "North", "South"], 1));
        assert_told(&drawing, told);
    }
    let circle =
        lane("L1", "Sales", "") + &lane("L2", "Stock", "") + &lane("L3", "North", r#"ParentLane="L4""#) + &lane("L4", "South", r#"ParentLane="L3""#);
    let drawing = open(&pooled("", &circle, "L4"));
    assert_eq!(lanes(&drawing), (vec!["Sales", "Stock", "North"], 2));
    assert_told(&drawing, &[(class::LANE_NESTING_FLATTENED, 1, &["South"])]);
    let drawing = open(&pooled("", &lane("L1", "Sales", r#"ParentLane="P""#), "L1"));
    assert_eq!(lanes(&drawing), (vec!["Sales"], 0));
    assert_told(&drawing, &[]);
}

#[test]
fn v17_a_pool_that_asks_for_no_border_is_drawn_for_its_lanes_alone() {
    let hidden = r#"BoundaryVisible="false""#;
    let drawing = open(&pooled(hidden, r#"<Lane Id="L"/>"#, "L"));
    assert_eq!((ids(&drawing), only(&drawing).pools.len()), (vec!["t"], 0));
    assert_told(&drawing, &[]);
    let drawing = open(&pooled(hidden, r#"<Lane Id="L" Name="Sales"/>"#, "L"));
    assert_eq!(lanes(&drawing), (vec!["Sales"], 0));
    assert_told(&drawing, &[]);
    let drawing = open(&pooled(hidden, r#"<Lane Id="L"/><Lane Id="M"/>"#, "M"));
    assert_eq!(lanes(&drawing), (vec!["", ""], 1));
    assert_told(&drawing, &[]);
    // A flow that ends on what is not there is not drawn.
    let flows = r#"<MessageFlows><MessageFlow Id="m" Source="B" Target="P"/><MessageFlow Id="n" Source="B" Target="L"/></MessageFlows>"#;
    let file = pooled(hidden, r#"<Lane Id="L"/>"#, "L").replace("</Pools>", &format!(r#"<Pool Id="B"/></Pools>{flows}"#));
    let drawing = open(&file);
    assert_eq!((only(&drawing).pools.len(), only(&drawing).links.len()), (1, 0));
    assert_told(&drawing, &[(class::NOT_DEPICTED, 2, &["m", "n"])]);
}

#[test]
fn a_pool_is_named_after_its_process_and_a_second_one_for_it_is_a_black_box() {
    let process = r#"<WorkflowProcesses><WorkflowProcess Id="p" Name="Sell"><Activities><Activity Id="t"/><Activity Id="u"><NodeGraphicsInfos>
        <NodeGraphicsInfo LaneId="N"/></NodeGraphicsInfos></Activity></Activities></WorkflowProcess></WorkflowProcesses>"#;
    let pools = r#"<Pools><Pool Id="A" Process="p" Orientation="VERTICAL" MultiInstance="true"/><Pool Id="B" Process="p"><Lanes><Lane Id="M"/>
        <Lane Id="N" Name="Night"/></Lanes></Pool><Pool Id="C" Process="none" Participant="none"/></Pools>"#;
    let drawing = open(&package(&(pools.to_owned() + process)));
    let page = only(&drawing);
    let found: Vec<_> = page.pools.iter().map(|pool| (pool.label.text.as_ref(), pool.lanes.len(), pool.is_vertical, pool.many)).collect();
    assert_eq!(found, [("Sell", 1, true, true), ("Sell", 2, false, false), ("", 1, false, false)]);
    // The step that names a lane of the second pool stands in that lane.
    let steps: Vec<Vec<usize>> = page.areas.iter().map(|area| area.steps.iter().map(|step| step.lane).collect()).collect();
    assert_eq!(steps, [vec![0], vec![1], vec![]]);
    assert_told(&drawing, &[(class::DEPICTED_TWICE, 1, &["p"]), (class::REFERENCE_UNRESOLVED, 2, &["C: Process", "C: Participant"])]);
}

#[test]
fn the_notes_of_an_element_are_its_description_and_its_two_documentations() {
    let notes = "<Description>One</Description><Documentation>two.html</Documentation><Object><Documentation>Three</Documentation></Object>";
    let transition = format!(r#"<Transition Id="f" Name="go" From="t" To="t">{notes}</Transition>"#);
    let drawing = open(&one_process(&step("t", notes), &transition));
    let expected = "One\ntwo.html\nThree";
    assert_eq!(node(&drawing, "t").label.documentation.as_ref(), expected);
    assert_eq!((link(&drawing, "f").label.documentation.as_ref(), link(&drawing, "f").label.text.as_ref()), (expected, "go"));
    assert_told(&drawing, &[]);
}
