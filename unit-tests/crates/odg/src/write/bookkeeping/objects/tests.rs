use super::*;

fn href(page: u32, shape: u32, holder: Holder, text: &str) -> HrefAt {
    HrefAt { page: Some(page), shape, holder, href: text.to_owned() }
}

fn gone(shapes: &[u32]) -> HashMap<u32, Vec<bool>> {
    let mut flags = vec![false; 8];
    for s in shapes {
        flags[*s as usize] = true;
    }
    HashMap::from([(0, flags)])
}

#[test]
fn a_deleted_frames_object_folder_file_and_replacement_go_and_a_shared_one_stays() {
    let names = [
        "Object 1/content.xml",
        "Object 1/styles.xml",
        "Object 2",
        "ObjectReplacements/Object 1",
        "ObjectReplacements/Object 2",
        "Pictures/a.png",
        "Pictures/b.png",
        "content.xml",
    ];
    let hrefs = vec![
        href(0, 1, Holder::Object, "./Object 1"),
        href(0, 1, Holder::Image, "./ObjectReplacements/Object 1"),
        href(0, 2, Holder::Ole, "./Object%202"),
        href(0, 2, Holder::Image, "ObjectReplacements/Object 2"),
        href(0, 3, Holder::Image, "Pictures/a.png"),
        href(0, 3, Holder::Image, "Pictures/b.png"),
        href(0, 4, Holder::Image, "Pictures/a.png"),
        href(0, 5, Holder::Image, "ObjectReplacements/Object 2"),
    ];
    let flags = gone(&[1, 2, 3]);
    let found = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags, unpictured: &[] }], &names);
    let mut entries: Vec<&str> = found.entries.iter().map(String::as_str).collect();
    entries.sort_unstable();
    // Shape 5 still shows Object 2's replacement, so it stays; Object 2 itself goes with shape 2. Shape 4 still shows the first picture of the plain frame 3.
    assert_eq!(entries, ["Object 1/content.xml", "Object 1/styles.xml", "Object 2", "ObjectReplacements/Object 1", "Pictures/b.png"]);
    assert!(found.rows.contains("Object 1/") && found.rows.contains("Object 1") && found.rows.contains("Object 2"));
    assert!(!found.rows.contains("ObjectReplacements/Object 2") && !found.rows.contains("Pictures/a.png"));
    // A picture only a deleted plain frame named goes with its row.
    assert!(found.entries.contains("Pictures/b.png") && found.rows.contains("Pictures/b.png"), "{found:?}");
}

#[test]
fn nothing_structural_is_ever_doomed() {
    let names = ["META-INF/manifest.xml", "Thumbnails/thumbnail.png", "content.xml", "mimetype", "styles.xml"];
    let hrefs = vec![
        href(0, 1, Holder::Object, "content.xml"),
        href(0, 1, Holder::Ole, "./META-INF/manifest.xml"),
        href(0, 1, Holder::Object, "Thumbnails"),
        href(0, 1, Holder::Object, "/"),
        href(0, 1, Holder::Object, ""),
        href(0, 1, Holder::Ole, "mimetype"),
        href(0, 1, Holder::Object, "../styles.xml"),
    ];
    let flags = gone(&[1]);
    let found = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags, unpictured: &[] }], &names);
    assert!(found.entries.is_empty() && found.rows.is_empty(), "{found:?}");
}

#[test]
fn a_folder_goes_with_its_object_alone_and_keeps_what_another_names_in_it() {
    let names = ["Object 1/", "Object 1/Object 2/content.xml", "Object 1/content.xml", "Pictures/a.png", "Pictures/b.png"];
    let kept = href(0, 2, Holder::Object, "./Object 1/Object 2");
    let of = |hrefs: &[HrefAt]| {
        let flags = gone(&[1]);
        let found = doomed(&[PartRefs { hrefs, gone: &flags, unpictured: &[] }], &names);
        let mut entries: Vec<String> = found.entries.into_iter().collect();
        entries.sort_unstable();
        (entries, found.rows.contains("Object 1/"))
    };
    let whole = ["Object 1/", "Object 1/Object 2/content.xml", "Object 1/content.xml"].map(str::to_owned).to_vec();
    assert_eq!(of(&[href(0, 1, Holder::Object, "./Object 1")]), (whole.clone(), true));
    assert_eq!(of(&[href(0, 1, Holder::Object, "./Object 1"), kept]), (vec![whole[0].clone(), whole[2].clone()], false));
    // An image that names a folder shows nothing of it, and a folder of the pictures of many is no object's.
    assert_eq!(of(&[href(0, 1, Holder::Image, "./Object 1")]), (Vec::new(), false));
    assert_eq!(of(&[href(0, 1, Holder::Object, "Pictures/")]), (Vec::new(), false));
}

#[test]
fn a_name_is_taken_as_written_when_the_package_holds_none_that_it_decodes_to() {
    let names = ["Pictures/a b.png", "Pictures/c%20d.png"];
    let hrefs = vec![href(0, 1, Holder::Image, "Pictures/a%20b.png"), href(0, 1, Holder::Image, "./Pictures/c%20d.png")];
    let flags = gone(&[1]);
    let mut entries: Vec<String> = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags, unpictured: &[] }], &names).entries.into_iter().collect();
    entries.sort_unstable();
    assert_eq!(entries, names);
}

#[test]
fn a_deleted_picture_frame_takes_no_folder_and_no_entry_that_another_element_names_as_written() {
    let names = ["Pictures/a.png", "Pictures/c%20d.png", "Pictures/plan.pdf"];
    let hrefs = vec![
        href(0, 1, Holder::Image, "Pictures"),
        href(0, 1, Holder::Image, "./Pictures/plan.pdf"),
        href(0, 1, Holder::Image, "Pictures/c%2520d.png"),
        href(0, 2, Holder::Image, "./Pictures/c%20d.png"),
    ];
    let flags = gone(&[1]);
    let entries: Vec<String> = doomed(&[PartRefs { hrefs: &hrefs, gone: &flags, unpictured: &[] }], &names).entries.into_iter().collect();
    assert_eq!(entries, ["Pictures/plan.pdf"]);
}
