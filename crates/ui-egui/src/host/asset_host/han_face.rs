//! Which of the two typefaces for Japanese and Chinese an asset is, and which one a language needs, by its scripts.

use diacraft_i18n::catalogs;

/// Which of the two typefaces for Japanese and Chinese.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HanFace {
    /// For Japanese.
    Japanese,
    /// For Simplified Chinese.
    Chinese,
}

impl HanFace {
    /// The face the language `code` needs, by its scripts (`i18n/languages.toml`): `None` for a language another face of the window draws.
    pub fn of_language(code: &str) -> Option<HanFace> {
        let catalogs = catalogs();
        HanFace::of_scripts(catalogs.info(catalogs.lang(code)?).scripts)
    }

    /// The face a language written in `scripts` needs: `Hans` the Chinese one, `Jpan` the Japanese one.
    pub(crate) fn of_scripts(scripts: &[&str]) -> Option<HanFace> {
        if scripts.contains(&"Hans") {
            Some(HanFace::Chinese)
        } else if scripts.contains(&"Jpan") {
            Some(HanFace::Japanese)
        } else {
            None
        }
    }
}
