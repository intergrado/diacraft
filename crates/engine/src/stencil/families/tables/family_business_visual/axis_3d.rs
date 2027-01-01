use super::build::Figure;
use super::charting::whole_frame;
use super::kit::{self, GROUP, filled, framed};
use crate::stencil::family_general::figure::{Path, f};

/// The 3-D axis: a floor and two walls, seen from the front and above, with their thickness and seven grid lines. Its depth, thickness and grid spacing follow
/// handles 2, 3 and 4.
pub(super) fn axis_3d(fig: &mut Figure) {
    let depth = kit::fixed_in_member(0.071 * 35.0 / 25.4);
    let d = format!("(Width*0.071428571+({GROUP}!Controls.Row_2-(Width+{depth})))");
    let t = format!("(Width*0.028571429+({GROUP}!Controls.Row_3-Width*0.029))");
    let half_t = format!("({t}*0.5)");
    let neg_t = format!("(-{t})");
    let wd = format!("Width+{d}");
    let hd = format!("Height+{d}");
    let wdt = format!("Width+{d}+{half_t}");
    let hdt = format!("Height+{d}+{half_t}");
    let dmt = format!("({d}-{half_t})");
    let polygon = |points: &[(&str, &str)]| Path::polygon(points.iter().map(|&(x, y)| (f(x.to_owned()), f(y.to_owned()))).collect());
    let face =
        |name: &'static str, points: &[(&str, &str)], tint: u8| filled(framed(name, whole_frame(), vec![polygon(points)]), &kit::tint(1, tint));
    fig.pen.member(face("Floor", &[("0", "0"), ("Width", "0"), (wd.as_str(), d.as_str()), (d.as_str(), d.as_str())], 80));
    fig.pen.member(face(
        "Back wall",
        &[(d.as_str(), d.as_str()), (wd.as_str(), d.as_str()), (wd.as_str(), hd.as_str()), (d.as_str(), hd.as_str())],
        90,
    ));
    fig.pen.member(face("Left wall", &[("0", "0"), ("0", "Height"), (d.as_str(), hd.as_str()), (d.as_str(), d.as_str())], 70));
    fig.pen.member(face(
        "Front L",
        &[(neg_t.as_str(), neg_t.as_str()), ("Width", neg_t.as_str()), ("Width", "0"), ("0", "0"), ("0", "Height"), (neg_t.as_str(), "Height")],
        85,
    ));
    let top = framed(
        "Top",
        whole_frame(),
        vec![
            polygon(&[(d.as_str(), hd.as_str()), (wd.as_str(), hd.as_str()), (wdt.as_str(), hdt.as_str()), (dmt.as_str(), hdt.as_str())]),
            polygon(&[(neg_t.as_str(), "Height"), ("0", "Height"), (d.as_str(), hd.as_str()), (dmt.as_str(), hdt.as_str())]),
        ],
    );
    fig.pen.member(filled(top, &kit::tint(1, 95)));
    let right = framed(
        "Right",
        whole_frame(),
        vec![
            polygon(&[(wd.as_str(), d.as_str()), (wd.as_str(), hd.as_str()), (wdt.as_str(), hdt.as_str()), (wdt.as_str(), dmt.as_str())]),
            polygon(&[("Width", neg_t.as_str()), (wdt.as_str(), dmt.as_str()), (wd.as_str(), d.as_str()), ("Width", "0")]),
        ],
    );
    fig.pen.member(filled(right, &kit::tint(1, 60)));
    let spacing = format!("{GROUP}!Controls.Row_4.Y");
    let rules: Vec<Path> = (1..=7_u8)
        .map(|k| {
            let start = format!("{}*{spacing}", f64::from(k));
            let back = format!("({start}+{d})");
            Path::from(f("0".to_owned()), f(start.clone()))
                .line(f(d.clone()), f(back.clone()))
                .line(f(wd.clone()), f(back))
                .open()
                .hidden_when(format!("{start}>{GROUP}!Height"))
        })
        .collect();
    fig.pen.member(framed("Grid", whole_frame(), rules));
}
