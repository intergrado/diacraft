//! The rows of the Quick Access Toolbar's menus as they read now: the ticks, the words of the rows that move and hide
//! the toolbar, and what is greyed.

use super::entry_of;
use super::listed::listed;
use super::{MOST_BUTTONS, QuickAccessPrefs, refusal};
use crate::app::DiacraftApp;
use crate::ribbon::spec::{self, Ctl};

impl DiacraftApp {
    /// The row as it reads with the toolbar as it is now: the place row and the hide row say what a press does, and a ticked command's row takes it away.
    pub(crate) fn quick_access_row_now(&self, item: &Ctl) -> Ctl {
        let prefs = self.quick_access_prefs();
        match item.id {
            "RibbonQuickAccessBelow" | "QuickAccessBelow" => place_row(item, prefs, spec::QUICK_ACCESS_ABOVE),
            "QuickAccessListBelow" => place_row(item, prefs, spec::QUICK_ACCESS_ABOVE_SHORT),
            "RibbonHideQuickAccess" | "QuickAccessHide" | "QuickAccessListHide" => hide_row(item, prefs),
            id => match listed(id) {
                Some(command) if stands(prefs, command.id) => Ctl { args: command.remove, ..*item },
                _ => *item,
            },
        }
    }

    /// Whether the arrow's row `item` has its tick.
    pub(crate) fn quick_access_row_checked(&self, item: &Ctl) -> bool {
        listed(item.id).is_some_and(|command| stands(self.quick_access_prefs(), command.id))
    }

    /// Whether choosing `item` leaves its menu open: the ticks of the arrow's menu, so that several can be ticked.
    pub(crate) fn quick_access_keeps_menu(item: &Ctl) -> bool {
        listed(item.id).is_some()
    }

    /// Whether a row of one of the toolbar's menus can be chosen, or `None` for any other control. `target` is the control or button the right click met.
    pub(super) fn quick_access_verdict(&self, ctl: &Ctl, target: Option<&str>) -> Option<Result<(), String>> {
        match ctl.id {
            "RibbonAddToQuickAccess" => Some(self.add_verdict(target)),
            "QuickAccessRemove" => Some(target.map(|_| ()).ok_or_else(|| "the right click was not on a button".to_owned())),
            "RibbonQuickAccessBelow" | "QuickAccessBelow" | "QuickAccessListBelow" => {
                Some((!self.quick_access_prefs().hidden).then_some(()).ok_or_else(|| "the Quick Access Toolbar is hidden".to_owned()))
            }
            id => listed(id).map(|command| if stands(self.quick_access_prefs(), command.id) { Ok(()) } else { self.add_verdict(Some(command.id)) }),
        }
    }

    fn add_verdict(&self, target: Option<&str>) -> Result<(), String> {
        let id = target.ok_or_else(|| "the right click was not on a control".to_owned())?;
        if entry_of(id).is_none() {
            return Err(refusal(id));
        }
        let buttons = &self.quick_access_prefs().buttons;
        if stands(self.quick_access_prefs(), id) {
            return Err("it is already on the Quick Access Toolbar".to_owned());
        }
        if buttons.len() >= MOST_BUTTONS {
            return Err(format!("the Quick Access Toolbar holds {MOST_BUTTONS} buttons and is full"));
        }
        Ok(())
    }
}

/// Whether `id` is on the toolbar.
fn stands(prefs: &QuickAccessPrefs, id: &str) -> bool {
    prefs.buttons.iter().any(|button| button == id)
}

/// The row that moves the toolbar: its words and what it sends, for where the toolbar is.
fn place_row(item: &Ctl, prefs: &QuickAccessPrefs, above: &'static str) -> Ctl {
    let (label, args) = if prefs.below { (above, r#"{"below":false}"#) } else { (item.label, r#"{"below":true}"#) };
    Ctl { label, args, ..*item }
}

/// The row that hides the toolbar, or shows it again.
fn hide_row(item: &Ctl, prefs: &QuickAccessPrefs) -> Ctl {
    let (label, args) = if prefs.hidden { (spec::QUICK_ACCESS_SHOW, r#"{"hidden":false}"#) } else { (item.label, r#"{"hidden":true}"#) };
    Ctl { label, args, ..*item }
}
