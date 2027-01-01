//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-equipment-general.breaker" => {
            "G 0 1 1 1 .925 .5 .55 0 .45 0 .075 .5; M .2 .8 L .45 .15; M .8 .8 L .55 .15; M .2625 .25 L .037 .25; M .7375 .25 L .963 .25"
        }
        "pe-equipment-general.crusher" => "R 0 0 1 1; M .15 .85 L .45 .15; M .85 .85 L .55 .15; M .88 .4 L .96 .4; M .88 .3 L .96 .3",
        "pe-equipment-general.roll-crusher" => "R 0 0 1 1; ~C .3 .5 .2; ~C .7 .5 .2",
        "pe-equipment-general.hammer-crusher" => "R 0 0 1 1; ~C .5 .5 .2; M .5 .7 L .5 .85; M .5 .3 L .5 .15; M .3 .5 L .15 .5; M .7 .5 L .85 .5",
        "pe-equipment-general.various-crushers-1" => "R 0 0 1 1; M .2 .85 L .45 .2; M .8 .85 L .55 .2",
        "pe-equipment-general.various-crushers-2" => "R 0 0 1 1; M .2 .85 L .45 .2; M .8 .85 L .55 .2; M 1 .5 L 1.25 .5; M 0 .5 L -.25 .5",
        "pe-equipment-general.ball-mill" => "R 0 0 1 1; ~C .5 .5 .4; D .4 .25 .05; D .55 .22 .05; D .48 .35 .05",
        "pe-equipment-general.various-mills" => "R 0 0 1 1; ~C .5 .5 .35; M 1 .5 L 1.167 .5; M 0 .5 L -.167 .5",
        "pe-equipment-general.mixer" => "R 0 0 1 1; M .5 1 L .5 .2; M .2 .3 L .8 .2; M .2 .2 L .8 .3",
        "pe-equipment-general.various-mixers" => "R 0 0 1 1; M .5 1 L .5 .25; M .25 .35 L .75 .25; M .25 .25 L .75 .35",
        "pe-equipment-general.kneader" => "M 0 1 L 0 .3 A 1 .3 .5 0 L 1 1; M .3 .6 L .3 .2; M .2 .4 L .4 .4; M .7 .6 L .7 .2; M .6 .4 L .8 .4",
        "pe-equipment-general.various-kneaders" => "M 0 1 L 0 .3 A 1 .3 .5 0 L 1 1; M .35 .55 L .35 .25; M .65 .55 L .65 .25",
        "pe-equipment-general.blender" => "R 0 0 1 1; ~R .15 .25 .85 .75; M .1 .5 L .9 .5",
        "pe-equipment-general.double-blender" => "R 0 0 1 1; ~R .05 .25 .48 .75; ~R .52 .25 .95 .75",
        "pe-equipment-general.fluid-separators" => "R 0 0 1 1; M .5 .1 L .5 .9; M .2 .7 L .4 .7; M .6 .3 L .8 .3",
        "pe-equipment-general.cyclone-1" => "M 0 1 L 0 .5 L .4 0 L .6 0 L 1 .5 L 1 1 Z; M 0 .875 L -.1 .875; M .45 1 L .45 .65; M .55 1 L .55 .65",
        "pe-equipment-general.cyclone-2" => "M 0 1 L 0 .5 L .4 0 L .6 0 L 1 .5 L 1 1 Z; M 1 .875 L 1.1 .875; M .45 1 L .45 .65; M .55 1 L .55 .65",
        "pe-equipment-general.centrifuge-1" => "R 0 0 1 1; M .5 .95 L .5 .05; M .35 .75 L .35 .3 L .65 .3 L .65 .75",
        "pe-equipment-general.centrifuge-2" => "R 0 0 1 1; M .5 .95 L .5 .05; M .25 .75 L .25 .3 L .75 .3 L .75 .75",
        "pe-equipment-general.filter-1" => "R 0 0 1 1; M .05 .5 L .2 .5; M .3 .5 L .45 .5; M .55 .5 L .7 .5; M .8 .5 L .95 .5",
        "pe-equipment-general.filter-2" => "R 0 0 1 1; M .05 .05 L .25 .25; M .4 .4 L .6 .6; M .75 .75 L .95 .95",
        "pe-equipment-general.rotary-filter" => "M 0 .6 L 0 0 L 1 0 L 1 .6; ~C .5 .55 .3; M .5 .85 L .5 1",
        "pe-equipment-general.screen" => "R 0 0 1 1; M .1 .75 L .3 .62; M .4 .55 L .6 .45; M .7 .38 L .9 .25",
        "pe-equipment-general.electromagnet" => "R 0 0 1 1; M .35 .2 L .35 .6 A .65 .6 .5 .8 L .65 .2",
        "pe-equipment-general.briquetting-machine" => {
            "~C .25 .25 .25; ~C .75 .25 .25; {User.Alternative=1}~G .25 1 .75 1 .5 .25; {User.Alternative<>1}M .5 1 L .5 .25"
        }
        "pe-equipment-general.prill-tower" => {
            "R 0 0 1 1; M .5 1 L .5 .85; M .3 .85 L .7 .85; M .35 .85 L .25 .7; M .5 .85 L .5 .7; M .65 .85 L .75 .7"
        }
        "pe-equipment-general.dryer" => "R 0 0 1 1; G .1 .55 .85 .8 .9 .45 .15 .2",
        "pe-equipment-general.conveyor" => {
            "M .125 0 L .875 0 A .875 1 1 .5 L .125 1 A .125 0 0 .5; {User.OneCircle=1}~C .125 .5 .1; {User.OneLine=1}M .125 .5 L .875 .5; ~C .875 .5 .1; M 0 .5 L -.125 .5; M 1 .5 L 1.125 .5"
        }
        "pe-equipment-general.conveyor-wheel" => "C .5 .5 .5; D .5 .5 .08",
        "pe-equipment-general.boom-loader" => {
            "C .1 .75 .1; C .9 .25 .1; M .1 1 L .333333 1 L .9 .5; M .1 .5 L .333333 .5 L .866 .017; M .962 1 L .985 .775 L .922 .55; M .95 .902 L .962 1 L .987 .923; M .929 .648 L .922 .55 L .957 .6"
        }
        "pe-equipment-general.scraper-conveyor" => {
            "M .05 .2 L .95 .2 A .95 .8 1 .5 L .05 .8 A .05 .2 0 .5; M .2 .8 L .2 1; M .4 .8 L .4 1; M .6 .8 L .6 1; M .8 .8 L .8 1"
        }
        "pe-equipment-general.screw-conveyor" => {
            "R 0 0 1 1; M .05 .5 L .1 .8 L .2 .2 L .3 .8 L .4 .2 L .5 .8 L .6 .2 L .7 .8 L .8 .2 L .9 .8 L .95 .5"
        }
        "pe-equipment-general.elevator-1" => {
            "M .05 .25 L .95 .25 A .95 .75 1 .5 L .05 .75 A .05 .25 0 .5; M .2 .75 L .2 .9 L .26 .9 L .26 .75; M .5 .75 L .5 .9 L .56 .9 L .56 .75; M .8 .75 L .8 .9 L .86 .9 L .86 .75"
        }
        "pe-equipment-general.elevator-2" => {
            "M .05 .33 L .9 .2 A .9 .8 1 .5 L .05 .67 A .05 .33 0 .5; M .3 .63 L .3 .78 L .36 .78 L .36 .62; M .6 .6 L .6 .75 L .66 .75 L .66 .58"
        }
        "pe-equipment-general.skip-hoist" => "M 0 .75 L 1 .25; M 0 .55 L 1 .05; G .4 .75 .6 .65 .55 .4 .35 .5",
        "pe-equipment-general.overhead-conveyor" => {
            "M 0 1 L 1 1; M .25 1 L .25 .4 A .35 .4 .3 .3; M .5 1 L .5 .4 A .6 .4 .55 .3; M .75 1 L .75 .4 A .85 .4 .8 .3"
        }
        "pe-equipment-general.hoists" => "R .2 .8 .8 1; M .5 .8 L .5 .25; M .5 .25 A .3 .2 .4 .05",
        "pe-equipment-general.electric-motor" => "R 0 0 1 1; M .25 -.2 L .25 1.2; M .75 -.2 L .75 1.2; M 1 .5 L 1.25 .5",
        "pe-equipment-general.tank-truck" => {
            "M .1 .35 L .7 .35 A .7 .95 .76 .65 L .1 .95 A .1 .35 .04 .65 Z; M 0 .25 L 1 .25; G .78 .25 .78 .7 .95 .7 1 .5 1 .25; ~C .15 .12 .05; ~C .6 .12 .05; ~C .88 .12 .05"
        }
        "pe-equipment-general.tank-car" => {
            "M .1 .35 L .9 .35 A .9 .95 .97 .65 L .1 .95 A .1 .35 .03 .65 Z; M 0 .25 L 1 .25; ~C .15 .12 .04; ~C .25 .12 .04; ~C .75 .12 .04; ~C .85 .12 .04; M .5 .25 L .5 0"
        }
        _ => "",
    }
}
