//! The room the pictures of a drawing take, looked up once.

use std::sync::Arc;

use super::MediaIndex;
use crate::draw::pictures::{Format, Info};

fn info() -> Info {
    Info { format: Format::Png, width: 1.0, height: 1.0, at_96: (1.0, 1.0) }
}

#[test]
fn a_picture_that_is_replaced_leaves_its_room_and_the_same_bytes_are_one_picture() {
    let mut index = MediaIndex::empty(100);
    let (first, shared) = index.media_for(&info(), Arc::from(vec![1_u8; 60]), None).unwrap();
    assert!(!shared);
    index.record(&first, None);
    let (again, shared) = index.media_for(&info(), Arc::from(vec![1_u8; 60]), None).unwrap();
    assert!(shared && Arc::ptr_eq(&first, &again), "the same bytes are held once");
    let too_much = index.media_for(&info(), Arc::from(vec![2_u8; 60]), None).unwrap_err();
    assert!(too_much.message.contains("MiB"), "{}", too_much.message);
    let (second, _) = index.media_for(&info(), Arc::from(vec![2_u8; 60]), Some(&first)).unwrap();
    index.record(&second, Some(&first));
    let (third, _) = index.media_for(&info(), Arc::from(vec![3_u8; 40]), None).unwrap();
    assert_ne!(first.part, second.part, "each new picture is a part of its own");
    assert_ne!(second.part, third.part);
}
