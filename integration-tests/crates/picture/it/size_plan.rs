//! The canvas, the drawing's box and the resolution of a picture (`SizePlan`).

use diacraft_picture::{DrawingBox, PictureError, Resolution, Size, SizePlan, SizeUnit};

/// The box of R and its line of the reading, in inches.
const R: (f64, f64) = (2.0104, 1.0104);

/// The plan of `R` with the display at `screen` and the printer at 600 pixels to the inch.
fn plan(resolution: Resolution, size: Size, screen: f64) -> SizePlan {
    SizePlan::of(R, resolution, size, screen, 600.0).unwrap()
}

/// The words of a refusal.
fn refused(result: Result<SizePlan, PictureError>) -> String {
    match result {
        Err(PictureError::Refused(why)) => why,
        other => panic!("not refused: {other:?}"),
    }
}

fn whole(width: u32, height: u32) -> DrawingBox {
    DrawingBox { x: 0, y: 0, width, height }
}

fn custom(width: f64, height: f64, unit: SizeUnit) -> Size {
    Size::Custom { width, height, unit }
}

#[test]
fn a_side_is_inches_times_resolution_to_the_nearest_pixel() {
    for (screen, width, height) in [(96.0, 193, 97), (120.0, 241, 121)] {
        for (resolution, size) in [(Resolution::Screen, Size::Screen), (Resolution::Source, Size::Source)] {
            let p = plan(resolution, size, screen);
            assert_eq!((p.width, p.height, p.drawing, p.ppi), (width, height, whole(width, height), (screen, screen)));
        }
    }
    let three_hundred = Resolution::Custom { x: 300.0, y: 300.0 };
    let p = plan(three_hundred, Size::Source, 120.0);
    assert_eq!((p.width, p.height, p.drawing, p.ppi), (603, 303, whole(603, 303), (300.0, 300.0)));
    let printer = plan(Resolution::Printer, Size::Source, 120.0);
    assert_eq!((printer.width, printer.height, printer.ppi), (1206, 606, (600.0, 600.0)));
}

#[test]
fn printer_size_is_the_screen_pixels_at_the_printers_resolution() {
    // 241 by 121 screen pixels at 600 to the inch are 0.402 by 0.202 in.
    let at_screen = plan(Resolution::Screen, Size::Printer, 120.0);
    assert_eq!((at_screen.width, at_screen.height, at_screen.ppi), (48, 24, (120.0, 120.0)));
    let at_printer = plan(Resolution::Printer, Size::Printer, 120.0);
    assert_eq!((at_printer.width, at_printer.height, at_printer.drawing), (241, 121, whole(241, 121)));
}

#[test]
fn a_custom_size_in_inches_takes_the_drawing_fitted_and_centred() {
    let at_100 = Resolution::Custom { x: 100.0, y: 100.0 };
    let p = plan(at_100, custom(4.0, 2.0, SizeUnit::Inches), 120.0);
    assert_eq!((p.width, p.height), (400, 200));
    assert_eq!(p.drawing, DrawingBox { x: 1, y: 0, width: 398, height: 200 });
    let cm = plan(at_100, custom(10.16, 5.08, SizeUnit::Centimeters), 120.0);
    assert_eq!(cm, p);
}

#[test]
fn a_custom_size_in_pixels_keeps_the_drawings_proportion_with_bands() {
    let p = plan(Resolution::Screen, custom(400.0, 300.0, SizeUnit::Pixels), 120.0);
    assert_eq!((p.width, p.height), (400, 300));
    assert_eq!(p.drawing, DrawingBox { x: 0, y: 49, width: 400, height: 201 });
    // Pixels do not change with the resolution, and a wide canvas bands left and right.
    let wide = plan(Resolution::Printer, custom(1_000.0, 100.0, SizeUnit::Pixels), 120.0);
    assert_eq!((wide.width, wide.height, wide.drawing), (1_000, 100, DrawingBox { x: 400, y: 0, width: 199, height: 100 }));
}

