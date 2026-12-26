//! Pools and lanes.

use super::*;

fn lane(name: &str, holds: &[&str]) -> (String, Vec<String>) {
    (name.to_owned(), holds.iter().map(|name| (*name).to_owned()).collect())
}

/// Adds a lane under the lane `lane` of the pool `frame`. → the lane added.
fn insert_lane(d: &mut Drawing, page: u32, frame: u32, lane: u32) -> u32 {
    run(&mut d.s, "swimlane.insert", json!({"page": page, "lane": lane, "where": "after"}));
    d.lanes(page, frame)[1]
}

#[test]
fn v3_a_page_with_pools_is_a_collaboration_of_their_processes() {
    let mut d = Drawing::new();
    let (p, sales) = d.pool(1, "P", 16.0);
    let stock = insert_lane(&mut d, 1, p, sales);
    d.write(1, sales, "Sales");
    d.write(1, stock, "Stock");
    d.set(1, stock, "BpmnMultiInstance", true);
    d.put(1, sales, "start-event", "S");
    let task = d.put(1, sales, "task", "T");
    let (q, _) = d.pool(1, "Q", 6.0);
    d.drop(1, "task", "U");
    let data = d.drop(1, "data-object", "D");
    let joins = d.flow(1, "data-association", "", [data, task]);
    let asks = d.line(1, "message-flow", "", [json!({"id": task}), json!({"id": q, "point": 0})]);
    let out = d.export();

    let pools = out.all("participant");
    // A new pool goes to the back of the page, so the file has the one that was made last first.
    let [second, first] = pools[..] else { panic!("two participants, not {pools:?}") };
    assert_eq!([first, second].map(|pool| pool.attr("id").unwrap().to_owned()), [p, q].map(|id| format!("pool_1_{id}")));
    assert_eq!([first, second].map(name), ["P", "Q"]);
    assert_eq!((first.attr("processRef"), second.attr("processRef")), (Some(format!("process_1_{p}").as_str()), None));
    let most = |pool: &El| pool.child("participantMultiplicity").map(|most| most.attr("maximum").unwrap().to_owned());
    assert_eq!((most(first), most(second)), (Some("2".to_owned()), None));

    let of_pool = out.with_id(&format!("process_1_{p}"));
    assert_eq!(outline(of_pool), "process [startEvent S, task T]");
    assert_eq!(out.lane_sets(of_pool), [(String::new(), vec![lane("Sales", &["S", "T"]), lane("Stock", &[])])]);
    assert_eq!(outline(out.with_id("process_1")), "process Page-1 [task U]");
    assert_eq!(out.all("process").len(), 2, "a black box has no process");
    assert!(out.all("process").iter().all(|process| process.attr("isExecutable") == Some("false")));
    assert_eq!(out.planes(), [("Page-1".to_owned(), "collaboration_1".to_owned())]);
    let data = format!("data_1_{data}");
    assert_eq!(out.holder(&data).attr("id"), of_pool.attr("id"), "the data is in the process of the step that it is joined to");
    let joins = format!("flow_1_{joins}");
    assert_eq!((name(out.holder(&joins)), ends(out.with_id(&joins))[0].as_str()), ("T".to_owned(), data.as_str()));
    let asks = format!("flow_1_{asks}");
    assert_eq!((out.with_id(&asks).local(), out.holder(&asks).local()), ("messageFlow", "collaboration"));
    assert_eq!(ends(out.with_id(&asks)), [format!("activity_1_{task}"), format!("pool_1_{q}")]);
    assert_eq!(out.classes(), [""; 0]);
}

