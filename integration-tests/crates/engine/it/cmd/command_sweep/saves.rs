//! The every-command sweeps over saves: the result of each undoable command is saved in DiaCraft's own format and in both foreign formats, and read back.

use diacraft_engine::Session;
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use super::{declared_default_size, set_up, undoable_samples};
use crate::{check_session, run, session_with_history, support::native_common::as_filed};

/// The model a command made survives DiaCraft's own format: each sample is run in its session, the drawing is saved as `.diacraft` and opened in a session of its own, and the model after
/// the reopen is the model saved, for a second save of it too. A command whose result the format could not hold would be a drawing that is lost the first time it is saved.
/// The model a command made survives DiaCraft's own format: each sample is run in its session, the drawing is saved as `.diacraft` and opened in a session of its own, and the model after the reopen is
/// the model saved, for a second save of it too. A command whose result the format could not hold would be a drawing that is lost the first time it is saved.
fn every_commands_result_survives_a_diacraft_save_and_reopen(part: Part) {
    let _declared = declared_default_size();
    let dir = crate::support::native_common::Dir::new();
    let samples = undoable_samples();
    assert!(samples.len() > 40, "the sweep looks at the commands: {}", samples.len());
    for (k, (id, params)) in part.of(samples.into_iter().enumerate()) {
        let mut s = session_with_history();
        set_up(&mut s, id);
        run(&mut s, id, params.clone());
        let first = dir.path(&format!("c{k}.diacraft"));
        // Every Save As writes its time: both saves below read one pinned clock.
        s.pin_clock(Some(crate::support::native_common::PINNED));
        run(&mut s, "file.save_as", json!({ "path": first }));
        let mut again = Session::isolated();
        again.pin_clock(Some(crate::support::native_common::PINNED));
        run(&mut again, "file.open", json!({ "path": first }));
        assert!(as_filed(&s).as_ref() == again.document(), "after `{id}` {params}: the model read back is not the model saved");
        check_session(&again).unwrap_or_else(|e| panic!("after `{id}` {params}: {e}"));
        // The reopened drawing saves as the same file, and its second generation is the same model.
        let second = dir.path(&format!("d{k}.diacraft"));
        run(&mut again, "file.save_as", json!({ "path": second }));
        assert!(
            dir.read(&format!("c{k}.diacraft")) == dir.read(&format!("d{k}.diacraft")),
            "after `{id}` {params}: the save after a reopen is another file"
        );
    }
}
diacraft_testkit_base::in_parts!(every_commands_result_survives_a_diacraft_save_and_reopen: part_1, part_2, part_3, part_4);

/// **Saving as both foreign formats.** The result of every undoable command is saved as **both foreign formats** and read back through the real readers, and then
/// **across**: the VSDX file is opened and saved as an `.odg`, the `.odg` is opened and saved as a VSDX type. Each save answers the `carried` field, and **none is refused** but for one thing the
/// target cannot represent, refused in words with nothing written: a text on a position's picture. A background page is written as a master page.
fn every_commands_result_saves_as_both_foreign_formats_and_reads_back(part: Part) {
    let _declared = declared_default_size();
    let dir = crate::support::native_common::Dir::new();
    let samples = undoable_samples();
    assert!(samples.len() > 40, "the sweep looks at the commands: {}", samples.len());
    let made = |id: &str, params: &Value| {
        let mut s = session_with_history();
        set_up(&mut s, id);
        run(&mut s, id, params.clone());
        s
    };
    let vsdx_ok = |name: &str, what: &str| {
        diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default())
            .unwrap_or_else(|e| panic!("{what}: the VSDX file does not read: {e}"));
    };
    let odg_ok = |name: &str, what: &str| {
        diacraft_odg::read(&dir.read(name), &diacraft_odg::Limits::default()).unwrap_or_else(|e| panic!("{what}: the .odg does not read: {e}"));
    };
    let mut refused: Vec<String> = Vec::new();
    for (k, (id, params)) in part.of(samples.into_iter().enumerate()) {
        let what = format!("after `{id}` {params}");
        // From the drawing to a VSDX type, and across to an `.odg`.
        let mut s = made(id, &params);
        run(&mut s, "file.save_as", json!({ "path": dir.path(&format!("v{k}.vsdx")) }));
        vsdx_ok(&format!("v{k}.vsdx"), &what);
        match s.execute("file.save_as", &json!({ "path": dir.path(&format!("v{k}-across.odg")) })) {
            Ok(out) => {
                assert!(out["carried"]["classes"].is_array(), "{what}: {out}");
                odg_ok(&format!("v{k}-across.odg"), &what);
            }
            Err(e) => refused.push(format!("{what}: VSDX to .odg: {e}")),
        }
        check_session(&s).unwrap_or_else(|e| panic!("{what}: {e}"));
        // From the drawing to an `.odg`, and across to a VSDX type.
        let mut t = made(id, &params);
        match t.execute("file.save_as", &json!({ "path": dir.path(&format!("o{k}.odg")) })) {
            Ok(_) => {
                odg_ok(&format!("o{k}.odg"), &what);
                match t.execute("file.save_as", &json!({ "path": dir.path(&format!("o{k}-across.vsdx")) })) {
                    Ok(out) => {
                        assert!(out["carried"]["classes"].is_array(), "{what}: {out}");
                        vsdx_ok(&format!("o{k}-across.vsdx"), &what);
                    }
                    Err(e) => refused.push(format!("{what}: .odg to VSDX: {e}")),
                }
            }
            Err(e) => refused.push(format!("{what}: to .odg: {e}")),
        }
        check_session(&t).unwrap_or_else(|e| panic!("{what}: {e}"));
    }
    // A position that holds a picture and its text in one shape is saved too: its words are in the picture's `draw:image`.
    assert!(refused.is_empty(), "{} saves were refused:\n{}", refused.len(), refused.join("\n"));
}
diacraft_testkit_base::in_parts!(
    every_commands_result_saves_as_both_foreign_formats_and_reads_back:
        part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8, part_9, part_10
);
