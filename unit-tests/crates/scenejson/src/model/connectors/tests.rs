use super::*;
/// The places of the points of an arrow saved as `points`, on a page of one inch to 96 units.
fn places(points: &[[f64; 2]]) -> Vec<(f64, f64)> {
    let mut e: Element = serde_json::from_value(serde_json::json!({"id":"a","type":"arrow","x":0,"y":0,"width":0,"height":0})).unwrap();
    e.points = points.to_vec();
    let limits = crate::Limits::default();
    let mut b = Budget::new(&limits, crate::Form::Scene);
    let bounds = crate::geom::Bounds { min: Point { x: 0., y: 0. }, max: Point { x: 96., y: 96. } };
    let place = PageTransform::for_bounds(bounds, &limits).unwrap();
    route(&e, &place, &mut b).unwrap().iter().map(|p| (p.x, p.y)).collect()
}
#[test]
fn a_route_drops_the_points_on_top_of_each_other_and_keeps_its_begin_and_end() {
    let kept = places(&[[0., 0.], [0., 0.], [48., 0.], [48., 0.000_000_1], [96., 96.], [96.000_000_01, 96.], [96., 96.]]);
    assert_eq!(kept.len(), 3, "{kept:?}");
    let all_on_one = places(&[[5., 5.], [5., 5.], [5., 5.]]);
    assert_eq!(all_on_one.len(), 2);
    assert_eq!(places(&[[0., 0.], [96., 0.]]).len(), 2);
    // A loop that comes back to its start keeps the way there.
    assert_eq!(places(&[[0., 0.], [96., 0.], [96., 96.], [0., 0.]]).len(), 4);
}
#[test]
fn point_capacity_is_admitted_before_processing_any_point() {
    for count in [1usize, 1000] {
        let mut e: Element =
            serde_json::from_value(serde_json::json!({"id":"line","type":"line","x":0,"y":0,"width":96,"height":96,"points":vec![[0.,0.];count]}))
                .unwrap();
        // As the reader does: the points are the saved ones that are two numbers.
        e.points = std::mem::take(&mut e.saved_points.kept);
        let limits = crate::Limits { max_live_bytes: SHAPE + (count.max(2) * 32) as u64 - 1, ..Default::default() };
        let mut b = Budget::new(&limits, crate::Form::Scene);
        let bounds = crate::geom::Bounds { min: Point { x: 0., y: 0. }, max: Point { x: 96., y: 96. } };
        let place = PageTransform::for_bounds(bounds, &limits).unwrap();
        let error = build(&e, 1, &place, &mut b).unwrap_err();
        assert!(error.words.contains("memory"), "{error}");
        assert_eq!(b.report.work.total, 1, "no point walk before capacity admission");
    }
}
