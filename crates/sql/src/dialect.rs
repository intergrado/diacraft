//! The dialects a script is read in.

mod detect;
mod mark;

pub(crate) use detect::detect;

/// The dialect a script is read in. It decides how the text is cut into words, quoted text, comments and statements; the clauses of a table are read the same way in each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    PostgreSql,
    /// MySQL and MariaDB.
    MySql,
    Sqlite,
    SqlServer,
    Oracle,
    /// Any other product.
    Other,
}

impl Dialect {
    pub const ALL: [Dialect; 6] = [Dialect::PostgreSql, Dialect::MySql, Dialect::Sqlite, Dialect::SqlServer, Dialect::Oracle, Dialect::Other];

    /// The name a command takes.
    pub const fn name(self) -> &'static str {
        match self {
            Dialect::PostgreSql => "postgresql",
            Dialect::MySql => "mysql",
            Dialect::Sqlite => "sqlite",
            Dialect::SqlServer => "sqlserver",
            Dialect::Oracle => "oracle",
            Dialect::Other => "other",
        }
    }

    /// The dialect of a [`Dialect::name`], in any letter case.
    pub fn from_name(name: &str) -> Option<Dialect> {
        Dialect::ALL.into_iter().find(|dialect| dialect.name().eq_ignore_ascii_case(name))
    }
}