/// The lanes of a pool in a sub-process are the sub-process's, and an empty pool there is a partner outside.
#[test]
fn v17_a_pool_on_the_page_of_a_sub_process_is_a_lane_set_of_it() {
    let mut d = Drawing::new();
    let a = d.drop(1, "sub-process", "A");
    let page = d.page("Pay");
    d.lead(1, a, "Pay");
    let (_, desk) = d.pool(page, "Shop", 16.0);
    d.write(page, desk, "Desk");
    let task = d.put(page, desk, "task", "T");
    let (bank, _) = d.pool(page, "Bank", 6.0);
    let asks = d.line(page, "message-flow", "", [json!({"id": task}), json!({"id": bank, "point": 0})]);
    let out = d.export();

    assert_eq!(out.processes(), ["process Page-1 [subProcess A [task T]]"]);
    assert_eq!(out.lane_sets(out.node("A")), [("Shop".to_owned(), vec![lane("Desk", &["T"])])]);
    let pools = out.all("participant");
    assert_eq!(
        pools.iter().map(|pool| (name(pool), pool.attr("id"), pool.attr("processRef"))).collect::<Vec<_>>(),
        [("Bank".to_owned(), Some(format!("pool_{page}_{bank}").as_str()), None)]
    );
    let asks = format!("flow_{page}_{asks}");
    let (step, partner) = (format!("activity_{page}_{task}"), format!("pool_{page}_{bank}"));
    assert_eq!(ends(out.with_id(&asks)), [step.clone(), partner.clone()]);
    assert_eq!((out.all("collaboration").len(), out.holder(&asks).local()), (1, "collaboration"));
    let shown = out.shown();
    assert!([&format!("lane_{page}_{desk}"), &step, &partner].into_iter().all(|id| shown.contains(&id.as_str())), "{shown:?}");
    assert_eq!(out.edge(&asks).attr("bpmnElement"), Some(asks.as_str()));
    let id = out.node("A").attr("id").unwrap().to_owned();
    assert_eq!(out.planes(), [("Page-1".to_owned(), "process_1".to_owned()), ("Pay".to_owned(), id)]);
    assert_eq!(out.classes(), ["bpmn_write_pool_in_subprocess"]);
    out.assert_noted("bpmn_write_pool_in_subprocess", 1, &["Shop"]);
}

/// A pool inside an expanded sub-process is as one on the page of a sub-process.
#[test]
fn e6_a_pool_in_an_expanded_sub_process_is_a_lane_set_of_it() {
    let mut d = Drawing::new();
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    let (shop, desk) = d.pool(1, "Shop", 5.0);
    d.write(1, desk, "Desk");
    d.put(1, desk, "task", "T");
    run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [shop], "container": wide}));
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess X [task T]]"]);
    assert_eq!(out.lane_sets(out.node("X")), [("Shop".to_owned(), vec![lane("Desk", &["T"])])]);
    assert!(out.all("participant").is_empty());
    out.assert_noted("bpmn_write_pool_in_subprocess", 1, &["Shop"]);
}

/// One empty pool is a drawing that can be written.
#[test]
fn e1_an_empty_pool_alone_is_a_collaboration_of_one_partner() {
    let mut d = Drawing::new();
    d.pool(1, "Bank", 5.0);
    let out = d.export();
    assert_eq!(out.all("participant").into_iter().map(|pool| (name(pool), pool.attr("processRef"))).collect::<Vec<_>>(), [("Bank".to_owned(), None)]);
    assert!(out.all("process").is_empty(), "nothing stands outside the pool");
    assert_eq!(out.classes(), [""; 0]);
}

/// A pool of nothing has a process when it has two lanes, or keeps the id of one.
#[test]
fn an_empty_pool_with_two_lanes_or_a_kept_process_has_a_process() {
    let mut d = Drawing::new();
    let (two, first) = d.pool(1, "Two", 16.0);
    insert_lane(&mut d, 1, two, first);
    let (kept, _) = d.pool(1, "Kept", 6.0);
    d.keep(&json!({"page": 1, "id": kept}), "bpmn_process_id", "Bank_Process");
    let out = d.export();
    // A new pool goes to the back of the page, so the file has the one that was made last first.
    let named: Vec<_> = out.all("participant").into_iter().rev().map(|pool| pool.attr("processRef").unwrap().to_owned()).collect();
    assert_eq!(named, [format!("process_1_{two}"), "Bank_Process".to_owned()]);
    assert_eq!(out.lane_sets(out.with_id(&named[0]))[0].1.len(), 2);
}

