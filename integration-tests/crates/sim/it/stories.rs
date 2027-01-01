//! Three processes as a person draws them, with constant times. The comment above each works the run out by hand, and the test holds every number
//! of every table of its results.

use diacraft_sim::{Cell, How, Level, Results, TableName, Trigger, tables};

use crate::models::{Draft, begin, exclusive, finish, length, minutes, sub_process};

/// The rows of each table of `draft`'s whole run, in the order of the tables, each row's cells joined. A number has nine decimals at the most.
fn written(draft: &Draft) -> (Results, Vec<(TableName, Vec<String>)>) {
    let results = draft.results(Level::Resources);
    let number = |value: f64| format!("{value:.9}").trim_end_matches('0').trim_end_matches('.').to_owned();
    let cell = |cell: &Cell| match cell {
        Cell::Text(words) => words.clone(),
        Cell::Count(count) => count.to_string(),
        Cell::Time(value) | Cell::Money(value) | Cell::Share(value) => number(*value),
        Cell::None => "-".to_owned(),
    };
    let tables = tables(&draft.model, &draft.scenario, &results)
        .iter()
        .map(|table| (table.name, table.rows.iter().map(|row| row.iter().map(cell).collect::<Vec<_>>().join("|")).collect()))
        .collect();
    (results, tables)
}

/// Holds the four tables of `draft` to the rows of `processes`, `elements`, `resources` and `run`.
fn hold(draft: &Draft, processes: &[&str], elements: &[&str], resources: &[&str], run: &[&str]) -> Results {
    let (results, found) = written(draft);
    let wanted = [(TableName::Processes, processes), (TableName::Elements, elements), (TableName::Resources, resources), (TableName::Run, run)];
    assert_eq!(found.len(), wanted.len());
    for ((name, rows), (wanted_name, wanted_rows)) in found.iter().zip(wanted) {
        assert_eq!((*name, rows), (wanted_name, &wanted_rows.iter().map(|&row| row.to_owned()).collect::<Vec<_>>()), "{name:?}");
    }
    results
}

/// An order is checked by one of two clerks, and a manager approves it. An order with a missing paper goes to ask for it and is checked again.
///
/// Four orders come, one every 2 minutes. A check takes 6 minutes of a clerk, asking for a paper 5, and an approval 9 minutes of the manager.
/// "Complete?" sends an order to ask for its paper with 10 % and to the approval with the rest. It stands at place 2, so it draws from the stream 8
/// of the vector V41: 0.457, 0.498, 0.660, 0.086 and 0.492 with a seed of 1. Only the fourth token to come there asks.
///
/// - 0, 2: the first two orders are checked. 4: the third waits for a clerk.
/// - 6: the first check ends, the third check begins (waited 2), the manager approves the first order (6 to 15). The fourth order waits.
/// - 8: the second check ends, the fourth begins (waited 2), and the second order waits for the manager.
/// - 12: the third check ends, its order waits for the manager. 14: the fourth check ends and asks for the paper, 14 to 19.
/// - 15: the first order is done, the manager takes the second (waited 7) until 24.
/// - 19: the fourth order is checked again, 19 to 25.
/// - 24: the second order is done, the manager takes the third (waited 12) until 33.
/// - 25: the check ends, and the fourth order waits for the manager. 33: it is taken (waited 8). 42: done.
///
/// A check's times are 6, 6, 8, 8 and 6 and its waits 0, 0, 2, 2 and 0. An approval's times are 9, 16, 21 and 17 and its waits 0, 7, 12 and 8. The
/// orders take 15, 22, 29 and 36. The clerks work 5 times 6 and once 5, 35 of 2 times 42 minutes, and the manager 36 of 42.
#[test]
fn an_order_with_a_check_a_loop_two_clerks_and_a_manager() {
    let mut draft = Draft::new();
    let start = draft.start("Order received", 4);
    draft.data(start).interval = Some(minutes(2.0));
    let check = draft.task("Check order", 6.0);
    let complete = draft.node("Complete?", exclusive());
    let ask = draft.task("Ask for paper", 5.0);
    let approve = draft.task("Approve", 9.0);
    let done = draft.node("Order done", finish());
    draft.chain(&[start, check, complete]);
    draft.share(complete, ask, 0.1);
    draft.flow(complete, approve);
    draft.flow(ask, check);
    draft.flow(approve, done);
    let (clerk, manager) = (draft.resource("Clerk", 2), draft.resource("Manager", 1));
    for (at, fixed, per_minute) in [(0, 0.5, 0.1), (1, 4.0, 0.5)] {
        draft.scenario.resources[at].fixed_cost = fixed;
        draft.scenario.resources[at].unit_cost = per_minute;
    }
    draft.needs(check, How::All, &[(clerk, 1)]);
    draft.needs(ask, How::All, &[(clerk, 1)]);
    draft.needs(approve, How::All, &[(manager, 1)]);
    draft.data(check).fixed_cost = Some(1.0);
    draft.data(approve).fixed_cost = Some(2.0);
    let results = hold(
        &draft,
        &["Orders|4|4|4|15|36|25.5|102"],
        &[
            "Order received|Start event|Orders|-|4|4|0|0|0|0|-|-|-|-|-|-",
            "Check order|Task|Orders|-|5|5|6|8|6.8|34|0|2|0.8|0.979795897|4|5",
            "Complete?|Exclusive gateway|Orders|-|5|5|0|0|0|0|-|-|-|-|-|-",
            "Ask for paper|Task|Orders|-|1|1|5|5|5|5|0|0|0|0|0|0",
            "Approve|Task|Orders|-|4|4|9|21|15.75|63|0|12|6.75|4.322904116|27|8",
            "Order done|End event|Orders|-|4|4|0|0|0|0|-|-|-|-|-|-",
        ],
        &["Clerk|2|0.416666667|6|3|3.5|6.5", "Manager|1|0.857142857|4|16|18|34", "Total|-|-|-|19|21.5|40.5"],
        &["Level|Resource analysis", "Ended|When nothing was left to do", "Length|42", "Seed|1", "Time unit|Minutes"],
    );
    assert_eq!(results.flows, [4, 5, 1, 4, 1, 4]);
}

