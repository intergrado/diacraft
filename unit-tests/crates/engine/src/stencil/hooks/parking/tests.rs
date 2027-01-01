use super::closed;

/// The widths and the length of a stall in the lists of a metric and of a US page, in inches.
const STALLS: [([f64; 3], f64); 2] = [([2500.0 / 25.4, 2750.0 / 25.4, 3000.0 / 25.4], 5000.0 / 25.4), ([96.0, 108.0, 120.0], 192.0)];
/// How many stalls the longest strip here holds.
const MOST: u32 = 200;

/// A strip counts its stalls as its master does: the whole ones in its width without the lean of the first.
#[test]
fn a_closed_strip_holds_the_stalls_it_closed_on_at_every_width_and_angle() {
    let mut lost = Vec::new();
    for (widths, length) in STALLS {
        for (width, angle) in widths.into_iter().flat_map(|width| (45_u32..=90).step_by(5).map(move |angle| (width, f64::from(angle).to_radians()))) {
            let (stall, lead) = (width / angle.sin(), length * angle.cos());
            for count in (1..=MOST).map(f64::from) {
                let long = closed(count, stall, lead);
                let held = ((long - lead) / stall).floor();
                if held != count || long - (count * stall + lead) > 1.0e-7 {
                    lost.push(format!("{count} stalls of {width} in at {angle:.4} rad: {held} in {long} in"));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{} of them:\n{}", lost.len(), lost.join("\n"));
}