/// A pool whose one lane has no heading has no lane set, and one with a heading has.
#[test]
fn the_one_lane_of_a_pool_is_written_when_it_has_a_heading() {
    for (heading, sets) in [("", vec![]), ("Desk", vec![(String::new(), vec![lane("Desk", &["T"])])])] {
        let mut d = Drawing::new();
        let (shop, desk) = d.pool(1, "Shop", 5.0);
        run(&mut d.s, "shape.set_text", json!({"page": 1, "id": desk, "text": heading}));
        d.put(1, desk, "task", "T");
        let out = d.export();
        assert_eq!(out.lane_sets(out.with_id(&format!("process_1_{shop}"))), sets, "{heading:?}");
    }
}

/// What stands in an expanded sub-process is in no lane of the pool, and the sub-process is.
#[test]
fn a_lane_names_the_steps_directly_in_its_process() {
    let mut d = Drawing::new();
    let (shop, desk) = d.pool(1, "Shop", 5.0);
    d.write(1, desk, "Desk");
    let wide = d.put(1, desk, "expanded-sub-process", "X");
    d.put(1, wide, "task", "Inside");
    let out = d.export();
    let process = out.with_id(&format!("process_1_{shop}"));
    assert_eq!(outline(process), "process [subProcess X [task Inside]]");
    assert_eq!(out.lane_sets(process), [(String::new(), vec![lane("Desk", &["X"])])]);
}

/// The process of a pool has the name and the type that the frame's rows say.
#[test]
fn the_process_of_a_pool_says_what_the_rows_of_the_frame_say() {
    for (word, wanted) in [("None", None), ("Private", Some("Private")), ("Abstract", Some("Public")), ("Collaboration", None)] {
        let mut d = Drawing::new();
        let (shop, desk) = d.pool(1, "Shop", 5.0);
        d.put(1, desk, "task", "T");
        d.say(1, shop, "BpmnProcessRef_Name", "Selling");
        d.say(1, shop, "BpmnProcessRef_ProcessType", word);
        let out = d.export();
        let process = out.with_id(&format!("process_1_{shop}"));
        assert_eq!((name(process).as_str(), process.attr("processType")), ("Selling", wanted), "{word}");
    }
}

/// The row holds the name as an opened file has it, blanks and all, and the file has it so again. Blanks alone are no name.
#[test]
fn the_process_of_a_pool_keeps_the_blanks_of_its_name() {
    for (row, wanted) in [(" two  words ", Some(" two  words ")), ("  ", None)] {
        let mut d = Drawing::new();
        let (shop, _) = d.pool(1, "Shop", 5.0);
        // It stands in the lane, for where it stands is what a reader goes by.
        d.drop_at(1, "task", "T", [5.0, 5.0]);
        d.say(1, shop, "BpmnProcessRef_Name", row);
        let out = d.export();
        assert_eq!(out.with_id(&format!("process_1_{shop}")).attr("name"), wanted, "{row:?}");
        assert_eq!(out.opened().export().all("process")[0].attr("name"), wanted, "{row:?}, opened again");
    }
}

/// A cross-functional flowchart round BPMN elements is a pool.
#[test]
fn a_flowchart_round_a_task_is_a_participant() {
    let mut d = Drawing::new();
    let made = run(&mut d.s, "swimlane.create", json!({"page": 1, "x": 1.0, "y": 9.0, "length": 6.0, "lanes": 2}));
    let (frame, second) = (id_at(&made, "frame"), u32::try_from(made["lanes"][1].as_u64().unwrap()).unwrap());
    d.put(1, second, "task", "T");
    let out = d.export();
    assert_eq!(out.all("participant").len(), 1);
    let sets = out.lane_sets(out.with_id(&format!("process_1_{frame}")));
    assert_eq!(sets[0].1.iter().map(|lane| lane.1.clone()).collect::<Vec<_>>(), [vec![], vec!["T".to_owned()]]);
}
