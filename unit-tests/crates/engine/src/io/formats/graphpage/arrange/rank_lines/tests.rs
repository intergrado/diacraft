use super::*;

#[test]
fn the_lines_of_a_graph_diacraft_lays_out_are_of_the_flowchart_style_of_its_way() {
    for (ranks, style) in
        [(Direction::TopToBottom, 5.0), (Direction::LeftToRight, 6.0), (Direction::BottomToTop, 12.0), (Direction::RightToLeft, 13.0)]
    {
        assert_eq!(RankLines::RightAngle.cells(Some(ranks)), (style, 1.0), "{ranks:?}");
        assert_eq!(RankLines::Curved.cells(Some(ranks)), (style, 2.0), "{ranks:?}");
        assert_eq!(RankLines::Straight.cells(Some(ranks)), (2.0, 1.0), "{ranks:?}");
    }
}

#[test]
fn the_lines_of_a_graph_its_file_places_go_by_where_the_shapes_stand() {
    assert_eq!(RankLines::RightAngle.cells(None), (1.0, 1.0));
    assert_eq!(RankLines::Curved.cells(None), (1.0, 2.0));
    assert_eq!(RankLines::Straight.cells(None), (2.0, 1.0));
}
