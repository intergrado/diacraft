//! The rule sets DiaCraft ships (`check-diagram.md`): the texts of the Flowchart and the DiaCraft Rule Set as a drawing's file holds them, and the table
//! that offers all four.

use diacraft_doc::RuleSet;
use diacraft_engine::validate::rule_sets;
use serde_json::json;

use crate::{blank_session, run};

const TABLE: &str = include_str!("shipped_rules.tsv");

/// Every rule of `set` as the table has it: its name, category, description, target, filter and test.
fn texts(set: &RuleSet) -> Vec<[String; 6]> {
    let text = |r: &diacraft_doc::Rule| {
        [r.name_u.to_string(), r.category.to_string(), r.description.to_string(), r.target.to_string(), r.filter.to_string(), r.test.to_string()]
    };
    set.rules.iter().map(text).collect()
}

/// The rows of the table for the set whose universal name is `name_u`, in order.
fn rows_of(name_u: &str) -> Vec<[String; 6]> {
    let columns = ["name_u", "category", "description", "target", "filter", "test"];
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|row| row.get("set") == name_u).collect();
    for (place, row) in rows.iter().enumerate() {
        assert_eq!(usize::try_from(row.i64("place")).unwrap(), place + 1, "{name_u}: the rows are in order");
    }
    rows.iter().map(|row| columns.map(|column| row.get(column).to_owned())).collect()
}

#[test]
fn each_rule_of_the_two_sets_has_the_texts_of_the_table() {
    for (set, count) in [(rule_sets::flowchart(), 11), (rule_sets::diacraft(), 2)] {
        let want = rows_of(&set.name_u);
        assert_eq!((want.len(), set.rules.len()), (count, count), "{}", set.name_u);
        for (got, want) in texts(&set).iter().zip(&want) {
            assert_eq!(got, want, "{}", set.name_u);
        }
    }
}

#[test]
fn the_two_sets_say_who_they_are_and_are_on() {
    let about = |set: &RuleSet| (set.name_u.to_string(), set.name.to_string(), set.description.to_string(), set.enabled, set.hidden);
    let flowchart = "Checks that a flowchart starts and ends, and that its shapes are joined by connectors.";
    assert_eq!(about(&rule_sets::flowchart()), ("Flowchart".to_owned(), String::new(), flowchart.to_owned(), true, Some(false)));
    let diacraft = "Finds connectors that are not glued at both ends, and shapes that overlap.";
    assert_eq!(about(&rule_sets::diacraft()), ("DiaCraft".to_owned(), "DiaCraft Rule Set".to_owned(), diacraft.to_owned(), true, Some(false)));
}

/// The table names each set as the window does, and by the word that the import takes for it.
#[test]
fn each_set_of_the_table_is_the_one_its_word_imports() {
    let offered: Vec<_> = rule_sets::shipped().iter().map(|set| (set.name_u, set.shown, set.word)).collect();
    assert_eq!(
        offered,
        [
            ("Flowchart", "Flowchart Rule Set", "flowchart"),
            ("DiaCraft", "DiaCraft Rule Set", "diacraft"),
            ("BPMN 2.0", "BPMN 2.0 Rule Set", "bpmn"),
            ("DiaCraftBPMN", "DiaCraft BPMN Rule Set", "diacraft_bpmn"),
        ]
    );
    for offer in rule_sets::shipped() {
        let mut s = blank_session();
        run(&mut s, "process.import_rules", json!({"from": offer.word}));
        let [imported] = &s.document().unwrap().validation.rule_sets[..] else { panic!("{} imports one set", offer.word) };
        let made = (offer.make)();
        assert_eq!((&*imported.name_u, texts(imported)), (offer.name_u, texts(&made)));
        assert_eq!(&*made.name_u, offer.name_u);
    }
}
