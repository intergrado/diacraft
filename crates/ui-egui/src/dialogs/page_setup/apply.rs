//! Apply, the button of the Page Setup dialog that sends the draft and keeps the dialog open.
//!
//! Apply stands between OK and Cancel and is greyed while the draft would send nothing. It sends what OK would, in one undo step of the same name, and reads the page again
//! as the new starting point: the dialog stays on its tab, with the page's setup in the draft. A draft that cannot be sent shows OK's refusal and changes nothing. A dialog for a
//! page not made yet has nothing to apply to, so its Apply stays greyed.

use diacraft_engine::draw::paper::{SIZE_TOLERANCE, size_preset};

use super::{Dialog, SizeOption};
use crate::app::DiacraftApp;

impl Dialog {
    /// Whether Apply is live: the page exists, and the draft sends something, or is refused in words.
    pub(super) fn can_apply(&self) -> bool {
        self.fresh.is_none() && !matches!(self.commands(), Ok(sent) if sent.is_empty())
    }

    /// Keeps the family and the size `before` had chosen in the size box when the page, read again, holds a size of the same measure under another name (a Letter page is
    /// also ANSI A).
    fn keep_listed_size(&mut self, before: &Dialog) {
        let (was, now) = (&before.draft, &mut self.draft);
        if was.size_option != SizeOption::Predefined || now.size_option != SizeOption::Predefined || was.size_preset == now.size_preset {
            return;
        }
        let same = size_preset(was.size_preset)
            .zip(size_preset(now.size_preset))
            .is_some_and(|(a, b)| (a.width - b.width).abs() <= SIZE_TOLERANCE && (a.height - b.height).abs() <= SIZE_TOLERANCE);
        if same {
            now.size_family = was.size_family;
            now.size_preset = was.size_preset;
        }
    }
}

impl DiacraftApp {
    /// Reads the page again after Apply and puts it in the dialog as its new starting point, on the tab the dialog was on.
    pub(super) fn reread_page_setup(&mut self) {
        let Some(before) = self.ui.page_setup.dialog.take() else { return };
        match self.page_setup_for(before.tab, before.page, None) {
            Ok(mut dialog) => {
                dialog.keep_listed_size(&before);
                self.ui.page_setup.dialog = Some(dialog);
            }
            Err(why) => self.say_failure(&why),
        }
    }
}
