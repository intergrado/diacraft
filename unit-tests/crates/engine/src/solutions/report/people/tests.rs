use super::*;

/// An export that has written nothing, with the columns an import reads.
fn empty() -> People {
    let columns: Vec<String> = HEADINGS.iter().map(|h| (*h).to_owned()).collect();
    let mapping = recognized(&columns).unwrap();
    People { bytes: Vec::new(), pages: 0, positions: 0, columns, mapping, cut: false, notes: Vec::new() }
}

fn written(guarded: usize, cut: usize) -> Vec<String> {
    let mut out = empty();
    writer_notes(guarded, cut, &mut out);
    out.notes
}

fn imported(without_manager: usize, in_loops: usize) -> Vec<String> {
    let mut out = empty();
    import_notes(&mut out, without_manager, in_loops);
    out.notes
}

fn left(second_managers: usize, hidden_fields: usize, unread_fields: usize) -> Vec<String> {
    let mut out = empty();
    notes(&Gathered { second_managers, hidden_fields, unread_fields, ..Gathered::default() }, &[], &mut out);
    out.notes
}

#[test]
fn the_fields_the_writer_changed_are_said_for_each_count() {
    let quote = "given a quote, so that a spreadsheet shows the text and does not run it: an import takes it off.";
    let cut = |n: usize, verb: &str| format!("{n} {verb} longer than {} characters and cut.", diacraft_data::MAX_FIELD_CHARS);
    assert_eq!(written(0, 0), Vec::<String>::new());
    assert_eq!(written(1, 0), [format!("1 field was {quote}")]);
    assert_eq!(written(2, 0), [format!("2 fields were {quote}")]);
    assert_eq!(written(1_000, 0), [format!("1000 fields were {quote}")]);
    assert_eq!(written(0, 1), [cut(1, "field was")]);
    assert_eq!(written(0, 2), [cut(2, "fields were")]);
    assert_eq!(written(0, 1_000), [cut(1_000, "fields were")]);
}

#[test]
fn the_people_in_a_loop_are_said_for_each_count() {
    let many = |n: usize| format!("{n} people are in a loop of reporting lines, or under one: an import cannot place them.");
    assert_eq!(imported(0, 0), Vec::<String>::new());
    assert_eq!(imported(0, 1), ["1 person is in a loop of reporting lines, or under one: an import cannot place them."]);
    assert_eq!(imported(0, 2), [many(2)]);
    assert_eq!(imported(0, 1_000), [many(1_000)]);
}

#[test]
fn what_is_left_out_of_the_people_is_said_for_each_count() {
    let second = |n: usize, who: &str| format!("{n} {who} a second manager, which a table cannot hold: it was left out.");
    assert_eq!(left(0, 0, 0), Vec::<String>::new());
    assert_eq!(left(1, 0, 0), [second(1, "person has")]);
    assert_eq!(left(2, 0, 0), [second(2, "people have")]);
    assert_eq!(left(1_000, 0, 0), [second(1_000, "people have")]);
    assert_eq!(left(0, 1, 0), ["1 hidden Shape Data field was left out."]);
    assert_eq!(left(0, 2, 0), ["2 hidden Shape Data fields were left out."]);
    assert_eq!(left(0, 1_000, 0), ["1000 hidden Shape Data fields were left out."]);
    assert_eq!(left(0, 0, 1), ["1 fields past the most a shape holds were not read."]);
    assert_eq!(left(0, 0, 2), ["2 fields past the most a shape holds were not read."]);
}
