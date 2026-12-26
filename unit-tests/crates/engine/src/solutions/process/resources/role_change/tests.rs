use super::*;

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// What `change` makes of a role that holds `value`.
fn made(change: &RoleChange, value: Option<&str>) -> Result<Option<String>, Problem> {
    let roles = Roles::default().changed(|role, _| value.filter(|_| role == Role::Responsible).map(str::to_owned));
    change.made_of(&roles, Role::Responsible)
}

#[test]
fn names_given_are_the_role_and_names_added_or_removed_leave_the_others() {
    let two = names(&["Auditor", "Clerk"]);
    for (change, value, after) in [
        (RoleChange::Replace(two.clone()), "Clerk;Boss", "Auditor;Clerk"),
        (RoleChange::Replace(Vec::new()), "Clerk", ""),
        (RoleChange::Add(two.clone()), "clerk;Boss", "clerk;Boss;Auditor"),
        (RoleChange::Remove(two), "clerk;Boss", "Boss"),
    ] {
        assert_eq!(made(&change, Some(value)), Ok(Some(after.to_owned())), "{change:?}");
    }
}

#[test]
fn a_change_that_says_what_is_there_leaves_the_text_as_it_was() {
    let clerk = names(&["Clerk"]);
    let value = "Clerk ;Boss";
    assert_eq!(made(&RoleChange::Replace(names(&["Clerk", "Boss"])), Some(value)), Ok(Some(value.to_owned())));
    assert_eq!(made(&RoleChange::Add(clerk.clone()), Some(value)), Ok(Some(value.to_owned())));
    assert_eq!(made(&RoleChange::Remove(names(&["Auditor"])), Some(value)), Ok(Some(value.to_owned())));
    assert_eq!((made(&RoleChange::Replace(Vec::new()), None), made(&RoleChange::Remove(clerk), None)), (Ok(None), Ok(None)));
}

#[test]
fn a_role_holds_32_names_and_one_too_many_of_a_file_can_be_taken_out() {
    let many: Vec<String> = (0..33).map(|n| format!("Name {n}")).collect();
    let refused = made(&RoleChange::Replace(many.clone()), Some("")).unwrap_err();
    assert_eq!(refused.message, "One role of an activity holds at most 32 names.");
    let full = many[..32].join(";");
    assert!(made(&RoleChange::Add(names(&["Clerk"])), Some(&full)).is_err());
    assert_eq!(made(&RoleChange::Add(names(&["name 3"])), Some(&full)), Ok(Some(full)));
    let over = format!("{};Clerk", many.join(";"));
    assert_eq!(made(&RoleChange::Remove(names(&["Clerk"])), Some(&over)), Ok(Some(many.join(";"))));
}
