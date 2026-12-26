//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's M18,
//! never a tracing. The signal lines are DiaCraft's routed connector and draw no figure of their own; the pattern pieces draw one repeat of each line's marks.

/// The instrument bubble filling a square box.
const BUBBLE: &str = "C .5 .5 .5";
/// A bubble with its level line across the middle (a main panel).
const BUBBLE_LINE: &str = "C .5 .5 .5; M 0 .5 L 1 .5";

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-instruments.indicator" => BUBBLE,
        "pe-instruments.indicator-2" => BUBBLE_LINE,
        "pe-instruments.dashed-mid-line" => {
            "C .5 .5 .5; M .02 .5 L .14 .5; M .22 .5 L .36 .5; M .44 .5 L .58 .5; M .66 .5 L .8 .5; M .88 .5 L .98 .5"
        }
        "pe-instruments.steam-traced" => "C .5 .5 .5; M .06 .06 A .16 .06 .11 .1 A .26 .06 .21 .02 A .36 .06 .31 .1",
        "pe-instruments.level-meter" => "C .5 .5 .5; M .5 1 L .5 1.25 L 1.25 1.25 L 1.25 1.5; M .5 0 L .5 -.25 L 1.25 -.25 L 1.25 -.5",
        "pe-instruments.double" => "C .25 .5 .25; C .75 .5 .25",
        "pe-instruments.light" => {
            "C .5 .5 .4; M .5 .92 L .5 1; M .5 .08 L .5 0; M .08 .5 L 0 .5; M .92 .5 L 1 .5; M .8 .8 L .86 .86; M .2 .2 L .14 .14; M .2 .8 L .14 .86; M .8 .2 L .86 .14"
        }
        "pe-instruments.crt" => "R 0 0 1 1; ~C .5 .5 .5",
        "pe-instruments.crt-2" => "R 0 0 1 1; ~C .5 .5 .5; M 0 .5 L 1 .5",
        "pe-instruments.plc" => "R 0 0 1 1; ~G .5 0 1 .5 .5 1 0 .5",
        "pe-instruments.plc-2" => "R 0 0 1 1; ~G .5 0 1 .5 .5 1 0 .5; M 0 .5 L 1 .5",
        "pe-instruments.computer" => "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5",
        "pe-instruments.computer-2" => "G .25 .067 .75 .067 1 .5 .75 .933 .25 .933 0 .5; M 0 .5 L 1 .5",
        // A bubble on the left on its stem, with the kind's mark to its right.
        "pe-instruments.pressure-gauges" => "C .25 .5 .25; M .5 .5 L .62 .5; ~C .78 .5 .14; M .78 .5 L .86 .64",
        "pe-instruments.thermometers" => "C .25 .5 .25; M .5 .5 L .62 .5; ~R .74 .3 .82 .9; ~C .78 .22 .06",
        "pe-instruments.flowmeters" => {
            "M 0 .5 L .3 .5; R .3 .2 .7 .8; M .7 .5 L 1 .5; M .38 .5 L .62 .5; M .56 .6 L .62 .5 L .56 .4; M .5 .2 L .5 0; M .5 .8 L .5 1"
        }
        "pe-instruments.level-meters" => "C .25 .5 .25; M .5 .5 L .62 .5; ~R .7 .1 .9 .9; M .7 .45 L .9 .45",
        "pe-instruments.indicator-recorder" => "C .25 .5 .25; M .5 .5 L .62 .5; ~R .66 .2 .96 .8; M .7 .3 L .78 .55 L .84 .4 L .92 .7",
        "pe-instruments.venturi" => {
            "M -.5 1 L 0 1; G 0 .9 .4 .62 .4 .38 0 .1 1 .1 .6 .38 .6 .62 1 .9; M 1 1 L 1.5 1; {User.WithoutPressureTaps=1}M .5 .62 L .5 1"
        }
        "pe-instruments.flowmeter" => "R 0 .2 1 .8; M .2 .5 L .8 .5; M .7 .6 L .8 .5 L .7 .4; M .5 .2 L .5 0; M .5 .8 L .5 1",
        "pe-instruments.rotameter" => "G .2 1 .8 1 .55 0 .45 0; ~G .4 .5 .6 .5 .5 .35; M 0 .5 L .325 .5; M .675 .5 L 1 .5; M .333 0 L .45 0",
        "pe-instruments.vortex-sensor" => "R 0 0 1 1; M .5 .5 A .7 .5 .6 .6 A .3 .5 .5 .25 A .9 .5 .6 .9",
        "pe-instruments.propeller-meter" => "R 0 0 1 1; M .5 .2 L .5 .8; ~G .5 .5 .8 .62 .8 .38; ~G .5 .5 .2 .38 .2 .62",
        "pe-instruments.generic-utility" => "R 0 0 1 1",
        // A filled half is drawn hatched (the figure's fill is the shape's, white by default): the menu's choice shows one.
        "pe-instruments.converter" => {
            "R 0 0 1 1; M 0 0 L 1 1; {User.Half<>1}M 0 .25 L .75 1; {User.Half<>1}M 0 .5 L .5 1; {User.Half<>1}M 0 .75 L .25 1; \
             {User.Half<>2}M .25 0 L 1 .75; {User.Half<>2}M .5 0 L 1 .5; {User.Half<>2}M .75 0 L 1 .25"
        }
        "pe-instruments.operator-box" => {
            "R 0 0 1 1; M 0 .5 L 1 .5; {User.Half<>1}M 0 .625 L 1 .625; {User.Half<>1}M 0 .75 L 1 .75; {User.Half<>1}M 0 .875 L 1 .875; \
             {User.Half<>2}M 0 .125 L 1 .125; {User.Half<>2}M 0 .25 L 1 .25; {User.Half<>2}M 0 .375 L 1 .375"
        }
        "pe-instruments.and-gate" => "M .5 0 L 0 0 L 0 1 L .5 1 A .5 0 1 .5 Z",
        "pe-instruments.or-gate" => "M 0 0 A 0 1 .125 .5 A 1 .5 .65 .92 A 0 0 .65 .08 Z",
        "pe-instruments.not-gate" => "G 0 0 0 1 .85 .5; ~C .925 .5 .075; M 1 .5 L 1.15 .5",
        "pe-instruments.correcting-element" => "R .25 0 .75 1; M .3 .1 L .7 .9; M .58 .86 L .7 .9 L .7 .76",
        "pe-instruments.diamond" => "G .5 0 1 .5 .5 1 0 .5",
        // One repeat of each signal line's marks (the pattern pieces), with the line along the middle of its box. A piece on top of its line
        // holds the marks; one of a line of dashes holds the dashes, so that the piece shows them by itself, and white boxes over the gaps, 1.6
        // mm high to hide a line of up to 4.5 points. It begins and ends in the middle of a dash: where the copies do not fill the line, the
        // line that shows between two of them makes that dash longer, and is no mark of its own. The others are drawn in place of the line and hold it too. The marks
        // reach 2.5 mm across the line and leave the box, which is 0.8 or 1.6 mm high (nothing cuts a copy): 1.25 mm to each side for a mark
        // that crosses the line (1.5823 of a 0.8 mm box, 0.7862 of a 1.6 mm one), and 2.5 mm to one side for an L and a companion line (3.1646
        // and 1.5723).
        "pe-instruments.pid-signal" => {
            "M 0 .5 L .2 .5; M .32 .5 L .44 .5; M .56 .5 L .68 .5; M .8 .5 L 1 .5; !R .2 -.5 .32 1.5; !R .44 -.5 .56 1.5; !R .68 -.5 .8 1.5"
        }
        "pe-instruments.pid-data" => "C .5 .5 .0984",
        "pe-instruments.pid-pneumatic" => "M .34 -1.0823 L .46 2.0823; M .54 -1.0823 L .66 2.0823",
        "pe-instruments.pid-pneumatic-2" => "M .44 -1.0823 L .56 2.0823",
        "pe-instruments.pid-pneumatic-binary" => "M .22 -1.0823 L .34 2.0823; M .4 -1.0823 L .52 2.0823; M .66 2.0823 L .78 -1.0823",
        "pe-instruments.pid-electric" => {
            "M 0 .5 L .1575 .5; M .3425 .5 L .6575 .5; M .8425 .5 L 1 .5; !R .1575 -.5 .3425 1.5; !R .6575 -.5 .8425 1.5"
        }
        "pe-instruments.pid-electric-2" => {
            "M 0 .5 L .04 .5; M .21 .5 L .29 .5; M .46 .5 L .54 .5; M .71 .5 L .79 .5; M .96 .5 L 1 .5; !R .04 -.5 .21 1.5; !R .29 -.5 .46 1.5; !R .54 -.5 .71 1.5; !R .79 -.5 .96 1.5"
        }
        "pe-instruments.pid-electrical-3" => "M 0 .5 L 1 .5; M .22 -1.0823 L .34 2.0823; M .44 -1.0823 L .56 2.0823; M .66 -1.0823 L .78 2.0823",
        "pe-instruments.pid-electric-binary" => {
            "M 0 .5 L .1575 .5; M .3425 .5 L .6575 .5; M .8425 .5 L 1 .5; M .44 2.0823 L .56 -1.0823; !R .1575 -.5 .3425 1.5; !R .6575 -.5 .8425 1.5"
        }
        "pe-instruments.pid-electrical-binary-2" => {
            "M .085 .5 L .165 .5; M .335 .5 L .415 .5; M .585 .5 L .665 .5; M .835 .5 L .915 .5; M .44 2.0823 L .56 -1.0823"
        }
        "pe-instruments.pid-capillary-tube" => "M .4 -1.0823 L .6 2.0823; M .4 2.0823 L .6 -1.0823",
        "pe-instruments.pid-hydraulic" => "M .42 .5 L .42 3.6646 L .58 3.6646",
        "pe-instruments.pid-hydraulic-2" => "M .42 .5 L .42 -2.6646 L .58 -2.6646",
        "pe-instruments.pid-electromagnetic" => "M 0 .5 L .3 .5 A .5 .5 .4 1.2862 A .7 .5 .6 -.2862 L 1 .5; !R .3 0 .7 1",
        "pe-instruments.pid-electromagnetic-2" => "M 0 .5 A .25 .5 .125 1.2862 A .5 .5 .375 -.2862 A .75 .5 .625 1.2862 A 1 .5 .875 -.2862",
        "pe-instruments.pid-heated-cooled" => {
            "M 0 .5 L 1 .5; M .05 -1.0723 L .2 -1.0723; M .3 -1.0723 L .45 -1.0723; M .55 -1.0723 L .7 -1.0723; M .8 -1.0723 L .95 -1.0723"
        }
        "pe-instruments.pid-heat-trace" => "M 0 .5 L 1 .5; M .2 -1.0723 L .6 -1.0723",
        "pe-instruments.pid-mechanical" => "C .5 .5 .0984",
        "pe-instruments.pid-mechanical-2" => "M 0 .5 L 1 .5; M .25 -1.0823 L .25 2.0823; M .75 -1.0823 L .75 2.0823",
        _ => "",
    }
}

/// The fill of a pattern piece, as an index of the colours a drawing always holds: black (0) takes the colour of the line the piece is put on, and
/// white (1) hides the line under it. `None` for a master that is no piece, whose fill is its style's.
pub(in crate::stencil) fn piece_fill(id: &str) -> Option<f64> {
    match id.strip_prefix("pe-instruments.pid-")? {
        "mechanical" => Some(0.0),
        _ => Some(1.0),
    }
}