/// A customer asks and waits for the answer of an expert in the supplier's pool.
///
/// Three customers come, one every 5 minutes. A question is written in 2, sent, and answered. The one expert finds an answer in 8 minutes and
/// the answer is read in 1.
///
/// - The questions are sent at 2, 7 and 12. The expert finds them from 2 to 10, from 10 to 18 (waited 3) and from 18 to 26 (waited 6).
/// - The customers wait for their answers from 2 to 10, 7 to 18 and 12 to 26, and read them until 11, 19 and 27.
///
/// The customers take 11, 14 and 17 minutes, and the supplier 8, 11 and 14, the times of the answers. The expert works 24 of 27 minutes.
#[test]
fn two_pools_with_a_question_and_an_answer() {
    let mut draft = Draft::new();
    draft.model.processes[0].name = "Customer".to_owned();
    let start = draft.start("Customer comes", 3);
    draft.data(start).interval = Some(minutes(5.0));
    let write = draft.task("Write question", 2.0);
    let ask = draft.node("Ask", diacraft_sim::Kind::Throw(Trigger::Message));
    let answer = draft.node("Answer", diacraft_sim::Kind::Catch(Trigger::Message));
    let read = draft.task("Read answer", 1.0);
    let done = draft.node("Done", finish());
    draft.chain(&[start, write, ask, answer, read, done]);
    let supplier = draft.pool("Supplier");
    let asked = draft.node_of(supplier, "Question in", diacraft_sim::Kind::Start(Trigger::Message));
    let find = draft.task_of(supplier, "Find answer", 8.0);
    let sent = draft.node_of(supplier, "Answer sent", diacraft_sim::Kind::End(Trigger::Message));
    draft.chain(&[asked, find, sent]);
    draft.message(ask, asked);
    draft.message(sent, answer);
    let expert = draft.resource("Expert", 1);
    draft.scenario.resources[0].fixed_cost = 2.0;
    draft.scenario.resources[0].unit_cost = 1.0;
    draft.needs(find, How::All, &[(expert, 1)]);
    let results = hold(
        &draft,
        &["Customer|3|3|3|11|17|14|9", "Supplier|3|3|3|8|14|11|33"],
        &[
            "Customer comes|Start event|Customer|-|3|3|0|0|0|0|-|-|-|-|-|-",
            "Write question|Task|Customer|-|3|3|2|2|2|6|0|0|0|0|0|0",
            "Ask|Intermediate event|Customer|-|3|3|0|0|0|0|-|-|-|-|-|-",
            "Answer|Intermediate event|Customer|-|3|3|8|14|11|33|-|-|-|-|-|-",
            "Read answer|Task|Customer|-|3|3|1|1|1|3|0|0|0|0|0|0",
            "Done|End event|Customer|-|3|3|0|0|0|0|-|-|-|-|-|-",
            "Question in|Start event|Supplier|-|3|3|0|0|0|0|-|-|-|-|-|-",
            "Find answer|Task|Supplier|-|3|3|8|14|11|33|0|6|3|2.449489743|9|0",
            "Answer sent|End event|Supplier|-|3|3|0|0|0|0|-|-|-|-|-|-",
        ],
        &["Expert|1|0.888888889|3|6|24|30", "Total|-|-|-|6|24|30"],
        &["Level|Resource analysis", "Ended|When nothing was left to do", "Length|27", "Seed|1", "Time unit|Minutes"],
    );
    assert_eq!((length(&results), results.flows), (27.0, vec![3, 3, 3, 3, 3, 3, 3]));
}

