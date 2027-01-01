//! `packaging/smoke.sh` and the paths the workflows hand to the packaging scripts. The workflows give relative paths (`unpacked/diacraft-<version>-linux-x86_64`), and a script
//! that changes folder before it reads one finds nothing there: the release workflow's first run stopped on it, in every job that unpacks an archive. The programs here are
//! stand-ins that say nothing a smoke test could use, so the runs stop at the programs' versions, which is after the step these tests are about.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

use crate::TempDir;
use crate::ci::packaging::{say, write_script};

/// An unpacked download in `dir/unpacked/package`: the five licence files (the real ones: the script holds the third-party list to its size and words) and two stand-in
/// programs.
fn unpacked(dir: &TempDir) {
    let folder = dir.path().join("unpacked/package");
    std::fs::create_dir_all(&folder).unwrap();
    for file in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "THIRD-PARTY-LICENSES.txt"] {
        std::fs::copy(xtask::root().join(file), folder.join(file)).unwrap();
    }
    for program in ["diacraft", "diacraft-cli"] {
        std::fs::write(folder.join(program), "#!/bin/sh\necho stand-in\n").unwrap();
        std::fs::set_permissions(folder.join(program), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Runs `bash packaging/smoke.sh BIN` from `cwd`, with `SMOKE_PACKAGE_DIR` as given, and the stencil index of a test (`cwd/index`, which `packaging::stencils` writes) for the files.
fn smoke(cwd: &Path, bin: &str, package_dir: Option<&str>) -> Output {
    let mut command = Command::new("bash");
    command
        .current_dir(cwd)
        .env("PATH", crate::script_path())
        .env("DIACRAFT_STENCIL_INDEX", cwd.join("index"))
        .env_remove("SMOKE_PACKAGE_DIR")
        .arg(xtask::root().join("packaging/smoke.sh"))
        .arg(bin);
    if let Some(folder) = package_dir {
        command.env("SMOKE_PACKAGE_DIR", folder);
    }
    command.output().unwrap()
}

#[test]
fn the_scripts_read_bytes_with_the_systems_own_od() {
    for script in ["smoke.sh", "common.sh", "mcp-bundle-check.sh"] {
        let text = std::fs::read_to_string(xtask::root().join("packaging").join(script)).unwrap();
        let lines: Vec<&str> = text.lines().filter(|line| !line.trim_start().starts_with('#') && line.contains("od -An")).collect();
        assert_eq!(lines.len(), 1, "{script}: {lines:?}");
        assert!(lines[0].contains("PATH=\"/usr/bin:$PATH\" od -An"), "{script}: {}", lines[0]);
    }
}

fn pwsh_block() -> String {
    let text = std::fs::read_to_string(xtask::root().join("packaging/smoke.sh")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|line| line.starts_with("if command -v pwsh")).unwrap();
    let end = start + lines[start..].iter().position(|line| *line == "fi").unwrap();
    lines[start..=end].join("\n")
}

fn run_pwsh_block(pwsh: &str, ci: Option<&str>) -> Output {
    let dir = TempDir::new("smoke-pwsh");
    write_script(&dir, "tools/pwsh", &format!("#!/bin/sh\n{pwsh}\n"));
    let script = format!(
        "set -euo pipefail; die() {{ echo \"smoke: FAILED: $*\" >&2; exit 1; }}; native() {{ printf '%s\\n' \"$1\"; }}; work=/nowhere;\n{}",
        pwsh_block()
    );
    let mut command = Command::new("bash");
    command.env("PATH", crate::script_path_with(&dir.path().join("tools"))).env_remove("CI").arg("-c").arg(script);
    if let Some(ci) = ci {
        command.env("CI", ci);
    }
    command.output().unwrap()
}

#[test]
fn a_pwsh_that_does_not_start_leaves_the_completions_unparsed_until_ci_makes_it_a_fault() {
    // A run of the workflows has a pwsh that starts: its not starting is a fault there.
    let out = run_pwsh_block("exit 150", None);
    assert!(out.status.success(), "{}", say(&out));
    let said = say(&out);
    assert!(said.contains("the PowerShell completions are not parsed") && !said.contains("do not parse"), "{said}");
    let out = run_pwsh_block("exit 150", Some("true"));
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("smoke: FAILED: pwsh does not start"), "{}", say(&out));
    // A pwsh that starts and refuses the completions is a fault everywhere.
    let out = run_pwsh_block("case \"$*\" in *ParseFile*) exit 1 ;; esac", None);
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("smoke: FAILED: the PowerShell completions do not parse"), "{}", say(&out));
    // A pwsh that starts and parses them says nothing.
    let out = run_pwsh_block("exit 0", None);
    assert!(out.status.success(), "{}", say(&out));
    assert_eq!(say(&out), "");
}

