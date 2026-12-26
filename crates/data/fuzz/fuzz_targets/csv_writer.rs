//! Any records and any of the three separators go into the CSV writer, and the crate's own reader reads the file back: the same records, but for the single quote that the writer's guard puts in
//! front of a field a spreadsheet would run.

#![no_main]

use diacraft_data::{Format, MAX_FIELD_CHARS, Separator, Source, Writer};
use libfuzzer_sys::fuzz_target;

/// The most records that one input makes, and the most fields in each.
const RECORDS: usize = 64;
const FIELDS: usize = 16;

fuzz_target!(|input: (u8, Vec<Vec<String>>)| {
    let (pick, mut records) = input;
    let separator = Separator::ALL[usize::from(pick) % Separator::ALL.len()];
    records.truncate(RECORDS);
    let width = records.first().map_or(0, Vec::len).clamp(1, FIELDS);
    for record in &mut records {
        record.resize(width, String::new());
    }
    if records.is_empty() {
        return;
    }
    let Ok(mut writer) = Writer::new(separator, 1 << 22) else { return };
    for record in &records {
        if writer.record(record).is_err() {
            return;
        }
    }
    let written = writer.finish();
    let table = match Source::open(Format::Delimited(separator.character()), &written.bytes).and_then(|source| source.table(0, false)) {
        Ok(table) => table,
        Err(e) => panic!("the writer's own file does not read: {e:?}"),
    };
    assert_eq!(table.rows.len(), records.len(), "records");
    for (read, wrote) in table.rows.iter().zip(&records) {
        assert_eq!(read.len(), wrote.len(), "fields");
        for (read, wrote) in read.iter().zip(wrote) {
            // The writer makes a NUL a blank, and cuts a field at the length a spreadsheet's cell holds.
            let plain = wrote.replace('\0', " ");
            if plain.chars().count() < MAX_FIELD_CHARS {
                let read = read.display();
                assert!(read == plain.as_str() || read.strip_prefix('\'') == Some(plain.as_str()), "{wrote:?} reads back as {read:?}");
            }
        }
    }
});
