use diacraft_engine::doc::data_sets::{Column, DataSets, NewDataSet};

use super::*;

/// The lines of a dialog on columns called `names`, in that order.
fn lines(names: &[&str]) -> Vec<Line> {
    names.iter().enumerate().map(|(place, name)| Line::of(&Column::new(*name, format!("_VisDM_{place}")), place, "en-US", "EUR")).collect()
}

/// The names and the order a data set of the columns `names` has after the calls of `changes` run against it in order, as `data.columns` runs them.
fn after(names: &[&str], calls: &[Value]) -> Vec<String> {
    let mut sets = DataSets::default();
    let columns = names.iter().enumerate().map(|(at, name)| Column::new(*name, format!("_VisDM_{at}"))).collect();
    let id = sets.add(NewDataSet { name: "t".to_owned(), columns, ..NewDataSet::default() }).unwrap();
    for call in calls {
        let column = call["column"].as_str().unwrap();
        let set = sets.get_mut(id).unwrap();
        if let Some(name) = call["display_name"].as_str() {
            set.rename_column(column, name).unwrap_or_else(|e| panic!("{call}: {e}"));
        }
        if call["reset_name"] == json!(true) {
            set.reset_column_name(column).unwrap_or_else(|e| panic!("{call}: {e}"));
        }
        if let Some(place) = call["order"].as_u64() {
            set.move_column(column, usize::try_from(place).unwrap()).unwrap();
        }
    }
    sets.get(id).unwrap().columns_in_window().iter().map(|c| c.display_name.to_string()).collect()
}

/// Every order of four columns is reached by the moves the draft sends.
#[test]
fn the_moves_sent_reach_every_order() {
    let names = ["A", "B", "C", "D"];
    let mut orders = vec![Vec::new()];
    for _ in names {
        orders = orders
            .into_iter()
            .flat_map(|o: Vec<usize>| (0..names.len()).filter(|n| !o.contains(n)).map(|n| [o.clone(), vec![n]].concat()).collect::<Vec<_>>())
            .collect();
    }
    assert_eq!(orders.len(), 24);
    for order in orders {
        let mut draft = lines(&names);
        // The lines in the order asked for.
        draft.sort_by_key(|l| order.iter().position(|&n| n == l.place));
        let wanted: Vec<String> = draft.iter().map(|l| l.name.clone()).collect();
        assert_eq!(after(&names, &changes(1, &draft)), wanted, "{order:?}");
    }
}

#[test]
fn two_columns_that_swap_their_names_get_them() {
    let names = ["A", "B", "C"];
    for new in [["B", "A", "C"], ["B", "C", "A"], ["C", "A", "B"], ["B", "D", "A"]] {
        let mut draft = lines(&names);
        for (line, name) in draft.iter_mut().zip(new) {
            name.clone_into(&mut line.name);
        }
        assert!(refusal(&draft).is_none());
        assert_eq!(after(&names, &changes(1, &draft)), new, "{new:?}");
    }
}

#[test]
fn a_column_not_changed_is_not_sent_and_a_changed_one_once() {
    let mut draft = lines(&["A", "B", "C"]);
    assert!(changes(1, &draft).is_empty());
    draft.get_mut(1).unwrap().width = "80".to_owned();
    draft.get_mut(1).unwrap().visible = false;
    assert_eq!(changes(1, &draft), [json!({"set": 1, "column": "B", "visible": false, "width": 80})]);
}

#[test]
fn a_width_is_taken_in_its_range_and_a_name_must_be_the_columns_own() {
    let with_width = |text: &str| {
        let mut draft = lines(&["A", "B"]);
        draft.get_mut(0).unwrap().width = text.to_owned();
        refusal(&draft).is_some()
    };
    for good in ["16", "2000", "2,000", " 52 ", "100"] {
        assert!(!with_width(good), "{good}");
    }
    // A comma that is no mark of thousands is not dropped: 12,5 is not 125.
    for bad in ["5", "15", "2001", "", "-20", "52.5", "wide", "12,5", "1,00", "5,2,0"] {
        assert!(with_width(bad), "{bad}");
    }
    let with_name = |text: &str| {
        let mut draft = lines(&["A", "B"]);
        draft.get_mut(0).unwrap().name = text.to_owned();
        refusal(&draft).is_some()
    };
    assert!(with_name("B") && with_name("b") && with_name("") && with_name("   "));
    assert!(!with_name("a") && !with_name("Z"));
}
