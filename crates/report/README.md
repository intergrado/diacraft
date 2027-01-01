# diacraft-report

This crate holds a report of headings, text, lists, tables and pictures, and writes it as one web page. It is made for process documentation.

The crate knows nothing of a drawing and shows no word of its own: the caller gives the titles and the heading of the contents. The page loads nothing and runs nothing. A picture is asked for when the writer reaches it, so one is in memory at a time.

```rust
use diacraft_report::html::{self, Options, Pictures};
use diacraft_report::{Block, Report, Run, TextKind};

struct NoPictures;

impl Pictures for NoPictures {
    fn markup(&mut self, _slot: u32, _room: usize) -> Result<String, String> {
        Err("this report has no pictures".to_owned())
    }
}

let mut report = Report::default();
report.title = "Order".to_owned();
report.push(Block::Text { kind: TextKind::Paragraph, runs: vec![Run::plain("Take the order.")] })?;
let page: Vec<u8> = html::write(&report, &mut NoPictures, &Options { max_bytes: 1 << 20, go_on: &|| true })?;
```

With the feature `markdown`, `markdown::read` turns a text written in Markdown into such blocks. It calls the shared engine craft-markdown and is the one place that does. A link with an unsafe address keeps only its words, a picture is its alternative text, and a text past a limit is shown as it was typed.

```rust
let read = diacraft_report::markdown::read("Check the **total**.\n\n- sign\n- file");
assert_eq!(read.blocks.len(), 3);
```
