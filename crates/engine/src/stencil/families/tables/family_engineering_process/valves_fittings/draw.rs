//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each
//! master's M18, never a tracing. A valve's pipe runs along the middle of its box; its body is the bow tie of two triangles meeting point to point.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "pe-valves-fittings.gate-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75",
        "pe-valves-fittings.wedge-parallel" => {
            "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; {User.ParallelSlide=1}M .42 .72 L .5 .5 L .58 .72; {User.ParallelSlide<>1}M .44 .3 L .44 .7; {User.ParallelSlide<>1}M .56 .3 L .56 .7"
        }
        "pe-valves-fittings.globe-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; D .5 .5 .1",
        "pe-valves-fittings.ball-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; C .5 .5 .12",
        "pe-valves-fittings.plug-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; S .44 .3 .56 .3 .56 .7 .44 .7",
        "pe-valves-fittings.butterfly-valve" => "M 0 .2 L 0 .8; M 1 .2 L 1 .8; M 0 .5 L 1 .5; M .3 .15 L .7 .85; ~C .5 .5 .06",
        "pe-valves-fittings.diaphragm-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; M .3 .62 A .7 .62 .5 .82",
        "pe-valves-fittings.needle-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; M .5 .5 L .5 .95; M .44 .82 L .5 .95 L .56 .82",
        "pe-valves-fittings.screw-down-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; M .5 .5 L .5 .95; M .3 .95 L .7 .95",
        "pe-valves-fittings.flanged-valve" => "G .08 .25 .5 .5 .08 .75; G .92 .25 .5 .5 .92 .75; M 0 .15 L 0 .85; M 1 .15 L 1 .85",
        "pe-valves-fittings.angle-valve" => "G 0 .25 .5 .5 0 .75; G .25 0 .5 .5 .75 0",
        "pe-valves-fittings.check-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; S 1 .25 .5 .5 1 .75",
        "pe-valves-fittings.stop-check-valve" => {
            "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; S 1 .25 .5 .5 1 .75; M .5 .5 L .5 .95; M .35 .95 L .65 .95"
        }
        "pe-valves-fittings.relief-valves" => {
            "G 0 .25 .5 .5 0 .75; G .25 0 .5 .5 .75 0; M .5 .5 L .5 .58 L .38 .64 L .62 .72 L .38 .8 L .62 .88 L .5 .94 L .5 1; M .5 .5 L 1 .5"
        }
        "pe-valves-fittings.relief-angle" => {
            "G 0 .25 .5 .5 0 .75; G .25 0 .5 .5 .75 0; M .5 .5 L .5 .58 L .38 .64 L .62 .72 L .38 .8 L .62 .88 L .5 .94; M .3 1 L .7 1"
        }
        "pe-valves-fittings.powered-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; M .5 .5 L .5 .8; M .3 .8 L .7 .8 A .3 .8 .5 1",
        "pe-valves-fittings.reducing-valve" => "G 0 .25 .5 .5 0 .75; G .8 .38 .5 .5 .8 .62; M .8 .5 L 1 .5; M .5 .5 L .5 .9 L .9 .9 L .9 .62",
        "pe-valves-fittings.float-operated" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; M .5 .5 L .5 .8 L .8 .8; ~C .88 .8 .08",
        "pe-valves-fittings.characterized-port" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; M .42 .64 L .5 .52 L .58 .64",
        "pe-valves-fittings.3-way-plug-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; G .25 0 .5 .5 .75 0; S .45 .42 .55 .42 .55 .58 .45 .58",
        "pe-valves-fittings.mixing-valve" => "G 0 .25 .5 .5 0 .75; G 1 .25 .5 .5 1 .75; G .25 0 .5 .5 .75 0",
        "pe-valves-fittings.valve-manifold" => {
            "M 0 0 L 0 1; M 1 0 L 1 1; M 0 .25 L 1 .25; M 0 .75 L 1 .75; G .15 .1 .5 .25 .15 .4; G .85 .1 .5 .25 .85 .4; G .15 .6 .5 .75 .15 .9; G .85 .6 .5 .75 .85 .9"
        }
        "pe-valves-fittings.general-joint" => "M 0 0 L 0 1",
        "pe-valves-fittings.butt-weld" => "M .5 .2 L .5 .8; D .5 .5 .25",
        "pe-valves-fittings.flanged-bolted" => "M 0 0 L 0 1; M 1 0 L 1 1",
        "pe-valves-fittings.soldered-solvent" => "D .5 .5 .3",
        "pe-valves-fittings.screwed-joints" => "M .5 0 L .5 1; M .5 .15 L .35 .3 L .65 .45 L .35 .6 L .65 .75 L .5 .85",
        "pe-valves-fittings.socket-with-spigot" => "M 1 .1 L 0 .1 L 0 .9 L 1 .9; M 1 .3 L .4 .3; M 1 .7 L .4 .7",
        "pe-valves-fittings.sleeve-joint" => "R 0 .15 1 .85; M 0 .5 L 1 .5",
        "pe-valves-fittings.socket-weld" => "M 1 .1 L .3 .1 L .3 .9 L 1 .9; D .15 .2 .1; D .15 .8 .1",
        "pe-valves-fittings.swivel-joint" => "~C .5 .5 .3; M .1 .9 A .9 .9 .5 1",
        "pe-valves-fittings.electrically-bonded" => "M .5 0 L .5 1; M .5 .5 L .7 .7 L .9 .5",
        "pe-valves-fittings.electrically-insulated" => "M 0 0 L 0 1; M 1 0 L 1 1",
        "pe-valves-fittings.reducer" => "{User.FlipSides=1}G 0 0 1 .25 1 .75 0 1; {User.FlipSides<>1}G 0 .25 1 0 1 1 0 .75",
        "pe-valves-fittings.end-caps-1" => "M 0 .5 L .3 .5; M .3 0 A .3 1 .9 .5",
        "pe-valves-fittings.end-caps-2" => "M 1 .5 L .7 .5; M .7 0 L .7 1",
        "pe-valves-fittings.bursting-disc" => "M 0 .5 L .4 .5; M .6 .5 L 1 .5; M .4 0 L .4 1; M .6 0 L .6 1; M .48 0 A .48 1 .56 .5",
        "pe-valves-fittings.flame-arrester" => {
            "R 0 0 1 1; M 0 .25 L .75 1; M 0 .75 L .25 1; M .25 0 L 1 .75; M .75 0 L 1 .25; M 0 .25 L .25 0; M 0 .75 L .75 0; M .25 1 L 1 .25; M .75 1 L 1 .75"
        }
        "pe-valves-fittings.strainer" => "R 0 0 1 1; M .1 .1 L .25 .25; M .4 .4 L .6 .6; M .75 .75 L .9 .9",
        "pe-valves-fittings.y-strainer" => "M 0 .5 L 1 .5; M .4 .5 L .75 -2; M .6 .5 L .9 -1.5; M .5 0 L .62 -.9",
        "pe-valves-fittings.separator" => "R 0 0 1 1; M .5 .75 A .5 .25 .3 .4 A .5 .75 .7 .4",
        "pe-valves-fittings.liquid-seal-open-closed" => "M 0 .5 L .2 .5 L .2 .1 L .8 .1 L .8 .5 L 1 .5; M .2 .3 L .8 .3",
        "pe-valves-fittings.exhaust-silencer" => "R 0 .2 .7 .8; M .7 .35 L 1 .35; M .7 .5 L 1 .5; M .7 .65 L 1 .65",
        "pe-valves-fittings.drain-silencer" => "R 0 .3 1 .9; M .5 .3 L .5 0",
        "pe-valves-fittings.tundish" => "M 0 .5 L .4 .5; M .2 .7 L .4 .55 L .4 .45 L .2 .3; M 1 1 L .5 .6 L .5 .4 L 1 0",
        "pe-valves-fittings.bell-mouth" => "M 0 .5 L .3 .5; M .3 .7 A 1 1 .6 .75; M .3 .3 A 1 0 .6 .25",
        "pe-valves-fittings.exhaust-head" => "M 0 .5 L .55 .5; M .55 .65 L .55 .35; M .7 .9 L .7 .1; M .7 .9 L 1 .9 L 1 .1 L .7 .1",
        "pe-valves-fittings.open-vent" => "M 0 0 L 0 .7 A 1 .7 .5 1 L 1 .4",
        "pe-valves-fittings.syphon-drain" => "M 0 1 L 0 .2 A 1 .2 .5 0 L 1 .6",
        "pe-valves-fittings.hydrant" => "M .5 0 L .5 .7; R .2 .7 .8 .85; M .5 .85 L .5 1; M .5 .4 L .9 .4",
        _ => "",
    }
}
