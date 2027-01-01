use egui::pos2;

use super::*;

/// Every base draws something, at the two sizes the ribbon uses, in both states, without a panic.
#[test]
fn every_icon_paints_shapes_in_both_states() {
    let ctx = egui::Context::default();
    let t = Tokens::light();
    let bases = [
        Base::Page,
        Base::Pages,
        Base::Bold,
        Base::Gear,
        Base::Cylinder,
        Base::Star,
        Base::Mark,
        Base::Undo,
        Base::Redo,
        Base::Octagon,
        Base::Printer,
        Base::PagePortrait,
        Base::PageLandscape,
        Base::Play,
        Base::Pause,
        Base::Stop,
        Base::HandDrawn,
    ];
    for base in bases {
        for size in [18.0, 32.0] {
            for enabled in [true, false] {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let r = Rect::from_min_size(pos2(4.0, 4.0), egui::vec2(size, size));
                    paint(ui.painter(), r, Icon::of(base).with(Badge::Plus), &t, enabled);
                });
                out.textures_delta.clear();
                assert!(!out.shapes.is_empty(), "{base:?} at {size} painted nothing");
            }
        }
    }
}

/// What `icon` paints into a box of `size` points.
fn painted(icon: Icon, size: f32, enabled: bool) -> Vec<egui::Shape> {
    let ctx = egui::Context::default();
    let t = Tokens::light();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let r = Rect::from_min_size(pos2(4.0, 4.0), egui::vec2(size, size));
        paint(ui.painter(), r, icon, &t, enabled);
    });
    out.textures_delta.clear();
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// The six effects of the Effects menu are drawn unlike each other, and the "No ..." item of each is its drawing with one stroke over it, from the lower left to the
/// upper right.
#[test]
fn the_effects_are_drawn_apart_and_each_no_item_is_its_drawing_with_a_stroke_over_it() {
    let home = crate::ribbon::spec::tab_by_label("Home").unwrap();
    let effects = home.groups.iter().flat_map(|group| group.top_level()).find(|c| c.id == "ShapeEffectsMenu").unwrap().items;
    assert_eq!(effects.len(), 6);
    for size in [16.0, 32.0] {
        for enabled in [true, false] {
            for (place, effect) in effects.iter().enumerate() {
                let shapes = painted(effect.icon, size, enabled);
                assert!(!shapes.is_empty(), "{} paints nothing", effect.id);
                for other in effects.iter().skip(place + 1) {
                    assert_ne!(shapes, painted(other.icon, size, enabled), "{} and {} are drawn alike at {size}", effect.id, other.id);
                }
                let none = effect.items.iter().find(|c| c.id.ends_with("None")).unwrap();
                let mut struck = painted(none.icon, size, enabled);
                let over = struck.pop();
                assert_eq!(struck, shapes, "{} is the drawing of {} and a stroke, at {size}", none.id, effect.id);
                assert!(matches!(over, Some(egui::Shape::LineSegment { points: [a, b], .. }) if a.x < b.x && a.y > b.y), "{}: {over:?}", none.id);
            }
        }
    }
}

/// The Hand-Drawn icon is an outline drawn twice, a little off: two paths round the same square that lie beside each other and not on each other.
#[test]
fn the_hand_drawn_icon_is_two_outlines_that_do_not_lie_on_each_other() {
    for size in [16.0, 32.0] {
        let shapes = painted(Icon::of(Base::HandDrawn), size, true);
        let outlines: Vec<egui::Rect> = shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Path(path) => Some(egui::Rect::from_points(&path.points)),
                _ => None,
            })
            .collect();
        assert_eq!(outlines.len(), 2, "at {size}: {shapes:?}");
        assert_ne!(outlines[0], outlines[1], "at {size} the second lies on the first");
        for outline in &outlines {
            assert!(outline.width() > size * 0.6 && outline.height() > size * 0.6, "at {size}: {outline:?} is not a square round the box");
        }
    }
}
