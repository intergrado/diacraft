//! The limits of a read, each inside the range the specification gives it.

/// The limits of a read. The default holds DiaCraft's own numbers; a caller lowers one, above all the memory it can spare.
///
/// A script past a limit of the whole read is refused. Past any other, what does not fit is left out or cut, and told. No limit is a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Most bytes of a file, checked before anything is read of it.
    pub file_bytes: usize,
    /// Most tables a script makes, those it drops or replaces later included.
    pub tables: usize,
    /// Most columns of one table.
    pub table_columns: usize,
    /// Most columns of all tables.
    pub columns: usize,
    /// Most foreign keys of all tables.
    pub foreign_keys: usize,
    /// Most foreign keys of one table.
    pub table_foreign_keys: usize,
    /// Most key sets of one table beside its primary key: its unique constraints and unique indexes.
    pub table_keys: usize,
    /// Most columns of one key.
    pub key_columns: usize,
    /// Most characters of one name.
    pub name_chars: usize,
    /// Most characters of one type or default.
    pub text_chars: usize,
    /// Most bytes of one comment.
    pub comment_bytes: usize,
    /// Most words and marks kept of one statement. No table inside the other limits comes near it.
    pub statement_tokens: usize,
    /// Most problems kept. All are counted.
    pub problems: usize,
    /// Most bytes the file and what is kept of it hold together. A read never takes more than [`Limits::MOST_MEMORY`].
    pub memory: usize,
}

impl Limits {
    /// The most memory of one script, whatever the caller allows.
    pub const MOST_MEMORY: usize = 512 << 20;
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            file_bytes: 64 << 20,
            tables: 20_000,
            table_columns: 4_096,
            columns: 500_000,
            foreign_keys: 100_000,
            table_foreign_keys: 256,
            table_keys: 64,
            key_columns: 32,
            name_chars: 256,
            text_chars: 1_024,
            comment_bytes: 4_096,
            statement_tokens: 1 << 21,
            problems: 100,
            memory: Limits::MOST_MEMORY,
        }
    }
}
