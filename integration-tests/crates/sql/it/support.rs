//! What a script's tables look like as the specification writes them, and the reads the tests make.

use diacraft_sql::notes::class;
use diacraft_sql::{Dialect, Error, ForeignKey, Limits, ReadOptions, Schema, Table, read};

/// Reads `script` with everything told from it.
pub fn auto(script: &str) -> Schema {
    read(script.as_bytes(), &ReadOptions::default(), &Limits::default()).unwrap()
}

/// Reads `script` in `dialect`.
pub fn read_as(dialect: Dialect, script: &str) -> Schema {
    try_read_as(dialect, script).unwrap()
}

/// Reads `script` in `dialect`, or says why it is refused.
pub fn try_read_as(dialect: Dialect, script: &str) -> Result<Schema, Error> {
    read(script.as_bytes(), &ReadOptions { dialect: Some(dialect), ..ReadOptions::default() }, &Limits::default())
}

/// The table called `name`.
pub fn table<'a>(schema: &'a Schema, name: &str) -> &'a Table {
    schema.tables.iter().find(|table| table.name == name).unwrap_or_else(|| panic!("no table {name}: {:?}", names(schema)))
}

/// The names of the tables, each with its schema when the tables are of more than one.
pub fn names(schema: &Schema) -> Vec<String> {
    let several = schema.tables.windows(2).any(|pair| pair[0].schema != pair[1].schema);
    let title = |table: &Table| match table.schema.as_ref().filter(|_| several) {
        Some(before) => format!("{before}.{}", table.name),
        None => table.name.clone(),
    };
    schema.tables.iter().map(title).collect()
}

/// The rows of the entity of the table called `name`, from top to bottom: `PK, FK order_id : INT !`, and `—` for the separator.
pub fn rows(schema: &Schema, name: &str) -> Vec<String> {
    let at = schema.tables.iter().position(|table| table.name == name).unwrap_or_else(|| panic!("no table {name}: {:?}", names(schema)));
    let table = &schema.tables[at];
    let row = |place: usize| {
        let column = &table.columns[place];
        let foreign = schema.foreign_keys.iter().any(|key| key.child == at && key.columns.contains(&place));
        let mark = match (table.primary_key.contains(&place), foreign) {
            (true, true) => "PK, FK ",
            (true, false) => "PK ",
            (false, true) => "FK ",
            (false, false) => "",
        };
        let data_type = if column.data_type.is_empty() { String::new() } else { format!(" : {}", column.data_type) };
        format!("{mark}{}{data_type}{}", column.name, if column.required { " !" } else { "" })
    };
    let mut rows: Vec<String> = table.primary_key.iter().copied().map(row).collect();
    if !rows.is_empty() {
        rows.push("—".to_owned());
    }
    rows.extend((0..table.columns.len()).filter(|place| !table.primary_key.contains(place)).map(row));
    rows
}

/// One relationship as the specification writes it: `book → person 0..n, 0..1, dashed`.
pub fn shown(schema: &Schema, key: &ForeignKey) -> Option<String> {
    let names = names(schema);
    let child = if key.unique { "0..1" } else { "0..n" };
    let parent = if key.optional { "0..1" } else { "1" };
    let line = if key.identifying { "solid" } else { "dashed" };
    key.parent.map(|at| format!("{} → {} {child}, {parent}, {line}", names[key.child], names[at]))
}

/// The relationships that are drawn.
pub fn relationships(schema: &Schema) -> Vec<String> {
    schema.foreign_keys.iter().filter_map(|key| shown(schema, key)).collect()
}

/// The pairs of columns of a foreign key as its Shape Data holds them: `order_id, line_no = id, no`.
pub fn pairs(schema: &Schema, key: &ForeignKey) -> String {
    let child: Vec<&str> = key.columns.iter().map(|at| schema.tables[key.child].columns[*at].name.as_str()).collect();
    format!("{} = {}", child.join(", "), key.parent_columns.join(", "))
}

/// The classes noted but the dialect's, each with its count and cases.
pub fn noted(schema: &Schema) -> Vec<(&'static str, u64, Vec<&str>)> {
    let told = schema.notes.iter().filter(|(name, _)| *name != class::DIALECT_USED);
    told.map(|(name, noted)| (name, noted.count, noted.cases.iter().map(String::as_str).collect())).collect()
}

/// The problems, each as its line, its code, its table and what was found.
pub fn problems(schema: &Schema) -> Vec<(usize, &'static str, &str, &str)> {
    schema
        .problems
        .iter()
        .map(|problem| (problem.line, problem.code.name(), problem.table.as_deref().unwrap_or(""), problem.found.as_str()))
        .collect()
}

/// Holds that nothing is told of the script but its dialect.
pub fn is_clean(schema: &Schema) {
    assert_eq!((noted(schema), problems(schema), schema.problem_count), (Vec::new(), Vec::new(), 0));
}
