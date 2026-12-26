use super::*;

fn roles(responsible: &str, informed: Option<&str>) -> Roles {
    Roles([Some(responsible.to_owned()), None, None, informed.map(str::to_owned)])
}

#[test]
fn a_role_shows_its_first_32_names_each_once() {
    let many: Vec<String> = (0..40).map(|n| format!("Name {n}")).collect();
    let roles = roles(&format!("name 0; {}", many.join(" ; ")), Some("Clerk;clerk"));
    let shown = roles.names(Role::Responsible);
    assert_eq!((shown.len(), shown.first(), shown.last()), (32, Some(&"name 0"), Some(&"Name 31")));
    assert_eq!((roles.names(Role::Informed), roles.names(Role::Consulted).len()), (vec!["Clerk"], 0));
    assert_eq!(roles.all(Role::Responsible).count(), 41);
}

#[test]
fn a_rename_writes_the_rows_that_hold_the_name_and_leaves_the_others_as_they_are() {
    let was = roles("Finance; clerk", Some("Boss ;Finance"));
    assert_eq!(was.renamed("clerk", Some("Case Clerk")), roles("Finance;Case Clerk", Some("Boss ;Finance")));
    assert_eq!(was.renamed("nobody", Some("Case Clerk")), was);
}

#[test]
fn a_rename_to_a_name_that_is_there_leaves_it_once() {
    assert_eq!(roles("Clerk;Finance;Case Clerk", None).renamed("clerk", Some("Case Clerk")), roles("Case Clerk;Finance", None));
}

#[test]
fn a_name_taken_out_leaves_the_row_empty_and_there() {
    assert_eq!(roles("Clerk", Some("Clerk;Finance")).renamed("clerk", None), roles("", Some("Finance")));
}
