//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-pumps.centrifugal-pump" => {
            "M .2 0 L .3 .14 L .7 .14 L .8 0 Z; C .5 .5 .4; M .5 .9 L 1 .9 L 1 1; M .1 .5 L -.25 .5; M .5 .9 L .5 1; M .5 0 L .5 -.1"
        }
        "pe-pumps.in-line-pump" => {
            "C .5 .5 .45; {User.Alternative=1}~G .2 .25 .2 .75 .82 .5; {User.Alternative<>1}M .1 .5 L .9 .5; {User.Alternative<>1}M .75 .62 L .9 .5 L .75 .38; \
             M .05 .5 L -.25 .5; M .95 .5 L 1.25 .5"
        }
        "pe-pumps.positive-displacement" => {
            "C .5 .5 .45; M .3 .35 L .7 .35 L .7 .65 L .3 .65 Z; M .5 .35 L .5 .1; M .05 .5 L -.25 .5; M .95 .5 L 1.25 .5; M .5 .05 L .5 -.1"
        }
        "pe-pumps.rotary-pump-1" => "C .5 .5 .45; ~C .6 .5 .22; M .05 .5 L -.25 .5; M .5 .95 L 1 .95 L 1 1",
        "pe-pumps.rotary-pump-2" => "M 0 .25 L 0 .75 A 1 .75 .5 1 L 1 .25 A 0 .25 .5 0 Z; ~C .5 .7 .25; ~C .5 .3 .25",
        "pe-pumps.reciprocating-pump-2" => {
            "C .5 .5 .45; M .25 .4 L .55 .4 L .55 .6 L .25 .6 Z; M .55 .5 L .85 .5; M .05 .5 L -.25 .5; M .95 .5 L 1.25 .5"
        }
        "pe-pumps.reciprocating-pump-compressor" => {
            "R 0 0 1 1; M .25 .95 L .25 .55 L .75 .55 L .75 .95; M .3 .75 L .7 .75; M .5 .75 L .5 .4; ~C .5 .25 .2; M .5 .4 L .62 .22; \
             M 0 .75 L -.5 .75; M 1 .75 L 1.5 .75; M .5 0 L .5 -.25"
        }
        "pe-pumps.proportioning-pump" => {
            "C .5 .5 .45; M .15 .15 L .85 .85; M .72 .85 L .85 .85 L .85 .72; M .918 .667 L 1 .667; M .082 .333 L -.333 .333"
        }
        "pe-pumps.selectable-pump-1" => "C .5 .5 .45; ~G .3 .25 .3 .75 .78 .5",
        "pe-pumps.selectable-pump-2" => "C .5 .5 .45; ~G .3 .25 .3 .75 .78 .5; M .5 .95 L .5 1.25; M .5 .05 L .5 -.25",
        "pe-pumps.selectable-pump-3" => "C .5 .5 .45; ~G .3 .25 .3 .75 .78 .5; M .05 .5 L -.25 .5; M .95 .5 L 1.25 .5",
        "pe-pumps.selectable-compressor-1" => "C .5 .5 .45; M .12 .75 L .88 .6; M .12 .25 L .88 .4",
        "pe-pumps.selectable-compressor-2" => "C .5 .5 .45; M .12 .75 L .88 .6; M .12 .25 L .88 .4; M .5 .95 L .5 1.25; M .5 .05 L .5 -.25",
        "pe-pumps.selectable-compressor-3" => "C .5 .5 .45; M .12 .75 L .88 .6; M .12 .25 L .88 .4; M .05 .5 L -.25 .5; M .95 .5 L 1.25 .5",
        "pe-pumps.rotary-compressor" => "R 0 0 1 1; M .1 .9 L .9 .65; M .1 .1 L .9 .35; ~C .5 .5 .1; M .5 1 L .5 1.25; M .5 0 L .5 -.25",
        // The stubs end at the two ports, so each starts at the corner that the form has there.
        "pe-pumps.compressor-turbine" => {
            "{User.Turbine=1}G 0 0 1 .25 1 .75 0 1; {User.Turbine<>1}G 0 .25 1 0 1 1 0 .75; {User.WithoutCenterLine=1}M -.1 .5 L 1.1 .5; \
             {User.Turbine=1}M 0 1 L 0 1.25; {User.Turbine=1}M 1 .25 L 1 -.25; {User.Turbine<>1}M 0 .75 L 0 1.25; {User.Turbine<>1}M 1 0 L 1 -.25"
        }
        "pe-pumps.motor-driven-turbine" => "G 0 .2 .6 0 .6 1 0 .8; M .6 .5 L .72 .5; ~C .86 .5 .14; M .8 .44 L .8 .56 L .86 .5 L .92 .56 L .92 .44",
        "pe-pumps.selectable-fan-1" => {
            "C .5 .5 .45; M .5 .5 L .2 .62 L .2 .38 Z; M .5 .5 L .8 .62 L .8 .38 Z; M .5 .95 L .5 1.25; M .5 .05 L .5 -.25"
        }
        "pe-pumps.selectable-fan-2" => {
            "C .5 .5 .45; M .5 .5 L .2 .62 L .2 .38 Z; M .5 .5 L .8 .62 L .8 .38 Z; M .95 .5 L 1.25 .5; M .05 .5 L -.25 .5"
        }
        "pe-pumps.centrifugal-fan" => "C .5 .5 .45; M .5 .95 L 1.2 .95 L 1.2 .65; {User.ShowCenterCircle<>1}~C .5 .5 .1",
        "pe-pumps.axial-flow-fan-1" => "R 0 0 1 1; M .5 .5 L .3 .8 L .5 .75 Z; M .5 .5 L .7 .2 L .5 .25 Z",
        "pe-pumps.axial-flow-fan-2" => {
            "C .5 .5 .45; M .5 .5 L .3 .8 L .5 .75 Z; M .5 .5 L .7 .2 L .5 .25 Z; M .1 .5 L .9 .5; M .78 .58 L .9 .5 L .78 .42"
        }
        "pe-pumps.fan-blades" => {
            "~C .5 .5 .05; {User.Blades=2}M .45 .5 L .05 .9 L .05 .1 Z; {User.Blades=2}M .55 .5 L .95 .1 L .95 .9 Z; \
             {User.Blades<>2}M .45 .4 L .45 0 L .55 0 L .55 .4; {User.Blades<>2}M .45 .6 L .45 1 L .55 1 L .55 .6; \
             {User.Blades<>3}M .45 .5 L .05 .9 L .05 .1 Z; {User.Blades<>3}M .55 .5 L .95 .1 L .95 .9 Z"
        }
        "pe-pumps.triple-fan-blades" => {
            "M .05 .333 L .95 .333; M .167 .333 L .1 .9 L .234 .9 Z; M .167 .333 L .1 0 L .234 0 Z; M .5 .333 L .433 .9 L .567 .9 Z; M .5 .333 L .433 0 L .567 0 Z; \
             M .833 .333 L .766 .9 L .9 .9 Z; M .833 .333 L .766 0 L .9 0 Z"
        }
        "pe-pumps.ejector-injector" => "G 0 .15 .5 .4 .5 .6 0 .85; G 1 .15 .5 .4 .5 .6 1 .85; M .2 1 L .2 .75; M .2 0 L .2 .25",
        "pe-pumps.spray" => "M 0 .5 L .4 .5; M .4 .3 L .4 .7; M .5 .5 L .9 .9; M .5 .5 L 1 .5; M .5 .5 L .9 .1; M .5 .5 L .95 .72; M .5 .5 L .95 .28",
        _ => "",
    }
}
