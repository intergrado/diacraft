//! The files of the vectors as the fuzzer starts from them: the law of the target `xpdl_read` holds for each, and for each with a few of its bytes changed.

use diacraft_testkit_base::rng::xorshift_bytes;

use super::places::{Second, along, at, before_processes, end, on_border, start};
use super::{FIRST, first_with};
use crate::fuzz::law::xpdl::check;
use crate::support::{V1_0, V2_0, V2_1, block, flow, one_process, package, package_in, process, route, step, steps_and_flows, task, task_of};

/// A file made after a vector.
struct Seed {
    name: &'static str,
    file: String,
    is_read: bool,
}

fn read(name: &'static str, file: String) -> Seed {
    Seed { name, file, is_read: true }
}

fn refused(name: &'static str, file: String) -> Seed {
    Seed { name, file, is_read: false }
}

/// The package of the process `p` of these steps and flows, with these pools.
fn with_pools(pools: &str, steps: &str, flows: &str) -> String {
    before_processes(&one_process(steps, flows), &format!("<Pools>{pools}</Pools>"))
}

/// The files that give no places.
fn without_places() -> Vec<Seed> {
    let kinds = ["", "<TaskService/>", r#"<TaskReceive Instantiate="TRUE"/>"#, "<TaskUser/>", "<TaskScript><Script>x</Script></TaskScript>"];
    let kinds: String = kinds.iter().enumerate().map(|(at, kind)| task_of(&format!("t{at}"), kind)).collect();
    let routes = ["", r#"GatewayType="XOR" MarkerVisible="true""#, r#"GatewayType="Exclusive" ExclusiveType="Event""#, r#"GatewayType="AND""#];
    let routes: String = routes.iter().enumerate().map(|(at, attributes)| route(&format!("g{at}"), attributes)).collect();
    let call = step("c", r#"<Implementation><SubFlow Id="far" PackageRef="other"/></Implementation>"#);
    let sequential = r#"<Loop LoopType="MultiInstance"><LoopMultiInstance MI_Ordering="Sequential"/></Loop>"#;
    let looped = step("l", &format!("<Implementation><No/></Implementation>{sequential}"));
    let split = r#"<TransitionRestrictions><TransitionRestriction><Split Type="XOREVENT"/></TransitionRestriction></TransitionRestrictions>"#;
    let set = |id: &str, more: &str, steps: &str| format!(r#"<ActivitySet Id="{id}" {more}>{}</ActivitySet>"#, steps_and_flows(steps, ""));
    let itself = set("S1", "", &(task("x") + &block("n", "S1")));
    let sets = [itself, set("S2", r#"AdHoc="true" AdHocOrdering="Sequential""#, ""), set("S4", "", &task("y"))].concat();
    let sets = format!("<ActivitySets>{sets}</ActivitySets>{}", steps_and_flows(&(block("b1", "S1") + &block("b2", "S2")), ""));
    let pools = r#"<Pool Id="A" Process="p" Name="Shop"><Lanes><Lane Id="L1" Name="Sales"/><Lane Id="L2"><NestedLane LaneId="L3"/></Lane><Lane Id="L3" ParentLane="L2"/></Lanes></Pool><Pool Id="B"/>"#;
    let between = r#"<MessageFlows><MessageFlow Id="m1" Source="t" Target="B"/><MessageFlow Id="m2" Source="B" Target="A"/></MessageFlows><Associations><Association Id="n1" Source="n" Target="t" AssociationDirection="From"/></Associations><Artifacts><Artifact Id="n" ArtifactType="Annotation" TextAnnotation="Check stock"/></Artifacts>"#;
    let data = r#"<DataObjects><DataObject Id="o" Name="Bill"><DataField Id="o1" IsArray="true"/></DataObject></DataObjects><DataAssociations><DataAssociation Id="d" From="o" To="t"/></DataAssociations>"#;
    let performed = r#"<Performer>Clerk</Performer><Documentation>/etc/hostname</Documentation><ExtendedAttributes><ExtendedAttribute Name="Cost" Value="3"/></ExtendedAttributes>"#;
    let two = steps_and_flows(&(task("1") + &task("2")), &flow("1", "1", "2"));
    let twice = |id: &str| format!(r#"<WorkflowProcess Id="{id}">{two}</WorkflowProcess>"#);
    vec![
        read("v01", FIRST.to_owned()),
        read("v04-version-1-0", package_in(V1_0, &format!("<WorkflowProcesses>{}{}</WorkflowProcesses>", twice("p"), twice("q")))),
        read("v04-version-2-1", package_in(V2_1, &process("p", &steps_and_flows(&task("a"), "")))),
        read("v05-tasks", one_process(&kinds, "")),
        read("v06-calls-and-loops", one_process(&(call + &looped), "")),
        read("v08-sets", package(&process("p", &sets))),
        read("v09-gateways", one_process(&routes, "")),
        read("v09-version-2-0", package_in(V2_0, &process("p", &steps_and_flows(&step("g", &format!("<Route/>{split}")), "")))),
        read("v14-pools-and-messages", before_processes(&with_pools(pools, &task("t"), ""), between)),
        read("v15-data", package(&process("p", &format!("{data}{}", steps_and_flows(&task("t"), ""))))),
        read("v29-what-is-left-out", first_with(r#"<DataFields><DataField Id="a"/></DataFields>"#, r#"xmlns:x="urn:vendor" x:tone="a""#, performed)),
        read("v33-nothing-to-draw", package(r#"<Participants><Participant Id="P"/><Participant Id="Q"/></Participants>"#)),
    ]
}

/// The files that say where their steps stand.
fn with_places() -> Vec<Seed> {
    let second = Second::default().file();
    let units = r#"<PackageHeader><LayoutInfo PixelsPerMillimeter="2.8346457"/></PackageHeader>"#;
    let border = at(&task("t"), &["100,100,100,80"]) + &at(&on_border("b", "t"), &["132,162,36,36"]);
    let two = at(&task("t"), &[r#"10,10,50,50 ToolId="B""#, r#"200,78,100,80 ToolId="A""#]);
    let tools = two + &at(&end("e"), &[r#"360,200,36,36 ToolId="A""#]);
    let lane = |id: &str, place: &str| at(&format!(r#"<Lane Id="{id}" Name="{id}"/>"#), &[place]);
    let lanes = lane("L1", "30,0,570,125") + &lane("L2", "30,125,570,125");
    let framed = at(&format!(r#"<Pool Id="P" Process="p" BoundaryVisible="true"><Lanes>{lanes}</Lanes></Pool>"#), &["30,30,600,250"]);
    let unframed = r#"<Pool Id="P" Process="p" BoundaryVisible="true"><Lanes><Lane Id="L1"/><Lane Id="L2"/></Lanes></Pool>"#;
    let in_lanes = at(&task("a"), &[r#"90,22,100,80 LaneId="L1""#]) + &at(&task("b"), &[r#"90,22,100,80 LaneId="L2""#]);
    let inner = at(&task("x"), &["40,50,100,80"]);
    let set = format!(r#"<ActivitySets><ActivitySet Id="S"><Activities>{inner}</Activities></ActivitySet></ActivitySets>"#);
    let open_block = at(&step("sp", r#"<BlockActivity ActivitySetId="S" View="EXPANDED"/>"#), &["100,100,300,200"]);
    let pages = r#"<Pages><Page Id="1" Name="Order"/><Page Id="2" Name="Returns"/><Page Id="3"/></Pages>"#;
    let on_pages = at(&task("a"), &[r#"100,100,100,80 PageId="1""#]) + &at(&start("s"), &[r#"100,100,36,36 PageId="2""#]);
    let ends = along(r#"<Association Id="a1"/>"#, "250,250 250,158") + &along(r#"<Association Id="a2"/>"#, "250,250 500,400");
    let note = at(r#"<Artifact Id="n" ArtifactType="Annotation" TextAnnotation="Look"/>"#, &["200,250,100,40"]);
    vec![
        read("v02", second.clone()),
        read("v03-units", before_processes(&second, units)),
        read("v12-border", one_process(&border, "")),
        read("v19-tools", one_process(&tools, &along(&flow("f", "t", "e"), "300,118 360,218"))),
        read("v21-lanes-from-their-pool", with_pools(&framed, &in_lanes, "")),
        read("v22-pool-without-a-place", with_pools(unframed, &in_lanes, &flow("f", "a", "b"))),
        read("v23-open-block", package(&process("p", &format!("{set}{}", steps_and_flows(&open_block, ""))))),
        read("v26-pages", before_processes(&one_process(&on_pages, ""), pages)),
        read("v28-hidden", second.replacen("<NodeGraphicsInfo ", r#"<NodeGraphicsInfo IsVisible="false" "#, 1)),
        read("v37-ends-by-path", before_processes(&second, &format!("<Associations>{ends}</Associations><Artifacts>{note}</Artifacts>"))),
    ]
}

/// The files that are refused.
fn not_read() -> Vec<Seed> {
    let entity = format!(r#"<!DOCTYPE d [<!ENTITY a "aaaa">]>{}"#, FIRST.replace("Check", "&a;"));
    let next = |at: usize| steps_and_flows(&block(&format!("b{at}"), &format!("S{}", at + 1)), "");
    let sets: String = (1..=40).map(|at| format!(r#"<ActivitySet Id="S{at}">{}</ActivitySet>"#, next(at))).collect();
    let nested = format!("<ActivitySets>{sets}</ActivitySets>{}", next(0));
    vec![
        refused("v04-later-version", package_in("http://www.wfmc.org/2030/XPDL9.0", "")),
        refused("v31-entity", entity),
        refused("v31-document-type", format!(r#"<!DOCTYPE d SYSTEM "http://example.invalid/x.dtd">{FIRST}"#)),
        refused("v31-encoding", format!(r#"<?xml version="1.0" encoding="windows-1252"?>{FIRST}"#)),
        refused("v32-nested-sets", package(&process("p", &nested))),
    ]
}

fn seeds() -> Vec<Seed> {
    [without_places(), with_places(), not_read()].into_iter().flatten().collect()
}

#[test]
fn the_law_holds_for_the_file_of_each_vector() {
    for Seed { name, file, is_read } in seeds() {
        assert_eq!(check(file.as_bytes()), is_read, "{name}: {file}");
    }
}

#[test]
fn the_law_holds_for_each_file_with_a_few_bytes_changed() {
    for (number, Seed { file, .. }) in (0_u64..).zip(seeds()) {
        for round in 0..60 {
            let mut bytes = file.clone().into_bytes();
            for change in xorshift_bytes(number * 100 + round, 12).as_chunks::<4>().0 {
                let place = usize::from(change[0]) << 8 | usize::from(change[1]);
                let length = bytes.len();
                // A byte of the file itself keeps more of the files well formed than any other byte does.
                let other = if change[2] % 4 == 0 { change[3] } else { bytes[(place + usize::from(change[3])) % length] };
                bytes[place % length] = other;
            }
            check(&bytes);
        }
    }
}

#[test]
#[ignore = "writes the seed corpus of the fuzz target xpdl_read into the folder named by XPDL_SEED_DIR"]
fn write_fuzz_seeds() {
    let folder = std::env::var("XPDL_SEED_DIR").expect("XPDL_SEED_DIR names a folder");
    for Seed { name, file, .. } in seeds() {
        std::fs::write(format!("{folder}/{name}.xpdl"), file).expect("a seed is written");
    }
}
