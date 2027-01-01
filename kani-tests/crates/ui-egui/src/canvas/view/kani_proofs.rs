//! The arithmetic of the view: where a followed link puts its middle (`View::centre_on`), the zoom of a fit, the steps of the plus and minus buttons and Page Width once it was scrolled.
use super::*;

/// `View::centre_on` from a view whose middle is **any** point within [`MAX_CENTER`] of the origin (its zoom, top and fit mode any), to **any** point, NaN and both
/// infinities included: a point of numbers becomes the middle, each coordinate held to [`MAX_CENTER`], and the view is no longer in a fit mode, but Page Width stays when
/// the middle did not move across; a point with a coordinate that is no number changes nothing. The zoom and the top never change, and the middle stays a finite point
/// within [`MAX_CENTER`].
#[kani::proof]
fn centring_on_a_point_keeps_the_middle_within_reach() {
    let middle: (f64, f64) = (kani::any(), kani::any());
    kani::assume((middle.0.abs() <= MAX_CENTER) & (middle.1.abs() <= MAX_CENTER));
    let fit = match kani::any::<u8>() {
        0 => Fit::None,
        1 => Fit::Page,
        _ => Fit::Width(kani::any()),
    };
    let before = View { zoom: kani::any(), center: middle, fit, top: kani::any() };
    let p: (f64, f64) = (kani::any(), kani::any());
    let mut view = before;
    view.centre_on(p);
    assert!(view.center.0.is_finite() & view.center.1.is_finite());
    assert!((view.center.0.abs() <= MAX_CENTER) & (view.center.1.abs() <= MAX_CENTER));
    assert!((view.zoom.to_bits() == before.zoom.to_bits()) & (view.top.to_bits() == before.top.to_bits()));
    let held = |v: f64| {
        if v > MAX_CENTER {
            MAX_CENTER
        } else if v < -MAX_CENTER {
            -MAX_CENTER
        } else {
            v
        }
    };
    if p.0.is_finite() & p.1.is_finite() {
        assert!(view.center.0.to_bits() == held(p.0).to_bits());
        assert!(view.center.1.to_bits() == held(p.1).to_bits());
        let stays = matches!(before.fit, Fit::Width(_)) & (view.center.0 == middle.0);
        assert!(if stays { matches!(view.fit, Fit::Width(_)) } else { matches!(view.fit, Fit::None) });
    } else {
        assert!((view.center.0.to_bits() == middle.0.to_bits()) & (view.center.1.to_bits() == middle.1.to_bits()));
        assert!(std::mem::discriminant(&view.fit) == std::mem::discriminant(&before.fit));
    }
    kani::cover!(p.0.is_nan() & p.1.is_finite(), "a point with a coordinate that is no number");
    kani::cover!(p.1 == f64::NEG_INFINITY, "a point infinitely far down");
    kani::cover!(p.0 > MAX_CENTER, "a point past the reach");
    kani::cover!((p.0.abs() <= MAX_CENTER) & (p.0 != 0.0) & matches!(before.fit, Fit::Page), "a point in reach, from a view made by Fit");
}

/// [`fit_zoom`], for **every** window whose sides are finite numbers and every page but one of an infinite size, one that is no number too: a zoom within the range. (Kani reports a finite number
/// over an infinity as no number, which it is not: a unit test goes over those, and over whether the page fits.)
#[kani::proof]
fn a_fit_of_any_page_in_any_window_is_a_zoom_within_the_range() {
    let (width, height): (f32, f32) = (kani::any(), kani::any());
    kani::assume(width.is_finite() && height.is_finite());
    let size: (f64, f64) = (kani::any(), kani::any());
    kani::assume(size.0 != f64::INFINITY && size.1 != f64::INFINITY);
    let zoom = fit_zoom(Rect::from_min_max(pos2(0.0, 0.0), pos2(width, height)), size, kani::any());
    assert!(zoom >= MIN_ZOOM && zoom <= MAX_TOP);
    kani::cover!(zoom == MIN_ZOOM, "a page too large for the least zoom");
    kani::cover!(size.0.is_nan() & (zoom > 1.0), "a page that is no number wide");
}

/// [`button_step`], for **every** zoom, one below 0 and one far past the range too: plus never goes down and minus never up, neither passes over 100%, and a zoom from 10% to 400% stays there. A press
/// stays only at the end it goes to, or past it, and else moves by a tenth of 100% at least or lands on 100% or on an end: so a bounded number of presses comes to the end (a unit test counts 22 at
/// the most). A zoom that is no number is given back.
#[kani::proof]
fn a_press_of_plus_or_minus_goes_its_way_stops_at_100_percent_and_comes_to_the_end() {
    let (zoom, up): (f64, bool) = (kani::any(), kani::any());
    let got = button_step(zoom, up);
    if !zoom.is_finite() {
        assert!(got.to_bits() == zoom.to_bits());
        return;
    }
    let lands = got == 1.0 || got == BAR_MIN || got == BAR_MAX;
    if up {
        assert!(got >= zoom && !(zoom < 1.0 && got > 1.0));
        assert!((got == zoom) == (zoom >= BAR_MAX));
        assert!(got == zoom || lands || got > zoom + 0.1);
    } else {
        assert!(got <= zoom && !(zoom > 1.0 && got < 1.0));
        assert!((got == zoom) == (zoom <= BAR_MIN));
        assert!(got == zoom || lands || got < zoom - 0.1);
    }
    if zoom >= BAR_MIN && zoom <= BAR_MAX {
        assert!(got >= BAR_MIN && got <= BAR_MAX);
    }
    kani::cover!((got == 1.0) & up & (zoom < 1.0), "plus stops at 100%");
    kani::cover!((got == 1.0) & !up & (zoom > 1.0), "minus stops at 100%");
    kani::cover!((got == BAR_MAX) & !up, "minus from past 400%");
    kani::cover!((got == BAR_MIN) & !up & (zoom > BAR_MIN), "minus comes to the end");
}

/// [`View::scrolled_as`] of any two views on a grid of quarters of an inch: where both are Page Width, the height of the page that stays put is as far up as it was in the view that was scrolled;
/// any other view is left as it is.
#[kani::proof]
fn page_width_again_keeps_the_height_it_was_scrolled_to() {
    let quarters = || f64::from(kani::any::<i8>()) * 0.25;
    let any_fit = || match kani::any::<u8>() {
        0 => Fit::None,
        1 => Fit::Page,
        _ => Fit::Width(quarters()),
    };
    let any_view = || View { zoom: 1.0, center: (quarters(), quarters()), fit: any_fit(), top: TOP_FLOOR };
    let (fitted, kept) = (any_view(), any_view());
    let got = fitted.scrolled_as(&kept);
    assert!(got.zoom == fitted.zoom && got.fit == fitted.fit && got.top == fitted.top && got.center.0 == fitted.center.0);
    if let (Fit::Width(rise), Fit::Width(before)) = (fitted.fit, kept.fit) {
        assert!(got.center.1 + rise == kept.center.1 + before);
        kani::cover!(got.center.1 != fitted.center.1, "a view that was scrolled");
    } else {
        assert!(got.center.1 == fitted.center.1);
    }
}
