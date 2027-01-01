//! Files that hold as much as an XPDL file may: each count at its limit and one past it, and one file at every limit at once. [`super::hostile`] has the depths and the sizes.

use std::time::Instant;

use diacraft_bpmn::notes::{class, xpdl_class};
use diacraft_bpmn::{ErrorKind, MAX_LANES, MAX_LINKS, MAX_NODES, MAX_PAGES, MAX_POOLS, MAX_SUB_PROCESS_DEPTH};
use diacraft_testkit_base::cost;

use super::places::{along, at};
use crate::fuzz::law::check_drawing;
use crate::support::{ROOM, flow, noted, one_process, only, open, package, process, refused, step, steps_and_flows, task, try_open};

const PROCESSES: usize = 1_024;
const SETS: usize = 20_000;
/// Steps, artifacts and data shapes.
const SHAPES: usize = 20_000;
/// Transitions, message flows and associations.
const FLOWS: usize = 20_000;
const TOOLS: usize = 1_024;
const POINTS: usize = 200_000;

/// The drawn connectors of [`full`] below this number are transitions.
const TRANSITIONS: usize = 6_000;
/// Those from there to below this number are message flows, and the rest are associations.
const MESSAGES: usize = 7_000;

/// A package whose process has a set that no block opens, with what it holds, beside `steps` and `flows` of its own.
fn beside_a_closed_set(inner: &str, steps: &str, flows: &str) -> String {
    let set = format!(r#"<ActivitySets><ActivitySet Id="S">{inner}</ActivitySet></ActivitySets>"#);
    package(&process("p", &format!("{set}{}", steps_and_flows(steps, flows))))
}

#[test]
fn a_file_of_1024_processes_opens_and_one_more_is_refused() {
    let processes = |count| package(&format!("<WorkflowProcesses>{}</WorkflowProcesses>", "<WorkflowProcess/>".repeat(count)));
    assert_eq!(noted(&open(&processes(PROCESSES)), xpdl_class::NOTHING_TO_DRAW).0, 1);
    assert_eq!(refused(&processes(PROCESSES + 1)), "the file has more than 1024 processes");
}

#[test]
fn a_file_of_20000_sets_opens_and_one_more_is_refused() {
    let sets = |count| package(&process("p", &format!("<ActivitySets>{}</ActivitySets>", "<ActivitySet/>".repeat(count))));
    assert_eq!(noted(&open(&sets(SETS)), class::NOT_DEPICTED).0, 20_000);
    assert_eq!(refused(&sets(SETS + 1)), "the file has more than 20000 activity sets");
}

#[test]
fn a_file_of_20000_steps_opens_when_its_drawing_has_5000_and_one_more_step_is_refused() {
    let drawn: String = (0..MAX_NODES).map(|number| task(&format!("t{number}"))).collect();
    let steps = |count: usize| beside_a_closed_set(&steps_and_flows(&"<Activity/>".repeat(count - MAX_NODES), ""), &drawn, "");
    assert_eq!(only(&open(&steps(SHAPES))).nodes.len(), MAX_NODES);
    assert_eq!(refused(&steps(SHAPES + 1)), "the file has more than 20000 steps, artifacts and data shapes");
}

#[test]
fn a_file_of_20000_flows_opens_when_its_drawing_has_8000_and_one_more_flow_is_refused() {
    let drawn = flow("", "a", "b").repeat(MAX_LINKS);
    let steps = task("a") + &task("b");
    let flows = |count: usize| beside_a_closed_set(&steps_and_flows(&task("c"), &flow("", "c", "c").repeat(count - MAX_LINKS)), &steps, &drawn);
    assert_eq!(only(&open(&flows(FLOWS))).links.len(), MAX_LINKS);
    assert_eq!(refused(&flows(FLOWS + 1)), "the file has more than 20000 transitions, message flows and associations");
}

#[test]
fn the_places_of_1024_programs_are_looked_at_and_those_of_the_rest_are_passed_over() {
    let placed_by = |count: usize| {
        let places: Vec<String> = (0..count).map(|tool| format!(r#"{tool},100,100,80 ToolId="T{tool}""#)).collect();
        open(&one_process(&at(&task("t"), &places.iter().map(String::as_str).collect::<Vec<_>>()), ""))
    };
    for count in [TOOLS, TOOLS + 1] {
        assert_eq!(noted(&placed_by(count), xpdl_class::TOOLS_LEFT_OUT).0, 1_023, "{count} programs");
    }
}

#[test]
fn a_drawing_of_8000_connectors_or_256_pools_opens_and_one_more_is_refused() {
    let flows = |count| one_process(&(task("a") + &task("b")), &flow("", "a", "b").repeat(count));
    assert_eq!(only(&open(&flows(MAX_LINKS))).links.len(), MAX_LINKS);
    assert_eq!(refused(&flows(MAX_LINKS + 1)), "the drawing would hold more than 8000 connectors");
    let pools = |count| package(&format!("<Pools>{}</Pools>", "<Pool/>".repeat(count)));
    assert_eq!(only(&open(&pools(MAX_POOLS))).pools.len(), MAX_POOLS);
    assert_eq!(refused(&pools(MAX_POOLS + 1)), "the drawing would hold more than 256 pools");
}

/// The corner of a drawn step of [`full`]. The steps of a process are side by side on one page, and the processes of a page one below the other.
fn corner(number: usize) -> (usize, usize) {
    (100 + number / PROCESSES * 150, 50 + number % PROCESSES / MAX_PAGES * 200)
}

/// A drawn step of [`full`], placed by the program `A`. The first is a block on the first set, and has a place of every other program too.
fn placed(number: usize) -> String {
    let (x, y) = corner(number);
    let mut places = vec![format!(r#"{x},{y},100,60 ToolId="A" PageId="{}""#, number % MAX_PAGES)];
    let id = format!("t{number}");
    if number > 0 {
        return at(&task(&id), &[&places[0]]);
    }
    places.extend((1..TOOLS).map(|tool| format!(r#"1,1 ToolId="T{tool}""#)));
    at(&step(&id, r#"<BlockActivity ActivitySetId="S0"/>"#), &places.iter().map(String::as_str).collect::<Vec<_>>())
}

/// A drawn connector of [`full`] with as long a path as each may have when all have as many points.
fn connector(number: usize) -> String {
    let (sort, [start, end]) = match number {
        ..TRANSITIONS => ("Transition", ["From", "To"]),
        TRANSITIONS..MESSAGES => ("MessageFlow", ["Source", "Target"]),
        _ => ("Association", ["Source", "Target"]),
    };
    let from = if number < TRANSITIONS { number % MAX_NODES } else { number - TRANSITIONS };
    // A transition stays in its process, and the others go to the next process of the page.
    let to = if number < TRANSITIONS { from % PROCESSES + (from / PROCESSES + 1) % 4 * PROCESSES } else { from + MAX_PAGES };
    let middle = |step: usize| (corner(step).0 + 50, corner(step).1 + 30);
    let between = (2..POINTS / MAX_LINKS).map(|at| (at, number % 10));
    let points: Vec<String> = [middle(from)].into_iter().chain(between).chain([middle(to)]).map(|(x, y)| format!("{x},{y}")).collect();
    along(&format!(r#"<{sort} Id="f{number}" {start}="t{from}" {end}="t{to}"/>"#), &points.join(" "))
}

/// A set of [`full`]. The first open one the next, as deep as they may, and nothing opens the others.
fn closed_set(number: usize) -> String {
    let steps = match number + 1 {
        next @ ..MAX_SUB_PROCESS_DEPTH => step(&format!("x{number}"), &format!(r#"<BlockActivity ActivitySetId="S{next}"/>"#)),
        next if next <= SHAPES - MAX_NODES => format!(r#"<Activity Id="x{number}"/>"#),
        _ => String::new(),
    };
    let flows = if number < FLOWS - MAX_LINKS { format!(r#"<Transition From="x{number}" To="x{number}"/>"#) } else { String::new() };
    format!(r#"<ActivitySet Id="S{number}">{}</ActivitySet>"#, steps_and_flows(&steps, &flows))
}

/// A pool of [`full`] round the steps of the process of its number. The first has as many lanes as a pool may have, and those of the second are nested as deep as they may be.
fn pool(number: usize) -> String {
    let lanes: String = match number {
        0 => "<Lane/>".repeat(MAX_LANES),
        1 => (1..16).map(|lane| format!(r#"<Lane Id="N{lane}" ParentLane="N{}"/>"#, lane + 1)).chain([r#"<Lane Id="N16"/>"#.to_owned()]).collect(),
        _ => String::new(),
    };
    let place = format!(r#"50,{},900,160 ToolId="A" PageId="{}""#, number / MAX_PAGES * 200, number % MAX_PAGES);
    at(&format!(r#"<Pool Id="P{number}" Process="p{number}"><Lanes>{lanes}</Lanes></Pool>"#), &[&place])
}

/// A package at every limit at once: those, and of a drawing its shapes, connectors, pools, lanes, pages and points and the depths of its sets and lanes. It stays below those of
/// the bytes and the items of a file.
fn full() -> String {
    let mut parts: Vec<[String; 3]> = vec![Default::default(); PROCESSES];
    for set in 0..SETS {
        // The sets that open one another are of one process.
        let holder = if set < MAX_SUB_PROCESS_DEPTH { 0 } else { set % PROCESSES };
        parts[holder][0].push_str(&closed_set(set));
    }
    (0..MAX_NODES).for_each(|number| parts[number % PROCESSES][1].push_str(&placed(number)));
    (0..TRANSITIONS).for_each(|number| parts[number % MAX_NODES % PROCESSES][2].push_str(&connector(number)));
    let processes: String = (0..PROCESSES)
        .map(|number| {
            let [sets, steps, flows] = &parts[number];
            let own = steps_and_flows(steps, flows);
            format!(r#"<WorkflowProcess Id="p{number}"><ActivitySets>{sets}</ActivitySets>{own}</WorkflowProcess>"#)
        })
        .collect();
    let pages: String = (0..MAX_PAGES).map(|page| format!(r#"<Page Id="{page}"/>"#)).collect();
    let pools: String = (0..MAX_POOLS).map(pool).collect();
    let messages: String = (TRANSITIONS..MESSAGES).map(connector).collect();
    let associations: String = (MESSAGES..MAX_LINKS).map(connector).collect();
    let lists = [("Pages", pages), ("Pools", pools), ("MessageFlows", messages), ("Associations", associations), ("WorkflowProcesses", processes)];
    package(&lists.map(|(name, list)| format!("<{name}>{list}</{name}>")).concat())
}

#[test]
fn a_file_at_every_limit_at_once_opens() {
    let drawing = try_open(&full()).unwrap_or_else(|error| panic!("{error}"));
    check_drawing(&drawing);
    let sum = |count: fn(&diacraft_bpmn::model::Page) -> usize| drawing.pages.iter().map(count).sum::<usize>();
    assert_eq!(drawing.pages.len(), MAX_PAGES);
    assert_eq!((sum(|page| page.nodes.len()), sum(|page| page.links.len()), sum(|page| page.pools.len())), (MAX_NODES, MAX_LINKS, MAX_POOLS));
    assert_eq!(noted(&drawing, xpdl_class::TOOLS_LEFT_OUT).0, 1_023);
    assert_eq!(noted(&drawing, class::SUBPROCESS_CONTENT_HIDDEN), (1, vec!["t0"]));
    // The sets that no block opens.
    assert_eq!(noted(&drawing, class::NOT_DEPICTED).0, 20_000 - 32);
}

/// As many connectors as a file may have, each of which has to be looked for among as many shapes as a page may have at both its ends. They are more than a drawing may have.
fn ends_to_find() -> String {
    let place = |number: usize| (number % 100 * 20, number / 100 * 20);
    let steps: String = (0..MAX_NODES)
        .map(|number| {
            let (x, y) = place(number);
            at(&task(&format!("t{number}")), &[&format!("{x},{y},10,10")])
        })
        .collect();
    let associations: String = (0..FLOWS)
        .map(|number| {
            let (x, y) = place(number % MAX_NODES);
            along("<Association/>", &format!("{x},{y} {},{y}", (x + 1_000) % 2_000))
        })
        .collect();
    one_process(&steps, "").replacen("<WorkflowProcesses>", &format!("<Associations>{associations}</Associations><WorkflowProcesses>"), 1)
}

/// As many pools as the items of a file allow, which are more than a drawing may have.
fn pools_alone() -> String {
    package(&format!("<Pools>{}</Pools>", "<Pool/>".repeat(990_000)))
}

/// As many lanes of one pool as the items of a file allow, which are more than a pool may have.
fn lanes_alone() -> String {
    package(&format!("<Pools><Pool><Lanes>{}</Lanes></Pool></Pools>", "<Lane/>".repeat(990_000)))
}

/// Prints how long `file` takes to open, how much more memory this process held at most than before, and how much the reader asks for. Each runs in a process of its own, since the most a
/// process held never goes down.
fn measure(file: &str) {
    let before = cost::status_kib("VmRSS").unwrap_or_default();
    let start = Instant::now();
    let found = try_open(file);
    let took = start.elapsed();
    let held = (cost::peak_rss_bytes() >> 10).saturating_sub(before) >> 10;
    let (mut too_little, mut enough) = (0_usize, ROOM);
    while enough - too_little > 1 << 20 {
        let middle = too_little.midpoint(enough);
        let is_too_little = diacraft_bpmn::xpdl::read(file.as_bytes(), middle).is_err_and(|error| error.kind == ErrorKind::OutOfMemory);
        (too_little, enough) = if is_too_little { (middle, enough) } else { (too_little, middle) };
    }
    let end = found.map_or_else(|error| error.words, |_| "opens".to_owned());
    eprintln!("{} KiB: {took:?}, held {held} MiB, asked for {} MiB: {end}", file.len() >> 10, enough >> 20);
}

#[test]
#[ignore = "a measurement of time and memory, read by a person"]
fn measure_the_open_of_the_file_at_every_limit() {
    measure(&full());
}

#[test]
#[ignore = "a measurement of time and memory, read by a person"]
fn measure_the_open_of_20000_connectors_whose_ends_have_to_be_found() {
    measure(&ends_to_find());
}

#[test]
#[ignore = "a measurement of time and memory, read by a person"]
fn measure_the_open_of_a_file_of_pools_alone() {
    measure(&pools_alone());
}

#[test]
#[ignore = "a measurement of time and memory, read by a person"]
fn measure_the_open_of_a_file_of_lanes_alone() {
    measure(&lanes_alone());
}

#[test]
#[ignore = "writes the files that take most to open into the folder named by XPDL_SEED_DIR"]
fn write_the_dearest_files() {
    let folder = std::env::var("XPDL_SEED_DIR").expect("XPDL_SEED_DIR names a folder");
    for (name, file) in [("full", full()), ("ends", ends_to_find()), ("pools", pools_alone()), ("lanes", lanes_alone())] {
        std::fs::write(format!("{folder}/{name}.xpdl"), file).expect("a file is written");
    }
}
