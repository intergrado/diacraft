use diacraft_engine::Session;
use diacraft_engine::data::Table;
use serde_json::json;

use super::{DiacraftApp, defaults};

/// The columns the wizard chooses: (identifier, reports to, name, title).
type Chosen = (usize, usize, usize, Option<usize>);

fn chosen(headings: &[&str]) -> Chosen {
    let table = Table { headers: headings.iter().map(|&heading| heading.to_owned()).collect(), rows: Vec::new(), blank_formulas: 0 };
    let map = defaults(&table);
    (map.identifier, map.reports_to, map.name, map.title)
}

#[test]
fn the_columns_are_found_whatever_the_case_and_spelling_of_the_headings() {
    let cases: [(&[&str], Chosen); 12] = [
        (&["Id", "Name", "Title", "Reports to"], (0, 3, 1, Some(2))),
        (&["Name", "Reports_To", "Title"], (0, 1, 0, Some(2))),
        (&["EMPLOYEE_ID", "FULL NAME", "MANAGER ID"], (0, 2, 1, None)),
        (&["ID", "Id", "Name", "Manager"], (0, 3, 2, None)),
        // The heading written as the word goes before one that only reads the same.
        (&["Id", "ID", "Name", "Manager"], (1, 3, 2, None)),
        // Of two that only read the same, the first.
        (&["id", "I_D", "Name", "Boss"], (0, 3, 2, None)),
        (&["Employee-ID", "Display.Name", "Supervisor #", "Job Title"], (0, 2, 1, Some(3))),
        (&["Role", "Employee", "Boss", "Position"], (3, 2, 1, Some(0))),
        // No heading says who one reports to: the first column that is not one of the others.
        (&["Title", "Name", "Team"], (1, 2, 1, Some(0))),
        (&["A", "B", "C"], (0, 1, 0, None)),
        // A table of one column has no second one: the wizard refuses it.
        (&["Person"], (0, 1, 0, None)),
        (&["İD", "Adı", "Yönetici"], (0, 1, 0, None)),
    ];
    let wrong: Vec<_> =
        cases.iter().map(|&(headings, expected)| (headings, chosen(headings), expected)).filter(|&(_, found, expected)| found != expected).collect();
    assert!(wrong.is_empty(), "(headings, chosen, expected): {wrong:?}");
}

#[test]
fn a_completion_whose_input_is_not_an_object_is_refused_and_not_a_panic() {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).expect("a drawing");
    let revision = app.session.revision();
    for input in [json!("x"), json!(3), json!(null)] {
        let result = app.finish_employee_import(1, revision, json!({"input": input}));
        assert!(result.is_err(), "{input:?}");
    }
}
