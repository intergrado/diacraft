//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from each master's
//! M18, never a tracing. A bearing is its section: the races above and below the axis with the rolling parts between them.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-springs-bearings.general" => {
            "R 0 .55 1 1; R 0 0 1 .45; {User.AlternateSymbol=1}M 0 .55 L 1 1; {User.AlternateSymbol=1}M 0 1 L 1 .55; {User.AlternateSymbol=1}M 0 0 L 1 .45; {User.AlternateSymbol=1}M 0 .45 L 1 0; {User.AlternateSymbol=0}~C .5 .75 .2; {User.AlternateSymbol=0}~C .5 .25 .2"
        }
        "me-springs-bearings.deep-groove" => {
            "R 0 .55 1 1; R 0 0 1 .45; ~C .5 .775 .25; ~C .5 .225 .25; M 0 .7 L .25 .7; M .75 .7 L 1 .7; M 0 .3 L .25 .3; M .75 .3 L 1 .3"
        }
        "me-springs-bearings.angular-contact" => "R 0 .55 1 1; R 0 0 1 .45; ~C .5 .775 .25; ~C .5 .225 .25; M .2 .6 L .8 .95; M .2 .4 L .8 .05",
        "me-springs-bearings.angular-cont-dbl" => {
            "R 0 .55 1 1; R 0 0 1 .45; ~C .3 .775 .17; ~C .7 .775 .17; ~C .3 .225 .17; ~C .7 .225 .17; M .1 .6 L .45 .95; M .9 .6 L .55 .95"
        }
        "me-springs-bearings.self-aligning-double" => {
            "R 0 .55 1 1; R 0 0 1 .45; ~C .3 .775 .17; ~C .7 .775 .17; ~C .3 .225 .17; ~C .7 .225 .17; M .05 .95 A .95 .95 .5 .6"
        }
        "me-springs-bearings.thrust" => "R 0 .8 1 1; R 0 0 1 .2; ~C .25 .5 .2; ~C .75 .5 .2; {User.AlternateSymbol=1}M 0 .5 L 1 .5",
        "me-springs-bearings.cylindrical-roller" => "R 0 .55 1 1; R 0 0 1 .45; ~R .3 .65 .7 .9; ~R .3 .1 .7 .35",
        "me-springs-bearings.cylindrical-roller-dbl" => {
            "R 0 .55 1 1; R 0 0 1 .45; ~R .1 .65 .45 .9; ~R .55 .65 .9 .9; ~R .1 .1 .45 .35; ~R .55 .1 .9 .35"
        }
        "me-springs-bearings.taper-roller" => "R 0 .55 1 1; R 0 0 1 .45; ~G .25 .65 .75 .7 .7 .92 .3 .88; ~G .25 .35 .75 .3 .7 .08 .3 .12",
        "me-springs-bearings.needle-roller" => "R 0 .55 1 1; R 0 0 1 .45; ~R .1 .7 .9 .8; ~R .1 .2 .9 .3; {User.AlternateSymbol=1}M .1 .75 L .9 .75",
        "me-springs-bearings.spherical-roller-dbl" => {
            "R 0 .55 1 1; R 0 0 1 .45; ~O .3 .775 .15 .1; ~O .7 .775 .15 .1; ~O .3 .225 .15 .1; ~O .7 .225 .15 .1; M .05 .95 A .95 .95 .5 .6"
        }
        "me-springs-bearings.helical-spring" => {
            "M 0 0 L 1 0; M 0 1 L 1 1; M .1 0 L .9 .1 L .1 .2 L .9 .3 L .1 .4 L .9 .5 L .1 .6 L .9 .7 L .1 .8 L .9 .9 L .1 1; M .5 1 L .5 1.083"
        }
        "me-springs-bearings.spring-hook" => "M 0 .5 L .5 .5 A .5 0 1 .25 L .3 0",
        "me-springs-bearings.gear" => {
            "C .5 .5 .5; ~C .5 .5 .42; M .1 .5 L .2 .5; M .25 .5 L .3 .5; M .7 .5 L .75 .5; M .8 .5 L .9 .5; ~C .5 .5 .15; {User.HideKeyway=1}M .45 .65 L .45 .72 L .55 .72 L .55 .65; {User.ShowWeb=1}~C .5 .5 .32"
        }
        "me-springs-bearings.tapered-shaft" => {
            "G 0 0 1 .15 1 .85 0 1; M -.03 .5 L .3 .5; M .36 .5 L .4 .5; M .46 .5 L 1.03 .5; M 1 .15 L 1 -.2; M 1 .85 L 1 1.2"
        }
        "me-springs-bearings.tapered-key" => "G 0 0 1 0 1 .7 0 1; {User.RemoveGibHead=1}R .85 .7 1 1.4",
        "me-springs-bearings.round-key" => "M .1 0 L .9 0 A .9 1 1 .5 L .1 1 A .1 0 0 .5 Z",
        "me-springs-bearings.keyway" => "M .4 .98 A .6 .98 .5 0 Z; ~R .4 .8 .6 .98",
        "me-springs-bearings.countersunk-hole" => "C .5 .5 .5; ~C .5 .5 .25; M .5 .15 L .5 .85; M .15 .5 L .85 .5",
        "me-springs-bearings.threaded-hole-1" => {
            "C .5 .5 .3; M .5 .9 A .9 .5 .78 .78; M .9 .5 A .5 .1 .78 .22; M .5 .1 A .1 .5 .22 .22; M .5 .05 L .5 .95; M .05 .5 L .95 .5"
        }
        "me-springs-bearings.threaded-hole-2" => {
            "M 0 .15 L .85 .15; M 0 .85 L .85 .85; M 0 .3 L .8 .3; M 0 .7 L .8 .7; M .8 .3 L .95 .5 L .8 .7; {User.AlternateSymbol=0}M .1 .15 L .2 .3; {User.AlternateSymbol=0}M .3 .15 L .4 .3"
        }
        "me-springs-bearings.through-hole" => "M 0 .2 L 1 .2; M 0 .8 L 1 .8; M -.03 .5 L .3 .5; M .36 .5 L .4 .5; M .46 .5 L 1.03 .5",
        "me-springs-bearings.chamfer" => "M 0 0 L 1 1",
        "me-springs-bearings.undercut" => "M 0 1 L .3 1 A .7 1 .5 .2 L 1 1",
        "me-springs-bearings.centering-bore" => "M 0 .7 L .6 .7 L .8 .5 L .6 .3 L 0 .3",
        "me-springs-bearings.cutaway" => "M 0 .5 A .3 .5 .15 .8 A .6 .5 .45 .2 A 1 .5 .8 .8",
        "me-springs-bearings.spindle-end" => "M 0 0 L .85 0 L 1 .2 L 1 .8 L .85 1 L 0 1; {User.ShowBore=0}M 1 .4 L .9 .5 L 1 .6",
        _ => "",
    }
}
