use diacraft_doc::{Document, Master};

use super::*;
use crate::stencil::{
    Identity, Units, Way, build_master_in, builtin_of_master, ensure_master, find_any, find_master, find_same_master, known_master, stencil_of_guid,
};

/// A drawing's master with the `BaseID` `guid`.
fn held(guid: &str) -> Master {
    let mut master = Master { id: 1, ..Master::default() };
    master.raw.push("BaseID", guid);
    master
}

/// 0.2.8 wrote it for TQM's Result, and 0.3.0 wrote another.
#[test]
fn an_identity_of_0_2_8_alone_is_known_as_the_master_that_wrote_it() {
    let (stencil, spec) = known_master(&held("{D1AC01C8-0000-4000-8000-000000000039}")).unwrap();
    assert_eq!((stencil, spec.id), ("tqm", "tqm.result"));
    assert_eq!(spec.guid(), "{D1AC01C8-0000-4000-8000-000000000063}", "the identity it writes now");
}

/// What a shape is asks [`known_master`]; a drop, a paste and the stencils of a drawing do not.
#[test]
fn a_former_identity_is_a_built_in_masters_for_what_a_shape_is_and_not_for_a_drop_or_a_paste() {
    // The identities that no master writes now: a line may stand in the table before the change it is for.
    let former: Vec<_> = rows().filter(|(guid, _)| stencil_of_guid(guid).is_none()).collect();
    assert!(!former.is_empty());
    for (guid, id) in former {
        assert_eq!(known_master(&held(guid)).map(|(_, spec)| spec.id), Some(id), "{guid}");
        assert_eq!(builtin_of_master(&held(guid)).map(|spec| spec.id), Some(id), "{guid}");
        let mut doc = Document::new_blank();
        doc.add_master(held(guid)).unwrap();
        let spec = find_any(id).unwrap_or_else(|| panic!("no master {id}"));
        let alone = Identity { unique_is_unique: true, base_is_unique: true };
        assert_eq!(
            find_same_master(&doc, &build_master_in(spec, 9, Units::Us), alone, Way::Pasted),
            None,
            "{guid}: a paste does not take the old master"
        );
        let added = ensure_master(&mut doc, spec).unwrap();
        assert_ne!(added, 1, "{id}: a drop does not take the old master");
        assert_eq!(doc.master(added).unwrap().raw.get("BaseID"), Some(spec.guid_for(Units::of_drawing(Some(&doc))).as_str()), "{id}");
        assert_eq!(doc.master(1).unwrap().raw.get("BaseID"), Some(guid), "{id}: the old master stays as it is");
    }
}

/// Each identity that a master writes now, the US and the metric one of two sizes too, and each that one wrote before finds the master that wrote it. Two masters that wrote one identity would show as the
/// second of them not found.
#[test]
fn every_identity_finds_the_one_master_that_wrote_it() {
    let mut written: HashMap<String, &'static str> = HashMap::new();
    let mut shared = Vec::new();
    crate::stencil::catalogue::current().each_identity(|guid, _, spec| {
        if let Some(other) = written.insert(guid.clone(), spec.id) {
            shared.push(format!("{guid}: {other} and {}", spec.id));
        }
    });
    assert!(written.len() > 10_000, "{} identities", written.len());
    // A line may stand in the table before the change it is for: the master that wrote it then writes it still.
    shared.extend(
        rows().filter(|(guid, id)| written.get(*guid).is_some_and(|now| now != id)).map(|(guid, id)| format!("{guid}: {id}, and another master now")),
    );
    assert!(shared.is_empty(), "{shared:#?}");
    let finds = |guid: &str, id: &str| assert_eq!(known_master(&held(guid)).map(|(_, spec)| spec.id), Some(id), "{guid}");
    written.iter().for_each(|(guid, id)| finds(guid, id));
    rows().for_each(|(guid, id)| finds(guid, id));
}

/// As the identities written now are compared: `BaseID` before `UniqueID`, whole, in any case, with white space round it.
#[test]
fn a_former_identity_is_read_from_the_base_id_and_else_from_the_unique_id() {
    let (guid, id) = rows().next().unwrap();
    let mut unique = Master { id: 1, ..Master::default() };
    unique.unique_id = Some(format!(" {} ", guid.to_lowercase()).as_str().into());
    assert_eq!(known_master(&unique).map(|(_, spec)| spec.id), Some(id));
    unique.raw.push("BaseID", "{00000000-1111-4222-8333-444444444444}");
    assert!(known_master(&unique).is_none(), "the BaseID says whose master it is");
    for text in [String::new(), "{".repeat(60), format!("{guid}0"), " ".repeat(100_000), format!("{guid}{}", " ".repeat(100_000))] {
        assert!(known_master(&held(&text)).is_none(), "{} characters", text.len());
    }
}

/// Each names a master of the table and a row that the menu of the master of today has.
#[test]
fn the_rows_an_old_figure_does_not_follow_are_rows_of_a_master_of_the_table() {
    for (master, not) in NOT_FOLLOWED {
        assert!(rows().any(|(_, id)| id == master), "{master} has a former identity");
        let menu: Vec<_> = find_master(master).unwrap().action_keys().into_iter().map(|(row, _)| row).collect();
        for row in not {
            assert!(menu.contains(row), "{row} is no row of the menu of {master}: {menu:?}");
            assert!(!follows(master, row) && !follows(master, &row.to_lowercase()), "{row}");
        }
        assert!(follows(master, "AnotherRow") && follows("another-master", not[0]));
    }
}

#[test]
fn a_line_of_the_table_is_an_identity_and_a_master() {
    for (guid, id) in rows() {
        assert!(guid.len() == 38 && guid.starts_with("{D1AC") && guid.ends_with('}'), "{guid}");
        assert_eq!(guid, guid.to_ascii_uppercase());
        assert!(find_any(id).is_some(), "{id} is a master's id, shown or hidden");
    }
}

/// The program holds the table deflated, at less than a fifth of its text, and reads it back to the letter.
#[test]
fn the_packed_table_is_the_table_of_the_repository() {
    let text = include_str!("../../../../../../../crates/engine/src/stencil/former_identities.tsv");
    assert_eq!(TABLE.as_str(), text);
    assert!(PACK.len() * 5 < text.len(), "{} bytes packed and {} as text", PACK.len(), text.len());
}
