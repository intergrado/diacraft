//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's M18,
//! never a tracing. The signal lines are DiaCraft's routed connector and draw no figure of their own; the pattern pieces draw one repeat of each line's marks.

/// A bubble with its level line across the middle (a main panel).
const BUBBLE_LINE: &str = "C .5 .5 .5; M 0 .5 L 1 .5";

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-instruments.indicator" => BUBBLE_LINE,
        "pe-instruments.indicator-2" => BUBBLE_LINE,
        "pe-instruments.dashed-mid-line" => "C .5 .5 .5; M .02 .5 L .26 .5; M .38 .5 L .62 .5; M .74 .5 L .98 .5",
        "pe-instruments.steam-traced" => {
            "C .5 .5 .5; M 1.031259 0.357650 A 1.031259 0.642350 1.050000 0.500000; M 0.976314 0.775000 A 0.775000 0.976314 0.888909 0.888909; M 0.642350 1.031259 A 0.357650 1.031259 0.500000 1.050000; M 0.225000 0.976314 A 0.023686 0.775000 0.111091 0.888909; M -0.031259 0.642350 A -0.031259 0.357650 -0.050000 0.500000; M 0.023686 0.225000 A 0.225000 0.023686 0.111091 0.111091; M 0.357650 -0.031259 A 0.642350 -0.031259 0.500000 -0.050000; M 0.775000 0.023686 A 0.976314 0.225000 0.888909 0.111091"
        }
        "pe-instruments.level-meter" => "C .5 .5 .5; M 0 .5 L 1 .5; M .5 1 L .5 1.5 L 1.25 1.5; M .5 0 L .5 -.5 L 1.25 -.5",
        "pe-instruments.double" => "C .25 .5 .25; C .75 .5 .25; M 0 .5 L 1 .5",
        "pe-instruments.light" => "C .5 .5 .5; M 0 .5 L 1 .5; M 0 0 L .1 .1; M 1 0 L .9 .1; M 0 1 L .1 .9; M 1 1 L .9 .9",
        "pe-instruments.crt" => "R 0 0 1 1; ~C .5 .5 .5; M 0 .5 L 1 .5",
        "pe-instruments.crt-2" => "R 0 0 1 1; ~C .5 .5 .5; M 0 .5 L 1 .5",
        "pe-instruments.plc" => "R 0 0 1 1; ~G .5 0 1 .5 .5 1 0 .5; M 0 .5 L 1 .5",
        "pe-instruments.plc-2" => "R 0 0 1 1; ~G .5 0 1 .5 .5 1 0 .5; M 0 .5 L 1 .5",
        "pe-instruments.computer" => "R 0 0 1 1; G 0 .5 .3 1 .7 1 1 .5 .7 0 .3 0; M 0 .5 L 1 .5",
        "pe-instruments.computer-2" => "R 0 0 1 1; G 0 .5 .3 1 .7 1 1 .5 .7 0 .3 0; M 0 .5 L 1 .5",
        // Plain rectangles as large as the box; the letters of those that have one are members (`letters.rs`).
        "pe-instruments.pressure-gauges" => "R 0 0 1 1",
        "pe-instruments.thermometers" => "R 0 0 1 1; M .1 .5 A .3 .5 .2 .3 A .5 .5 .4 .3",
        "pe-instruments.flowmeters" => "R 0 0 1 1",
        "pe-instruments.level-meters" => "R 0 0 1 1",
        "pe-instruments.indicator-recorder" => "R 0 0 1 1; M .4 .3 L .2 .8",
        "pe-instruments.venturi" => {
            "M 0 1 A 1 1 .5 .75 L 1 0 A 0 0 .5 .25 Z; {User.WithoutPressureTaps=1}M 0 .75 L -.5 1; {User.WithoutPressureTaps=1}M 1 .75 L 1.5 1"
        }
        "pe-instruments.flowmeter" => "R 0 0 1 1; C .3 .5 .2; C .7 .5 .2",
        "pe-instruments.rotameter" => "C .333333 .5 .333333; M 1 .5 L .5 .933013; M 1 .5 L .5 .066987",
        "pe-instruments.vortex-sensor" => "R 0 0 1 1; ~G .25 .25 .25 .75 .75 .5",
        "pe-instruments.propeller-meter" => "R 0 0 1 1; M .5 .95 A .5 .5 .6 .725 A .5 .05 .4 .275 A .5 .5 .6 .275 A .5 .95 .4 .725",
        "pe-instruments.generic-utility" => "R 0 0 1 1",
        // A filled half is drawn hatched (the figure's fill is the shape's, white by default): the menu's choice shows one.
        "pe-instruments.converter" => {
            "R 0 0 1 1; M 0 0 L 1 1; {User.Half<>1}M 0 .25 L .75 1; {User.Half<>1}M 0 .5 L .5 1; {User.Half<>1}M 0 .75 L .25 1; \
             {User.Half<>2}M .25 0 L 1 .75; {User.Half<>2}M .5 0 L 1 .5; {User.Half<>2}M .75 0 L 1 .25"
        }
        "pe-instruments.operator-box" => {
            "R 0 0 1 1; M 0 0 L 1 1; {User.Half<>1}M 0 .25 L .75 1; {User.Half<>1}M 0 .5 L .5 1; {User.Half<>1}M 0 .75 L .25 1; \
             {User.Half<>2}M .25 0 L 1 .75; {User.Half<>2}M .5 0 L 1 .5; {User.Half<>2}M .75 0 L 1 .25"
        }
        "pe-instruments.and-gate" => "M 0 0 L 0 1 L .666667 1 A 1 .5 .843 .9 A .666667 0 .843 .1 Z",
        "pe-instruments.or-gate" => "M 0 0 A 0 1 .125 .5 L .53 1 A 1 .5 .825 .8 A .53 0 .825 .2 Z",
        "pe-instruments.not-gate" => "G 0 0 0 1 1 .5; ~C 1.075 .5 .075",
        "pe-instruments.correcting-element" => "G 0 1 1 1 .5 0",
        "pe-instruments.diamond" => "G .5 0 1 .5 .5 1 0 .5",
        // One repeat of each signal line's marks (the pattern pieces), with the line along the middle of its box. A piece on top of its line holds the marks alone, and the line under them is the
        // line's own. A piece of dashes or of bars holds them and begins and ends in the middle of one: Electrical 3, Electrical Binary 2 and Mechanical 2 are bent to their line and drawn in its
        // place. The others are drawn in place of the line and hold it too. The marks reach 2.5 mm across the line and leave the box, which is 0.8 or 1.6 mm high (nothing cuts a
        // copy): 1.25 mm to each side for a mark that crosses the line (1.5823 of a 0.8 mm box, 0.7862 of a 1.6 mm one), and 2.5 mm to one side for a companion line (3.1646 and 1.5723).
        "pe-instruments.pid-signal" => "M .44 -1.0823 L .56 2.0823",
        "pe-instruments.pid-data" => "C .5 .5 .0984",
        "pe-instruments.pid-pneumatic" => "M .34 -1.0823 L .46 2.0823; M .54 -1.0823 L .66 2.0823",
        "pe-instruments.pid-pneumatic-2" => "M .4 -1.0823 L .5 2.0823 L .6 -1.0823",
        "pe-instruments.pid-pneumatic-binary" => "M .34 -1.0823 L .46 2.0823; M .54 -1.0823 L .66 2.0823; M .3 2.0823 L .7 -1.0823",
        "pe-instruments.pid-electric" => "M .24 -1.0823 L .36 2.0823; M .44 -1.0823 L .56 2.0823; M .64 -1.0823 L .76 2.0823",
        "pe-instruments.pid-electric-2" => "M .52 -1.0823 L .44 -1.0823 L .56 2.0823 L .64 2.0823",
        "pe-instruments.pid-electrical-3" => "M 0 .5 L .1575 .5; M .3425 .5 L .6575 .5; M .8425 .5 L 1 .5",
        "pe-instruments.pid-electric-binary" => {
            "M .24 -1.0823 L .36 2.0823; M .44 -1.0823 L .56 2.0823; M .64 -1.0823 L .76 2.0823; M .24 2.0823 L .76 -1.0823"
        }
        "pe-instruments.pid-electrical-binary-2" => "M .12 .5 L .38 .5; M .62 .5 L .88 .5; M .06 -1.0823 L .18 2.0823; M .56 -1.0823 L .68 2.0823",
        "pe-instruments.pid-capillary-tube" => "M .4 -1.0823 L .6 2.0823; M .4 2.0823 L .6 -1.0823",
        "pe-instruments.pid-hydraulic" => "M .44 2.0823 L .44 -1.0823 L .56 -1.0823",
        "pe-instruments.pid-hydraulic-2" => "M .56 2.0823 L .44 -1.0823 L .56 -1.0823",
        "pe-instruments.pid-electromagnetic" => "M .3 .5 A .5 .5 .4 1.2862 A .7 .5 .6 -.2862",
        "pe-instruments.pid-electromagnetic-2" => "M .3 .5 A .5 .5 .4 1.2862 A .7 .5 .6 -.2862",
        "pe-instruments.pid-heated-cooled" => {
            "M 0 .5 L 1 .5; M .05 -1.0723 L .2 -1.0723; M .3 -1.0723 L .45 -1.0723; M .55 -1.0723 L .7 -1.0723; M .8 -1.0723 L .95 -1.0723"
        }
        "pe-instruments.pid-heat-trace" => "M 0 .5 L 1 .5; M .2 -1.0723 L .6 -1.0723",
        // A ring, white inside, and a black dot in it: rings closer than the stroke of a quarter of a point, so that they cover the dot.
        "pe-instruments.pid-mechanical" => {
            "C .5 .5 .0984; ~C .5 .5 .0315; ~C .5 .5 .027; ~C .5 .5 .0225; ~C .5 .5 .018; ~C .5 .5 .0135; ~C .5 .5 .009; ~C .5 .5 .0045"
        }
        // Bars in turn, in place of the line: the first filled, the second open with a thin outline.
        "pe-instruments.pid-mechanical-2" => "R 0 .1785 .5 .8215; M .5 .1785 L 1 .1785; M .5 .8215 L 1 .8215",
        _ => "",
    }
}

/// The fill of a pattern piece, as an index of the colours a drawing always holds: black (0) takes the colour of the line the piece is put on, and
/// white (1) hides the line under it. `None` for a master that is no piece, whose fill is its style's.
pub(in crate::stencil) fn piece_fill(id: &str) -> Option<f64> {
    match id.strip_prefix("pe-instruments.pid-")? {
        "mechanical-2" => Some(0.0),
        _ => Some(1.0),
    }
}
