use super::*;

/// The Home tab's controls a pane or the mini toolbar asks for are those of its groups' top level: a row of one of its menus is not found.
#[test]
fn a_home_control_is_of_the_top_level_and_a_row_of_a_menu_is_not_found() {
    assert_eq!(home_control("Bold").map(|c| c.id), Some("Bold"));
    assert_eq!(home_control("ChangeCaseDialogClassic").map(|c| c.id), Some("ChangeCaseDialogClassic"));
    assert!(home_control("TextAllCaps").is_none(), "a row of the Change Case menu");
    assert!(home_control("no such control").is_none());
}

#[test]
fn the_home_order_buttons_are_split_buttons_whose_rows_run_one_step_first() {
    let front = home_control("ObjectBringToFrontMenu").expect("the Bring to Front control");
    assert_eq!((front.kind, front.key, front.command, front.args), (Kind::Split, "AF", Some("arrange.order"), r#"{"to":"front"}"#));
    assert_eq!(front.items.iter().map(|row| row.label).collect::<Vec<_>>(), ["Bring Forward", "Bring to Front"]);
    let back = home_control("ObjectSendToBackMenu").expect("the Send to Back control");
    assert_eq!((back.kind, back.key, back.command, back.args), (Kind::Split, "AE", Some("arrange.order"), r#"{"to":"back"}"#));
    assert_eq!(back.items.iter().map(|row| row.label).collect::<Vec<_>>(), ["Send Backward", "Send to Back"]);
}
