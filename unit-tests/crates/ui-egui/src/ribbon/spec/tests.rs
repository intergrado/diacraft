use super::*;

/// The Home tab's controls a pane or the mini toolbar asks for are those of its groups' top level: a row of one of its menus is not found.
#[test]
fn a_home_control_is_of_the_top_level_and_a_row_of_a_menu_is_not_found() {
    assert_eq!(home_control("Bold").map(|c| c.id), Some("Bold"));
    assert_eq!(home_control("ChangeCaseDialogClassic").map(|c| c.id), Some("ChangeCaseDialogClassic"));
    assert!(home_control("TextAllCaps").is_none(), "a row of the Change Case menu");
    assert!(home_control("no such control").is_none());
}
