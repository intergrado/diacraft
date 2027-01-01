//! The text file a text connection names: the folder of its data source and the file of its command's table.

/// The file a text connection names: the folder of the data source and the file of the command's table. `FileName` is the file when the data source and the table name none, and when
/// it names that very file (the same folder and the table's file), so that the spelling of its path is kept; a connection file in it is never the file.
pub(super) fn text_file_path(file_name: &str, data_source: &str, table: Option<&str>) -> Option<String> {
    let named = Some(file_name).filter(|name| !name.is_empty() && !is_connection_file(name));
    let found = table.filter(|_| !data_source.is_empty()).map(|table| (table, join_path(data_source, &file_of_table(table))));
    match (named, found) {
        (Some(name), Some((table, _))) if names_the_file(name, data_source, table) => Some(name.to_owned()),
        (_, Some((_, path))) => Some(path),
        (Some(name), None) => Some(name.to_owned()),
        (None, None) => None,
    }
}

/// The folder and the file name of a path of either system.
pub(super) fn split_path(path: &str) -> (String, &str) {
    match path.rfind(['/', '\\']) {
        Some(at) => {
            let (folder, file) = (path.get(..at).unwrap_or_default(), path.get(at.saturating_add(1)..).unwrap_or_default());
            let folder = if folder.is_empty() || folder.ends_with(':') { path.get(..at.saturating_add(1)).unwrap_or(folder) } else { folder };
            (folder.to_owned(), file)
        }
        None => (".".to_owned(), path),
    }
}

/// The file a table of a text connection names: the provider writes the last point of a file's name as `#`, so a table whose last `#` stands after its last point is that file with the
/// point put back, and any other table is the file's name as it is.
pub(super) fn file_of_table(table: &str) -> String {
    let Some(hash) = table.rfind('#') else { return table.to_owned() };
    if table.rfind('.').is_some_and(|dot| dot > hash) {
        return table.to_owned();
    }
    match (table.get(..hash), table.get(hash.saturating_add(1)..)) {
        (Some(stem), Some(extension)) => format!("{stem}.{extension}"),
        _ => table.to_owned(),
    }
}

/// The table of a text connection that names `file`: the inverse of [`file_of_table`], the last point of the name written as `#`.
pub(super) fn table_of_file(file: &str) -> String {
    let Some(dot) = file.rfind('.') else { return file.to_owned() };
    match (file.get(..dot), file.get(dot.saturating_add(1)..)) {
        (Some(stem), Some(extension)) => format!("{stem}#{extension}"),
        _ => file.to_owned(),
    }
}

/// Whether `path` names a connection file (`.odc`), which holds a connection and is no data.
pub(super) fn is_connection_file(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("odc"))
}

/// Whether the path `name` is the table's file in the folder `data_source`. A `/` and a `\` are alike, a separator at the end of a folder does not count, and a path of a Windows system is
/// compared without the case of its letters.
fn names_the_file(name: &str, data_source: &str, table: &str) -> bool {
    let (folder, file) = split_path(name);
    let fold = is_windows_path(name) || is_windows_path(data_source);
    let same = |a: &str, b: &str| if fold { a.to_lowercase() == b.to_lowercase() } else { a == b };
    let spells_the_table = same(file, &file_of_table(table)) || same(&table_of_file(file), table);
    spells_the_table && same(&plain_folder(&folder), &plain_folder(data_source))
}

/// A path that starts with a drive letter, or that holds a `\`.
fn is_windows_path(path: &str) -> bool {
    path.contains('\\') || matches!(path.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic())
}

/// A folder with every separator a `/` and none at its end.
fn plain_folder(folder: &str) -> String {
    folder.replace('\\', "/").trim_end_matches('/').to_owned()
}

/// A folder and a file name as a path, with the separator the folder uses.
fn join_path(folder: &str, file: &str) -> String {
    let separator = if folder.contains('\\') { '\\' } else { '/' };
    format!("{}{separator}{file}", folder.trim_end_matches(['/', '\\']))
}
