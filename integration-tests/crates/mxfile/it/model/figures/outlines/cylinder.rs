//! The outline of the old `cylinder`, whose lid follows its height.

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, same_points, vtx};

#[test]
fn the_old_cylinder_has_its_lid_follow_its_height() {
    let style = "shape=cylinder;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;";
    for (height, d) in [20.0, 30.0, 40.0, 60.0, 80.0, 100.0, 150.0, 220.0].into_iter().zip([4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 30.0, 40.0]) {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 100.0, height));
        let shape = only(&read);
        let s = S(&shape);
        let g = s.geo();
        assert_eq!(g.len(), 2, "{height}: two sections");
        let rows = g[0].rows();
        close(rows[2].cells["Y"] * 100.0, d, "{height}: the foot wall is d px above the foot");
        close(rows[0].cells["Y"] * 100.0, height - d, "{height}: the top wall is d px below the top");
        assert!(rows[2].formulas.contains_key("Y"), "{height}: a formula, so that the lid follows a resize");
        close(g[1].rows()[1].cells["B"] * 100.0, height - 2.0 * d, "{height}: the front of the lid drops to 2d");
        let share = d / height;
        same_points(&g[0].draw(), &[(0.0, share), (1.0, share), (1.0, 1.0 - share), (0.0, 1.0 - share), (0.0, share)], "{height}: the outline");
        assert_eq!(s.user().get("drawio_shape").map(String::as_str), Some("cylinder"), "{height}: its name");
        assert_eq!(s.user().get("drawio_library_values").map(String::as_str), Some("boundedLbl=1"), "{height}: its value");
    }
    let read = read_cells(&vtx("2", "1", &format!("{style}direction=south;"), 0.0, 0.0, 100.0, 40.0));
    same_points(&S(&only(&read)).geo()[0].draw(), &[(0.8, 0.0), (0.8, 1.0), (0.2, 1.0), (0.2, 0.0), (0.8, 0.0)], "the outline, the lid on the right");
    let read = read_cells(&vtx("2", "1", "shape=cylinder3;size=15;", 0.0, 0.0, 100.0, 40.0));
    close(S(&only(&read)).geo()[0].draw()[0].1 * 40.0, 15.0, "cylinder3 keeps 15 px");
    let read = read_cells(&vtx("2", "1", "shape=cylinder;size=5;", 0.0, 0.0, 100.0, 60.0));
    close(S(&only(&read)).geo()[0].draw()[0].1 * 60.0, 5.0, "the old cylinder with size=5 keeps 5 px");
}
