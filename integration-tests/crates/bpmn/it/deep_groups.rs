//! **The deepest nesting a model may have is read on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_bpmn::{MAX_SUB_PROCESS_DEPTH, read};
use diacraft_testkit_base::stack::on_small_stack;

#[test]
fn the_deepest_sub_processes_are_read_on_a_small_stack() {
    let mut body = r#"<task id="t"/>"#.to_owned();
    for level in (0..MAX_SUB_PROCESS_DEPTH).rev() {
        body = format!(r#"<subProcess id="s{level}">{body}</subProcess>"#);
    }
    let file = format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d" targetNamespace="urn:x"><process id="p">{body}</process></definitions>"#
    );
    on_small_stack(|| {
        read(file.as_bytes(), 1 << 30).unwrap();
    });
}
