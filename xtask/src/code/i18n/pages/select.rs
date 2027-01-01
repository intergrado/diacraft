//! The `--help` and `--site` of a sheet and of a fill: which topics and which pages.

use super::entries::{Area, Entry};

/// What a command chose: the topics and the pages, each either all (the flag with no name) or those it named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub help: Option<Vec<String>>,
    pub site: Option<Vec<String>>,
}

impl Selection {
    /// Reads `--help [<topic>…] --site [<page>…]`, in any order. A word before a flag is refused.
    pub fn parse(args: &[&str]) -> Result<Selection, String> {
        let mut chosen = Selection::default();
        let mut into: Option<Area> = None;
        for arg in args {
            match *arg {
                "--help" => {
                    chosen.help.get_or_insert_with(Vec::new);
                    into = Some(Area::Help);
                }
                "--site" => {
                    chosen.site.get_or_insert_with(Vec::new);
                    into = Some(Area::Site);
                }
                name => {
                    let names = match into {
                        Some(Area::Help) => chosen.help.as_mut(),
                        Some(Area::Site) => chosen.site.as_mut(),
                        None => None,
                    };
                    names.ok_or_else(|| format!("i18n: `{name}` follows neither --help nor --site"))?.push(name.to_owned());
                }
            }
        }
        if chosen.help.is_none() && chosen.site.is_none() {
            return Err("i18n: say what with --help or --site".to_owned());
        }
        Ok(chosen)
    }

    /// The catalogs of `entry` that this selection chose.
    pub fn files<'a>(&self, entry: &'a Entry) -> Vec<&'a str> {
        let chosen = match entry.area {
            Area::Help => self.help.as_ref(),
            Area::Site => self.site.as_ref(),
        };
        let Some(names) = chosen else { return Vec::new() };
        entry.files.iter().filter(|file| names.is_empty() || names.contains(*file)).map(String::as_str).collect()
    }

    /// Refuses a topic or a page that no piece stands in: a mistake in the name.
    pub fn known(&self, entries: &[Entry]) -> Result<(), String> {
        for (area, names) in [(Area::Help, &self.help), (Area::Site, &self.site)] {
            for name in names.iter().flatten() {
                if !entries.iter().any(|entry| entry.area == area && entry.files.contains(name)) {
                    return Err(format!("i18n: no piece stands in `{name}`: it is no topic and no page"));
                }
            }
        }
        Ok(())
    }
}