#[test]
fn a_package_folder_given_by_a_relative_path_is_found_after_the_script_has_changed_folder() {
    let dir = TempDir::new("smoke-relative");
    unpacked(&dir);
    // As the workflow runs it: from the root of the checkout, with the unpacked folder named by a path below it.
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/package"));
    let said = say(&out);
    assert!(!said.contains("no such folder"), "{said}");
    assert!(said.contains("smoke: licence files in ") && said.contains("unpacked/package: ok"), "the licence files were looked at: {said}");
    // The stand-in's answer is no version: the run stops there, after the step that is tested.
    assert!(!out.status.success() && said.contains("unexpected output of diacraft-cli --version"), "{said}");
}

/// The release workflow's own call: `bash packaging/smoke.sh`, by a path relative to the root of the checkout, with no index named. The script changes folder before it looks at the stencil
/// files, and still reads the index of the checkout it is in.
#[test]
fn the_stencil_index_of_the_checkout_is_found_when_the_script_was_started_by_a_relative_path_and_has_changed_folder() {
    let dir = TempDir::new("smoke-relative-index");
    unpacked(&dir);
    crate::ci::packaging::stencils(&dir);
    std::fs::rename(dir.path().join("bin/stencils"), dir.path().join("unpacked/package/stencils")).unwrap();
    std::fs::create_dir_all(dir.path().join("crates/engine")).unwrap();
    std::fs::rename(dir.path().join("index"), dir.path().join("crates/engine/stencil-index")).unwrap();
    std::fs::create_dir_all(dir.path().join("packaging")).unwrap();
    for script in ["smoke.sh", "stencils.sh", "packs.sh"] {
        std::fs::copy(xtask::root().join("packaging").join(script), dir.path().join("packaging").join(script)).unwrap();
    }
    let out = Command::new("bash")
        .current_dir(dir.path())
        .env("PATH", crate::script_path())
        .env("SMOKE_PACKAGE_DIR", "unpacked/package")
        .env_remove("DIACRAFT_STENCIL_INDEX")
        .args(["packaging/smoke.sh", "unpacked/package"])
        .output()
        .unwrap();
    let said = say(&out);
    assert!(!said.contains("there is no stencil index") && !said.contains("No such file or directory"), "{said}");
    assert!(said.contains("smoke: stencil files in ") && said.contains("unpacked/package/stencils: ok"), "the stencil files were looked at: {said}");
}

#[test]
fn an_absolute_package_folder_and_one_that_is_not_there_are_told_apart_in_the_same_words() {
    let dir = TempDir::new("smoke-absolute");
    unpacked(&dir);
    let absolute = dir.path().join("unpacked/package");
    let out = smoke(dir.path(), "unpacked/package", Some(absolute.to_str().unwrap()));
    assert!(say(&out).contains("smoke: licence files in ") && !say(&out).contains("no such folder"), "{}", say(&out));
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/missing"));
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("smoke: FAILED: no such folder: unpacked/missing"), "{}", say(&out));
    // No folder asked for: the licence step is left out, as on a bare build.
    let out = smoke(dir.path(), "unpacked/package", None);
    assert!(!say(&out).contains("licence files"), "{}", say(&out));
}

