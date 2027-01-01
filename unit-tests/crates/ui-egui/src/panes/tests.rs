use super::*;

#[test]
fn panes_open_close_and_share_a_space() {
    let mut s = PanesState::default();
    s.open(Pane::SizePosition);
    s.open(Pane::PanZoom);
    s.open(Pane::SizePosition);
    assert_eq!(s.layout(), [["size_position"], ["pan_zoom"]]);
    assert!(s.dock(Pane::PanZoom, Some(Pane::SizePosition)));
    assert_eq!(s.layout(), [vec!["size_position", "pan_zoom"]], "the second is a tab of the first, and on top");
    assert_eq!(s.spaces[0].active, 1);
    assert!(!s.dock(Pane::FormatShape, Some(Pane::DrawingExplorer)), "nothing to share with");
    assert!(!s.is_open(Pane::FormatShape));
    s.close(Pane::SizePosition);
    assert_eq!(s.layout(), [["pan_zoom"]]);
    assert!(s.dock(Pane::PanZoom, None));
    s.open(Pane::FormatShape);
    s.move_space(Pane::FormatShape, true);
    assert_eq!(s.layout(), [["format_shape"], ["pan_zoom"]]);
    s.move_space(Pane::FormatShape, true);
    assert_eq!(s.layout()[0], ["format_shape"], "the top space does not go higher");
    s.close(Pane::FormatShape);
    s.close(Pane::PanZoom);
    assert!(s.spaces.is_empty());
}

#[test]
fn a_pane_docks_at_each_side_and_goes_back_there_when_it_opens_again() {
    let mut s = PanesState::default();
    let pane = Window::Pane(Pane::PanZoom);
    s.open(Pane::SizePosition);
    for side in Side::ALL {
        s.dock_alone(Pane::PanZoom, side);
        assert_eq!(s.side_of(pane), Some(side));
        assert_eq!(s.layout_at(side).last(), Some(&vec!["pan_zoom"]), "at the end of the dock");
        s.close(Pane::PanZoom);
        assert_eq!(s.side_of(pane), None);
        s.open(Pane::PanZoom);
        assert_eq!(s.side_of(pane), Some(side), "opened again where it was last");
    }
    assert_eq!(s.layout(), [["size_position"]], "what the layout says is the dock at the right");
    assert_eq!(s.docks.home(Window::Shapes), Side::Left);
    assert_eq!(s.docks.home(Window::Pane(Pane::ExternalData)), Side::Bottom);
    assert_eq!(s.docks.home(Window::Pane(Pane::Comments)), Side::Right);
}

#[test]
fn a_space_changes_places_with_the_next_of_its_own_dock() {
    let mut s = PanesState::default();
    s.dock_alone(Pane::SizePosition, Side::Top);
    s.dock_alone(Pane::Comments, Side::Right);
    s.dock_alone(Pane::PanZoom, Side::Top);
    assert_eq!(s.neighbours(Pane::SizePosition, true), None);
    assert!(s.neighbours(Pane::SizePosition, false).is_some());
    assert_eq!(s.neighbours(Pane::Comments, false), None, "it stands alone in its dock");
    s.move_space(Pane::SizePosition, false);
    assert_eq!(s.layout_at(Side::Top), [["pan_zoom"], ["size_position"]]);
    assert_eq!(s.layout(), [["comments"]]);
    // A pane that joins a space goes to its side.
    assert!(s.dock(Pane::Comments, Some(Pane::PanZoom)));
    assert_eq!(s.layout_at(Side::Top), [vec!["pan_zoom", "comments"], vec!["size_position"]]);
    assert_eq!(s.docks.home(Window::Pane(Pane::Comments)), Side::Top);
}

#[test]
fn a_pane_that_was_closed_while_it_hid_by_itself_does_so_again() {
    let mut s = PanesState::default();
    s.open(Pane::PanZoom);
    s.spaces[0].hides = true;
    s.close(Pane::PanZoom);
    s.close(Pane::PanZoom);
    s.open(Pane::PanZoom);
    assert!(s.spaces[0].hides);
    s.spaces[0].hides = false;
    s.close(Pane::PanZoom);
    s.open(Pane::PanZoom);
    assert!(!s.spaces[0].hides);
}
