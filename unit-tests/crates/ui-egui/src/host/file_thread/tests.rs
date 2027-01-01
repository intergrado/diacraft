use std::hint::black_box;
use std::sync::mpsc;

use super::*;

/// What the work below takes of its stack: more than a thread of Rust's own size has.
const HELD: usize = 3 * 1024 * 1024;

#[test]
fn work_on_a_drawing_has_more_stack_than_a_thread_of_rusts_own_size() {
    let (send, receive) = mpsc::channel();
    spawn("diacraft-test", move || {
        let mut held = [0_u8; HELD];
        black_box(&mut held);
        let _ = send.send(held.len());
    })
    .unwrap();
    assert_eq!(receive.recv(), Ok(HELD));
}
