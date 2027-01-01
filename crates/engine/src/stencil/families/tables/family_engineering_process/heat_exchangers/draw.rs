//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each
//! master's M18, never a tracing.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-heat-exchangers.heat-exchanger-1" => "C .5 .5 .5; M 0 .5 L .2 .5 L .3 .75 L .4 .25 L .5 .75 L .6 .25 L .7 .75 L .8 .5 L 1 .5",
        "pe-heat-exchangers.heat-exchanger-2" => "C .5 .5 .5; M .1 .3 L .9 .7; M .76 .7 L .9 .7 L .84 .57",
        "pe-heat-exchangers.shell-and-tube" => {
            "M .1 0 L .9 0 A .9 1 1 .5 L .1 1 A .1 0 0 .5 Z; M .15 .35 L .85 .35; M .15 .5 L .85 .5; M .15 .65 L .85 .65; M .1 0 L .1 1; M .9 0 L .9 1"
        }
        "pe-heat-exchangers.tube-bundle-1" => "R 0 0 1 1; M .05 .25 L .95 .25; M .05 .5 L .95 .5; M .05 .75 L .95 .75",
        "pe-heat-exchangers.tube-bundle-2" => {
            "M 0 .25 L .8 .25; M 0 .75 L .8 .75; {User.UTubes=1}M .8 .15 L .8 .85 L .9 .85 L .9 .15 Z; {User.UTubes<>1}M .8 .25 A .8 .75 1 .5; M 0 .5 L .8 .5; M .9 .5 L 1 .5; M .5 .75 L .5 1; M .5 .25 L .5 0"
        }
        "pe-heat-exchangers.double-pipe-type" => {
            "M 0 .167 L .85 .167 A .85 .833 1 .5 L 0 .833; M 0 .3 L .85 .3 A .85 .7 .93 .5 L 0 .7; M 0 .5 L .85 .5"
        }
        "pe-heat-exchangers.plate-type" => "R 0 0 1 1; M .2 .1 L .2 .9; M .35 .1 L .35 .9; M .5 .1 L .5 .9; M .65 .1 L .65 .9; M .8 .1 L .8 .9",
        "pe-heat-exchangers.finned-tube" => {
            "R 0 0 1 1; M .05 .5 L .95 .5; M .2 .3 L .2 .7; M .35 .3 L .35 .7; M .5 .3 L .5 .7; M .65 .3 L .65 .7; M .8 .3 L .8 .7"
        }
        "pe-heat-exchangers.kettle-reboiler" => {
            "M .05 .1 L .2 .1 L .3 .0 L .9 0 A .9 1 1 .5 L .3 1 L .2 .7 L .05 .7 A .05 .1 0 .4 Z; M .1 .3 L .6 .3; M .1 .5 L .6 .5"
        }
        "pe-heat-exchangers.condenser" => {
            "M .1 0 L .9 0 A .9 1 1 .5 L .1 1 A .1 0 0 .5 Z; M .2 .5 L .27 .75 L .34 .25 L .41 .75 L .48 .25 L .55 .75 L .62 .25 L .69 .75 L .76 .25 L .8 .5"
        }
        "pe-heat-exchangers.evaporative-condenser" => {
            "R 0 0 1 1; M .1 .85 L .9 .85; M .3 .85 L .25 .72; M .5 .85 L .5 .72; M .7 .85 L .75 .72; M .15 .4 L .25 .6 L .35 .2 L .45 .6 L .55 .2 L .65 .6 L .75 .2 L .85 .4"
        }
        "pe-heat-exchangers.condenser-air-cooled" => {
            "R 0 .4 1 1; M .1 .7 L .2 .85 L .3 .55 L .4 .85 L .5 .55 L .6 .85 L .7 .55 L .8 .85 L .9 .7; ~C .5 .2 .08; M .38 .2 L .62 .2"
        }
        "pe-heat-exchangers.air-blown-cooler" => "R 0 .45 1 1; M .1 .72 L .9 .72; ~C .5 .2 .06; M .4 .2 L .6 .2; M .5 .26 L .5 .45",
        "pe-heat-exchangers.chilling-evaporator" => {
            "M .1 0 L .9 0 A .9 1 1 .5 L .1 1 A .1 0 0 .5 Z; M .25 .5 L .33 .75 L .41 .25 L .49 .75 L .57 .25 L .65 .75 L .73 .25 L .75 .5"
        }
        "pe-heat-exchangers.air-cooling-evaporator" => {
            "R .15 0 .85 1; M .25 .5 L .33 .7 L .41 .3 L .49 .7 L .57 .3 L .65 .7 L .73 .3 L .75 .5; M 0 .2 L .12 .2; M .06 .26 L .12 .2 L .06 .14; M .88 .8 L 1 .8; M .94 .86 L 1 .8 L .94 .74; M 0 .5 L .15 .5; M .85 .5 L 1 .5"
        }
        "pe-heat-exchangers.refrigerators" => {
            "R 0 0 1 1; M .25 .5 L .33 .7 L .41 .3 L .49 .7 L .57 .3 L .65 .7 L .73 .3 L .75 .5; M .85 .8 L .95 .8; M .9 .75 L .9 .85"
        }
        "pe-heat-exchangers.oil-separator" => "M 0 .2 L 0 .8 A 1 .8 .5 1 L 1 .2 A 0 .2 .5 0 Z",
        "pe-heat-exchangers.boiler" => "M 0 .15 L 0 .85 A 1 .85 .5 1 L 1 .15 A 0 .15 .5 0 Z; ~G .4 .1 .6 .1 .5 .35",
        "pe-heat-exchangers.fired-heater" => {
            "M 0 0 L 0 .75 L .35 .85 L .35 1 L .65 1 L .65 .85 L 1 .75 L 1 0 Z; M .2 .65 L .2 .3 L .8 .3 L .8 .65; ~G .4 .05 .6 .05 .5 .25"
        }
        "pe-heat-exchangers.oil-burner" => "M .425 1 L 1 1 L 1 .5 L .648 .5 A .425 1 .425 .1; M 0 .4 L 0 0 L .9 0 L .9 .4",
        "pe-heat-exchangers.automatic-stoker" => {
            "R 0 0 1 .5; G .55 .5 .9 1 .3 1 .45 .5; M .05 .25 L .15 .35 L .25 .15 L .35 .35 L .45 .15 L .55 .35 L .65 .15 L .75 .35 L .85 .25"
        }
        "pe-heat-exchangers.cooling-tower-1" => "M .1 0 L .9 0 A .85 1 .75 .5 L .15 1 A .1 0 .25 .5 Z; M .25 .5 L 0 .5; M .75 .5 L 1 .5",
        "pe-heat-exchangers.cooling-tower-2" => "R 0 0 1 .85; M .2 .85 L .2 1 L .8 1 L .8 .85; M .35 .93 L .65 .93",
        "pe-heat-exchangers.cooling-tower" => {
            "R 0 0 1 1; M 0 .2 L .1 .3; M 0 .35 L .1 .45; M 1 .2 L .9 .3; M 1 .35 L .9 .45; M .25 .8 L .75 .8; M .35 .8 L .3 .65; M .5 .8 L .5 .65; M .65 .8 L .7 .65"
        }
        "pe-heat-exchangers.extractor-hood" => {
            "M 0 0 L 0 .5 L .25 1 L .75 1 L 1 .5 L 1 0; M .5 1 L .5 1.5; M .25 0 L .75 0; M .125 -.5 L .125 .25; M .875 -.5 L .875 .25; {User.Open<>1}M 0 0 L 1 0"
        }
        "pe-heat-exchangers.autoclave" => {
            "M .1 .1 L .1 .8 A .9 .8 .5 .95 L .9 .1 A .1 .1 .5 0 Z; M 0 .12 L 0 .55; M 1 .12 L 1 .55; M .5 .95 L .5 .25; M .3 .3 L .7 .2; M .3 .2 L .7 .3; \
             {User.RemoveMotor=1}~C .5 .95 .08"
        }
        "pe-heat-exchangers.fan-blades" => {
            "~C .5 .5 .05; {User.Blades=2}M .45 .5 L .05 .9 L .05 .1 Z; {User.Blades=2}M .55 .5 L .95 .1 L .95 .9 Z; \
             {User.Blades<>2}M .45 .4 L .45 0 L .55 0 L .55 .4; {User.Blades<>2}M .45 .6 L .45 1 L .55 1 L .55 .6; \
             {User.Blades<>3}M .45 .5 L .05 .9 L .05 .1 Z; {User.Blades<>3}M .55 .5 L .95 .1 L .95 .9 Z"
        }
        "pe-heat-exchangers.triple-fan-blades" => {
            "M .05 .333 L .95 .333; M .167 .333 L .1 .9 L .234 .9 Z; M .167 .333 L .1 0 L .234 0 Z; M .5 .333 L .433 .9 L .567 .9 Z; M .5 .333 L .433 0 L .567 0 Z; \
             M .833 .333 L .766 .9 L .9 .9 Z; M .833 .333 L .766 0 L .9 0 Z"
        }
        _ => "",
    }
}