#[test]
fn a_resolution_that_differs_each_way_stretches_the_pixels_and_not_the_drawing() {
    let uneven = Resolution::Custom { x: 100.0, y: 200.0 };
    let p = plan(uneven, Size::Source, 120.0);
    assert_eq!((p.width, p.height, p.drawing, p.ppi), (201, 202, whole(201, 202), (100.0, 200.0)));
    // A canvas of 4 by 2 inches holds the drawing at the same proportion on paper: 398 by 400 pixels, of 400 by 400.
    let fitted = plan(uneven, custom(4.0, 2.0, SizeUnit::Inches), 120.0);
    assert_eq!((fitted.width, fitted.height), (400, 400));
    assert_eq!(fitted.drawing, DrawingBox { x: 1, y: 0, width: 398, height: 400 });
}

#[test]
fn a_custom_resolution_is_32_to_400_each_way() {
    for good in [32.0, 400.0] {
        for resolution in [Resolution::Custom { x: good, y: 96.0 }, Resolution::Custom { x: 96.0, y: good }] {
            assert!(SizePlan::of(R, resolution, Size::Source, 96.0, 600.0).is_ok(), "{resolution:?}");
        }
    }
    for bad in [31.0, 401.0, 31.9, 400.1, 0.0, -100.0, f64::NAN, f64::INFINITY] {
        for resolution in [Resolution::Custom { x: bad, y: 96.0 }, Resolution::Custom { x: 96.0, y: bad }] {
            let why = refused(SizePlan::of(R, resolution, Size::Source, 96.0, 600.0));
            assert_eq!(why, "a custom resolution is 32 to 400 pixels to the inch each way");
        }
    }
}

#[test]
fn a_side_is_at_least_one_pixel() {
    let p = SizePlan::of((0.000_01, 0.000_01), Resolution::Screen, Size::Source, 96.0, 600.0).unwrap();
    assert_eq!((p.width, p.height, p.drawing), (1, 1, whole(1, 1)));
}

#[test]
fn a_hostile_size_is_refused_before_anything_is_drawn() {
    let too_wide = "the picture would be past 16,384 pixels on a side";
    for inches in [(1e300, 1.0), (1.0, 1e300), (f64::MAX, f64::MAX), (200.0, 1.0)] {
        assert_eq!(refused(SizePlan::of(inches, Resolution::Screen, Size::Source, 96.0, 600.0)), too_wide, "{inches:?}");
    }
    for bad in [(0.0, 1.0), (1.0, -1.0), (f64::NAN, 1.0), (1.0, f64::INFINITY)] {
        let why = refused(SizePlan::of(bad, Resolution::Screen, Size::Source, 96.0, 600.0));
        assert_eq!(why, "the drawing has no size", "{bad:?}");
    }
    for (screen, printer) in [(0.0, 600.0), (f64::NAN, 600.0), (96.0, 1e9), (96.0, -1.0)] {
        let why = refused(SizePlan::of(R, Resolution::Screen, Size::Source, screen, printer));
        assert_eq!(why, "a resolution is 1 to 65,535 pixels to the inch");
    }
    for size in [custom(0.0, 1.0, SizeUnit::Inches), custom(1.0, f64::NAN, SizeUnit::Pixels), custom(-4.0, 2.0, SizeUnit::Centimeters)] {
        let why = refused(SizePlan::of(R, Resolution::Screen, size, 96.0, 600.0));
        assert_eq!(why, "a custom width and height are more than 0", "{size:?}");
    }
    let huge = SizePlan::of(R, Resolution::Screen, custom(1e9, 10.0, SizeUnit::Pixels), 96.0, 600.0);
    assert_eq!(refused(huge), too_wide);
    // Both sides are in bounds and the area is past 64 million pixels.
    let area = SizePlan::of(R, Resolution::Screen, custom(16_000.0, 16_000.0, SizeUnit::Pixels), 96.0, 600.0);
    assert_eq!(refused(area), "a picture holds at most 67,108,864 pixels, not 16000 by 16000");
}
