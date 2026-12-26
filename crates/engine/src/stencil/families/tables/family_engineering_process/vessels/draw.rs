//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing. An upright vessel is a capsule: straight sides with a dished end above and below.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-vessels.vessel" => "M 0 .12 L 0 .88 A 1 .88 .5 1 L 1 .12 A 0 .12 .5 0 Z",
        "pe-vessels.column" => "M 0 .1 L 0 .9 A 1 .9 .5 1 L 1 .1 A 0 .1 .5 0 Z; {User.ShowSeam<>1}M 0 .5 L 1 .5",
        "pe-vessels.tray-column" => {
            "M 0 .1 L 0 .9 A 1 .9 .5 1 L 1 .1 A 0 .1 .5 0 Z; M 0 .25 L .3 .25; M .45 .25 L .75 .25; M 0 .4 L .3 .4; M .45 .4 L .75 .4; M .25 .55 L .55 .55; M .7 .55 L 1 .55; \
             M .25 .7 L .55 .7; M .7 .7 L 1 .7"
        }
        "pe-vessels.fluid-contacting" => {
            "M 0 .1 L 0 .9 A 1 .9 .5 1 L 1 .1 A 0 .1 .5 0 Z; M 0 .35 L 1 .35; M 0 .65 L 1 .65; M 0 .35 L 1 .65; M 0 .65 L 1 .35; M .5 .35 L 1 .5; M .5 .65 L 0 .5"
        }
        "pe-vessels.reaction-vessel" => "M 0 .1 L 0 .9 A 1 .9 .5 1 L 1 .1 A 0 .1 .5 0 Z; M .5 1 L .5 .3; M .25 .35 L .75 .25; M .25 .25 L .75 .35",
        "pe-vessels.autoclave" => {
            "M .1 .1 L .1 .8 A .9 .8 .5 .95 L .9 .1 A .1 .1 .5 0 Z; M 0 .12 L 0 .7; M 1 .12 L 1 .7; M .5 .95 L .5 .25; M .3 .3 L .7 .2; M .3 .2 L .7 .3; \
             {User.RemoveMotor=1}~C .5 .95 .08"
        }
        "pe-vessels.tank" => "M 0 0 L 0 .85 L .5 1 L 1 .85 L 1 0 Z",
        "pe-vessels.open-tank" => "M 0 1 L 0 0 L 1 0 L 1 1; {User.ShowTankLip<>1}M 0 1 L -.06 1.04; {User.ShowTankLip<>1}M 1 1 L 1.06 1.04",
        "pe-vessels.closed-tank" => "{User.PeakedRoof=1}R 0 0 1 1; {User.PeakedRoof<>1}G 0 0 1 0 1 .85 .5 1 0 .85; {User.ShowSump<>1}~R .4 -.08 .6 0",
        "pe-vessels.covered-tank" => {
            "M 0 1 L 0 0 L 1 0 L 1 1; {User.FloatingRoof=1}M -.04 1.05 L 1.04 1.05; {User.FloatingRoof<>1}M .02 .85 L .98 .85; {User.ShowSump<>1}~R .4 -.08 .6 0"
        }
        "pe-vessels.clarifier" => "M 0 1 L 0 .3 L .45 .12 L .45 0 L .55 0 L .55 .12 L 1 .3 L 1 1; M .5 .9 L .5 .2; M .1 .32 L .9 .32; M .5 .9 L .5 1",
        "pe-vessels.gas-holder" => "M 0 .8 L 0 0 L 1 0 L 1 .8; M .1 .6 L 1 .6; M .15 .3 L .15 1.1 L .85 1.1 L .85 .3",
        "pe-vessels.storage-sphere" => "C .5 .667 .4; M .2 .4 L .15 0; M .8 .4 L .85 0; M .5 .4 L .5 0",
        "pe-vessels.barrel" => "R 0 0 1 1; M 0 .3 L 1 .3; M 0 .7 L 1 .7",
        "pe-vessels.gas-cylinder" => "M .1 .1 L .1 .75 A .9 .75 .5 .9 L .9 .1 A .1 .1 .5 0 Z; M .4 .9 L .4 1 L .6 1 L .6 .9",
        "pe-vessels.bag" => "M .3 .85 L .1 .7 L 0 .15 A 1 .15 .5 0 L .9 .7 L .7 .85 Z; M .3 .9 L .7 .9; M .35 .85 L .3 1; M .65 .85 L .7 1",
        "pe-vessels.carrying-vessel" => "M 0 1 L .1 .25 L .9 .25 L 1 1; ~C .25 .12 .06; ~C .75 .12 .06; M .5 .25 L .5 0",
        "pe-vessels.tray-dashed" => "M 0 .5 L .15 .5; M .25 .5 L .4 .5; M .5 .5 L .65 .5; M .75 .5 L .9 .5",
        "pe-vessels.tray-solid" => "M 0 .5 L 1 .5",
        "pe-vessels.water-surface" => "M 0 .2 L 1 .2; G .4 .9 .6 .9 .5 .4",
        "pe-vessels.branch-fitting" => "M .5 0 L .5 .8; M .1 .8 L .9 .8",
        "pe-vessels.access-point" => "M .15 0 L .15 .8; M .85 0 L .85 .8; M 0 .8 L 1 .8",
        "pe-vessels.flanged-access-point" => "M .2 0 L .2 .7; M .8 0 L .8 .7; M 0 .7 L 1 .7; M 0 .85 L 1 .85",
        _ => "",
    }
}
