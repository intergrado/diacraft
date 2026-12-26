//! The Review tab.

use diacraft_i18n::n_;

use super::{Ctl, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

const LANGUAGE_ITEMS: &[Ctl] = &[
    c("SetLanguage", i(Base::Globe)).k("L").l(n_!("Set Proofing Language...")).cmd("window.language"),
    c("LanguagePreferences", i(Base::Gear)).k("P").l(n_!("Language Preferences...")).cmd("window.languagePreferences"),
];
/// The menu under the arrow of the Comments Pane split button: the pane, and the comments' markers on the page, each with a tick
/// while it shows. Previous and Next are buttons of the pane and not of this menu.
const COMMENT_ITEMS: &[Ctl] = &[
    c("CommentingPane", i(Base::Bubble)).l(n_!("Comments Pane")).check().cmd_with("window.pane", r#"{"pane":"comments"}"#),
    c("ShowTags", i(Base::Bubble)).k("G").l(n_!("Reveal Tags")).check().cmd("comment.markers"),
];

pub(super) static REVIEW: Tab = Tab {
    id: "TabReviewWord",
    // i18n: The name of the tab with proofing, language and comments.
    label: n_!("Review"),
    key: "R",
    groups: &[
        g(
            "GroupProofing",
            n_!("Proofing"),
            true,
            i(Base::Spelling),
            &[
                Slot::Big(c("Spelling", i(Base::Spelling)).k("S").l(n_!("Spelling")).cmd("window.spelling")),
                Slot::Stack(&[c("ResearchPane", i(Base::Book)).k("R").g(n_!("Research")), c("Thesaurus", i(Base::Book)).k("E").l(n_!("Thesaurus"))]),
            ],
        )
        .k("ZP"),
        g(
            "GroupAccessibility",
            n_!("Accessibility"),
            true,
            i(Base::Eye),
            &[Slot::Big(
                c("AccessibilityChecker", i(Base::Eye).with(Badge::Check))
                    .k("A")
                    .l(n_!("Check Accessibility"))
                    .cmd_with("window.pane", r#"{"pane":"accessibility","shown":true}"#),
            )],
        )
        .k("ZA"),
        g(
            "GroupLanguage",
            n_!("Language"),
            true,
            i(Base::Globe),
            &[
                Slot::Big(c("Translate", i(Base::Globe)).k("T").g(n_!("Translate"))),
                Slot::Big(c("LanguageCommands", i(Base::Globe)).k("U").l(n_!("Language")).menu(LANGUAGE_ITEMS)),
            ],
        )
        .k("ZL"),
        g(
            "GroupComments",
            n_!("Comments"),
            true,
            i(Base::Bubble),
            &[
                Slot::Big(c("ReviewNewComment", i(Base::Bubble).with(PLUS)).k("C").l(n_!("New Comment")).cmd("window.newComment")),
                Slot::Big(
                    c("CommentsPaneSplitButton", i(Base::Bubble))
                        .k("P")
                        .l(n_!("Comments Pane"))
                        .split(COMMENT_ITEMS)
                        .cmd_with("window.pane", r#"{"pane":"comments"}"#),
                ),
            ],
        )
        .k("ZC"),
        g(
            "GroupReports",
            n_!("Reports"),
            true,
            i(Base::Table),
            &[Slot::Big(c("ShapeReports", i(Base::Table)).k("O").l(n_!("Shape Reports")).cmd("window.shapeReports"))],
        )
        .k("ZR"),
        // DiaCraft's own: the reference's Review tab has no control that compares two drawings.
        g(
            "GroupCompare",
            n_!("Compare"),
            true,
            i(Base::Swap),
            &[Slot::Big(c("CompareDrawings", i(Base::Swap)).k("D").l(n_!("Compare Drawings")).cmd("window.compareDrawings"))],
        )
        .k("ZD"),
    ],
};
