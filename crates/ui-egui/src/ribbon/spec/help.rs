//! The Help tab.

use diacraft_i18n::n_;

use super::{Slot, Tab, c, g, i};
use crate::window::icons::Base;

/// The five buttons of the reference's tab and About DiaCraft, DiaCraft's own addition after What's New.
/// `OfficeFeedbackIcon` of Microsoft's control list is drawn nowhere.
pub(super) static HELP: Tab = Tab {
    id: "HelpTab",
    label: n_!("Help"),
    key: "E",
    groups: &[g(
        "GroupHelpAndSupport",
        n_!("Help & Support"),
        false,
        i(Base::Help),
        &[
            Slot::Big(c("Help", i(Base::Help)).k("H").g(n_!("Help")).cmd("window.help")),
            Slot::Stack(&[
                c("ContactUs", i(Base::Bubble)).k("C").g(n_!("Contact Support")).cmd_with("window.help", r#"{"topic":"get-help"}"#),
                c("OfficeFeedbackHelpTab", i(Base::Bubble)).k("K").g(n_!("Feedback")).cmd("app.feedback"),
                c("ShowTraining", i(Base::Play)).k("S").g(n_!("Show Training")).cmd_with("window.help", r#"{"topic":"learn"}"#),
            ]),
            Slot::Stack(&[
                c("WhatsNewRecentUpdates", i(Base::Star)).k("W").g(n_!("What's New")).cmd_with("window.help", r#"{"topic":"whats-new"}"#),
                c("AboutDiaCraft", i(Base::Window)).k("A").g(n_!("About DiaCraft")).cmd("app.about"),
            ]),
        ],
    )
    .k("Z")],
};