/// A parcel is picked and packed in a sub-process, which has 9 minutes. When they are over, the order is apologized for.
///
/// Three orders come, one every 4 minutes. Picking takes 3 minutes and packing 5 minutes of the one packer, shipping 2 and the apology 1.
///
/// - The first order is picked until 3, packed until 8, shipped until 10.
/// - The second is picked from 4 to 7, waits for the packer until 8, is packed until 13, which is the instant of its deadline: the work is done, and
///   it goes on. It is shipped until 15.
/// - The third is picked from 8 to 11, waits until 13 and is packed, but its deadline is at 17: the packer is free again at 17 after 4 minutes, the
///   order is apologized for until 18.
///
/// The sub-process takes 8 and 9 minutes and the third token does not complete it. Its fixed cost of 3 is charged when it begins, three times, and
/// that of picking, 1. Packing's waits are 0, 1 and 2 and its times 5 and 6. The orders take 10, 11 and 10. The packer works 5, 5 and 4 of 18.
#[test]
fn a_sub_process_with_a_deadline_on_its_edge() {
    let mut draft = Draft::new();
    let start = draft.start("Order received", 3);
    draft.data(start).interval = Some(minutes(4.0));
    let parcel = draft.node("Prepare parcel", sub_process());
    let (timer, too_late) = draft.edge(parcel, Trigger::Timer, true);
    draft.model.nodes[timer.0 as usize].name = "Too long".to_owned();
    draft.model.nodes[too_late.0 as usize].kind = crate::models::work();
    draft.model.nodes[too_late.0 as usize].name = "Apologize".to_owned();
    draft.data(too_late).time = Some(minutes(1.0));
    draft.data(timer).time = Some(minutes(9.0));
    let begins = draft.inside(parcel, "Begin", begin());
    let pick = draft.task_inside(parcel, "Pick", 3.0);
    let pack = draft.task_inside(parcel, "Pack", 5.0);
    let packed = draft.inside(parcel, "Packed", finish());
    let ship = draft.task("Ship", 2.0);
    let shipped = draft.node("Shipped", finish());
    let late = draft.node("Late", finish());
    draft.chain(&[start, parcel, ship, shipped]);
    draft.chain(&[begins, pick, pack, packed]);
    draft.flow(too_late, late);
    let packer = draft.resource("Packer", 1);
    draft.scenario.resources[0].fixed_cost = 1.0;
    draft.scenario.resources[0].unit_cost = 0.5;
    draft.needs(pack, How::All, &[(packer, 1)]);
    draft.data(parcel).fixed_cost = Some(3.0);
    draft.data(pick).fixed_cost = Some(1.0);
    hold(
        &draft,
        &["Orders|3|3|3|10|11|10.333333333|25"],
        &[
            "Order received|Start event|Orders|-|3|3|0|0|0|0|-|-|-|-|-|-",
            "Prepare parcel|Sub-process|Orders|-|3|2|8|9|8.5|17|-|-|-|-|-|9",
            "Too long|Event on an edge|Orders|-|1|1|0|0|0|0|-|-|-|-|-|-",
            "Apologize|Task|Orders|-|1|1|1|1|1|1|0|0|0|0|0|0",
            "Begin|Start event|Orders|Prepare parcel|3|3|0|0|0|0|-|-|-|-|-|-",
            "Pick|Task|Orders|Prepare parcel|3|3|3|3|3|9|0|0|0|0|0|3",
            "Pack|Task|Orders|Prepare parcel|3|2|5|6|5.5|11|0|2|1|0.816496581|3|0",
            "Packed|End event|Orders|Prepare parcel|2|2|0|0|0|0|-|-|-|-|-|-",
            "Ship|Task|Orders|-|2|2|2|2|2|4|0|0|0|0|0|0",
            "Shipped|End event|Orders|-|2|2|0|0|0|0|-|-|-|-|-|-",
            "Late|End event|Orders|-|1|1|0|0|0|0|-|-|-|-|-|-",
        ],
        &["Packer|1|0.777777778|3|3|7|10", "Total|-|-|-|3|7|10"],
        &["Level|Resource analysis", "Ended|When nothing was left to do", "Length|18", "Seed|1", "Time unit|Minutes"],
    );
}