#[test]
fn the_stencil_files_of_an_unpacked_download_and_of_a_mounted_image_are_held_to_the_index() {
    let dir = TempDir::new("smoke-stencils");
    unpacked(&dir);
    crate::ci::packaging::stencils(&dir);
    std::fs::rename(dir.path().join("bin/stencils"), dir.path().join("unpacked/package/stencils")).unwrap();
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/package"));
    assert!(
        say(&out).contains("smoke: stencil files in ") && say(&out).contains("unpacked/package/stencils: ok"),
        "the stencil files were looked at: {}",
        say(&out)
    );
    // A file of another build in the folder stops the run before any program is started.
    std::fs::write(dir.path().join("unpacked/package/stencils").join(&crate::ci::packaging::stencil_files()[0].0), b"changed").unwrap();
    let out = smoke(dir.path(), "unpacked/package", Some("unpacked/package"));
    assert!(!out.status.success(), "{}", say(&out));
    assert!(say(&out).contains("smoke: FAILED: the download holds stencil files that are not the build's"), "{}", say(&out));
    assert!(!say(&out).contains("diacraft-cli --version"), "no program was run: {}", say(&out));
    // The licence-only mode of a mounted image looks at the app's stencil files too.
    let image = dir.path().join("image");
    std::fs::create_dir_all(&image).unwrap();
    for file in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "ATTRIBUTION.md", "THIRD-PARTY-LICENSES.txt"] {
        std::fs::copy(xtask::root().join(file), image.join(file)).unwrap();
    }
    std::fs::create_dir_all(image.join("DiaCraft.app/Contents/Resources")).unwrap();
    std::fs::rename(dir.path().join("unpacked/package/stencils"), image.join("DiaCraft.app/Contents/Resources/stencils")).unwrap();
    let out = Command::new("bash")
        .env("PATH", crate::script_path())
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .arg(xtask::root().join("packaging/smoke.sh"))
        .arg("--licences")
        .arg(&image)
        .output()
        .unwrap();
    assert!(!out.status.success() && say(&out).contains("stencil files that are not the build's"), "{}", say(&out));
    std::fs::write(
        image.join("DiaCraft.app/Contents/Resources/stencils").join(&crate::ci::packaging::stencil_files()[0].0),
        &crate::ci::packaging::stencil_files()[0].1,
    )
    .unwrap();
    let out = Command::new("bash")
        .env("PATH", crate::script_path())
        .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
        .arg(xtask::root().join("packaging/smoke.sh"))
        .arg("--licences")
        .arg(&image)
        .output()
        .unwrap();
    assert!(out.status.success() && say(&out).contains("DiaCraft.app/Contents/Resources/stencils: ok"), "{}", say(&out));
    // The folder of an installed package, looked at alone.
    let folder = image.join("DiaCraft.app/Contents/Resources/stencils");
    let look = |folder: &Path| {
        Command::new("bash")
            .env("PATH", crate::script_path())
            .env("DIACRAFT_STENCIL_INDEX", dir.path().join("index"))
            .arg(xtask::root().join("packaging/smoke.sh"))
            .arg("--stencil-files")
            .arg(folder)
            .output()
            .unwrap()
    };
    let out = look(&folder);
    assert!(out.status.success() && say(&out).contains("smoke: stencil files in "), "{}", say(&out));
    std::fs::remove_file(folder.join(&crate::ci::packaging::stencil_files()[1].0)).unwrap();
    let out = look(&folder);
    assert!(!out.status.success() && say(&out).contains("1 missing:") && say(&out).contains("cargo xtask stencils"), "{}", say(&out));
    let out = look(&dir.path().join("no-such-folder"));
    assert!(!out.status.success() && say(&out).contains("there is no folder"), "{}", say(&out));
}
