use super::*;

fn media(part: &str, byte: u8) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(part), content_type: Arc::from("image/png"), bytes: Arc::from([byte; 8].as_slice()) })
}

#[test]
fn a_picture_is_given_again_for_as_long_as_somebody_holds_it() {
    let live = LivePictures::default();
    let first = live.put("/a.png".to_owned(), media("/a.png", 1));
    assert!(live.get("/a.png").is_some_and(|again| Arc::ptr_eq(&again, &first)));
    assert!(live.get("/b.png").is_none());
    // Two reads that loaded one part at the same time end with one picture.
    assert!(Arc::ptr_eq(&live.put("/a.png".to_owned(), media("/a.png", 1)), &first));
    drop(first);
    assert!(live.get("/a.png").is_none(), "the table holds none itself");
}

#[test]
fn a_picture_that_is_not_the_held_one_is_never_taken_for_it() {
    let live = LivePictures::default();
    let first = live.put("/a.png".to_owned(), media("/a.png", 1));
    let other = live.put("/a.png".to_owned(), media("/a.png", 2));
    assert_eq!((first.bytes[0], other.bytes[0]), (1, 2));
}

#[test]
fn the_table_lets_go_of_the_names_of_pictures_nobody_holds() {
    let live = LivePictures::default();
    let held: Vec<Arc<Media>> = (0..10).map(|n| live.put(format!("/held{n}.png"), media("/held.png", n))).collect();
    for n in 0..10_000 {
        live.put(format!("/gone{n}.png"), media("/gone.png", 0));
    }
    assert!(live.0.lock().unwrap().of.len() <= FIRST_SWEEP, "{}", live.0.lock().unwrap().of.len());
    for (n, one) in held.iter().enumerate() {
        assert!(live.get(&format!("/held{n}.png")).is_some_and(|again| Arc::ptr_eq(&again, one)), "{n}");
    }
}
