//! Seams for the tests of the crates above: the catalogs of a language written in scripts the test names, and the region whose way with numbers the counts take.

use craft_i18n::{Digits, Format, Region};

use super::Catalogs;

impl Catalogs {
    /// As [`Catalogs::from_owned`], with the language written in `scripts` whatever `i18n/languages.toml` says of its code: for a test that needs
    /// a catalog a window can fetch (an offered code) of a language written in other letters.
    pub fn from_owned_in(locale: &str, text: &str, scripts: &'static [&'static str]) -> Catalogs {
        let mut catalogs = Catalogs::from_owned(locale, text);
        if let Some(info) = catalogs.infos.get_mut(1) {
            info.scripts = scripts;
        }
        catalogs
    }

    /// Writes the numbers of the counts as the region of `tag` does from now on, in place of the system's: for a test that reads them.
    pub fn write_numbers_as(&self, tag: &str) {
        self.i18n.set_format(Format::new(&Region::from_tag(tag), Digits::Locale));
    }
}
