use std::collections::HashSet;

use super::{can_stand, entry_of, refusal};
use crate::help::candidates::{self, What};
use crate::ribbon::spec::{self, Kind};

/// Every control of the ribbon: a button, a check box or a split button with a command stands, and nothing else does.
#[test]
fn every_control_of_the_ribbon_is_judged_by_its_kind_and_its_command() {
    for tab in spec::all_tabs() {
        for group in tab.groups {
            group.walk(&mut |ctl| {
                let stands = can_stand(ctl).is_ok();
                if matches!(ctl.kind, Kind::Menu | Kind::Gallery | Kind::Combo | Kind::Heading | Kind::Separator) || ctl.command.is_none() {
                    assert!(!stands, "{}", ctl.id);
                }
                if !stands {
                    assert!(refusal(ctl.id).contains(ctl.id), "{}", ctl.id);
                }
            });
        }
    }
}

#[test]
fn the_font_box_the_position_menu_and_the_themes_gallery_cannot_stand() {
    for id in ["Font", "FontSize", "PositionMenu", "ThemesGallery", "FillColorGallery", "NoSuchControl"] {
        assert!(entry_of(id).is_none(), "{id}");
    }
    // Its own part puts the last colour chosen on the text, and only its arrow opens the colours.
    assert!(entry_of("FontColorGallery").is_some());
}

/// Every row that search lists and that can stand comes back by its id.
#[test]
fn every_candidate_that_can_stand_comes_back_by_its_id() {
    for candidate in candidates::all() {
        let stands = match candidate.what {
            What::Control { ctl, .. } => can_stand(ctl).is_ok(),
            What::Command(_) => true,
        };
        assert_eq!(entry_of(candidate.id).map(|e| e.id), stands.then_some(candidate.id), "{}", candidate.id);
    }
}

#[test]
fn no_id_is_both_a_controls_and_a_commands() {
    let mut controls = HashSet::new();
    let mut commands = HashSet::new();
    for candidate in candidates::all() {
        match candidate.what {
            What::Control { .. } => controls.insert(candidate.id),
            What::Command(_) => commands.insert(candidate.id),
        };
    }
    assert_eq!(controls.intersection(&commands).count(), 0);
}
