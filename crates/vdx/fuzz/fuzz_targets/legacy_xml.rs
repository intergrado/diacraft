//! Read both arbitrary XML input and arbitrary shape elements inside a recognized drawing.
#![no_main]

use libfuzzer_sys::fuzz_target;

const ROOM: u64 = 128 * 1024 * 1024;
const MAX_INPUT: usize = 512 * 1024;

fuzz_target!(|input: &[u8]| {
    // Refusal and successful import are both valid; the target checks that neither crashes.
    let _ = diacraft_vdx::read(input, ROOM);
    if input.len() <= MAX_INPUT {
        let start = br#"<VisioDocument xmlns="http://schemas.microsoft.com/visio/2003/core"><Pages><Page ID="1"><Shapes>"#; // brand-ok: file-format namespace
        let end = b"</Shapes></Page></Pages></VisioDocument>";
        let mut drawing = Vec::with_capacity(start.len() + input.len() + end.len());
        drawing.extend_from_slice(start);
        drawing.extend_from_slice(input);
        drawing.extend_from_slice(end);
        let _ = diacraft_vdx::read(&drawing, ROOM);
    }
});
