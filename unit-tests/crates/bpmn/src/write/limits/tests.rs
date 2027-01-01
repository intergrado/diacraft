use diacraft_container::xml::{El, Node};

use super::*;
use crate::write::Ids;
use crate::write::part::Part;
use crate::write::room::{Further, Room};
use crate::write::tests::make::{key, nodes, task};
use crate::write::write_with;

/// The table with the limit of `what` at `most`.
fn lowered(what: What, most: usize) -> [Limit; 12] {
    let mut table = TABLE;
    for limit in table.iter_mut().filter(|limit| limit.what == what) {
        limit.most = most;
    }
    table
}

fn tasks(count: u32) -> crate::write::model::File {
    nodes((1..=count).map(|shape| task(shape, "")).collect())
}

#[test]
fn eleven_tasks_are_refused_when_the_limit_of_shapes_is_ten() {
    let table = lowered(What::Shapes, 10);
    assert_eq!(check(&tasks(10), &table), Ok(()));
    let words = "this drawing has more than 10 BPMN shapes, the most that DiaCraft writes into one process model";
    assert_eq!(check(&tasks(11), &table), Err(Refusal::Limit(words.to_owned())));
}

#[test]
fn the_words_of_each_row_have_its_number_with_commas() {
    let numbers = ["128", "5,000", "8,000", "256", "128", "32", "10,000", "200,000", "1,000,000", "512", "256 KiB", "16 MiB"];
    for (limit, number) in TABLE.iter().zip(numbers) {
        let Refusal::Limit(words) = limit.refusal() else { panic!() };
        assert!(words.contains(&format!("more than {number}")), "{words}");
    }
}

#[test]
fn what_is_kept_counts_toward_the_limit_of_the_file() {
    let file = tasks(1);
    let text = "x".repeat(MAX_FILE_BYTES);
    let large = El { name: "acme:x".to_owned(), children: vec![Node::Text(text)], ..El::default() };
    let mut room = Room::default();
    room.further.insert((key(1), Part::Itself), Further { extension: vec![Node::El(large)], ..Further::default() });
    let error = write_with(&file, &Ids::of(&file), None, &room).unwrap_err();
    assert_eq!(error, FILE.refusal());
}
