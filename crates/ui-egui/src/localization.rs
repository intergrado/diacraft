//! Interface labels translated by stable ID, with the original English label as fallback.

use std::sync::LazyLock;

use craft_i18n::{Embedded, I18n, Lang};

use crate::app::DiacraftApp;

const CATALOGS: &Embedded = &[
    ("da", "", include_str!("../../../i18n/ui/da/ribbon.tsv")),
    ("de", "", include_str!("../../../i18n/ui/de/ribbon.tsv")),
    ("es", "", include_str!("../../../i18n/ui/es/ribbon.tsv")),
    ("fr", "", include_str!("../../../i18n/ui/fr/ribbon.tsv")),
    ("it", "", include_str!("../../../i18n/ui/it/ribbon.tsv")),
    ("sv", "", include_str!("../../../i18n/ui/sv/ribbon.tsv")),
];

fn catalogs() -> (I18n, Vec<String>) {
    let offered: Vec<_> = CATALOGS.iter().map(|(locale, _, _)| *locale).collect();
    I18n::new(CATALOGS, &offered)
}

static I18N: LazyLock<I18n> = LazyLock::new(|| {
    let (i18n, problems) = catalogs();
    for problem in problems {
        log::warn!("interface translation catalog: {problem}");
    }
    i18n
});

impl DiacraftApp {
    pub(crate) fn display_language(&self) -> Lang {
        let preference = self.prefs().map_or("en", |p| p.get().interface.display_language.as_str()).trim();
        if preference == "en" {
            Lang::EN
        } else if preference.eq_ignore_ascii_case("auto") {
            I18N.system_lang()
        } else {
            I18N.match_tag(preference).unwrap_or(Lang::EN)
        }
    }
}

pub(crate) fn label(language: Lang, id: &str, english: &'static str) -> &'static str {
    I18N.tid(language, id, english)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ribbon::spec;

    #[test]
    fn every_shipped_catalog_covers_the_ribbon_row() {
        let (i18n, problems) = catalogs();
        assert!(problems.is_empty(), "{problems:?}");
        let problems = i18n.check_all();
        assert!(problems.is_empty(), "{problems:?}");

        for &(code, _, rows) in CATALOGS {
            let language = i18n.from_code(code).expect("the compiled locale is offered");
            let tab_ids = spec::all_tabs().into_iter().map(|tab| tab.id);
            let other_ids = ["TabFile", "ribbon.more-tabs", "ribbon.expand", "ribbon.comments", "ribbon.share"];
            let ids: Vec<_> = tab_ids.chain(other_ids).collect();
            assert_eq!(rows.lines().count(), ids.len(), "{code}: one row per ribbon label");
            for id in ids {
                assert!(i18n.get(language, "@id", id).is_some_and(|text| !text.trim().is_empty()), "{code}: missing {id}");
            }
        }
    }

    #[test]
    fn untranslated_labels_fall_back_to_english() {
        let german = I18N.match_tag("de-DE").expect("German is offered");
        assert_eq!(label(german, "ribbon.not-translated", "Untranslated"), "Untranslated");
        assert_eq!(label(Lang::EN, "TabFile", "File"), "File");
    }
}
