# diacraft-docx

Writes a `diacraft_report::Report` as a Word document: title, contents, numbered headings, lists, tables whose header row repeats, and pictures, a wide one on a landscape page. No program is needed to make it. A picture is asked for when the writer reaches it.

```rust,ignore
let mut report = diacraft_report::Report::default();
report.title = "Order".to_owned();
let file = diacraft_docx::write(&report, &mut pictures, &diacraft_docx::Options { paper: diacraft_docx::Paper::A4, max_bytes: 1 << 20, go_on: &|| true })?;
```
