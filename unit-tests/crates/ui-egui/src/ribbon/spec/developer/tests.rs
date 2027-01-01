use super::*;

/// The ids of the rows of a menu, in order.
fn ids(rows: &[Ctl]) -> Vec<&'static str> {
    rows.iter().map(|c| c.id).collect()
}

/// The Developer menu lists the nine operations; the Draw menu is the same rows with Fit Curve before the last.
#[test]
fn the_draw_menu_is_the_developer_menu_with_fit_curve_before_the_last() {
    let developer = ids(OPERATIONS);
    assert_eq!(
        developer,
        [
            "ShapesObjectUnion",
            "ShapesObjectCombine",
            "ShapesObjectFragment",
            "ShapesObjectIntersect",
            "ShapesObjectSubtract",
            "ShapesObjectJoin",
            "ShapesObjectTrim",
            "ShapesObjectOffset",
            "ShapesObjectUpdateAlignmentBox",
        ]
    );
    let mut draw = developer;
    draw.insert(draw.len() - 1, "FitCurveDialog");
    assert_eq!(ids(DRAW_OPERATIONS), draw);
}
